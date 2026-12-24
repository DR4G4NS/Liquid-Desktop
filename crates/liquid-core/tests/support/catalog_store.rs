//! Real SQLite control-index tests. Metadata fixtures do not claim physical
//! durability, transfers, production eviction or performance at 10000 rows.
use super::tests::sample;
use super::*;

fn rows(connection: &Connection) -> Vec<Vec<String>> {
    ["jobs", "requests", "events", "job_catalog", "catalog_state"]
        .into_iter()
        .map(|table| {
            let mut statement = connection
                .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
                .unwrap();
            let columns = statement.column_count();
            statement
                .query_map([], |row| {
                    Ok((0..columns)
                        .map(|n| format!("{:?}", row.get_ref(n).unwrap()))
                        .collect::<Vec<_>>()
                        .join("|"))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        })
        .collect()
}
fn ordinal(connection: &Connection, id: Uuid) -> i64 {
    connection
        .query_row(
            "SELECT ordinal FROM job_catalog WHERE job_id=?1",
            [id.to_string()],
            |row| row.get(0),
        )
        .unwrap()
}
fn seed_fifteen(path: &Path, records: &[StoredJob]) {
    let mut connection = Connection::open(path).unwrap();
    connection.execute_batch("PRAGMA foreign_keys=ON;CREATE TABLE jobs(id TEXT PRIMARY KEY,record TEXT NOT NULL);CREATE TABLE requests(key TEXT PRIMARY KEY,fingerprint TEXT NOT NULL,job_id TEXT NOT NULL REFERENCES jobs(id));CREATE TABLE events(sequence INTEGER PRIMARY KEY AUTOINCREMENT,job TEXT NOT NULL);").unwrap();
    let tx = connection.transaction().unwrap();
    for record in records {
        let json = serde_json::to_string_pretty(record).unwrap();
        tx.execute(
            "INSERT INTO jobs(id,record)VALUES(?1,?2)",
            params![record.job.id.to_string(), json],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO requests(key,fingerprint,job_id)VALUES(?1,'schema15-fixture',?2)",
            params![Uuid::new_v4().to_string(), record.job.id.to_string()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO events(job)VALUES(?1)",
            [serde_json::to_string(&record.job).unwrap()],
        )
        .unwrap();
    }
    // This helper is the unchanged <=15 DDL, deliberately excluding catalog16.
    create_block_tables(&tx).unwrap();
    tx.pragma_update(None, "user_version", 15).unwrap();
    tx.commit().unwrap();
    connection.close().unwrap();
}

#[tokio::test]
async fn projection_counts_epochs_and_ordinals_follow_only_relevant_changes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    assert_eq!(store.catalog_counts().await.unwrap().records, 0);
    let mut record = sample();
    record.job.placement.order = 4;
    let key = Uuid::new_v4();
    store
        .insert(record.clone(), key, "index".into())
        .await
        .unwrap();
    let connection = Connection::open(&path).unwrap();
    let first = store.catalog_counts().await.unwrap();
    assert_eq!((first.records, first.identities, first.requests), (1, 1, 1));
    assert_eq!(
        first.metadata_bytes,
        serde_json::to_string(&record).unwrap().len() as u64
    );
    assert_eq!(
        first.epochs,
        CatalogEpochs {
            membership: 1,
            ..Default::default()
        }
    );
    let original_ordinal = ordinal(&connection, record.job.id);
    store.update(record.clone()).await.unwrap();
    assert_eq!(store.catalog_counts().await.unwrap(), first);
    assert_eq!(ordinal(&connection, record.job.id), original_ordinal);
    assert_eq!(
        connection
            .query_row(
                "SELECT seq FROM sqlite_sequence WHERE name='job_catalog'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        original_ordinal
    );
    // Deliberate legacy telemetry metadata: not an actual transfer owner.
    record.job.received = 123;
    record.job.metrics.useful_bytes_per_second = 4096;
    store.update(record.clone()).await.unwrap();
    let progress = store.catalog_counts().await.unwrap();
    assert_eq!(progress.epochs, first.epochs);
    assert_eq!(
        progress.metadata_bytes,
        serde_json::to_string(&record).unwrap().len() as u64
    );
    assert_eq!(
        connection
            .query_row("SELECT runtime_dirty FROM job_catalog", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
    record.job.name = "日本語 Candidate".into();
    record.job.state = JobState::Held;
    record.job.placement.priority = Priority::High;
    record.job.placement.order = 10;
    record.job.revision += 1;
    store.update(record.clone()).await.unwrap();
    let changed = store.catalog_counts().await.unwrap();
    assert_eq!(
        changed.epochs,
        CatalogEpochs {
            membership: 1,
            states: 1,
            names: 1,
            queues: 1
        }
    );
    assert!(store.catalog_candidates().await.unwrap().is_empty());
    let queue = store.catalog_queue_counts().await.unwrap().remove(0);
    assert_eq!((queue.total, queue.held, queue.queued), (1, 1, 0));
    record.job.metrics = Default::default();
    store.update(record.clone()).await.unwrap();
    assert_eq!(
        connection
            .query_row("SELECT runtime_dirty FROM job_catalog", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(store.catalog_counts().await.unwrap().epochs, changed.epochs);
    record.job.name = record.job.name.to_uppercase();
    store.update(record).await.unwrap();
    assert_eq!(store.catalog_counts().await.unwrap().epochs, changed.epochs);
    store.close().await.unwrap();
}

#[tokio::test]
async fn current_literal_digests_are_private_and_do_not_reinterpret_add_evidence() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    store
        .insert(record.clone(), Uuid::new_v4(), "private-index".into())
        .await
        .unwrap();
    let connection = Connection::open(&path).unwrap();
    let read = || {
        connection
            .query_row(
                "SELECT url_digest,destination_digest FROM job_catalog",
                [],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .unwrap()
    };
    let before = read();
    let epochs = store.catalog_counts().await.unwrap().epochs;
    record.url = "http://localhost/current?token=changed&b=2&a=1".into();
    record.job.destination = "changed-secret.bin".into();
    store.update(record.clone()).await.unwrap();
    let after = read();
    assert_ne!(before, after);
    assert_eq!(after.0.len(), 64);
    assert_eq!(after.1.len(), 64);
    assert!(
        after
            .0
            .bytes()
            .chain(after.1.bytes())
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
    let schema = connection
        .query_row(
            "SELECT sql FROM sqlite_master WHERE name='job_catalog'",
            [],
            |r| r.get::<_, String>(0),
        )
        .unwrap();
    assert!(!schema.contains("canonical_destination"));
    assert_eq!(store.catalog_counts().await.unwrap().epochs, epochs);
    assert_eq!(
        connection
            .query_row("SELECT fingerprint FROM requests", [], |r| r
                .get::<_, String>(0))
            .unwrap(),
        "private-index"
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn heads_are_bounded_to_96_and_preserve_fifo_then_durable_insertion_order() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut queues = vec![Queue::general()];
    for index in 1..MAX_QUEUES {
        let mut queue = Queue::general();
        queue.id = Uuid::new_v4();
        queue.config.name = format!("Queue {index}");
        queues.push(
            store
                .create_queue(queue, Uuid::new_v4(), format!("queue-{index}"))
                .await
                .unwrap(),
        );
    }
    let mut first_ids = Vec::new();
    for queue in &queues {
        for priority in [Priority::Low, Priority::Normal, Priority::High] {
            let mut first = sample();
            first.job.id = Uuid::from_u128(u128::MAX - u128::try_from(first_ids.len()).unwrap());
            first.job.placement.queue_id = queue.id;
            first.job.placement.priority = priority;
            first.job.placement.order = 0;
            let mut second = first.clone();
            second.job.id = Uuid::new_v4();
            first_ids.push(first.job.id);
            store
                .insert(first, Uuid::new_v4(), "head".into())
                .await
                .unwrap();
            store
                .insert(second, Uuid::new_v4(), "later".into())
                .await
                .unwrap();
        }
    }
    let heads = store.catalog_candidates().await.unwrap();
    assert_eq!(heads.len(), 96);
    assert!(
        heads.iter().all(|head| first_ids.contains(&head.id)
            && head.ordinal > 0
            && head.enqueue_order == 0)
    );
    let counts = store.catalog_queue_counts().await.unwrap();
    assert_eq!(counts.len(), MAX_QUEUES);
    assert!(
        counts
            .iter()
            .all(|queue| queue.total == 6 && queue.queued == 6 && queue.held == 0)
    );
    let chosen = heads[0].id;
    let mut record = store
        .retained_job(chosen)
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .unwrap();
    record.job.state = JobState::Paused;
    record.job.revision += 1;
    store.update(record).await.unwrap();
    let next = store.catalog_candidates().await.unwrap();
    assert_eq!(next.len(), 96);
    assert!(!next.iter().any(|head| head.id == chosen));
    store.close().await.unwrap();
}

#[tokio::test]
async fn all_states_and_retirement_preserve_identity_but_remove_catalog_payload() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    let mut record = sample();
    let key = Uuid::new_v4();
    store
        .insert(record.clone(), key, "states".into())
        .await
        .unwrap();
    for state in [
        JobState::Held,
        JobState::Queued,
        JobState::Transferring,
        JobState::Pausing,
        JobState::Paused,
        JobState::Cancelling,
        JobState::Finalizing,
        JobState::Completed,
        JobState::Failed,
        JobState::Interrupted,
        JobState::Cancelled,
    ] {
        record.job.state = state.clone();
        record.job.revision += 1;
        store.update(record.clone()).await.unwrap();
        let actual: String = connection
            .query_row("SELECT state FROM job_catalog", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            actual,
            serde_json::to_value(state).unwrap().as_str().unwrap()
        );
    }
    let before = store.catalog_counts().await.unwrap();
    let receipt = store
        .retire_job(record.job.id, record.job.revision)
        .await
        .unwrap()
        .receipt;
    let after = store.catalog_counts().await.unwrap();
    assert_eq!(
        (
            after.records,
            after.metadata_bytes,
            after.identities,
            after.requests
        ),
        (0, 0, 1, 1)
    );
    assert_eq!(after.epochs.membership, before.epochs.membership + 1);
    assert_eq!(
        connection
            .query_row("SELECT record FROM jobs", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "{}"
    );
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*)FROM job_catalog", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert!(store.update(record).await.is_err());
    assert!(
        matches!(store.retained_job(receipt.id).await.unwrap(),Some(RetainedJob::Retired(value))if value==receipt)
    );
    assert!(store.insert(sample(), key, "states".into()).await.is_err());
    assert_eq!(store.catalog_counts().await.unwrap(), after);
    store.close().await.unwrap();
}

#[tokio::test]
async fn catalog_insert_update_remove_and_late_event_failures_roll_back_all_rows() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    for trigger in [
        "BEFORE INSERT ON job_catalog",
        "BEFORE UPDATE ON catalog_state",
        "BEFORE INSERT ON events",
    ] {
        let before = rows(&connection);
        connection
            .execute_batch(&format!(
                "CREATE TRIGGER fail_catalog {trigger} BEGIN SELECT RAISE(ABORT,'injected');END;"
            ))
            .unwrap();
        assert!(
            store
                .insert(sample(), Uuid::new_v4(), "injected-insert".into())
                .await
                .is_err()
        );
        assert_eq!(rows(&connection), before);
        connection
            .execute_batch("DROP TRIGGER fail_catalog")
            .unwrap();
    }
    let mut record = sample();
    record.job.state = JobState::Cancelled;
    store
        .insert(record.clone(), Uuid::new_v4(), "retire".into())
        .await
        .unwrap();
    for trigger in [
        "BEFORE UPDATE ON job_catalog",
        "BEFORE UPDATE ON catalog_state",
        "BEFORE INSERT ON events",
    ] {
        let before = rows(&connection);
        connection
            .execute_batch(&format!(
                "CREATE TRIGGER fail_catalog {trigger} BEGIN SELECT RAISE(ABORT,'injected');END;"
            ))
            .unwrap();
        let mut changed = record.clone();
        changed.job.name = "Updated".into();
        changed.job.revision += 1;
        assert!(store.update(changed).await.is_err());
        assert_eq!(rows(&connection), before);
        connection
            .execute_batch("DROP TRIGGER fail_catalog")
            .unwrap();
    }
    for trigger in [
        "BEFORE DELETE ON job_catalog",
        "BEFORE UPDATE ON catalog_state",
        "BEFORE INSERT ON retired_jobs",
    ] {
        let before = rows(&connection);
        connection
            .execute_batch(&format!(
                "CREATE TRIGGER fail_catalog {trigger} BEGIN SELECT RAISE(ABORT,'injected');END;"
            ))
            .unwrap();
        assert!(
            store
                .retire_job(record.job.id, record.job.revision)
                .await
                .is_err()
        );
        assert_eq!(rows(&connection), before);
        connection
            .execute_batch("DROP TRIGGER fail_catalog")
            .unwrap();
    }
    store.close().await.unwrap();
}

#[tokio::test]
async fn schema15_backfill_is_ordered_streamed_and_preserves_payload_events_and_backup() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let mut records = Vec::new();
    for index in 0..64 {
        let mut record = sample();
        record.job.placement.order = 0;
        record.job.name = format!("Metadata {index}");
        records.push(record);
    }
    seed_fifteen(&path, &records);
    let connection = Connection::open(&path).unwrap();
    let original: Vec<(String, String)> = connection
        .prepare("SELECT id,record FROM jobs ORDER BY rowid")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let events: i64 = connection
        .query_row("SELECT COUNT(*)FROM events", [], |r| r.get(0))
        .unwrap();
    connection.close().unwrap();
    let store = Store::open(&path).unwrap();
    let counts = store.catalog_counts().await.unwrap();
    assert_eq!(counts.records, 64);
    assert_eq!(counts.identities, 64);
    assert_eq!(counts.requests, 64);
    assert_eq!(
        counts.metadata_bytes,
        original
            .iter()
            .map(|(_, json)| json.len() as u64)
            .sum::<u64>()
    );
    let head = store.catalog_candidates().await.unwrap();
    assert_eq!(head.len(), 1);
    assert_eq!(head[0].id, records[0].job.id);
    store.close().await.unwrap();
    for (file, version, catalogs) in [
        (&path, SCHEMA_VERSION, 1),
        (&path.with_extension("v15-backup.sqlite"), 15, 0),
    ] {
        let connection =
            Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            version
        );
        let actual: Vec<(String, String)> = connection
            .prepare("SELECT id,record FROM jobs ORDER BY rowid")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(actual, original);
        assert_eq!(
            connection
                .query_row("SELECT COUNT(*)FROM events", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            events
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT COUNT(*)FROM sqlite_master WHERE name='job_catalog'",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            catalogs
        );
    }
    let backup = path.with_extension("v15-backup.sqlite");
    let bytes = std::fs::read(&backup).unwrap();
    let store = Store::open(&path).unwrap();
    store.close().await.unwrap();
    assert_eq!(std::fs::read(&backup).unwrap(), bytes);
}

#[test]
fn migration15_rejects_bad_identity_missing_queue_unrepresentable_revision_and_retired_anchor() {
    for kind in 0..4 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut record = sample();
        if kind == 1 {
            record.job.placement.queue_id = Uuid::new_v4();
        }
        if kind == 2 {
            record.job.revision = u64::MAX;
        }
        seed_fifteen(&path, &[record.clone()]);
        let connection = Connection::open(&path).unwrap();
        if kind == 0 {
            connection
                .execute(
                    "UPDATE jobs SET record=json_set(record,'$.job.id',?1)",
                    [Uuid::new_v4().to_string()],
                )
                .unwrap();
        }
        if kind == 3 {
            connection
                .execute("UPDATE jobs SET record='{}'", [])
                .unwrap();
        }
        let before: String = connection
            .query_row("SELECT record FROM jobs", [], |r| r.get(0))
            .unwrap();
        connection.close().unwrap();
        assert!(Store::open(&path).is_err());
        let connection = Connection::open(&path).unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            15
        );
        assert_eq!(
            connection
                .query_row("SELECT record FROM jobs", [], |r| r.get::<_, String>(0))
                .unwrap(),
            before
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT COUNT(*)FROM sqlite_master WHERE name='job_catalog'",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            0
        );
    }
}

#[tokio::test]
async fn legacy_acceptance_batch_new_start_and_block_delta_all_update_the_same_index() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let target = directory.path().join("held.bin");
    let intent = crate::legacy_add::Intent::new(
        StartMode::Held,
        "https://example.test/private?token=legacy".into(),
        target.clone(),
        None,
        Default::default(),
    )
    .unwrap();
    let prepared = intent.prepare(target.clone()).unwrap().0;
    store
        .commit_legacy_add(Uuid::new_v4(), intent, target, Some(prepared))
        .await
        .unwrap();
    let draft = crate::batch::create(
        "https://example.test/batch.bin".into(),
        directory.path().to_owned(),
        "Index batch".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    let draft = store.create_batch(draft).await.unwrap();
    let plan = crate::batch::plan(&draft, &[], draft.revision, StartMode::Held).unwrap();
    let accepted = store.submit_batch(plan).await.unwrap();
    assert_eq!(store.catalog_counts().await.unwrap().records, 2);
    assert!(store.catalog_candidates().await.unwrap().is_empty());
    let plan = crate::batch::plan(
        &accepted.batch,
        &accepted.jobs,
        accepted.batch.revision,
        StartMode::Immediate,
    )
    .unwrap();
    let started = store.submit_batch(plan).await.unwrap();
    let candidate = store.catalog_candidates().await.unwrap();
    assert_eq!(candidate.len(), 1);
    assert_eq!(candidate[0].id, started.jobs[0].job.id);
    assert_eq!(candidate[0].revision, started.jobs[0].job.revision);
    // Ledger hashes/identities are explicit synthetic metadata, not file bytes.
    let mut ledger =
        super::tests::begin_metadata_ledger(&store, 2 * crate::block_ledger::BLOCK_BYTES).await;
    let before = store.catalog_counts().await.unwrap();
    super::tests::metadata_coverage(&mut ledger, crate::block_ledger::BLOCK_BYTES);
    store
        .update_blocks(ledger.clone(), vec![super::tests::metadata_block(0)], false)
        .await
        .unwrap();
    let after = store.catalog_counts().await.unwrap();
    assert_eq!(after.epochs, before.epochs);
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        connection
            .query_row(
                "SELECT revision FROM job_catalog WHERE job_id=?1",
                [ledger.job.id.to_string()],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        i64::try_from(ledger.job.revision).unwrap()
    );
    let expected: i64 = connection
        .query_row(
            "SELECT SUM(length(CAST(record AS BLOB)))FROM jobs",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(after.metadata_bytes, u64::try_from(expected).unwrap());
    let baseline = rows(&connection);
    connection.execute_batch("CREATE TRIGGER fail_delta BEFORE UPDATE ON job_catalog BEGIN SELECT RAISE(ABORT,'delta index failure');END;").unwrap();
    super::tests::metadata_coverage(&mut ledger, 2 * crate::block_ledger::BLOCK_BYTES);
    assert!(
        store
            .update_blocks(ledger, vec![super::tests::metadata_block(1)], false)
            .await
            .is_err()
    );
    assert_eq!(rows(&connection), baseline);
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*)FROM blocks", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn schema15_retired_anchors_are_validated_but_never_indexed_or_rehydrated() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let mut record = sample();
    record.job.state = JobState::Cancelled;
    seed_fifteen(&path, &[record.clone()]);
    let connection = Connection::open(&path).unwrap();
    let receipt = RetiredRecord {
        id: record.job.id,
        previous_revision: record.job.revision,
        revision: record.job.revision + 1,
        sequence: 2,
    };
    connection
        .execute("UPDATE jobs SET record='{}'", [])
        .unwrap();
    connection.execute("DELETE FROM library_items", []).unwrap();
    connection.execute("DELETE FROM events", []).unwrap();
    connection
        .execute(
            "INSERT INTO events(sequence,job)VALUES(2,?1)",
            [serde_json::to_string(&EventChange::Retired {
                receipt: receipt.clone(),
            })
            .unwrap()],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO retired_jobs(id,previous_revision,revision,sequence)VALUES(?1,?2,?3,2)",
            params![record.job.id.to_string(), 1_i64, 2_i64],
        )
        .unwrap();
    connection.close().unwrap();
    let store = Store::open(&path).unwrap();
    let counts = store.catalog_counts().await.unwrap();
    assert_eq!(
        (
            counts.records,
            counts.metadata_bytes,
            counts.identities,
            counts.requests
        ),
        (0, 0, 1, 1)
    );
    assert!(store.catalog_queue_counts().await.unwrap().is_empty());
    assert!(store.catalog_candidates().await.unwrap().is_empty());
    assert!(
        matches!(store.retained_job(record.job.id).await.unwrap(),Some(RetainedJob::Retired(value))if value==receipt)
    );
    assert_eq!(
        store.retire_job(record.job.id, 1).await.unwrap().receipt,
        receipt
    );
    assert_eq!(store.catalog_counts().await.unwrap(), counts);
    store.close().await.unwrap();
}

#[tokio::test]
async fn signed_counter_bounds_reject_overflow_and_corrupt_totals_atomically() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    for kind in 0..4 {
        let mut record = sample();
        match kind {
            0 => record.job.revision = u64::MAX,
            1 => record.job.generation = u64::MAX,
            2 => record.job.placement.order = u64::MAX,
            _ => record.job.revision = 0,
        };
        let before = rows(&connection);
        assert!(
            store
                .insert(record, Uuid::new_v4(), "bounds".into())
                .await
                .is_err()
        );
        assert_eq!(rows(&connection), before);
    }
    let record = sample();
    store
        .insert(record.clone(), Uuid::new_v4(), "valid".into())
        .await
        .unwrap();
    connection
        .execute(
            "UPDATE catalog_state SET states_epoch=?1 WHERE id=1",
            [i64::MAX],
        )
        .unwrap();
    let before = rows(&connection);
    let mut update = record.clone();
    update.job.state = JobState::Held;
    update.job.revision += 1;
    assert!(store.update(update).await.is_err());
    assert_eq!(rows(&connection), before);
    connection
        .execute(
            "UPDATE catalog_state SET states_epoch=0,records=99 WHERE id=1",
            [],
        )
        .unwrap();
    assert!(store.catalog_counts().await.is_err());
    connection
        .execute("UPDATE catalog_state SET records=1 WHERE id=1", [])
        .unwrap();
    connection.execute_batch("CREATE TEMP TABLE saved_projection AS SELECT * FROM job_catalog;DELETE FROM job_catalog;UPDATE catalog_state SET records=0,metadata_bytes=0 WHERE id=1;").unwrap();
    // Matching local counters cannot hide an omitted live identity.
    assert!(store.catalog_counts().await.is_err());
    connection
        .execute_batch("INSERT INTO job_catalog SELECT * FROM saved_projection;UPDATE catalog_state SET records=1,metadata_bytes=(SELECT json_bytes FROM saved_projection) WHERE id=1;DROP TABLE saved_projection;")
        .unwrap();
    connection
        .execute(
            "UPDATE sqlite_sequence SET seq=?1 WHERE name='job_catalog'",
            [i64::MAX],
        )
        .unwrap();
    let before = rows(&connection);
    assert!(
        store
            .insert(sample(), Uuid::new_v4(), "ordinal-overflow".into())
            .await
            .is_err()
    );
    assert_eq!(rows(&connection), before);
    store.update(record).await.unwrap();
    store.close().await.unwrap();
}
