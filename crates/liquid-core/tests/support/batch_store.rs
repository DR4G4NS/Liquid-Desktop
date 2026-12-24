//! Real SQLite transactions for private batch intentions. No mocked commits.
use super::tests::sample;
use super::*;

fn draft(directory: &Path, count: usize) -> StoredBatch {
    let text = (0..count)
        .map(|index| format!("https://example.test/file-{index}.bin?token=batch-private-secret"))
        .collect::<Vec<_>>()
        .join("\n");
    crate::batch::create(
        text,
        directory.to_path_buf(),
        "Batch fixture".into(),
        Uuid::new_v4(),
    )
    .unwrap()
}

fn planned(batch: &StoredBatch, mode: StartMode, jobs: &[StoredJob]) -> BatchSubmissionPlan {
    crate::batch::plan(batch, jobs, batch.revision, mode).unwrap()
}

#[tokio::test]
async fn create_patch_remove_and_replay_keep_durable_identity_without_resurrection() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let original = draft(directory.path(), 2);
    assert!(
        store
            .batch_by_create_key(Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
    let saved = store.create_batch(original.clone()).await.unwrap();
    assert_eq!(saved.revision, 1);
    let mut regenerated = draft(directory.path(), 2);
    regenerated.create_key = original.create_key;
    regenerated.create_fingerprint = original.create_fingerprint.clone();
    let replayed = store.create_batch(regenerated).await.unwrap();
    assert_eq!(replayed.id, saved.id);
    assert_eq!(replayed.entries[0].add_key, saved.entries[0].add_key);
    let mut edited = saved.clone();
    edited.entries[0].selected = false;
    edited.entries[1].url = "https://example.test/replaced?secret=still-private".into();
    edited.revision = 900; // The Store owns the control revision.
    let edited = store.save_batch(edited, saved.revision).await.unwrap();
    assert_eq!(edited.revision, 2);
    assert_eq!(
        store
            .save_batch(saved.clone(), saved.revision)
            .await
            .err()
            .unwrap()
            .code,
        "revision_conflict"
    );
    let mut changed_key = edited.clone();
    changed_key.entries[0].add_key = Uuid::new_v4();
    assert_eq!(
        store
            .save_batch(changed_key, edited.revision)
            .await
            .err()
            .unwrap()
            .code,
        "invalid_batch_edit"
    );
    store
        .remove_batch(edited.id, edited.revision)
        .await
        .unwrap();
    store
        .remove_batch(edited.id, edited.revision)
        .await
        .unwrap(); // ACK-loss replay.
    assert!(store.load_batches().await.unwrap().is_empty());
    let removed = store
        .batch_by_create_key(original.create_key)
        .await
        .unwrap()
        .unwrap();
    assert!(removed.removed && removed.entries.is_empty() && removed.name.is_empty());
    assert!(removed.directory.as_os_str().is_empty() && removed.last_submission.is_none());
    assert_eq!(removed.revision, 3);
    assert_eq!(removed.id, saved.id);
    assert_eq!(removed.create_fingerprint, original.create_fingerprint);
    assert_eq!(
        store.create_batch(original).await.err().unwrap().code,
        "batch_removed"
    );
    assert!(store.load().await.unwrap().0.is_empty());
    assert_eq!(store.events(0).await.unwrap().0, 0);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert!(reopened.load_batches().await.unwrap().is_empty());
    assert_eq!(
        reopened
            .batch_by_create_key(removed.create_key)
            .await
            .unwrap()
            .unwrap()
            .revision,
        3
    );
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn submit_rollback_is_atomic_across_jobs_requests_events_and_batch_results() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let saved = store
        .create_batch(draft(directory.path(), 2))
        .await
        .unwrap();
    let connection = Connection::open(&path).unwrap();
    // Only a generated UUID is interpolated into this fixture's trigger.
    connection.execute_batch(&format!("CREATE TRIGGER fail_batch_second BEFORE INSERT ON requests WHEN NEW.key='{}' BEGIN SELECT RAISE(ABORT,'injected batch transaction failure'); END;", saved.entries[1].add_key)).unwrap();
    assert_eq!(
        store
            .submit_batch(planned(&saved, StartMode::Held, &[]))
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert!(store.load().await.unwrap().0.is_empty());
    assert_eq!(store.events(0).await.unwrap().0, 0);
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM requests", [], |row| row
                .get::<_, u32>(0))
            .unwrap(),
        0
    );
    let unchanged = store.load_batches().await.unwrap().remove(0);
    assert_eq!(unchanged.revision, saved.revision);
    assert!(
        unchanged.last_submission.is_none()
            && unchanged.entries.iter().all(|entry| entry.job_id.is_none())
    );
    connection
        .execute_batch("DROP TRIGGER fail_batch_second;")
        .unwrap();
    drop(connection);
    let commit = store
        .submit_batch(planned(&saved, StartMode::Held, &[]))
        .await
        .unwrap();
    assert_eq!(commit.jobs.len(), 2);
    assert_eq!(commit.cursor, 2);
    assert!(
        commit
            .jobs
            .iter()
            .all(|record| record.job.state == JobState::Held && record.job.generation == 0)
    );
    assert_eq!(commit.batch.revision, 2);
    assert!(
        commit
            .batch
            .entries
            .iter()
            .all(|entry| entry.job_id.is_some())
    );
    let public_result =
        serde_json::to_string(commit.batch.last_submission.as_ref().unwrap()).unwrap();
    let public_events = serde_json::to_string(&store.events(0).await.unwrap().2).unwrap();
    assert!(
        !public_result.contains("batch-private-secret")
            && !public_events.contains("batch-private-secret")
    );
    // The actual signed input belongs only to the private row, not the result.
    assert!(commit.batch.entries[0].url.contains("batch-private-secret"));
    let mut edited = commit.batch.clone();
    edited.entries[0].selected = false;
    let edited = store
        .save_batch(edited, commit.batch.revision)
        .await
        .unwrap();
    assert!(!edited.entries[0].selected);
    for kind in 0..3 {
        let mut invalid = edited.clone();
        match kind {
            0 => invalid.entries[0].url = "https://example.test/other".into(),
            1 => invalid.entries[0].destination = directory.path().join("other.bin"),
            _ => invalid.entries[0].job_id = Some(Uuid::new_v4()),
        }
        assert_eq!(
            store
                .save_batch(invalid, edited.revision)
                .await
                .err()
                .unwrap()
                .code,
            "invalid_batch_edit"
        );
    }
    store.close().await.unwrap();
}

#[tokio::test]
async fn submission_replay_and_selected_start_never_reinsert_or_restart_jobs() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let saved = store
        .create_batch(draft(directory.path(), 2))
        .await
        .unwrap();
    let commit = store
        .submit_batch(planned(&saved, StartMode::Held, &[]))
        .await
        .unwrap();
    let replay = store
        .submit_batch(BatchSubmissionPlan {
            id: saved.id,
            expected_revision: saved.revision,
            start_mode: StartMode::Held,
            entries: vec![],
        })
        .await
        .unwrap();
    assert_eq!(replay.cursor, commit.cursor);
    assert_eq!(replay.batch.revision, commit.batch.revision);
    assert_eq!(replay.jobs.len(), 2);
    assert_eq!(store.load().await.unwrap().0.len(), 2);
    assert_eq!(
        store
            .submit_batch(BatchSubmissionPlan {
                id: saved.id,
                expected_revision: saved.revision,
                start_mode: StartMode::Immediate,
                entries: vec![]
            })
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    let mut selected = commit.batch.clone();
    selected.entries[1].selected = false;
    let selected = store
        .save_batch(selected, commit.batch.revision)
        .await
        .unwrap();
    let started = store
        .submit_batch(planned(&selected, StartMode::Immediate, &replay.jobs))
        .await
        .unwrap();
    assert_eq!(started.cursor, commit.cursor + 1);
    assert_eq!(started.jobs.len(), 1);
    assert_eq!(started.jobs[0].job.id, commit.jobs[0].job.id);
    assert_eq!(started.jobs[0].job.generation, 0);
    assert_eq!(
        started.jobs[0].job.revision,
        commit.jobs[0].job.revision + 1
    );
    assert_eq!(started.jobs[0].job.state, JobState::Queued);
    assert_eq!(
        started.batch.last_submission.as_ref().unwrap().results[0].status,
        BatchEntryStatus::Started
    );
    let (_, _, events) = store.events(0).await.unwrap();
    assert_eq!(events.len(), 3);
    let restarted = store
        .submit_batch(BatchSubmissionPlan {
            id: saved.id,
            expected_revision: selected.revision,
            start_mode: StartMode::Immediate,
            entries: vec![],
        })
        .await
        .unwrap();
    assert_eq!(restarted.cursor, started.cursor);
    assert_eq!(restarted.jobs[0].job.revision, started.jobs[0].job.revision);
    assert_eq!(
        store
            .submit_batch(BatchSubmissionPlan {
                id: saved.id,
                expected_revision: saved.revision,
                start_mode: StartMode::Held,
                entries: vec![]
            })
            .await
            .err()
            .unwrap()
            .code,
        "revision_conflict"
    );
    let all = store.load().await.unwrap().0;
    assert_eq!(
        all.iter()
            .find(|record| record.job.id == commit.jobs[1].job.id)
            .unwrap()
            .job
            .state,
        JobState::Held
    );
    // A stale Start plan is a durable per-row rejection, not an implicit retry.
    let stale = store
        .submit_batch(BatchSubmissionPlan {
            id: saved.id,
            expected_revision: started.batch.revision,
            start_mode: StartMode::Immediate,
            entries: vec![BatchPlannedEntry::Start {
                entry_id: saved.entries[0].id,
                record: Box::new(commit.jobs[0].clone()),
            }],
        })
        .await
        .unwrap();
    let result = &stale.batch.last_submission.as_ref().unwrap().results[0];
    assert_eq!(result.status, BatchEntryStatus::Rejected);
    assert_eq!(result.problem.as_ref().unwrap().code, "revision_conflict");
    assert_eq!(stale.cursor, started.cursor);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    let recovered = reopened.load_batches().await.unwrap().remove(0);
    assert_eq!(recovered.revision, stale.batch.revision);
    assert_eq!(recovered.entries[0].job_id, Some(commit.jobs[0].job.id));
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn capacity_rejection_is_partial_durable_and_replays_at_full_profile_capacity() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let saved = store
        .create_batch(draft(directory.path(), 2))
        .await
        .unwrap();
    // Bounded SQL fixture, not16K API calls or a full private-record load.
    super::capacity_policy_tests::seed_jobs(&path, crate::service::MAX_JOBS - 1, false);
    let jobs = Vec::new(); // Fixture URLs do not overlap the two draft entries.
    let commit = store
        .submit_batch(planned(&saved, StartMode::Held, &jobs))
        .await
        .unwrap();
    let results = &commit.batch.last_submission.as_ref().unwrap().results;
    assert_eq!(results[0].status, BatchEntryStatus::Accepted);
    assert_eq!(results[1].status, BatchEntryStatus::Rejected);
    assert_eq!(
        results[1].problem.as_ref().unwrap().code,
        "profile_capacity"
    );
    assert_eq!(commit.cursor, 1);
    assert_eq!(
        store.startup_catalog().await.unwrap().counts.records,
        crate::service::MAX_JOBS as u64
    );
    assert_eq!(commit.batch.entries[0].job_id, results[0].job_id);
    assert!(commit.batch.entries[1].job_id.is_none());
    let replay = store
        .submit_batch(BatchSubmissionPlan {
            id: saved.id,
            expected_revision: saved.revision,
            start_mode: StartMode::Held,
            entries: vec![],
        })
        .await
        .unwrap();
    assert_eq!(replay.cursor, commit.cursor);
    assert_eq!(
        serde_json::to_string(&replay.batch.last_submission).unwrap(),
        serde_json::to_string(&commit.batch.last_submission).unwrap()
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn batch_active_history_and_input_limits_never_evict_idempotency_tombstones() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut first = None;
    for index in 0..MAX_BATCHES {
        let mut batch = draft(directory.path(), 1);
        batch.name = format!("Batch{index}");
        let saved = store.create_batch(batch).await.unwrap();
        if first.is_none() {
            first = Some(saved);
        }
    }
    let first = first.unwrap();
    assert_eq!(store.load_batches().await.unwrap().len(), MAX_BATCHES);
    assert_eq!(
        store.create_batch(first.clone()).await.unwrap().id,
        first.id
    );
    assert_eq!(
        store
            .create_batch(draft(directory.path(), 1))
            .await
            .err()
            .unwrap()
            .code,
        "batch_capacity"
    );
    store.remove_batch(first.id, first.revision).await.unwrap();
    let replacement = store
        .create_batch(draft(directory.path(), 1))
        .await
        .unwrap();
    let mut connection = Connection::open(&path).unwrap();
    let tx = connection.transaction().unwrap();
    for _ in MAX_BATCHES + 1..MAX_BATCH_HISTORY {
        let mut tombstone = first.clone();
        tombstone.id = Uuid::new_v4();
        tombstone.create_key = Uuid::new_v4();
        tombstone.removed = true;
        tombstone.entries.clear();
        tombstone.name.clear();
        tombstone.directory.clear();
        tombstone.last_submission = None;
        tx.execute(
            "INSERT INTO batches(id,create_key,record) VALUES(?1,?2,?3)",
            params![
                tombstone.id.to_string(),
                tombstone.create_key.to_string(),
                serde_json::to_string(&tombstone).unwrap()
            ],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    drop(connection);
    assert_eq!(
        store.create_batch(replacement.clone()).await.unwrap().id,
        replacement.id
    );
    assert_eq!(
        store.create_batch(first.clone()).await.err().unwrap().code,
        "batch_removed"
    );
    assert_eq!(
        store
            .create_batch(draft(directory.path(), 1))
            .await
            .err()
            .unwrap()
            .code,
        "batch_history_capacity"
    );
    let mut too_many = draft(directory.path(), MAX_BATCH_ENTRIES);
    let mut extra = too_many.entries[0].clone();
    extra.id = u16::MAX;
    extra.add_key = Uuid::new_v4();
    too_many.entries.push(extra);
    assert_eq!(
        store.create_batch(too_many).await.err().unwrap().code,
        "invalid_batch_edit"
    );
    let mut too_large = draft(directory.path(), 1);
    too_large.entries[0].url = "x".repeat(MAX_BATCH_TEXT_BYTES + 1);
    assert_eq!(
        store.create_batch(too_large).await.err().unwrap().code,
        "invalid_batch_edit"
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn schema_nine_migration_creates_batches_and_preserves_old_jobs_keys_events_and_backup() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let key = Uuid::new_v4();
    let (original, original_cursor) = store
        .insert(sample(), key, "schema9-key".into())
        .await
        .unwrap();
    let (_, _, original_events) = store.events(0).await.unwrap();
    let original_events = serde_json::to_string(&original_events).unwrap();
    let limits = GlobalLimits {
        active_jobs: 50,
        volume_writers: 50,
        ..Default::default()
    };
    store.set_limits(limits.clone(), 0).await.unwrap();
    store.close().await.unwrap();
    let connection = Connection::open(&path).unwrap();
    usage::remove_for_legacy_fixture(&connection);
    connection
        .execute_batch("DROP TABLE batches; PRAGMA user_version=9;")
        .unwrap();
    connection.close().unwrap();
    let migrated = Store::open(&path).unwrap();
    assert!(migrated.load_batches().await.unwrap().is_empty());
    let (loaded, migrated_cursor) = migrated.load().await.unwrap();
    assert_eq!(migrated_cursor, original_cursor);
    assert_eq!(
        serde_json::to_string(&loaded[0]).unwrap(),
        serde_json::to_string(&original).unwrap()
    );
    assert_eq!(migrated.limits().await.unwrap(), (limits, 1));
    assert_eq!(
        serde_json::to_string(&migrated.events(0).await.unwrap().2).unwrap(),
        original_events
    );
    assert_eq!(
        migrated
            .insert(sample(), key, "schema9-key".into())
            .await
            .unwrap()
            .0
            .job
            .id,
        original.job.id
    );
    migrated
        .create_batch(draft(directory.path(), 1))
        .await
        .unwrap();
    migrated.close().await.unwrap();
    let backup_path = path.with_extension("v9-backup.sqlite");
    let bytes = std::fs::read(&backup_path).unwrap();
    for (database, version, batches) in [(&path, SCHEMA_VERSION, 1), (&backup_path, 9, 0)] {
        let connection =
            Connection::open_with_flags(database, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            version
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='batches'",
                    [],
                    |row| row.get::<_, u32>(0)
                )
                .unwrap(),
            batches
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT fingerprint FROM requests WHERE key=?1",
                    [key.to_string()],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
            "schema9-key"
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT record FROM jobs WHERE id=?1",
                    [original.job.id.to_string()],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
            serde_json::to_string(&original).unwrap()
        );
    }
    Store::open(&path).unwrap().close().await.unwrap();
    assert_eq!(std::fs::read(backup_path).unwrap(), bytes);
}
