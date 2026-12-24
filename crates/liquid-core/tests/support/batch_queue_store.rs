//! Real SQLite transactions for frozen batch queue snapshots. These metadata
//! fixtures do not claim HTTP transfer, device-failure or platform coverage.
use super::tests::sample;
use super::*;
use liquid_protocol::{TransferMode, TransferPolicy, batch::BatchPlacement};

async fn create_queue(store: &Store, directory: &Path, name: &str) -> Queue {
    let mut queue = Queue::general();
    queue.id = Uuid::new_v4();
    queue.config.name = name.into();
    queue.config.directory = Some(directory.to_path_buf());
    queue.config.policy = Some(TransferPolicy {
        mode: TransferMode::Sequential,
        max_streams: 2,
        bytes_per_second: Some(128 * 1024),
    });
    store
        .create_queue(queue, Uuid::new_v4(), format!("queue-{name}"))
        .await
        .unwrap()
}

fn origin(queue: &Queue) -> OptionOrigin {
    OptionOrigin::Queue {
        id: queue.id,
        revision: queue.revision,
    }
}

fn draft(directory: &Path, count: usize) -> StoredBatch {
    crate::batch::create(
        (0..count)
            .map(|index| format!("https://example.test/file-{index}.bin?token=private"))
            .collect::<Vec<_>>()
            .join("\n"),
        directory.to_path_buf(),
        "Snapshot metadata".into(),
        Uuid::new_v4(),
    )
    .unwrap()
}

fn apply_snapshot(mut batch: StoredBatch, queue: &Queue) -> StoredBatch {
    batch.placement = Some(BatchPlacement {
        policy_origins: None,
        configuration_stamp: None,
        queue_id: queue.id,
        queue_revision: queue.revision,
        priority: Priority::High,
        policy: queue.effective_policy(),
        policy_origin: queue.policy_origin(),
    });
    batch.directory_origin = origin(queue);
    for entry in &mut batch.entries {
        if entry.job_id.is_none() {
            entry.directory_origin = origin(queue);
        }
    }
    batch
}

fn plan(batch: &StoredBatch, jobs: &[StoredJob], mode: StartMode) -> BatchSubmissionPlan {
    let mut plan = crate::batch::plan(batch, jobs, batch.revision, mode).unwrap();
    for (index, entry) in plan.entries.iter_mut().enumerate() {
        if let BatchPlannedEntry::New { record, .. } | BatchPlannedEntry::Start { record, .. } =
            entry
        {
            record.job.placement.order = 100 + u64::try_from(index).unwrap();
        }
    }
    plan
}

async fn current(store: &Store, batch: &StoredBatch) -> StoredBatch {
    store
        .batch_by_create_key(batch.create_key)
        .await
        .unwrap()
        .unwrap()
}

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).unwrap()
}

#[tokio::test]
async fn pending_rows_keep_the_queue_alive_even_unselected_and_tombstones_clear_snapshot_data() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let queue = create_queue(&store, directory.path(), "Pending").await;
    let mut batch = apply_snapshot(draft(directory.path(), 2), &queue);
    for entry in &mut batch.entries {
        entry.selected = false;
    }
    let batch = store.create_batch(batch).await.unwrap();
    assert!(store.load().await.unwrap().0.is_empty());
    assert_eq!(
        store
            .remove_queue(queue.id, queue.revision)
            .await
            .err()
            .unwrap()
            .code,
        "queue_in_use"
    );
    let mut newer = queue.clone();
    newer.config.policy.as_mut().unwrap().max_streams = 3;
    let newer = store.save_queue(newer, queue.revision).await.unwrap();
    let saved = store
        .save_batch(batch.clone(), batch.revision)
        .await
        .unwrap();
    assert_eq!(
        saved.placement, batch.placement,
        "A newer queue does not reinterpret an applied snapshot"
    );
    assert_eq!(saved.placement.as_ref().unwrap().queue_revision, 1);
    assert_eq!(saved.placement.as_ref().unwrap().policy.max_streams, 2);
    assert_eq!(
        store
            .remove_queue(queue.id, newer.revision)
            .await
            .err()
            .unwrap()
            .code,
        "queue_in_use"
    );
    store.remove_batch(saved.id, saved.revision).await.unwrap();
    let removed = current(&store, &saved).await;
    assert!(removed.removed && removed.entries.is_empty());
    assert!(removed.placement.is_none());
    assert_eq!(removed.directory_origin, OptionOrigin::Explicit);
    assert!(removed.name.is_empty() && removed.directory.as_os_str().is_empty());
    assert!(removed.last_submission.is_none());
    store.remove_queue(queue.id, newer.revision).await.unwrap();
    assert_eq!(
        store.create_batch(batch).await.err().unwrap().code,
        "batch_removed"
    );
    assert_eq!(store.events(0).await.unwrap().0, 0);
    store.close().await.unwrap();
}

#[tokio::test]
async fn create_and_reconfigure_validate_pending_membership_and_sql_failure_is_atomic() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let queue = create_queue(&store, directory.path(), "Valid").await;
    let original = apply_snapshot(draft(directory.path(), 2), &queue);
    let mut missing = original.clone();
    missing.placement.as_mut().unwrap().queue_id = Uuid::new_v4();
    assert_eq!(
        store.create_batch(missing).await.err().unwrap().code,
        "queue_not_found"
    );
    assert!(
        store
            .batch_by_create_key(original.create_key)
            .await
            .unwrap()
            .is_none()
    );
    let retired = create_queue(&store, directory.path(), "Retired").await;
    store
        .remove_queue(retired.id, retired.revision)
        .await
        .unwrap();
    assert_eq!(
        store
            .create_batch(apply_snapshot(original.clone(), &retired))
            .await
            .err()
            .unwrap()
            .code,
        "queue_removed"
    );
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TRIGGER batch_queue_abort_insert BEFORE INSERT ON batches BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    assert_eq!(
        store
            .create_batch(original.clone())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert!(store.load_batches().await.unwrap().is_empty());
    connection
        .execute_batch("DROP TRIGGER batch_queue_abort_insert;")
        .unwrap();
    let original = store.create_batch(original).await.unwrap();
    let mut missing = original.clone();
    missing.placement.as_mut().unwrap().queue_id = Uuid::new_v4();
    assert_eq!(
        store
            .save_batch(missing, original.revision)
            .await
            .err()
            .unwrap()
            .code,
        "queue_not_found"
    );
    assert_eq!(json(&current(&store, &original).await), json(&original));
    let next = create_queue(&store, directory.path(), "Next").await;
    let configured = apply_snapshot(original.clone(), &next);
    connection.execute_batch("CREATE TRIGGER batch_queue_abort_update BEFORE UPDATE ON batches BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    assert_eq!(
        store
            .save_batch(configured.clone(), original.revision)
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(json(&current(&store, &original).await), json(&original));
    assert_eq!(
        store
            .remove_queue(queue.id, queue.revision)
            .await
            .err()
            .unwrap()
            .code,
        "queue_in_use"
    );
    store.remove_queue(next.id, next.revision).await.unwrap();
    connection
        .execute_batch("DROP TRIGGER batch_queue_abort_update;")
        .unwrap();
    assert_eq!(
        store
            .save_batch(configured, original.revision)
            .await
            .err()
            .unwrap()
            .code,
        "queue_removed"
    );
    assert_eq!(json(&current(&store, &original).await), json(&original));
    assert!(store.load().await.unwrap().0.is_empty());
    assert_eq!(store.events(0).await.unwrap().0, 0);
    connection.close().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn submit_new_requires_exact_applied_snapshot_and_sql_abort_rolls_back_every_row() {
    for configured in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let queue = create_queue(&store, directory.path(), "Snapshot").await;
        let batch = draft(directory.path(), 2);
        let batch = store
            .create_batch(if configured {
                apply_snapshot(batch, &queue)
            } else {
                batch
            })
            .await
            .unwrap();
        for field in 0..5 {
            let mut wrong = plan(&batch, &[], StartMode::Held);
            let BatchPlannedEntry::New { record, .. } = &mut wrong.entries[1] else {
                panic!("new row")
            };
            match field {
                0 => {
                    record.job.placement.queue_id = if configured {
                        GENERAL_QUEUE_ID
                    } else {
                        queue.id
                    }
                }
                1 => {
                    record.job.placement.priority = if configured {
                        Priority::Low
                    } else {
                        Priority::High
                    }
                }
                2 => record.job.policy.max_streams = 63,
                3 => record.job.placement.policy_origin = OptionOrigin::Global,
                _ => record.job.placement.directory_origin = OptionOrigin::Global,
            }
            assert_eq!(
                store.submit_batch(wrong).await.err().unwrap().code,
                "invalid_batch_edit"
            );
            assert!(
                store.load().await.unwrap().0.is_empty(),
                "Earlier valid rows must roll back with a mismatched later row"
            );
            assert_eq!(store.events(0).await.unwrap().0, 0);
            assert_eq!(json(&current(&store, &batch).await), json(&batch));
        }
        let connection = Connection::open(&path).unwrap();
        assert_eq!(
            connection
                .query_row("SELECT COUNT(*) FROM requests", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        connection.execute_batch("CREATE TRIGGER batch_queue_abort_submit BEFORE UPDATE ON batches BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
        assert_eq!(
            store
                .submit_batch(plan(&batch, &[], StartMode::Held))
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
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(json(&current(&store, &batch).await), json(&batch));
        connection
            .execute_batch("DROP TRIGGER batch_queue_abort_submit;")
            .unwrap();
        let accepted = store
            .submit_batch(plan(&batch, &[], StartMode::Held))
            .await
            .unwrap();
        assert_eq!(accepted.jobs.len(), 2);
        for job in accepted.jobs {
            assert_eq!(job.job.state, JobState::Held);
            assert_eq!(job.job.generation, 0);
            assert_eq!(
                job.job.placement.queue_id,
                if configured {
                    queue.id
                } else {
                    GENERAL_QUEUE_ID
                }
            );
        }
        connection.close().unwrap();
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn partial_reconfiguration_keeps_accepted_jobs_and_submission_replay_then_starts_each_snapshot()
 {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let first_directory = directory.path().join("first");
    let next_directory = directory.path().join("next");
    std::fs::create_dir(&first_directory).unwrap();
    std::fs::create_dir(&next_directory).unwrap();
    let store = Store::open(&path).unwrap();
    let first = create_queue(&store, &first_directory, "First").await;
    let next = create_queue(&store, &next_directory, "Next").await;
    let mut changed = next.clone();
    changed.config.policy.as_mut().unwrap().max_streams = 5;
    let next = store.save_queue(changed, next.revision).await.unwrap();
    let mut batch = apply_snapshot(draft(&first_directory, 2), &first);
    // Real preparation rejects the second selected destination as a duplicate.
    batch.entries[1].destination = batch.entries[0].destination.clone();
    let batch = store.create_batch(batch).await.unwrap();
    let partial = store
        .submit_batch(plan(&batch, &[], StartMode::Held))
        .await
        .unwrap();
    assert_eq!(partial.jobs.len(), 1);
    let submission = partial.batch.last_submission.as_ref().unwrap();
    assert_eq!(submission.results[0].status, BatchEntryStatus::Accepted);
    assert_eq!(submission.results[1].status, BatchEntryStatus::Rejected);
    assert_eq!(
        submission.results[1].problem.as_ref().unwrap().code,
        "batch_destination_conflict"
    );
    let original_job = partial.jobs[0].clone();
    let mut configured = apply_snapshot(partial.batch.clone(), &next);
    configured.directory = next_directory.canonicalize().unwrap();
    configured.entries[1].destination = configured.directory.join("second.bin");
    configured.entries[1].problem = None;
    configured.last_submission = None; // Store must preserve the durable journal.
    for field in 0..3 {
        let mut invalid = configured.clone();
        match field {
            0 => invalid.entries[0].url = "https://example.test/forbidden".into(),
            1 => invalid.entries[0].destination = configured.directory.join("forbidden.bin"),
            _ => invalid.entries[0].directory_origin = OptionOrigin::Explicit,
        }
        assert_eq!(
            store
                .save_batch(invalid, partial.batch.revision)
                .await
                .err()
                .unwrap()
                .code,
            "invalid_batch_edit"
        );
    }
    let configured = store
        .save_batch(configured, partial.batch.revision)
        .await
        .unwrap();
    assert_eq!(
        json(&configured.last_submission),
        json(&partial.batch.last_submission)
    );
    for (old, new) in partial.batch.entries.iter().zip(&configured.entries) {
        assert_eq!(old.add_key, new.add_key);
        assert_eq!(old.job_id, new.job_id);
    }
    assert_eq!(configured.entries[0].directory_origin, origin(&first));
    assert_eq!(configured.entries[1].directory_origin, origin(&next));
    assert_eq!(json(&store.load().await.unwrap().0[0]), json(&original_job));
    let replay = store
        .submit_batch(BatchSubmissionPlan {
            id: batch.id,
            expected_revision: batch.revision,
            start_mode: StartMode::Held,
            entries: Vec::new(),
        })
        .await
        .unwrap();
    assert_eq!(json(&replay.jobs[0]), json(&original_job));
    assert_eq!(
        json(&replay.batch.last_submission),
        json(&partial.batch.last_submission)
    );
    assert_eq!(replay.batch.placement, configured.placement);
    let current_jobs = store.load().await.unwrap().0;
    let started = store
        .submit_batch(plan(&configured, &current_jobs, StartMode::Immediate))
        .await
        .unwrap();
    assert_eq!(started.jobs.len(), 2);
    let old = started
        .jobs
        .iter()
        .find(|job| job.job.id == original_job.job.id)
        .unwrap();
    let new = started
        .jobs
        .iter()
        .find(|job| job.job.id != original_job.job.id)
        .unwrap();
    assert_eq!(old.job.state, JobState::Queued);
    assert_eq!(old.job.generation, 0);
    assert_eq!(old.job.policy, original_job.job.policy);
    assert_eq!(old.job.destination, original_job.job.destination);
    assert_eq!(old.job.placement.queue_id, first.id);
    assert_eq!(old.job.placement.directory_origin, origin(&first));
    assert_eq!(new.job.placement.queue_id, next.id);
    assert_eq!(new.job.policy.max_streams, 5);
    assert_eq!(new.job.placement.directory_origin, origin(&next));
    assert_eq!(new.job.destination, configured.entries[1].destination);
    let expected_start_revision = configured.revision;
    for mut job in started.jobs {
        job.job.placement.queue_id = GENERAL_QUEUE_ID;
        job.job.revision += 1;
        store.update(job).await.unwrap();
    }
    store.remove_queue(first.id, first.revision).await.unwrap();
    store.remove_queue(next.id, next.revision).await.unwrap();
    // An all-accepted batch keeps historical provenance without a live binding.
    let historical = current(&store, &configured).await;
    let historical = store
        .save_batch(historical.clone(), historical.revision)
        .await
        .unwrap();
    assert_eq!(historical.placement, configured.placement);
    assert_eq!(historical.directory_origin, origin(&next));
    let replay = store
        .submit_batch(BatchSubmissionPlan {
            id: batch.id,
            expected_revision: expected_start_revision,
            start_mode: StartMode::Immediate,
            entries: Vec::new(),
        })
        .await
        .unwrap();
    assert_eq!(replay.jobs.len(), 2);
    assert!(
        replay
            .jobs
            .iter()
            .all(|job| job.job.placement.queue_id == GENERAL_QUEUE_ID)
    );
    assert_eq!(store.load().await.unwrap().0.len(), 2);
    store.close().await.unwrap();
}

#[tokio::test]
async fn retained_and_explicit_directory_origins_are_independent_of_a_new_membership_snapshot() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let first = create_queue(&store, directory.path(), "Directory source").await;
    let next = create_queue(&store, directory.path(), "Membership").await;
    let batch = store
        .create_batch(apply_snapshot(draft(directory.path(), 2), &first))
        .await
        .unwrap();
    let mut edited = batch.clone();
    edited.entries[1].destination = batch.directory.join("explicit.bin");
    edited.entries[1].directory_origin = OptionOrigin::Explicit;
    let edited = store.save_batch(edited, batch.revision).await.unwrap();
    let mut configured = edited.clone();
    configured.placement = apply_snapshot(edited.clone(), &next).placement;
    let configured = store.save_batch(configured, edited.revision).await.unwrap();
    assert_eq!(configured.directory_origin, origin(&first));
    assert_eq!(configured.entries[0].directory_origin, origin(&first));
    assert_eq!(
        configured.entries[1].directory_origin,
        OptionOrigin::Explicit
    );
    store.remove_queue(first.id, first.revision).await.unwrap();
    assert_eq!(
        store
            .remove_queue(next.id, next.revision)
            .await
            .err()
            .unwrap()
            .code,
        "queue_in_use"
    );
    let accepted = store
        .submit_batch(plan(&configured, &[], StartMode::Held))
        .await
        .unwrap();
    assert!(
        accepted
            .jobs
            .iter()
            .all(|job| job.job.placement.queue_id == next.id)
    );
    assert_eq!(
        accepted.jobs[0].job.placement.directory_origin,
        origin(&first)
    );
    assert_eq!(
        accepted.jobs[1].job.placement.directory_origin,
        OptionOrigin::Explicit
    );
    assert_eq!(
        accepted.jobs[1].job.destination,
        edited.entries[1].destination
    );
    store.close().await.unwrap();
}

fn metadata_rows(connection: &Connection) -> Vec<Vec<String>> {
    [
        "SELECT record FROM jobs ORDER BY rowid",
        "SELECT json_array(key,fingerprint,job_id) FROM requests ORDER BY rowid",
        "SELECT json_array(sequence,job) FROM events ORDER BY sequence",
        "SELECT json_array(id,create_key,record) FROM batches ORDER BY rowid",
        "SELECT json_array(id,create_key,fingerprint,record) FROM queues ORDER BY rowid",
        "SELECT json_array(id,revision,limits) FROM settings ORDER BY id",
    ]
    .into_iter()
    .map(|sql| {
        connection
            .prepare(sql)
            .unwrap()
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    })
    .collect()
}

#[tokio::test]
async fn schema_eleven_migration_keeps_literal_batch_job_request_event_and_backup_data() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let queue = create_queue(&store, directory.path(), "Existing single job").await;
    let key = Uuid::new_v4();
    let mut single = sample();
    single.job.state = JobState::Held;
    single.job.destination = directory.path().join("single.bin");
    single.job.policy = queue.effective_policy();
    single.job.placement.queue_id = queue.id;
    single.job.placement.policy_origin = queue.policy_origin();
    single.job.placement.directory_origin = origin(&queue);
    let (single, _) = store
        .insert(single, key, "single-schema11".into())
        .await
        .unwrap();
    let batch = store
        .create_batch(draft(directory.path(), 1))
        .await
        .unwrap();
    let accepted = store
        .submit_batch(plan(&batch, &[], StartMode::Held))
        .await
        .unwrap();
    let removed = store
        .create_batch(draft(directory.path(), 1))
        .await
        .unwrap();
    store
        .remove_batch(removed.id, removed.revision)
        .await
        .unwrap();
    let limits = GlobalLimits {
        active_jobs: 5,
        ..Default::default()
    };
    store.set_limits(limits.clone(), 0).await.unwrap();
    store.close().await.unwrap();

    let connection = Connection::open(&path).unwrap();
    let originals: Vec<(String, String)> = connection
        .prepare("SELECT id,record FROM batches ORDER BY rowid")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    for (id, record) in originals {
        let mut legacy: serde_json::Value = serde_json::from_str(&record).unwrap();
        let object = legacy.as_object_mut().unwrap();
        object.remove("placement");
        object.remove("directory_origin");
        for entry in object.get_mut("entries").unwrap().as_array_mut().unwrap() {
            entry.as_object_mut().unwrap().remove("directory_origin");
        }
        connection
            .execute(
                "UPDATE batches SET record=?1 WHERE id=?2",
                params![legacy.to_string(), id],
            )
            .unwrap();
    }
    usage::remove_for_legacy_fixture(&connection);
    connection.pragma_update(None, "user_version", 11).unwrap();
    let before = metadata_rows(&connection);
    connection.close().unwrap();

    let migrated = Store::open(&path).unwrap();
    let loaded = migrated.load_batches().await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, batch.id);
    assert!(loaded[0].placement.is_none());
    assert_eq!(loaded[0].directory_origin, OptionOrigin::Explicit);
    assert!(
        loaded[0]
            .entries
            .iter()
            .all(|entry| entry.directory_origin == OptionOrigin::Explicit)
    );
    assert_eq!(loaded[0].entries[0].job_id, Some(accepted.jobs[0].job.id));
    assert_eq!(
        json(&loaded[0].last_submission),
        json(&accepted.batch.last_submission)
    );
    let tombstone = migrated
        .batch_by_create_key(removed.create_key)
        .await
        .unwrap()
        .unwrap();
    assert!(tombstone.removed && tombstone.placement.is_none());
    assert_eq!(tombstone.directory_origin, OptionOrigin::Explicit);
    assert_eq!(migrated.limits().await.unwrap(), (limits, 1));
    let reconciled = migrated
        .job_by_key(key, "single-schema11".into())
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .expect("live retained job");
    assert_eq!(json(&reconciled), json(&single));
    assert_eq!(reconciled.job.state, JobState::Held);
    assert_eq!(reconciled.job.generation, 0);
    assert!(
        migrated
            .load()
            .await
            .unwrap()
            .0
            .iter()
            .all(|job| job.job.state == JobState::Held && job.job.generation == 0)
    );
    migrated.close().await.unwrap();

    let backup_path = path.with_extension("v11-backup.sqlite");
    let backup_bytes = std::fs::read(&backup_path).unwrap();
    for (database, version) in [(&path, SCHEMA_VERSION), (&backup_path, 11)] {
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
            metadata_rows(&connection),
            before,
            "Migration must not rewrite legacy JSON or reinterpret accepted snapshots"
        );
        assert_eq!(
            connection
                .pragma_query_value(None, "integrity_check", |row| row.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
    }
    let reopened = Store::open(&path).unwrap();
    reopened.close().await.unwrap();
    assert_eq!(std::fs::read(&backup_path).unwrap(), backup_bytes);
}
