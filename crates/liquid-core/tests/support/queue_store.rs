//! Queue metadata uses the real bounded SQLite worker and real transactions.
use super::tests::sample;
use super::*;
use liquid_protocol::queues::{OptionOrigin, Priority};

fn queue(name: &str) -> Queue {
    let mut queue = Queue::general();
    queue.id = Uuid::new_v4();
    queue.config.name = name.into();
    queue.config.active_jobs = 2;
    queue
}

#[tokio::test]
async fn batch_start_persists_new_fifo_order_without_copying_stale_snapshot_fields() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let draft = crate::batch::create(
        "https://example.test/held.bin?token=private".into(),
        directory.path().to_path_buf(),
        "Held earlier".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    let draft = store.create_batch(draft).await.unwrap();
    let mut hold = crate::batch::plan(&draft, &[], draft.revision, StartMode::Held).unwrap();
    for entry in &mut hold.entries {
        if let BatchPlannedEntry::New { record, .. } = entry {
            record.job.placement.order = 1;
        }
    }
    let held = store.submit_batch(hold).await.unwrap();
    let original = held.jobs[0].clone();
    assert_eq!(original.job.state, JobState::Held);
    assert_eq!(original.job.placement.order, 1);

    let mut later = sample();
    later.job.placement.order = 2;
    let (later, _) = store
        .insert(later, Uuid::new_v4(), "later".into())
        .await
        .unwrap();
    let expected_revision = held.batch.revision;
    let mut start = crate::batch::plan(
        &held.batch,
        &[original.clone(), later.clone()],
        expected_revision,
        StartMode::Immediate,
    )
    .unwrap();
    for entry in &mut start.entries {
        if let BatchPlannedEntry::Start { record, .. } = entry {
            record.job.placement.order = 3;
            // Only the actor-assigned order may cross this boundary. These
            // intentionally stale plan fields must not replace durable data.
            record.job.destination = directory.path().join("must-not-apply.bin");
            record.job.policy.max_streams = 1;
            record.job.placement.policy_origin = OptionOrigin::Global;
        }
    }
    let started = store.submit_batch(start).await.unwrap();
    let job = &started.jobs[0].job;
    assert_eq!(job.id, original.job.id);
    assert_eq!(job.state, JobState::Queued);
    assert_eq!(job.generation, 0);
    assert_eq!(
        job.placement.order, 3,
        "Start joins the end at acceptance, not at its earlier Held creation"
    );
    assert_eq!(job.destination, original.job.destination);
    assert_eq!(job.policy, original.job.policy);
    assert_eq!(
        job.placement.policy_origin,
        original.job.placement.policy_origin
    );
    assert_eq!(
        job.placement.directory_origin,
        original.job.placement.directory_origin
    );
    let events = store.events(0).await.unwrap().2;
    assert_eq!(
        events
            .iter()
            .rev()
            .find(|event| event.job().unwrap().id == job.id)
            .unwrap()
            .job()
            .unwrap()
            .placement
            .order,
        3
    );
    store.close().await.unwrap();

    let reopened = Store::open(&path).unwrap();
    let records = reopened.load().await.unwrap().0;
    let queues = reopened.load_queues().await.unwrap();
    let mut admission = crate::queues::Admission::default();
    assert_eq!(
        admission.next(&queues, &records, &std::collections::HashSet::new()),
        Some(later.job.id)
    );
    let replay = reopened
        .submit_batch(BatchSubmissionPlan {
            id: held.batch.id,
            expected_revision,
            start_mode: StartMode::Immediate,
            entries: Vec::new(),
        })
        .await
        .unwrap();
    assert_eq!(replay.jobs[0].job.id, job.id);
    assert_eq!(replay.jobs[0].job.placement.order, 3);
    assert_eq!(replay.cursor, started.cursor);
    assert_eq!(
        serde_json::to_string(&replay.jobs[0]).unwrap(),
        serde_json::to_string(&started.jobs[0]).unwrap()
    );
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn queue_create_edit_remove_replays_durable_identity_without_resurrection() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    assert_eq!(store.load_queues().await.unwrap(), vec![Queue::general()]);
    let key = Uuid::new_v4();
    let original = queue("Archivos Unicode ñ");
    assert!(
        store
            .queue_by_create_key(key, "intent".into())
            .await
            .unwrap()
            .is_none()
    );
    let saved = store
        .create_queue(original.clone(), key, "intent".into())
        .await
        .unwrap();
    let regenerated = queue("Ignored regenerated identity");
    let replayed = store
        .create_queue(regenerated, key, "intent".into())
        .await
        .unwrap();
    assert_eq!(saved, replayed);
    assert_eq!(saved.revision, 1);
    assert_eq!(
        store
            .create_queue(original.clone(), key, "changed".into())
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );

    let mut edited = saved.clone();
    edited.revision = 999; // Revisions belong to Store, not to a caller.
    edited.config.priority = Priority::High;
    edited.config.active_jobs = 1;
    edited.config.directory = Some(directory.path().to_path_buf());
    let edited = store.save_queue(edited, saved.revision).await.unwrap();
    assert_eq!(edited.revision, 2);
    assert_eq!(
        store
            .queue_by_create_key(key, "intent".into())
            .await
            .unwrap(),
        Some(edited.clone())
    );
    assert_eq!(
        store.save_queue(saved, 1).await.err().unwrap().code,
        "revision_conflict"
    );
    assert_eq!(
        store.remove_queue(edited.id, 1).await.err().unwrap().code,
        "revision_conflict"
    );
    let mut invalid = edited.clone();
    invalid.config.name.clear();
    assert_eq!(
        store.save_queue(invalid, 2).await.err().unwrap().code,
        "invalid_queue"
    );
    assert_eq!(store.load_queues().await.unwrap()[1], edited);
    store.remove_queue(edited.id, 2).await.unwrap();
    store.remove_queue(edited.id, 2).await.unwrap(); // Lost ACK replay.
    assert_eq!(store.load_queues().await.unwrap(), vec![Queue::general()]);
    assert_eq!(
        store
            .queue_by_create_key(key, "intent".into())
            .await
            .err()
            .unwrap()
            .code,
        "queue_removed"
    );
    assert_eq!(
        store
            .create_queue(original, key, "intent".into())
            .await
            .err()
            .unwrap()
            .code,
        "queue_removed"
    );
    assert_eq!(
        store
            .queue_by_create_key(key, "changed".into())
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    assert_eq!(
        store.save_queue(edited, 2).await.err().unwrap().code,
        "queue_removed"
    );
    assert!(store.load().await.unwrap().0.is_empty());
    assert_eq!(store.events(0).await.unwrap().0, 0);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(
        reopened.load_queues().await.unwrap(),
        vec![Queue::general()]
    );
    assert_eq!(
        reopened
            .queue_by_create_key(key, "intent".into())
            .await
            .err()
            .unwrap()
            .code,
        "queue_removed"
    );
    reopened.close().await.unwrap();
    let connection = Connection::open(&path).unwrap();
    let (record, fingerprint): (Option<String>, String) = connection
        .query_row(
            "SELECT record,fingerprint FROM queues WHERE create_key=?1",
            [key.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(
        record.is_none(),
        "Tombstones retain no directory, policy or name"
    );
    assert_eq!(fingerprint, "intent");
}

#[tokio::test]
async fn general_is_editable_but_protected_and_every_job_state_keeps_its_queue_reference() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store
            .remove_queue(GENERAL_QUEUE_ID, 1)
            .await
            .err()
            .unwrap()
            .code,
        "queue_protected"
    );
    let mut general = Queue::general();
    general.config.active_jobs = 3;
    let general = store.save_queue(general, 1).await.unwrap();
    assert_eq!(general.revision, 2);
    let created = store
        .create_queue(queue("Owned"), Uuid::new_v4(), "owned".into())
        .await
        .unwrap();
    let key = Uuid::new_v4();
    let mut record = sample();
    record.job.state = JobState::Held;
    record.job.placement.queue_id = created.id;
    record.job.placement.policy_origin = OptionOrigin::Queue {
        id: created.id,
        revision: 1,
    };
    record.job.placement.directory_origin = OptionOrigin::Queue {
        id: created.id,
        revision: 1,
    };
    let (mut record, original_cursor) = store
        .insert(record, key, "configured".into())
        .await
        .unwrap();
    assert_eq!(
        store.remove_queue(created.id, 1).await.err().unwrap().code,
        "queue_in_use"
    );
    assert!(
        store
            .job_by_key(Uuid::new_v4(), "configured".into())
            .await
            .unwrap()
            .is_none()
    );
    let found = store
        .job_by_key(key, "configured".into())
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .expect("live retained job");
    assert_eq!(found.job.id, record.job.id);
    assert_eq!(found.job.state, JobState::Held);
    assert_eq!(found.job.generation, 0);
    assert_eq!(store.load().await.unwrap().1, original_cursor);
    let error = store.job_by_key(key, "changed".into()).await.err().unwrap();
    assert_eq!(error.code, "idempotency_conflict");
    let diagnostic = serde_json::to_string(&error).unwrap();
    assert!(!diagnostic.contains("token=hidden"));
    for state in [JobState::Completed, JobState::Cancelled] {
        record.job.state = state;
        record.job.revision += 1;
        store.update(record.clone()).await.unwrap();
        assert_eq!(
            store.remove_queue(created.id, 1).await.err().unwrap().code,
            "queue_in_use"
        );
    }
    let destination = record.job.destination.clone();
    let policy = record.job.policy.clone();
    record.job.placement.queue_id = GENERAL_QUEUE_ID;
    record.job.revision += 1;
    store.update(record.clone()).await.unwrap();
    store.remove_queue(created.id, 1).await.unwrap();
    let reconciled = store
        .job_by_key(key, "configured".into())
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .expect("live retained job");
    assert_eq!(reconciled.job.id, record.job.id);
    assert_eq!(reconciled.job.state, JobState::Cancelled);
    assert_eq!(reconciled.job.generation, 0);
    assert_eq!(reconciled.job.destination, destination);
    assert_eq!(reconciled.job.policy, policy);
    assert_eq!(reconciled.job.placement.queue_id, GENERAL_QUEUE_ID);
    assert_eq!(store.load_queues().await.unwrap(), vec![general.clone()]);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.load_queues().await.unwrap(), vec![general]);
    assert_eq!(reopened.load().await.unwrap().0[0].job.id, record.job.id);
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn active_queue_capacity_includes_general_and_replays_before_rejecting_new_intents() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let first_key = Uuid::new_v4();
    let first = store
        .create_queue(queue("First"), first_key, "first".into())
        .await
        .unwrap();
    for index in 2..MAX_QUEUES {
        store
            .create_queue(
                queue(&format!("Queue {index}")),
                Uuid::new_v4(),
                format!("intent-{index}"),
            )
            .await
            .unwrap();
    }
    assert_eq!(store.load_queues().await.unwrap().len(), MAX_QUEUES);
    assert_eq!(
        store
            .create_queue(queue("Overflow"), Uuid::new_v4(), "overflow".into())
            .await
            .err()
            .unwrap()
            .code,
        "queue_capacity"
    );
    assert_eq!(
        store
            .create_queue(queue("Regenerated"), first_key, "first".into())
            .await
            .unwrap(),
        first
    );
    store.remove_queue(first.id, first.revision).await.unwrap();
    store
        .create_queue(
            queue("Capacity released"),
            Uuid::new_v4(),
            "replacement".into(),
        )
        .await
        .unwrap();
    assert_eq!(store.load_queues().await.unwrap().len(), MAX_QUEUES);
    store.close().await.unwrap();
}

#[tokio::test]
async fn queue_history_has_a_durable_bound_without_silent_key_eviction() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let key = Uuid::new_v4();
    let first = store
        .create_queue(queue("First"), key, "first".into())
        .await
        .unwrap();
    store.close().await.unwrap();
    let mut connection = Connection::open(&path).unwrap();
    let tx = connection.transaction().unwrap();
    // Synthetic tombstone metadata exercises only capacity, with real SQL.
    for _ in 1..MAX_QUEUE_HISTORY {
        tx.execute(
            "INSERT INTO queues(id,create_key,fingerprint,record) VALUES(?1,?2,'retained',NULL)",
            params![Uuid::new_v4().to_string(), Uuid::new_v4().to_string()],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    connection.close().unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store
            .create_queue(queue("Regenerated"), key, "first".into())
            .await
            .unwrap(),
        first
    );
    assert_eq!(
        store
            .create_queue(queue("Overflow"), Uuid::new_v4(), "overflow".into())
            .await
            .err()
            .unwrap()
            .code,
        "queue_history_capacity"
    );
    store.remove_queue(first.id, 1).await.unwrap();
    assert_eq!(
        store
            .queue_by_create_key(key, "first".into())
            .await
            .err()
            .unwrap()
            .code,
        "queue_removed"
    );
    assert_eq!(
        store
            .create_queue(queue("Still full"), Uuid::new_v4(), "new".into())
            .await
            .err()
            .unwrap()
            .code,
        "queue_history_capacity"
    );
    assert_eq!(store.load_queues().await.unwrap(), vec![Queue::general()]);
    store.close().await.unwrap();
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM queues WHERE create_key IS NOT NULL",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        i64::try_from(MAX_QUEUE_HISTORY).unwrap()
    );
}

#[tokio::test]
async fn aborted_queue_transactions_leave_no_partial_create_edit_or_removal() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TRIGGER queue_abort_insert BEFORE INSERT ON queues BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    let key = Uuid::new_v4();
    let original = queue("Atomic");
    assert_eq!(
        store
            .create_queue(original.clone(), key, "atomic".into())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert!(
        store
            .queue_by_create_key(key, "atomic".into())
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(store.load_queues().await.unwrap(), vec![Queue::general()]);
    connection
        .execute_batch("DROP TRIGGER queue_abort_insert;")
        .unwrap();
    let original = store
        .create_queue(original, key, "atomic".into())
        .await
        .unwrap();
    connection.execute_batch("CREATE TRIGGER queue_abort_update BEFORE UPDATE ON queues BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    let mut edited = original.clone();
    edited.config.active_jobs = 1;
    assert_eq!(
        store.save_queue(edited, 1).await.err().unwrap().code,
        "storage_failure"
    );
    assert_eq!(
        store.remove_queue(original.id, 1).await.err().unwrap().code,
        "storage_failure"
    );
    assert_eq!(
        store
            .queue_by_create_key(key, "atomic".into())
            .await
            .unwrap(),
        Some(original.clone())
    );
    connection
        .execute_batch("DROP TRIGGER queue_abort_update;")
        .unwrap();
    store.remove_queue(original.id, 1).await.unwrap();
    assert_eq!(store.events(0).await.unwrap().0, 0);
    connection.close().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn schema_ten_migration_preserves_legacy_held_job_events_batches_and_backup_bytes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let key = Uuid::new_v4();
    let mut held = sample();
    held.job.state = JobState::Held;
    let store = Store::open(&path).unwrap();
    let (held, original_cursor) = store
        .insert(held, key, "legacy-configured".into())
        .await
        .unwrap();
    let batch = crate::batch::create(
        "https://example.test/legacy?token=private".into(),
        directory.path().to_path_buf(),
        "Legacy".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    let batch = store.create_batch(batch).await.unwrap();
    let limits = GlobalLimits {
        active_jobs: 5,
        ..Default::default()
    };
    store.set_limits(limits.clone(), 0).await.unwrap();
    store.close().await.unwrap();
    let mut legacy = serde_json::to_value(&held).unwrap();
    legacy["job"].as_object_mut().unwrap().remove("placement");
    let legacy_json = legacy.to_string();
    let legacy_event_json = legacy["job"].to_string();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "UPDATE jobs SET record=?1 WHERE id=?2",
            params![legacy_json, held.job.id.to_string()],
        )
        .unwrap();
    connection
        .execute("UPDATE events SET job=?1", [&legacy_event_json])
        .unwrap();
    usage::remove_for_legacy_fixture(&connection);
    connection
        // Seed the actual schema10 table set: later indexes must not survive a
        // fixture downgrade or mask migration work. Keep foreign keys enabled.
        .execute_batch(
            "DROP TABLE job_catalog; DROP TABLE catalog_state;
            DROP TABLE retired_legacy; DROP TABLE library_items; DROP TABLE retired_jobs;
            DROP TABLE library_state; DROP TABLE library_revision; DROP TABLE request_intents;
            DROP TABLE transfer_profiles; DROP TABLE transfer_defaults; DROP TABLE queues;
            PRAGMA user_version=10;",
        )
        .unwrap();
    let tables: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        tables,
        [
            "batches",
            "block_generations",
            "blocks",
            "events",
            "jobs",
            "requests",
            "settings",
            "sqlite_sequence"
        ]
    );
    connection.close().unwrap();

    let migrated = Store::open(&path).unwrap();
    assert_eq!(
        migrated.load_queues().await.unwrap(),
        vec![Queue::general()]
    );
    let (records, migrated_cursor) = migrated.load().await.unwrap();
    assert_eq!(migrated_cursor, original_cursor);
    assert_eq!(records[0].job.id, held.job.id);
    assert_eq!(records[0].job.state, JobState::Held);
    assert_eq!(records[0].job.generation, 0);
    assert_eq!(records[0].job.placement, Default::default());
    assert_eq!(
        migrated
            .job_by_key(key, "legacy-configured".into())
            .await
            .unwrap()
            .unwrap()
            .into_job()
            .expect("live retained job")
            .job
            .id,
        held.job.id
    );
    assert_eq!(migrated.load_batches().await.unwrap()[0].id, batch.id);
    assert_eq!(migrated.limits().await.unwrap(), (limits, 1));
    migrated.close().await.unwrap();

    let backup_path = path.with_extension("v10-backup.sqlite");
    let backup_bytes = std::fs::read(&backup_path).unwrap();
    for (database, expected_version, queue_count) in
        [(&path, SCHEMA_VERSION, 1), (&backup_path, 10, 0)]
    {
        let connection =
            Connection::open_with_flags(database, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            expected_version
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='queues'",
                    [],
                    |row| row.get::<_, u32>(0)
                )
                .unwrap(),
            queue_count
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT record FROM jobs WHERE id=?1",
                    [held.job.id.to_string()],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
            legacy_json
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT job FROM events WHERE sequence=?1",
                    [i64::try_from(original_cursor).unwrap()],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
            legacy_event_json
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT fingerprint FROM requests WHERE key=?1",
                    [key.to_string()],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
            "legacy-configured"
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
    assert_eq!(
        std::fs::read(&backup_path).unwrap(),
        backup_bytes,
        "Reopening cannot replace the completed migration backup"
    );
}
