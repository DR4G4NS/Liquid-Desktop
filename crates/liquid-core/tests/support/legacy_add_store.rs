//! Real SQLite acceptance/reconciliation tests. Synthetic rows exercise bounded
//! metadata budgets; this module does not claim HTTP or filesystem I/O evidence.
use super::tests::sample;
use super::*;
use crate::legacy_add::Intent;
use liquid_protocol::TransferPolicy;

const URL: &str = "https://example.test/legacy.bin?signature=private&b=%2F";

fn intent(destination: &Path, mode: StartMode) -> Intent {
    Intent::new(
        mode,
        URL.into(),
        destination.to_path_buf(),
        None,
        TransferPolicy::default(),
    )
    .unwrap()
}

fn record(destination: &Path, mode: StartMode) -> StoredJob {
    let mut record = intent(destination, mode)
        .prepare(destination.to_path_buf())
        .unwrap()
        .0;
    record.job.placement.order = 17;
    record
}

async fn replay(store: &Store, key: Uuid, intent: Intent) -> (StoredJob, u64) {
    match store.probe_legacy_add(key, intent).await.unwrap() {
        LegacyAddProbe::Replay { record, cursor } => (*record, cursor),
        _ => panic!("expected a proven replay"),
    }
}

fn counts(connection: &Connection) -> [i64; 4] {
    ["jobs", "requests", "request_intents", "events"].map(|table| {
        connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    })
}

#[tokio::test]
async fn immutable_intent_replays_current_jobs_after_mutation_restart_and_missing_parent() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let original_parent = directory.path().join("original");
    std::fs::create_dir(&original_parent).unwrap();
    let destination = original_parent.join("accepted.bin");
    let store = Store::open(&path).unwrap();
    let mut accepted = Vec::new();
    for mode in [StartMode::Held, StartMode::Immediate] {
        let key = Uuid::new_v4();
        let request = intent(&destination, mode);
        assert!(matches!(
            store.probe_legacy_add(key, request.clone()).await.unwrap(),
            LegacyAddProbe::Missing
        ));
        let result = store
            .commit_legacy_add(
                key,
                request.clone(),
                destination.clone(),
                Some(record(&destination, mode)),
            )
            .await
            .unwrap();
        assert!(result.created);
        let mut current = result.outcome.into_job().expect("live acceptance");
        current.job.destination = directory.path().join("changed-by-apply.bin");
        current.job.policy.max_streams = 2;
        current.url = "https://renewed.example.test/new?secret=changed".into();
        current.job.state = if mode == StartMode::Held {
            JobState::Held
        } else {
            JobState::Completed
        };
        current.job.revision += 1;
        if mode == StartMode::Immediate {
            current.job.state = JobState::Queued;
            store.update(current.clone()).await.unwrap();
            current = super::tests::admit_metadata_record(&store, current).await;
            current.job.state = JobState::Completed;
            current.job.revision += 1;
            store.update_quiescent(current.clone()).await.unwrap();
            store
                .release_execution(current.job.id, current.job.generation)
                .await
                .unwrap();
        } else {
            store.update(current.clone()).await.unwrap();
        }
        accepted.push((key, request, current));
    }
    let cursor = store.load().await.unwrap().1;
    let seed = counts(&Connection::open(&path).unwrap());
    // Held acceptance/edit gives2 events. Immediate additionally persists
    // Queued edit, admitted generation and completed barrier: four events.
    assert_eq!(seed, [2, 2, 2, 6]);
    assert_eq!(cursor, 6);
    store.close().await.unwrap();
    std::fs::rename(&original_parent, directory.path().join("renamed")).unwrap();
    assert!(!original_parent.exists());
    let store = Store::open(&path).unwrap();
    for (key, request, current) in accepted {
        let (same, replay_cursor) = replay(&store, key, request.clone()).await;
        assert_eq!(
            serde_json::to_string(&same).unwrap(),
            serde_json::to_string(&current).unwrap()
        );
        assert_eq!(replay_cursor, cursor);
        let mut stale = record(&destination, StartMode::Held);
        stale.job.placement.order = 999;
        let committed = store
            .commit_legacy_add(key, request, destination.clone(), Some(stale))
            .await
            .unwrap();
        assert!(!committed.created);
        assert_eq!(
            committed.outcome.as_job().expect("live acceptance").job.id,
            current.job.id
        );
        assert_eq!(
            committed
                .outcome
                .as_job()
                .expect("live acceptance")
                .job
                .placement
                .order,
            17
        );
        assert_eq!(committed.cursor, cursor);
    }
    store.close().await.unwrap();
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        counts(&connection),
        seed,
        "proven replays add no job, request, evidence or event"
    );
    let schema: String = connection
        .query_row(
            "SELECT sql FROM sqlite_master WHERE name='request_intents'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(!schema.contains("url"));
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM request_intents WHERE evidence=1",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        2
    );
}

#[tokio::test]
async fn immutable_evidence_rejects_changed_nonpath_fields_without_the_original_parent() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let parent = directory.path().join("original-parent");
    std::fs::create_dir(&parent).unwrap();
    let destination = parent.join("accepted.bin");
    let reference = "ab".repeat(32);
    let request = Intent::new(
        StartMode::Held,
        URL.into(),
        destination.clone(),
        Some(reference.clone()),
        TransferPolicy::default(),
    )
    .unwrap();
    let key = Uuid::new_v4();
    let store = Store::open(&path).unwrap();
    let mut prepared = request.prepare(destination.clone()).unwrap().0;
    prepared.job.placement.order = 23;
    store
        .commit_legacy_add(key, request.clone(), destination.clone(), Some(prepared))
        .await
        .unwrap();
    store.close().await.unwrap();
    std::fs::rename(&parent, directory.path().join("renamed-parent")).unwrap();
    let store = Store::open(&path).unwrap();
    let changes = [
        Intent::new(
            StartMode::Held,
            "https://example.test/legacy.bin?b=%2F&signature=private".into(),
            destination.clone(),
            Some(reference.clone()),
            TransferPolicy::default(),
        )
        .unwrap(),
        Intent::new(
            StartMode::Held,
            URL.into(),
            destination.clone(),
            Some("cd".repeat(32)),
            TransferPolicy::default(),
        )
        .unwrap(),
        Intent::new(
            StartMode::Held,
            URL.into(),
            destination.clone(),
            Some(reference.clone()),
            TransferPolicy {
                max_streams: 4,
                ..Default::default()
            },
        )
        .unwrap(),
        Intent::new(
            StartMode::Immediate,
            URL.into(),
            destination.clone(),
            Some(reference.clone()),
            TransferPolicy::default(),
        )
        .unwrap(),
    ];
    for changed in changes {
        assert_eq!(
            store
                .probe_legacy_add(key, changed.clone())
                .await
                .err()
                .unwrap()
                .code,
            "idempotency_conflict"
        );
        assert_eq!(
            store
                .commit_legacy_add(key, changed, destination.clone(), None)
                .await
                .err()
                .unwrap()
                .code,
            "idempotency_conflict"
        );
    }
    let alias = parent.join("subdirectory").join("..").join("accepted.bin");
    let changed_path = Intent::new(
        StartMode::Held,
        URL.into(),
        alias,
        Some(reference),
        TransferPolicy::default(),
    )
    .unwrap();
    assert!(matches!(
        store.probe_legacy_add(key, changed_path).await.unwrap(),
        LegacyAddProbe::NeedsCanonical { .. }
    ));
    assert_eq!(replay(&store, key, request).await.1, 1);
    store.close().await.unwrap();
    assert_eq!(counts(&Connection::open(&path).unwrap()), [1, 1, 1, 1]);
}

#[tokio::test]
async fn v1_textual_proof_enrolls_without_filesystem_and_canonical_confirmation_keeps_first_digest()
{
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let destination = directory.path().join("missing-parent").join("old.bin");
    let store = Store::open(&path).unwrap();
    let key = Uuid::new_v4();
    let request = intent(&destination, StartMode::Held);
    let original = record(&destination, StartMode::Held);
    store
        .insert(
            original.clone(),
            key,
            request.fingerprint(&destination).unwrap(),
        )
        .await
        .unwrap();
    assert!(!destination.parent().unwrap().exists());
    let (same, cursor) = replay(&store, key, request.clone()).await;
    assert_eq!(same.job.id, original.job.id);
    assert_eq!(cursor, 1);

    let canonical = directory.path().join("canonical.bin");
    let raw = directory
        .path()
        .join("alias")
        .join("..")
        .join("canonical.bin");
    let alias_request = intent(&raw, StartMode::Immediate);
    let alias_key = Uuid::new_v4();
    let mut changed = record(&canonical, StartMode::Immediate);
    // The current snapshot is intentionally not the historical destination.
    changed.job.destination = directory.path().join("unrelated-current.bin");
    store
        .insert(
            changed.clone(),
            alias_key,
            alias_request.fingerprint(&canonical).unwrap(),
        )
        .await
        .unwrap();
    match store
        .probe_legacy_add(alias_key, alias_request.clone())
        .await
        .unwrap()
    {
        LegacyAddProbe::NeedsCanonical { job_id } => assert_eq!(job_id, changed.job.id),
        _ => panic!("raw spelling cannot prove canonical equivalence"),
    }
    let confirmed = store
        .commit_legacy_add(alias_key, alias_request.clone(), canonical.clone(), None)
        .await
        .unwrap();
    assert!(!confirmed.created);
    assert_eq!(
        confirmed
            .outcome
            .as_job()
            .expect("live acceptance")
            .job
            .destination,
        changed.job.destination
    );
    assert_eq!(confirmed.cursor, 2);
    // A canonical textual spelling also proves V1, but is not an alias ledger.
    replay(&store, alias_key, intent(&canonical, StartMode::Immediate)).await;
    replay(&store, alias_key, alias_request.clone()).await;
    store.close().await.unwrap();
    let connection = Connection::open(&path).unwrap();
    assert_eq!(counts(&connection), [2, 2, 2, 2]);
    let (digest, proof): (String, i64) = connection
        .query_row(
            "SELECT raw_digest,evidence FROM request_intents WHERE request_key=?1",
            [alias_key.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(digest, alias_request.raw_digest());
    assert_eq!(proof, 2);
}

#[tokio::test]
async fn configured_families_conflict_and_undemonstrated_paths_do_not_enroll() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let destination = directory.path().join("old.bin");
    let request = intent(&destination, StartMode::Held);
    let store = Store::open(&path).unwrap();
    let configured = Uuid::new_v4();
    store
        .insert(
            record(&destination, StartMode::Held),
            configured,
            "queue-job-fields-v1:configured".into(),
        )
        .await
        .unwrap();
    assert_eq!(
        store
            .probe_legacy_add(configured, request.clone())
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    assert_eq!(
        store
            .commit_legacy_add(configured, request.clone(), destination.clone(), None)
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    let key = Uuid::new_v4();
    let historical = directory.path().join("historical.bin");
    store
        .insert(
            record(&destination, StartMode::Held),
            key,
            request.fingerprint(&historical).unwrap(),
        )
        .await
        .unwrap();
    assert!(matches!(
        store.probe_legacy_add(key, request.clone()).await.unwrap(),
        LegacyAddProbe::NeedsCanonical { .. }
    ));
    assert_eq!(
        store
            .commit_legacy_add(key, request, destination, None)
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    store.close().await.unwrap();
    assert_eq!(counts(&Connection::open(&path).unwrap()), [2, 2, 0, 2]);
}

#[tokio::test]
async fn acceptance_and_old_row_enrollment_failures_roll_back_without_events_or_ghosts() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let destination = directory.path().join("atomic.bin");
    let request = intent(&destination, StartMode::Held);
    let store = Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    let key = Uuid::new_v4();
    connection.execute_batch("CREATE TRIGGER intent_abort BEFORE INSERT ON request_intents BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    assert_eq!(
        store
            .commit_legacy_add(
                key,
                request.clone(),
                destination.clone(),
                Some(record(&destination, StartMode::Held))
            )
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(counts(&connection), [0, 0, 0, 0]);
    assert!(matches!(
        store.probe_legacy_add(key, request.clone()).await.unwrap(),
        LegacyAddProbe::Missing
    ));
    connection.execute_batch("DROP TRIGGER intent_abort; CREATE TRIGGER event_abort BEFORE INSERT ON events BEGIN SELECT RAISE(ABORT,'late injected'); END;").unwrap();
    assert_eq!(
        store
            .commit_legacy_add(
                key,
                request.clone(),
                destination.clone(),
                Some(record(&destination, StartMode::Held))
            )
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(counts(&connection), [0, 0, 0, 0]);
    connection.execute_batch("DROP TRIGGER event_abort; CREATE TRIGGER intent_abort BEFORE INSERT ON request_intents BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    store
        .insert(
            record(&destination, StartMode::Held),
            key,
            request.fingerprint(&destination).unwrap(),
        )
        .await
        .unwrap();
    let before: String = connection
        .query_row("SELECT record FROM jobs", [], |row| row.get(0))
        .unwrap();
    assert_eq!(
        store
            .probe_legacy_add(key, request.clone())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(
        store
            .commit_legacy_add(key, request.clone(), destination.clone(), None)
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(counts(&connection), [1, 1, 0, 1]);
    assert_eq!(
        connection
            .query_row("SELECT record FROM jobs", [], |row| row.get::<_, String>(0))
            .unwrap(),
        before
    );
    connection
        .execute_batch("DROP TRIGGER intent_abort;")
        .unwrap();
    replay(&store, key, request).await;
    assert_eq!(counts(&connection), [1, 1, 1, 1]);
    store.close().await.unwrap();
}

#[tokio::test]
async fn commit_rechecks_probe_races_and_none_never_creates_a_missing_request() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let destination = directory.path().join("race.bin");
    let request = intent(&destination, StartMode::Held);
    let key = Uuid::new_v4();
    let store = Store::open(&path).unwrap();
    assert!(matches!(
        store.probe_legacy_add(key, request.clone()).await.unwrap(),
        LegacyAddProbe::Missing
    ));
    assert_eq!(
        store
            .commit_legacy_add(key, request.clone(), destination.clone(), None)
            .await
            .err()
            .unwrap()
            .code,
        "legacy_add_missing"
    );
    let mut wrong = record(&destination, StartMode::Held);
    wrong.job.destination = directory.path().join("wrong.bin");
    assert_eq!(
        store
            .commit_legacy_add(key, request.clone(), destination.clone(), Some(wrong))
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    let winner = store
        .commit_legacy_add(
            key,
            request.clone(),
            destination.clone(),
            Some(record(&destination, StartMode::Held)),
        )
        .await
        .unwrap();
    let mut stale = record(&destination, StartMode::Held);
    stale.job.placement.order = 999;
    let loser_id = stale.job.id;
    let replayed = store
        .commit_legacy_add(key, request, destination.clone(), Some(stale))
        .await
        .unwrap();
    assert!(!replayed.created);
    assert_eq!(
        replayed.outcome.as_job().expect("live acceptance").job.id,
        winner.outcome.as_job().expect("live acceptance").job.id
    );
    assert_ne!(
        replayed.outcome.as_job().expect("live acceptance").job.id,
        loser_id
    );
    assert_eq!(
        replayed
            .outcome
            .as_job()
            .expect("live acceptance")
            .job
            .placement
            .order,
        17
    );
    assert_eq!(replayed.cursor, winner.cursor);
    let other = Intent::new(
        StartMode::Held,
        "https://example.test/changed".into(),
        destination.clone(),
        None,
        TransferPolicy::default(),
    )
    .unwrap();
    assert_eq!(
        store
            .commit_legacy_add(key, other, destination, Some(sample()))
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    store.close().await.unwrap();
    assert_eq!(counts(&Connection::open(&path).unwrap()), [1, 1, 1, 1]);
}

#[tokio::test]
async fn new_acceptance_rejects_payloads_unrelated_to_the_validated_intent() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let destination = directory.path().join("fresh.bin");
    let request = intent(&destination, StartMode::Held);
    let key = Uuid::new_v4();
    let store = Store::open(&path).unwrap();
    let changes: [fn(&mut StoredJob); 8] = [
        |record| record.url = "https://other.example.test/unrelated".into(),
        |record| record.job.policy.max_streams = 2,
        |record| record.job.received = 1,
        |record| record.job.durable_bytes = 1,
        |record| record.job.generation = 1,
        |record| record.job.state = JobState::Queued,
        |record| record.temporary = record.temporary.with_extension("unrelated"),
        |record| record.job.placement.priority = Priority::High,
    ];
    for change in changes {
        let mut candidate = record(&destination, StartMode::Held);
        change(&mut candidate);
        assert_eq!(
            store
                .commit_legacy_add(key, request.clone(), destination.clone(), Some(candidate))
                .await
                .err()
                .unwrap()
                .code,
            "storage_failure"
        );
        assert!(matches!(
            store.probe_legacy_add(key, request.clone()).await.unwrap(),
            LegacyAddProbe::Missing
        ));
    }
    let committed = store
        .commit_legacy_add(
            key,
            request,
            destination.clone(),
            Some(record(&destination, StartMode::Held)),
        )
        .await
        .unwrap();
    assert!(committed.created);
    assert_eq!(
        committed
            .outcome
            .as_job()
            .expect("live acceptance")
            .job
            .placement
            .order,
        17
    );
    assert_eq!(committed.cursor, 1);
    store.close().await.unwrap();
    assert_eq!(counts(&Connection::open(&path).unwrap()), [1, 1, 1, 1]);
}

#[tokio::test]
async fn full_profile_still_replays_before_capacity_and_rejects_only_new_jobs() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let destination = directory.path().join("full.bin");
    let request = intent(&destination, StartMode::Held);
    let key = Uuid::new_v4();
    let store = Store::open(&path).unwrap();
    let original = store
        .commit_legacy_add(
            key,
            request.clone(),
            destination.clone(),
            Some(record(&destination, StartMode::Held)),
        )
        .await
        .unwrap();
    // One labeled structural fixture transaction, including actual catalog,
    // reservations, keys and event retention; not16K API/sync round trips.
    super::capacity_policy_tests::seed_jobs(&path, crate::service::MAX_JOBS - 2, true);
    let batch = crate::batch::create(
        "https://example.test/a\nhttps://example.test/b\nhttps://example.test/c".into(),
        directory.path().to_path_buf(),
        "capacity preflight".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    let batch = store.create_batch(batch).await.unwrap();
    let partial = store
        .begin_batch_acceptance(batch.id, batch.revision, StartMode::Held)
        .await
        .unwrap();
    assert_eq!(partial.funded.len(), 1);
    assert_eq!(partial.rejected.len(), 2);
    assert!(
        partial
            .rejected
            .iter()
            .all(|(_, problem)| problem.code == "profile_capacity")
    );
    store.release_acceptance(batch.id).await.unwrap();
    store
        .insert(sample(), Uuid::new_v4(), "capacity last".into())
        .await
        .unwrap();
    let profile_cursor = store.startup_catalog().await.unwrap().cursor;
    assert_eq!(profile_cursor, crate::service::MAX_JOBS as u64);
    store.close().await.unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(
        replay(&store, key, request.clone()).await.0.job.id,
        original.outcome.as_job().expect("live acceptance").job.id
    );
    let existing = store
        .commit_legacy_add(
            key,
            request.clone(),
            destination.clone(),
            Some(record(&destination, StartMode::Held)),
        )
        .await
        .unwrap();
    assert!(!existing.created);
    assert_eq!(existing.cursor, profile_cursor);
    // Old-row enrollment also precedes the full-profile admission rejection.
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "DELETE FROM request_intents WHERE request_key=?1",
            [key.to_string()],
        )
        .unwrap();
    assert_eq!(replay(&store, key, request.clone()).await.1, profile_cursor);
    assert_eq!(
        connection
            .query_row(
                "SELECT evidence FROM request_intents WHERE request_key=?1",
                [key.to_string()],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        2
    );
    connection.close().unwrap();
    let full = store
        .begin_batch_acceptance(batch.id, batch.revision, StartMode::Held)
        .await
        .unwrap();
    assert!(full.funded.is_empty());
    assert_eq!(full.rejected.len(), 3);
    assert!(
        full.rejected
            .iter()
            .all(|(_, problem)| problem.code == "profile_capacity")
    );
    store.release_acceptance(batch.id).await.unwrap();
    let before = store.storage_usage().await.unwrap();
    let budget = store.storage_budget().await.unwrap();
    let cursor = store.startup_catalog().await.unwrap().cursor;
    assert_eq!(
        store
            .begin_acceptance(Uuid::new_v4())
            .await
            .err()
            .unwrap()
            .code,
        "profile_capacity"
    );
    assert_eq!(store.storage_usage().await.unwrap(), before);
    assert_eq!(store.storage_budget().await.unwrap(), budget);
    assert_eq!(store.startup_catalog().await.unwrap().cursor, cursor);
    assert_eq!(
        store
            .commit_legacy_add(
                Uuid::new_v4(),
                request,
                destination.clone(),
                Some(record(&destination, StartMode::Held))
            )
            .await
            .err()
            .unwrap()
            .code,
        "profile_capacity"
    );
    store.close().await.unwrap();
    assert_eq!(
        counts(&Connection::open(&path).unwrap()),
        [
            crate::service::MAX_JOBS as i64,
            crate::service::MAX_JOBS as i64,
            1,
            (crate::service::MAX_JOBS as i64).min(1024)
        ]
    );
}

#[tokio::test]
async fn corrupted_immutable_canonical_evidence_never_replays_from_the_current_job() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let destination = directory.path().join("original.bin");
    let request = intent(&destination, StartMode::Held);
    let key = Uuid::new_v4();
    let store = Store::open(&path).unwrap();
    store
        .commit_legacy_add(
            key,
            request.clone(),
            destination.clone(),
            Some(record(&destination, StartMode::Held)),
        )
        .await
        .unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "UPDATE request_intents SET canonical_destination=?1 WHERE request_key=?2",
            params![
                directory.path().join("corrupt.bin").to_str().unwrap(),
                key.to_string()
            ],
        )
        .unwrap();
    assert_eq!(
        store
            .probe_legacy_add(key, request.clone())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(
        store
            .commit_legacy_add(key, request, destination, None)
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    let nul_destination = format!("{}\0invalid.bin", directory.path().display());
    connection
        .execute(
            "UPDATE request_intents SET canonical_destination=?1 WHERE request_key=?2",
            params![nul_destination, key.to_string()],
        )
        .unwrap();
    assert_eq!(
        store
            .probe_legacy_add(
                key,
                intent(&directory.path().join("original.bin"), StartMode::Held)
            )
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(counts(&connection), [1, 1, 1, 1]);
    store.close().await.unwrap();
}

pub(super) fn schema_thirteen_rows(connection: &Connection) -> Vec<Vec<String>> {
    [
        "SELECT record FROM jobs ORDER BY rowid",
        "SELECT json_array(key,fingerprint,job_id) FROM requests ORDER BY rowid",
        "SELECT json_array(sequence,job) FROM events ORDER BY sequence",
        "SELECT json_array(id,create_key,record) FROM batches ORDER BY rowid",
        "SELECT json_array(id,create_key,fingerprint,record) FROM queues ORDER BY rowid",
        "SELECT json_array(id,revision,limits) FROM settings ORDER BY id",
        "SELECT json_array(job_id,generation,block_index,length,sha256) FROM blocks ORDER BY job_id,generation,block_index",
        "SELECT json_array(job_id,generation,coverage,block_count) FROM block_generations ORDER BY job_id,generation",
        "SELECT json_array(id,record) FROM transfer_defaults ORDER BY id",
        "SELECT json_array(id,create_key,fingerprint,record) FROM transfer_profiles ORDER BY rowid",
    ].into_iter().map(|sql| {
        connection.prepare(sql).unwrap().query_map([], |row| row.get::<_, String>(0)).unwrap().collect::<Result<Vec<_>, _>>().unwrap()
    }).collect()
}

pub(super) fn seed_schema_thirteen(path: &Path, destination: &Path) -> (Uuid, String) {
    let connection = Connection::open(path).unwrap();
    // Literal schema13, not a new-schema database with its version changed.
    connection.execute_batch("PRAGMA foreign_keys=ON;
        CREATE TABLE jobs(id TEXT PRIMARY KEY,record TEXT NOT NULL);
        CREATE TABLE requests(key TEXT PRIMARY KEY,fingerprint TEXT NOT NULL,job_id TEXT NOT NULL REFERENCES jobs(id));
        CREATE TABLE events(sequence INTEGER PRIMARY KEY AUTOINCREMENT,job TEXT NOT NULL);
        CREATE TABLE blocks(job_id TEXT NOT NULL REFERENCES jobs(id),generation INTEGER NOT NULL,block_index INTEGER NOT NULL CHECK(block_index>=0 AND block_index<65536),length INTEGER NOT NULL CHECK(length>0 AND length<=4194304),sha256 TEXT NOT NULL,PRIMARY KEY(job_id,generation,block_index));
        CREATE TABLE block_generations(job_id TEXT NOT NULL REFERENCES jobs(id),generation INTEGER NOT NULL CHECK(generation>0),coverage INTEGER NOT NULL CHECK(coverage>=0 AND coverage<=274877906944),block_count INTEGER NOT NULL CHECK(block_count>=0 AND block_count<=65536),PRIMARY KEY(job_id,generation));
        CREATE TABLE settings(id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL,limits TEXT NOT NULL);
        CREATE TABLE batches(id TEXT PRIMARY KEY,create_key TEXT UNIQUE NOT NULL,record TEXT NOT NULL);
        CREATE TABLE queues(id TEXT PRIMARY KEY,create_key TEXT UNIQUE,fingerprint TEXT NOT NULL,record TEXT,CHECK(record IS NOT NULL OR create_key IS NOT NULL));
        CREATE TABLE transfer_defaults(id INTEGER PRIMARY KEY CHECK(id=1),record TEXT NOT NULL);
        CREATE TABLE transfer_profiles(id TEXT PRIMARY KEY,create_key TEXT UNIQUE NOT NULL,fingerprint TEXT NOT NULL,record TEXT);
        PRAGMA user_version=13;").unwrap();
    let key = Uuid::from_u128(0x11111111_2222_4333_8444_555555555555);
    let id = Uuid::from_u128(0x22222222_3333_4444_8555_666666666666);
    let changed_destination = destination
        .parent()
        .unwrap()
        .join("current-not-original.bin");
    // Keep whitespace, an unknown historical field and a mutated current Job.
    // These exact bytes must survive migration; they are not raw intent proof.
    let literal = format!(
        r#"{{
  "url": "https://renewed.example.test/current?token=private",
  "temporary": {}, "historical_private_field": "preserve exactly",
  "job": {{ "id": "{id}", "revision": 3, "generation": 0,
    "name": "current.bin", "source": "https://renewed.example.test",
    "destination": {}, "state": "held", "received": 0,
    "total": null, "local_sha256": null, "problem": null,
    "policy": {{"mode":"auto","max_streams":2,"bytes_per_second":null}}
  }}
}}"#,
        serde_json::to_string(&destination.with_extension("part")).unwrap(),
        serde_json::to_string(&changed_destination).unwrap()
    );
    let parsed: StoredJob = serde_json::from_str(&literal).unwrap();
    connection
        .execute(
            "INSERT INTO jobs(id,record) VALUES(?1,?2)",
            params![id.to_string(), literal],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO requests(key,fingerprint,job_id) VALUES(?1,?2,?3)",
            params![
                key.to_string(),
                intent(destination, StartMode::Held)
                    .fingerprint(destination)
                    .unwrap(),
                id.to_string()
            ],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO events(sequence,job) VALUES(1,?1)",
            [serde_json::to_string(&parsed.job).unwrap()],
        )
        .unwrap();
    // A separate synthetic paused generation gives the migration a real ledger
    // row to preserve, without asserting a physical-disk durability result.
    let mut ledger = record(destination, StartMode::Immediate);
    ledger.job.generation = 1;
    ledger.job.state = JobState::Paused;
    ledger.job.total = Some(1);
    ledger.job.durable_bytes = 1;
    connection
        .execute(
            "INSERT INTO jobs(id,record) VALUES(?1,?2)",
            params![
                ledger.job.id.to_string(),
                serde_json::to_string(&ledger).unwrap()
            ],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO blocks(job_id,generation,block_index,length,sha256) VALUES(?1,1,0,1,?2)",
            params![ledger.job.id.to_string(), "a".repeat(64)],
        )
        .unwrap();
    connection.execute("INSERT INTO block_generations(job_id,generation,coverage,block_count) VALUES(?1,1,1,1)", [ledger.job.id.to_string()]).unwrap();
    connection.execute("INSERT INTO settings(id,revision,limits) VALUES(1,7,?1)", [r#"{"active_jobs":3,"global_streams":32,"host_streams":4,"volume_writers":2,"global_bytes_per_second":null,"host_bytes_per_second":null}"#]).unwrap();
    connection
        .execute(
            "INSERT INTO queues(id,create_key,fingerprint,record) VALUES(?1,NULL,'general',?2)",
            params![
                GENERAL_QUEUE_ID.to_string(),
                serde_json::to_string(&Queue::general()).unwrap()
            ],
        )
        .unwrap();
    connection.execute("INSERT INTO transfer_defaults(id,record) VALUES(1,?1)", [r#"{ "revision":4,"policy":{"mode":"manual","max_streams":3,"bytes_per_second":null},"directory":null }"#]).unwrap();
    let recipe = TransferProfile {
        id: Uuid::new_v4(),
        revision: 2,
        config: liquid_protocol::options::TransferProfileConfig {
            name: "Historical recipe".into(),
            overrides: Default::default(),
        },
    };
    connection.execute("INSERT INTO transfer_profiles(id,create_key,fingerprint,record) VALUES(?1,?2,'profile-v1:historical',?3)", params![recipe.id.to_string(),Uuid::new_v4().to_string(),serde_json::to_string(&recipe).unwrap()]).unwrap();
    let batch = crate::batch::create(
        "https://example.test/pending.bin".into(),
        path.parent().unwrap().to_path_buf(),
        "Historical batch".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    connection
        .execute(
            "INSERT INTO batches(id,create_key,record) VALUES(?1,?2,?3)",
            params![
                batch.id.to_string(),
                batch.create_key.to_string(),
                serde_json::to_string(&batch).unwrap()
            ],
        )
        .unwrap();
    assert_eq!(
        connection
            .query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    connection.close().unwrap();
    (key, literal)
}

#[tokio::test]
async fn schema_thirteen_migration_preserves_literal_rows_and_backup_without_inventing_intents() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let destination = directory
        .path()
        .join("already-missing")
        .join("accepted.bin");
    let (key, literal) = seed_schema_thirteen(&path, &destination);
    let connection = Connection::open(&path).unwrap();
    let before = schema_thirteen_rows(&connection);
    connection.close().unwrap();
    let store = Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    assert_eq!(schema_thirteen_rows(&connection), before);
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM request_intents", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT record FROM jobs WHERE id=?1",
                ["22222222-3333-4444-8555-666666666666"],
                |row| row.get::<_, String>(0)
            )
            .unwrap(),
        literal
    );
    connection.close().unwrap();
    let loaded = store.load().await.unwrap();
    assert_eq!(loaded.1, 1);
    assert_eq!(loaded.0[0].job.state, JobState::Held);
    assert_eq!(loaded.0[0].job.generation, 0);
    assert_eq!(loaded.0[0].job.policy.max_streams, 2);
    // Exact V1 input proves the old intention despite the changed Job and
    // absent original parent; this is enrollment2, not migration backfill.
    let (same, cursor) = replay(&store, key, intent(&destination, StartMode::Held)).await;
    assert_eq!(same.job.id, loaded.0[0].job.id);
    assert_eq!(cursor, 1);
    store.close().await.unwrap();
    let backup_path = path.with_extension("v13-backup.sqlite");
    let backup_bytes = std::fs::read(&backup_path).unwrap();
    for (database, expected_version, intent_tables) in
        [(&path, SCHEMA_VERSION, 1), (&backup_path, 13, 0)]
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
        assert_eq!(schema_thirteen_rows(&connection), before);
        assert_eq!(connection.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='request_intents'", [], |row| row.get::<_, i64>(0)).unwrap(), intent_tables);
        assert_eq!(
            connection
                .query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
    }
    let reopened = Store::open(&path).unwrap();
    reopened.close().await.unwrap();
    assert_eq!(std::fs::read(&backup_path).unwrap(), backup_bytes);
    // Exercise the actual reader fence before any migration or WAL pragma.
    let connection = Connection::open(&path).unwrap();
    connection
        .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
        .unwrap();
    connection.close().unwrap();
    let fenced_bytes = std::fs::read(&path).unwrap();
    assert_eq!(Store::open(&path).err().unwrap().code, "schema_too_new");
    assert_eq!(std::fs::read(&path).unwrap(), fenced_bytes);
    assert_eq!(std::fs::read(&backup_path).unwrap(), backup_bytes);
}
