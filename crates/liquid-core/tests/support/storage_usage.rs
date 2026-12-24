//! Real SQLite accounting tests. Ledger/identity rows below are explicitly
//! synthetic metadata, not transfers, physical durability or byte quota proof.
use super::tests::sample;
use super::*;
use liquid_protocol::storage::StorageUsage;
use rusqlite::types::ValueRef;

// Independent oracle: enumerate original typed SQL columns, not the production
// accounting expressions or a reserialized StoredJob. Test data is bounded.
fn original_columns(connection: &Connection) -> StorageUsage {
    let mut result = StorageUsage::default();
    let mut tables = connection.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name<>'storage_usage' ORDER BY name").unwrap();
    let names = tables
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(names.len(), 25);
    for table in names {
        let mut query = connection
            .prepare(&format!("SELECT * FROM {table}"))
            .unwrap();
        let fields = query.column_names().map(str::to_owned).collect::<Vec<_>>();
        let mut rows = query.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            match table.as_str() {
                "jobs" => result.job_anchors += 1,
                "requests" => result.accepted_requests += 1,
                "retired_jobs" => result.retired_jobs += 1,
                "blocks" => result.ledger_blocks += 1,
                "block_generations" => result.ledger_generations += 1,
                "events" => result.events += 1,
                _ => (),
            }
            for (index, field) in fields.iter().enumerate() {
                let bytes = match row.get_ref(index).unwrap() {
                    ValueRef::Null => 0,
                    ValueRef::Integer(_) => 8,
                    ValueRef::Text(bytes) => bytes.len() as u64,
                    ValueRef::Blob(bytes) if table == "schedule_state" && field == "record" => {
                        bytes.len() as u64
                    }
                    other => panic!("unexpected fixture SQL type: {other:?}"),
                };
                let pool = match (table.as_str(), field.as_str()) {
                    ("jobs", "record") => &mut result.job_json_bytes,
                    ("blocks" | "block_generations", _) => &mut result.ledger_bytes,
                    ("events", _) => &mut result.event_bytes,
                    _ => &mut result.metadata_bytes,
                };
                *pool += bytes;
            }
        }
    }
    result
}

async fn exact(store: &Store, path: &Path) -> StorageUsage {
    let actual = store.storage_usage().await.unwrap();
    let connection = Connection::open(path).unwrap();
    let mut expected = original_columns(&connection);
    expected.revision = actual.revision;
    assert_eq!(actual, expected);
    actual.validate().unwrap();
    actual
}

#[tokio::test]
async fn publication_event_is_billed_until_acknowledged() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let (mut record, _) = store
        .insert(sample(), Uuid::new_v4(), "publication".into())
        .await
        .unwrap();
    record.job.state = JobState::Completed;
    record.job.revision += 1;
    record.job.local_sha256 = Some("a".repeat(64));
    store.update(record.clone()).await.unwrap();
    let charged = exact(&store, &path).await;
    let db = Connection::open(&path).unwrap();
    assert_eq!(
        db.execute(
            "UPDATE published_outbox SET retry_at=1 WHERE id=?1",
            [record.job.id.to_string()]
        )
        .unwrap(),
        1
    );
    let deferred = exact(&store, &path).await;
    assert_eq!(deferred.metadata_bytes, charged.metadata_bytes);
    assert!(deferred.revision > charged.revision);
    db.execute(
        "DELETE FROM published_outbox WHERE id=?1",
        [record.job.id.to_string()],
    )
    .unwrap();
    let released = exact(&store, &path).await;
    assert!(released.metadata_bytes < charged.metadata_bytes);
    assert!(released.revision > deferred.revision);
    store.close().await.unwrap();
}

#[tokio::test]
async fn empty_profile_and_read_only_queries_have_no_accounting_or_event_side_effect() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let initial = exact(&store, &path).await;
    assert_eq!(initial.revision, 0);
    assert!(initial.metadata_bytes > 0);
    assert_eq!(
        (
            initial.job_json_bytes,
            initial.event_bytes,
            initial.ledger_bytes
        ),
        (0, 0, 0)
    );
    assert_eq!(initial.retained_jobs(), Some(0));
    let cursor = store.startup_catalog().await.unwrap().cursor;
    for _ in 0..3 {
        assert_eq!(store.storage_usage().await.unwrap(), initial);
    }
    let mut connection = Connection::open(&path).unwrap();
    connection.execute_batch("PRAGMA query_only=ON").unwrap();
    assert_eq!(usage::read(&mut connection).unwrap(), initial);
    usage::validate(&mut connection).unwrap();
    assert_eq!(store.startup_catalog().await.unwrap().cursor, cursor);
    store.close().await.unwrap();
}

#[tokio::test]
async fn new_private_metadata_over_its_individual_bound_rolls_back_accounting() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    // Synthetic Store metadata, not an HTTP/header compatibility claim. Two
    // escaped opaque validators exceed the individual512KiB bound. The prior
    // schema17 acceptance test remains in the frozen accounting source245.
    let before = exact(&store, &path).await;
    let mut record = sample();
    record.job.state = JobState::Paused;
    record.job.name = "x".repeat(255);
    let representation = crate::representation::ObservedRepresentation {
        resource_url: "https://example.test/effective".into(),
        metadata: crate::representation::Representation {
            strong_etag: format!("\"{}\"", "\\".repeat(160 * 1024)),
            total: 1,
        },
    };
    record.representation = Some(representation.clone());
    let mut checkpoint = point(1, None, 1);
    checkpoint.representation = Some(representation);
    record.checkpoint = Some(checkpoint);
    record.attempts = (0..32)
        .map(|generation| Attempt {
            generation,
            start_offset: 0,
            reason: AttemptReason::Restart,
        })
        .collect();
    let json_bytes = serde_json::to_string(&record).unwrap().len() as u64;
    assert!(json_bytes > 512 * 1024);
    assert_eq!(
        store
            .insert(record, Uuid::new_v4(), "large metadata fixture".into())
            .await
            .err()
            .unwrap()
            .code,
        "metadata_limit"
    );
    assert_eq!(exact(&store, &path).await, before);
    store.close().await.unwrap();
}

fn seed_sixteen(path: &Path) -> (StoredJob, String, u64) {
    let mut connection = Connection::open(path).unwrap();
    connection.execute_batch("PRAGMA foreign_keys=ON;CREATE TABLE jobs(id TEXT PRIMARY KEY,record TEXT NOT NULL);CREATE TABLE requests(key TEXT PRIMARY KEY,fingerprint TEXT NOT NULL,job_id TEXT NOT NULL REFERENCES jobs(id));CREATE TABLE events(sequence INTEGER PRIMARY KEY AUTOINCREMENT,job TEXT NOT NULL);").unwrap();
    let tx = connection.transaction().unwrap();
    create_block_tables(&tx).unwrap();
    catalog::create_tables(&tx).unwrap();
    // Temporary current bookkeeping is removed before this historical16 fixture closes.
    budget::create(&tx).unwrap();
    profile_control::create(&tx).unwrap();
    schedule::create(&tx).unwrap();
    browser_capture::create(&tx).unwrap();
    create_publication_outbox(&tx).unwrap();
    usage::initialize(&tx).unwrap();
    let mut record = sample();
    record.job.name = "日本語, \\\".bin".into();
    record.job.state = JobState::Held;
    let pretty = serde_json::to_string_pretty(&record).unwrap();
    tx.execute(
        "INSERT INTO jobs(id,record)VALUES(?1,?2)",
        params![record.job.id.to_string(), &pretty],
    )
    .unwrap();
    catalog::sync_record(&tx, &record, pretty.len()).unwrap();
    tx.execute(
        "INSERT INTO requests(key,fingerprint,job_id)VALUES(?1,'queue-add-fields-v1:original',?2)",
        params![Uuid::new_v4().to_string(), record.job.id.to_string()],
    )
    .unwrap();
    append_event(&tx, &record.job).unwrap();
    let mut retired = sample();
    retired.job.state = JobState::Completed;
    write_job(&tx, &retired, true).unwrap();
    tx.execute(
        "INSERT INTO requests(key,fingerprint,job_id)VALUES(?1,'original',?2)",
        params![Uuid::new_v4().to_string(), retired.job.id.to_string()],
    )
    .unwrap();
    append_event(&tx, &retired.job).unwrap();
    tx.pragma_update(None, "user_version", 16).unwrap();
    tx.commit().unwrap();
    let last = library::retire(&mut connection, retired.job.id, retired.job.revision)
        .unwrap()
        .cursor;
    usage::remove_for_legacy_fixture(&connection);
    connection.close().unwrap();
    (record, pretty, last)
}

#[tokio::test]
async fn sixteen_migration_preserves_pretty_json_receipts_cursor_and_original_backup() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let (record, pretty, cursor) = seed_sixteen(&path);
    let original = std::fs::read(&path).unwrap();
    let store = Store::open(&path).unwrap();
    let initial = exact(&store, &path).await;
    assert_eq!(initial.revision, 0);
    assert_eq!(
        (
            initial.job_anchors,
            initial.accepted_requests,
            initial.retired_jobs
        ),
        (2, 2, 1)
    );
    assert_eq!(initial.job_json_bytes, pretty.len() as u64 + 2);
    assert_eq!(store.startup_catalog().await.unwrap().cursor, cursor);
    for (file, version, usage_tables) in [
        (&path, SCHEMA_VERSION, 1),
        (&path.with_extension("v16-backup.sqlite"), 16, 0),
    ] {
        let connection =
            Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            version
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT COUNT(*)FROM sqlite_schema WHERE name='storage_usage'",
                    [],
                    |row| row.get::<_, u32>(0)
                )
                .unwrap(),
            usage_tables
        );
        let raw: String = connection
            .query_row(
                "SELECT record FROM jobs WHERE id=?1",
                [record.job.id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(raw, pretty);
        assert_eq!(super::cursor(&connection).unwrap(), cursor);
    }
    store.close().await.unwrap();
    let backup = path.with_extension("v16-backup.sqlite");
    let backup_before = std::fs::read(&backup).unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(exact(&reopened, &path).await, initial);
    reopened.close().await.unwrap();
    assert_eq!(std::fs::read(&backup).unwrap(), backup_before);
    assert!(!original.is_empty()); // VACUUM produces a consistent logical backup, not a byte clone.
}

#[tokio::test]
async fn maximum_batch_journal_and_configuration_tombstones_charge_original_columns() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let initial = exact(&store, &path).await;
    let profile = TransferProfile {
        id: Uuid::new_v4(),
        revision: 1,
        config: liquid_protocol::options::TransferProfileConfig {
            name: "\\\"".repeat(64),
            overrides: liquid_protocol::options::TransferOverrides::default(),
        },
    };
    let profile = store
        .create_transfer_profile(profile, Uuid::new_v4(), "f".repeat(128))
        .await
        .unwrap();
    let mut queue = Queue::general();
    queue.id = Uuid::new_v4();
    queue.config.name = "日本語\\\"".repeat(8);
    let queue = store
        .create_queue(queue, Uuid::new_v4(), "q".repeat(128))
        .await
        .unwrap();
    let mut defaults = store.transfer_defaults().await.unwrap();
    defaults.directory = Some(directory.path().to_path_buf());
    store
        .set_transfer_defaults(defaults.clone(), defaults.revision)
        .await
        .unwrap();
    let (_, revision) = store.limits().await.unwrap();
    store
        .set_limits(
            GlobalLimits {
                active_jobs: 3,
                ..Default::default()
            },
            revision,
        )
        .await
        .unwrap();
    let configured = exact(&store, &path).await;
    assert!(configured.metadata_bytes > initial.metadata_bytes);
    assert_eq!(store.startup_catalog().await.unwrap().cursor, 0);
    store.remove_queue(queue.id, queue.revision).await.unwrap();
    store
        .remove_transfer_profile(profile.id, profile.revision)
        .await
        .unwrap();
    let removed = exact(&store, &path).await;
    assert!(removed.metadata_bytes < configured.metadata_bytes);
    assert!(removed.metadata_bytes > initial.metadata_bytes); // Keys/fingerprints remain.
    let text = (0..MAX_BATCH_ENTRIES)
        .map(|index| format!("https://example.test/file-{index}?q={}", "x".repeat(450)))
        .collect::<Vec<_>>()
        .join("\n");
    let draft = crate::batch::create(
        text,
        directory.path().to_path_buf(),
        "\\\"".repeat(64),
        Uuid::new_v4(),
    )
    .unwrap();
    let draft = store.create_batch(draft).await.unwrap();
    let before_submit = exact(&store, &path).await;
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TRIGGER usage_batch_abort BEFORE UPDATE ON batches BEGIN SELECT RAISE(ABORT,'fixture journal abort');END;").unwrap();
    let rejected = crate::batch::plan(&draft, &[], draft.revision, StartMode::Held).unwrap();
    assert!(store.submit_batch(rejected).await.is_err());
    assert_eq!(exact(&store, &path).await, before_submit);
    connection
        .execute_batch("DROP TRIGGER usage_batch_abort")
        .unwrap();
    let plan = crate::batch::plan(&draft, &[], draft.revision, StartMode::Held).unwrap();
    let accepted = store.submit_batch(plan).await.unwrap();
    assert_eq!(
        accepted
            .batch
            .last_submission
            .as_ref()
            .unwrap()
            .results
            .len(),
        128
    );
    let with_journal = exact(&store, &path).await;
    assert_eq!(
        (with_journal.job_anchors, with_journal.accepted_requests),
        (128, 128)
    );
    store
        .remove_batch(accepted.batch.id, accepted.batch.revision)
        .await
        .unwrap();
    let removed_batch = exact(&store, &path).await;
    assert!(removed_batch.metadata_bytes < with_journal.metadata_bytes);
    assert_eq!(removed_batch.job_json_bytes, with_journal.job_json_bytes);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(exact(&reopened, &path).await, removed_batch);
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn legacy_intent_retirement_and_replay_preserve_billed_identity_without_resurrection() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let destination = directory.path().join("original.bin");
    let intent = crate::legacy_add::Intent::new(
        StartMode::Held,
        "https://example.test/a?token=private".into(),
        destination.clone(),
        None,
        Default::default(),
    )
    .unwrap();
    let (record, _) = intent.prepare(destination.clone()).unwrap();
    let key = Uuid::new_v4();
    let before_accept = exact(&store, &path).await;
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TRIGGER usage_intent_abort BEFORE INSERT ON request_intents BEGIN SELECT RAISE(ABORT,'fixture intent abort');END;").unwrap();
    assert!(
        store
            .commit_legacy_add(
                key,
                intent.clone(),
                destination.clone(),
                Some(record.clone())
            )
            .await
            .is_err()
    );
    assert_eq!(exact(&store, &path).await, before_accept);
    connection
        .execute_batch("DROP TRIGGER usage_intent_abort")
        .unwrap();
    store
        .commit_legacy_add(key, intent.clone(), destination, Some(record.clone()))
        .await
        .unwrap();
    exact(&store, &path).await;
    let mut completed = record;
    completed.job.state = JobState::Completed;
    completed.job.revision += 1;
    store.update(completed.clone()).await.unwrap();
    let before = exact(&store, &path).await;
    let receipt = store
        .retire_job(completed.job.id, completed.job.revision)
        .await
        .unwrap();
    let after = exact(&store, &path).await;
    assert_eq!(
        (
            after.job_json_bytes,
            after.job_anchors,
            after.retired_jobs,
            after.accepted_requests
        ),
        (2, 1, 1, 1)
    );
    assert!(after.job_json_bytes < before.job_json_bytes);
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*)FROM request_intents", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*)FROM retired_legacy", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert!(
        matches!(store.probe_legacy_add(key, intent).await.unwrap(), LegacyAddProbe::Retired { receipt: seen, .. } if seen == receipt.receipt)
    );
    assert_eq!(store.storage_usage().await.unwrap(), after);
    store.close().await.unwrap();
}

fn point(generation: u64, recovery: Option<u64>, total: u64) -> crate::checkpoint::Checkpoint {
    crate::checkpoint::Checkpoint {
        segmented: true,
        ledger_generation: Some(generation),
        recovery_generation: recovery,
        file_identity: crate::file_identity::LocalFileIdentity::Unix {
            device: 1,
            inode: 2,
        },
        durable_bytes: 0,
        prefix_sha256: "0".repeat(64),
        representation: Some(crate::representation::ObservedRepresentation {
            resource_url: "https://example.test/effective".into(),
            metadata: crate::representation::Representation {
                strong_etag: "\"fixture\"".into(),
                total,
            },
        }),
    }
}
fn coverage(record: &mut StoredJob, bytes: u64) {
    record.job.durable_bytes = bytes;
    record.job.received = bytes;
    record.checkpoint.as_mut().unwrap().durable_bytes = bytes;
}

#[tokio::test]
async fn ledger_adoption_duplicate_delta_zero_restart_and_retirement_account_all_generations() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let block_bytes = crate::block_ledger::BLOCK_BYTES;
    let blocks = (0..2)
        .map(|index| BlockRecord {
            index,
            length: block_bytes as u32,
            sha256: "a".repeat(64),
        })
        .collect::<Vec<_>>();
    let mut record = sample();
    store
        .insert(record.clone(), Uuid::new_v4(), "ledger-fixture".into())
        .await
        .unwrap();
    record = super::tests::admit_metadata_record(&store, record).await;
    store
        .reserve_ledger(record.job.id, record.job.generation, 4 * block_bytes)
        .await
        .unwrap();
    record.checkpoint = Some(point(1, None, 4 * block_bytes));
    store
        .update_blocks(record.clone(), vec![], true)
        .await
        .unwrap();
    let empty = exact(&store, &path).await;
    assert_eq!(
        (
            empty.ledger_bytes,
            empty.ledger_generations,
            empty.ledger_blocks
        ),
        (60, 1, 0)
    );
    coverage(&mut record, 2 * block_bytes);
    store
        .update_blocks(record.clone(), blocks.clone(), false)
        .await
        .unwrap();
    let populated = exact(&store, &path).await;
    assert_eq!((populated.ledger_bytes, populated.ledger_blocks), (308, 2));
    store
        .update_blocks(record.clone(), blocks.clone(), false)
        .await
        .unwrap();
    let duplicate = exact(&store, &path).await;
    assert_eq!(duplicate.ledger_bytes, populated.ledger_bytes);
    assert_eq!(duplicate.ledger_blocks, populated.ledger_blocks);
    assert!(duplicate.revision > populated.revision); // Other SQL rows/events changed.
    let conflict = vec![
        BlockRecord {
            index: 2,
            length: block_bytes as u32,
            sha256: "a".repeat(64),
        },
        BlockRecord {
            sha256: "b".repeat(64),
            ..blocks[0].clone()
        },
    ];
    coverage(&mut record, 3 * block_bytes);
    assert!(
        store
            .update_blocks(record.clone(), conflict, false)
            .await
            .is_err()
    );
    assert_eq!(store.storage_usage().await.unwrap(), duplicate);
    coverage(&mut record, 2 * block_bytes);
    record = super::tests::queue_metadata_after_barrier(&store, record).await;
    record = super::tests::admit_metadata_record(&store, record).await;
    assert_eq!(record.job.generation, 2);
    store
        .reserve_ledger(record.job.id, record.job.generation, 2 * block_bytes)
        .await
        .unwrap();
    record.checkpoint = Some(point(2, Some(1), 2 * block_bytes));
    coverage(&mut record, 0);
    store
        .update_blocks(record.clone(), vec![], true)
        .await
        .unwrap();
    assert_eq!(exact(&store, &path).await.ledger_bytes, 368);
    coverage(&mut record, 2 * block_bytes);
    store
        .update_blocks(record.clone(), blocks, false)
        .await
        .unwrap();
    record.checkpoint.as_mut().unwrap().recovery_generation = None;
    store
        .update_blocks(record.clone(), vec![], false)
        .await
        .unwrap();
    let adopted = exact(&store, &path).await;
    assert_eq!(
        (
            adopted.ledger_bytes,
            adopted.ledger_blocks,
            adopted.ledger_generations
        ),
        (616, 4, 2)
    );
    record = super::tests::queue_metadata_after_barrier(&store, record).await;
    record.checkpoint = None;
    coverage_without_checkpoint(&mut record);
    record.job.revision += 1;
    store.update(record.clone()).await.unwrap();
    record = super::tests::admit_metadata_record(&store, record).await;
    assert_eq!(record.job.generation, 3);
    store
        .reserve_ledger(record.job.id, record.job.generation, 2 * block_bytes)
        .await
        .unwrap();
    // A zero restart alone leaves old ledgers; reserving is not deletion.
    assert_eq!(exact(&store, &path).await.ledger_bytes, 616);
    record.checkpoint = Some(point(3, None, 2 * block_bytes));
    store
        .update_blocks(record.clone(), vec![], true)
        .await
        .unwrap();
    let reset = exact(&store, &path).await;
    assert_eq!(
        (
            reset.ledger_bytes,
            reset.ledger_blocks,
            reset.ledger_generations
        ),
        (60, 0, 1)
    );
    record.job.state = JobState::Cancelled;
    record.job.revision += 1;
    store.update_quiescent(record.clone()).await.unwrap();
    store
        .release_execution(record.job.id, record.job.generation)
        .await
        .unwrap();
    let before_retire = exact(&store, &path).await;
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TRIGGER usage_retire_abort BEFORE INSERT ON retired_jobs BEGIN SELECT RAISE(ABORT,'fixture receipt abort');END;").unwrap();
    assert!(
        store
            .retire_job(record.job.id, record.job.revision)
            .await
            .is_err()
    );
    assert_eq!(exact(&store, &path).await, before_retire);
    connection
        .execute_batch("DROP TRIGGER usage_retire_abort")
        .unwrap();
    store
        .retire_job(record.job.id, record.job.revision)
        .await
        .unwrap();
    let retired = exact(&store, &path).await;
    assert_eq!(
        (
            retired.ledger_bytes,
            retired.ledger_blocks,
            retired.ledger_generations
        ),
        (0, 0, 0)
    );
    store.close().await.unwrap();
}
fn coverage_without_checkpoint(record: &mut StoredJob) {
    record.job.durable_bytes = 0;
    record.job.received = 0;
}

#[tokio::test]
async fn event_prefix_pruning_and_aborted_commit_restore_bytes_and_revision() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    record.job.state = JobState::Held;
    store
        .insert(record.clone(), Uuid::new_v4(), "events".into())
        .await
        .unwrap();
    for index in 0..1030 {
        record.job.revision += 1;
        record.job.problem = Some(Problem::new(
            "fixture",
            &format!("日本語\\\"{index}"),
            "bounded fixture",
        ));
        store.update(record.clone()).await.unwrap();
    }
    let before = exact(&store, &path).await;
    assert_eq!(before.events, 1024);
    assert!(store.events(0).await.unwrap().1);
    let cursor = store.startup_catalog().await.unwrap().cursor;
    let connection = Connection::open(&path).unwrap();
    let raw: String = connection
        .query_row("SELECT record FROM jobs", [], |row| row.get(0))
        .unwrap();
    connection.execute_batch("CREATE TRIGGER usage_fixture_abort BEFORE INSERT ON events BEGIN SELECT RAISE(ABORT,'test-only event abort');END;").unwrap();
    record.job.revision += 1;
    record.job.name = "must rollback".into();
    assert!(store.update(record).await.is_err());
    assert_eq!(exact(&store, &path).await, before);
    assert_eq!(store.startup_catalog().await.unwrap().cursor, cursor);
    assert_eq!(
        connection
            .query_row("SELECT record FROM jobs", [], |row| row.get::<_, String>(0))
            .unwrap(),
        raw
    );
    connection
        .execute_batch("DROP TRIGGER usage_fixture_abort;")
        .unwrap();
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(exact(&reopened, &path).await, before);
    reopened.close().await.unwrap();
}

#[test]
fn trigger_type_underflow_overflow_and_revision_guards_abort_the_entire_statement() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let mut connection = open_database(&path).unwrap();
    let original = usage::read(&mut connection).unwrap();
    assert!(
        connection
            .execute("UPDATE settings SET revision=1.5", [])
            .is_err()
    );
    assert_eq!(usage::read(&mut connection).unwrap(), original);
    let settings: String = connection
        .query_row("SELECT limits FROM settings", [], |row| row.get(0))
        .unwrap();
    let tx = connection.transaction().unwrap();
    tx.execute("UPDATE storage_usage SET metadata_bytes=0", [])
        .unwrap();
    assert!(tx.execute("UPDATE settings SET limits=limits", []).is_err());
    assert_eq!(
        tx.query_row("SELECT limits FROM settings", [], |row| row
            .get::<_, String>(0))
            .unwrap(),
        settings
    );
    tx.rollback().unwrap();
    let tx = connection.transaction().unwrap();
    tx.execute(
        "UPDATE storage_usage SET job_json_bytes=?1,metadata_bytes=0,event_bytes=0,ledger_bytes=0",
        [i64::MAX],
    )
    .unwrap();
    assert!(
        tx.execute("INSERT OR IGNORE INTO events(job)VALUES('{}')", [])
            .is_err()
    );
    assert_eq!(
        tx.query_row("SELECT COUNT(*)FROM events", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        tx.query_row("SELECT revision FROM storage_usage", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    tx.rollback().unwrap();
    let tx = connection.transaction().unwrap();
    tx.execute("UPDATE storage_usage SET revision=?1", [i64::MAX])
        .unwrap();
    assert!(tx.execute("UPDATE settings SET limits=limits", []).is_err());
    tx.rollback().unwrap();
    for sql in [
        "UPDATE storage_usage SET revision=-1",
        "UPDATE storage_usage SET metadata_bytes=1.5",
        "UPDATE storage_usage SET retired_jobs=1",
    ] {
        assert!(connection.execute(sql, []).is_err());
    }
    assert_eq!(usage::read(&mut connection).unwrap(), original);
    usage::validate(&mut connection).unwrap();
}

#[test]
fn seventeen_reopen_rejects_corrupt_counters_or_triggers_without_repairing_original_rows() {
    for corruption in [
        "UPDATE storage_usage SET metadata_bytes=metadata_bytes+1",
        "DROP TRIGGER storage_usage_jobs_insert",
        "DELETE FROM storage_usage",
        "DROP TRIGGER storage_usage_jobs_insert;CREATE TRIGGER storage_usage_jobs_insert AFTER INSERT ON jobs BEGIN SELECT 1;END;",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut connection = open_database(&path).unwrap();
        let tx = connection.transaction().unwrap();
        let record = sample();
        write_job(&tx, &record, true).unwrap();
        append_event(&tx, &record.job).unwrap();
        tx.commit().unwrap();
        let record_before: String = connection
            .query_row("SELECT record FROM jobs", [], |row| row.get(0))
            .unwrap();
        let cursor = super::cursor(&connection).unwrap();
        connection.execute_batch(corruption).unwrap();
        let counter_before: i64 = connection
            .query_row("SELECT COUNT(*)FROM storage_usage", [], |row| row.get(0))
            .unwrap();
        let metadata_before: Option<i64> = connection
            .query_row("SELECT metadata_bytes FROM storage_usage", [], |row| {
                row.get(0)
            })
            .optional()
            .unwrap();
        connection.close().unwrap();
        let error = match open_database(&path) {
            Ok(_) => panic!("corruption was accepted"),
            Err(error) => error,
        };
        assert_eq!(error.code, "storage_usage_invalid");
        let connection = Connection::open(&path).unwrap();
        assert_eq!(
            connection
                .query_row("SELECT record FROM jobs", [], |row| row.get::<_, String>(0))
                .unwrap(),
            record_before
        );
        assert_eq!(super::cursor(&connection).unwrap(), cursor);
        assert_eq!(
            connection
                .query_row("SELECT COUNT(*)FROM storage_usage", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            counter_before
        );
        assert_eq!(
            connection
                .query_row("SELECT metadata_bytes FROM storage_usage", [], |row| row
                    .get::<_, i64>(0))
                .optional()
                .unwrap(),
            metadata_before
        );
    }
}

#[test]
fn foreign_utf16_profile_is_rejected_before_wal_or_migration_without_converting_bytes() {
    for encoding in ["UTF-16le", "UTF-16be"] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("foreign.sqlite");
        let connection = Connection::open(&path).unwrap();
        connection.execute_batch(&format!("PRAGMA encoding='{encoding}';CREATE TABLE foreign_original(value TEXT NOT NULL);INSERT INTO foreign_original VALUES('日本語 original');PRAGMA user_version=16;")).unwrap();
        connection.close().unwrap();
        let before = std::fs::read(&path).unwrap();
        let error = match open_database(&path) {
            Ok(_) => panic!("foreign encoding accepted"),
            Err(error) => error,
        };
        assert_eq!(error.code, "storage_encoding_unsupported");
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(!path.with_extension("v16-backup.sqlite").exists());
        assert!(!PathBuf::from(format!("{}-wal", path.display())).exists());
        let read_only =
            Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(
            read_only
                .pragma_query_value(None, "encoding", |row| row.get::<_, String>(0))
                .unwrap(),
            encoding
        );
        assert_eq!(
            read_only
                .query_row("SELECT value FROM foreign_original", [], |row| row
                    .get::<_, String>(0))
                .unwrap(),
            "日本語 original"
        );
        assert_eq!(
            read_only
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            16
        );
    }
}

#[test]
fn insert_or_ignore_cannot_keep_a_new_block_when_its_accounting_would_overflow() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let mut connection = open_database(&path).unwrap();
    let record = sample();
    let tx = connection.transaction().unwrap();
    write_job(&tx, &record, true).unwrap();
    tx.execute(
        "INSERT INTO block_generations(job_id,generation,coverage,block_count)VALUES(?1,1,1,1)",
        [record.job.id.to_string()],
    )
    .unwrap();
    let insert = "INSERT OR IGNORE INTO blocks(job_id,generation,block_index,length,sha256)VALUES(?1,1,?2,1,?3)";
    tx.execute(
        insert,
        params![record.job.id.to_string(), 0, "a".repeat(64)],
    )
    .unwrap();
    tx.commit().unwrap();
    let before = usage::read(&mut connection).unwrap();
    assert_eq!(
        (
            before.ledger_blocks,
            before.ledger_generations,
            before.ledger_bytes
        ),
        (1, 1, 184)
    );
    let tx = connection.transaction().unwrap();
    let near_overflow = i64::MAX
        - i64::try_from(before.job_json_bytes + before.metadata_bytes + before.event_bytes)
            .unwrap();
    tx.execute("UPDATE storage_usage SET ledger_bytes=?1", [near_overflow])
        .unwrap();
    // The ignored duplicate neither fires a trigger nor consumes bytes. A NEW
    // row must ABORT even though the outer writer says OR IGNORE.
    assert_eq!(
        tx.execute(
            insert,
            params![record.job.id.to_string(), 0, "a".repeat(64)]
        )
        .unwrap(),
        0
    );
    assert!(
        tx.execute(
            insert,
            params![record.job.id.to_string(), 1, "a".repeat(64)]
        )
        .is_err()
    );
    assert_eq!(
        tx.query_row("SELECT COUNT(*)FROM blocks", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        tx.query_row("SELECT ledger_bytes FROM storage_usage", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        near_overflow
    );
    assert_eq!(
        u64::try_from(
            tx.query_row("SELECT revision FROM storage_usage", [], |row| row
                .get::<_, i64>(0))
                .unwrap()
        )
        .expect("stored usage revision must not be negative"),
        before.revision
    );
    tx.rollback().unwrap();
    assert_eq!(usage::read(&mut connection).unwrap(), before);
    usage::validate(&mut connection).unwrap();
}
