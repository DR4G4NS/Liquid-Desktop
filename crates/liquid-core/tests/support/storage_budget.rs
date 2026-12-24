//! Real SQLite quota/reservation transactions. Large JSON, old ledgers and
//! tombstones are explicitly synthetic metadata, not HTTP or power-loss proof.
use super::tests::sample;
use super::*;
use liquid_protocol::storage::*;

fn padded(mut record: StoredJob, bytes: usize) -> StoredJob {
    record.job.problem = Some(Problem::new("fixture", "", "private retained diagnostic"));
    let fixed = serde_json::to_vec(&record).unwrap().len();
    record.job.problem.as_mut().unwrap().message = "x".repeat(bytes - fixed);
    assert_eq!(serde_json::to_vec(&record).unwrap().len(), bytes);
    record
}
async fn observation(store: &Store) -> (StorageUsage, StorageBudget) {
    let usage = store.storage_usage().await.unwrap();
    let budget = store.storage_budget().await.unwrap();
    budget.validate(&usage).unwrap();
    (usage, budget)
}
async fn committed(store: &Store) -> StorageAmounts {
    let (u, b) = observation(store).await;
    b.commitment(&u).unwrap()
}
async fn admit(store: &Store, mut record: StoredJob) -> StoredJob {
    record.job.revision += 1;
    record.job.generation += 1;
    record.job.state = JobState::Transferring;
    store.admit_reserved(record).await.unwrap().0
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

#[tokio::test]
async fn acceptance_reserves_before_identity_and_exact_commit_consumes_without_double_billing() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let quotas = StorageQuotas {
        job_json_bytes: (MAX_JOB_JSON_BYTES + MAX_METADATA_TRANSITION_BYTES) as u64,
        ..Default::default()
    };
    store
        .set_storage_quotas(quotas.clone(), Some(0))
        .await
        .unwrap();
    let key = Uuid::new_v4();
    store.begin_acceptance(key).await.unwrap();
    let (u, ticket) = observation(&store).await;
    assert_eq!(u.job_anchors, 0);
    assert_eq!(ticket.pending_acceptances, 1);
    assert_eq!(ticket.reserved.job_json_bytes, quotas.job_json_bytes);
    assert_eq!(
        store
            .begin_acceptance(Uuid::new_v4())
            .await
            .err()
            .unwrap()
            .code,
        "acceptance_busy"
    );
    store.begin_acceptance(key).await.unwrap();
    let mut record = padded(sample(), MAX_JOB_JSON_BYTES);
    record.job.state = JobState::Held;
    // Restore the exact fixture length after changing the enum's serialized size.
    record = padded(record, MAX_JOB_JSON_BYTES);
    store
        .insert(record.clone(), key, "fixed-fingerprint".into())
        .await
        .unwrap();
    let (before, budget) = observation(&store).await;
    assert_eq!(budget.pending_acceptances, 0);
    assert_eq!(before.job_json_bytes, MAX_JOB_JSON_BYTES as u64);
    assert_eq!(
        budget.reserved.job_json_bytes,
        MAX_METADATA_TRANSITION_BYTES as u64
    );
    assert_eq!(
        budget.commitment(&before).unwrap().job_json_bytes,
        quotas.job_json_bytes
    );
    assert_eq!(
        store
            .begin_acceptance(Uuid::new_v4())
            .await
            .err()
            .unwrap()
            .code,
        "storage_quota_exceeded"
    );
    let mut oversized = record.clone();
    oversized.job.problem.as_mut().unwrap().message.push('x');
    let replay = store
        .insert(oversized, key, "fixed-fingerprint".into())
        .await
        .unwrap();
    assert_eq!(replay.0.job.id, record.job.id);
    assert_eq!(store.storage_usage().await.unwrap(), before);
    assert_eq!(store.storage_budget().await.unwrap(), budget);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(observation(&reopened).await, (before, budget));
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn exact_normal_record_has_one_fixed_funded_stop_margin_without_ratchet() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    record.job.state = JobState::Held;
    record = padded(record, MAX_JOB_JSON_BYTES);
    store
        .insert(record.clone(), Uuid::new_v4(), "stop-fixture".into())
        .await
        .unwrap();
    let quotas = StorageQuotas {
        job_json_bytes: 65536,
        ..Default::default()
    };
    store.set_storage_quotas(quotas, Some(0)).await.unwrap();
    let original = record.job.problem.clone();
    let before = committed(&store).await;
    let mut normal = record.clone();
    normal.job.problem.as_mut().unwrap().action.push('x');
    assert_eq!(
        store.update(normal).await.err().unwrap().code,
        "metadata_limit"
    );
    record.job.state = JobState::Cancelled;
    record.job.revision += 1;
    store.update_quiescent(record.clone()).await.unwrap();
    assert_eq!(record.job.problem, original);
    assert_eq!(
        committed(&store).await.job_json_bytes,
        before.job_json_bytes
    );
    let current = observation(&store).await;
    let mut ordinary = record.clone();
    ordinary.job.problem.as_mut().unwrap().message.push('x');
    assert_eq!(
        store.update(ordinary).await.err().unwrap().code,
        "metadata_limit"
    );
    let mut too_far = record.clone();
    too_far
        .job
        .problem
        .as_mut()
        .unwrap()
        .message
        .push_str(&"y".repeat(MAX_METADATA_TRANSITION_BYTES));
    assert_eq!(
        store.update_quiescent(too_far).await.err().unwrap().code,
        "metadata_limit"
    );
    assert_eq!(observation(&store).await, current);
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        budget::limits(&connection, record.job.id).unwrap(),
        (524288, 540672)
    );
    drop(connection);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(observation(&reopened).await, current);
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn owner_and_ledger_credit_survive_stop_until_generation_fenced_release() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let initial = sample();
    store
        .insert(initial.clone(), Uuid::new_v4(), "owner".into())
        .await
        .unwrap();
    let mut record = admit(&store, initial).await;
    let total = 2 * crate::block_ledger::BLOCK_BYTES;
    store
        .reserve_ledger(record.job.id, record.job.generation, total)
        .await
        .unwrap();
    let before = committed(&store).await;
    assert_eq!(before.ledger_bytes, 308);
    record.checkpoint = Some(point(1, None, total));
    store
        .update_blocks(record.clone(), vec![], true)
        .await
        .unwrap();
    assert_eq!(committed(&store).await.ledger_bytes, 308);
    let block = BlockRecord {
        index: 0,
        length: crate::block_ledger::BLOCK_BYTES as u32,
        sha256: "a".repeat(64),
    };
    record.job.durable_bytes = crate::block_ledger::BLOCK_BYTES;
    record.job.received = record.job.durable_bytes;
    record.checkpoint.as_mut().unwrap().durable_bytes = record.job.durable_bytes;
    store
        .update_blocks(record.clone(), vec![block.clone()], false)
        .await
        .unwrap();
    let populated = observation(&store).await;
    assert_eq!(populated.0.ledger_bytes, 184);
    assert_eq!(populated.1.reserved.ledger_bytes, 124);
    store
        .update_blocks(record.clone(), vec![block], false)
        .await
        .unwrap();
    assert_eq!(
        store.storage_budget().await.unwrap().reserved,
        populated.1.reserved
    );
    let stale = observation(&store).await;
    store.release_execution(record.job.id, 0).await.unwrap();
    // An unmatched stale completion performs no SQL row write or accounting revision.
    assert_eq!(observation(&store).await, stale);
    let quotas = StorageQuotas {
        job_json_bytes: 65536,
        ..Default::default()
    };
    store.set_storage_quotas(quotas, Some(0)).await.unwrap();
    record.job.state = JobState::Cancelled;
    record.job.revision += 1;
    store.update_quiescent(record.clone()).await.unwrap();
    assert_eq!(store.storage_budget().await.unwrap().active_reservations, 1);
    store.release_execution(record.job.id, 1).await.unwrap();
    let released = observation(&store).await;
    assert_eq!(released.1.active_reservations, 0);
    assert_eq!(released.1.reserved.ledger_bytes, 0);
    assert_eq!(released.0.ledger_bytes, 184);
    store.release_execution(record.job.id, 1).await.unwrap();
    assert_eq!(observation(&store).await, released);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(observation(&reopened).await, released);
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn waiting_records_only_the_typed_problem_once_without_generation_or_fifo() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let initial = padded(sample(), 40 * 1024);
    store
        .insert(initial.clone(), Uuid::new_v4(), "waiting".into())
        .await
        .unwrap();
    let quotas = StorageQuotas {
        job_json_bytes: 65536,
        ..Default::default()
    };
    store.set_storage_quotas(quotas, Some(0)).await.unwrap();
    let mut next = initial.clone();
    next.job.generation += 1;
    next.job.revision += 1;
    next.job.state = JobState::Transferring;
    let before = observation(&store).await;
    let error = store.admit_reserved(next).await.err().unwrap();
    assert_eq!(error.code, "storage_quota_exceeded");
    assert_eq!(observation(&store).await, before);
    let (mut saved, cursor) = store
        .note_admission_wait(initial.job.id, initial.job.revision, error.clone())
        .await
        .unwrap();
    let mut expected = initial;
    expected.job.problem = Some(error.clone());
    expected.job.revision += 1;
    assert_eq!(
        serde_json::to_vec(&saved).unwrap(),
        serde_json::to_vec(&expected).unwrap()
    );
    let stopped = observation(&store).await;
    assert_eq!(stopped.1.active_reservations, 0);
    let (_, same_cursor) = store
        .note_admission_wait(saved.job.id, saved.job.revision, error)
        .await
        .unwrap();
    assert_eq!(same_cursor, cursor);
    assert_eq!(observation(&store).await, stopped);
    assert!(
        store
            .note_admission_wait(
                saved.job.id,
                saved.job.revision,
                Problem::new("other", "x", "x")
            )
            .await
            .is_err()
    );
    saved.job.state = JobState::Held;
    assert!(store.update_quiescent(saved).await.is_err());
    store.close().await.unwrap();
}

#[tokio::test]
async fn batch_finances_a_subset_before_preparation_and_commits_rejections_in_one_journal() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let batch = crate::batch::create(
        "https://example.test/a\nhttps://example.test/b\nhttps://example.test/c".into(),
        directory.path().to_path_buf(),
        "quota batch".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    let batch = store.create_batch(batch).await.unwrap();
    let quotas = StorageQuotas {
        job_json_bytes: 600 * 1024,
        ..Default::default()
    };
    store.set_storage_quotas(quotas, Some(0)).await.unwrap();
    let funded = store
        .begin_batch_acceptance(batch.id, batch.revision, StartMode::Held)
        .await
        .unwrap();
    assert_eq!(funded.funded.len(), 1);
    assert_eq!(funded.rejected.len(), 2);
    assert!(
        funded
            .rejected
            .iter()
            .all(|(_, problem)| problem.code == "storage_quota_exceeded")
    );
    assert_eq!(store.storage_usage().await.unwrap().job_anchors, 0);
    // Preparing all paths here is deliberately a Store-only fixture; actor
    // integration tests own the rejection-before-filesystem guarantee.
    let mut plan = crate::batch::plan(&batch, &[], batch.revision, StartMode::Held).unwrap();
    for entry in &mut plan.entries {
        let id = match entry {
            BatchPlannedEntry::New { entry_id, .. }
            | BatchPlannedEntry::Start { entry_id, .. }
            | BatchPlannedEntry::Existing { entry_id, .. }
            | BatchPlannedEntry::Reject { entry_id, .. } => *entry_id,
        };
        if !funded.funded.contains(&id) {
            *entry = BatchPlannedEntry::Reject {
                entry_id: id,
                problem: budget::exhausted(),
            };
        }
    }
    let committed = store.submit_batch(plan).await.unwrap();
    assert_eq!(committed.jobs.len(), 1);
    let journal = committed.batch.last_submission.as_ref().unwrap();
    assert_eq!(
        journal
            .results
            .iter()
            .filter(|r| r.status == BatchEntryStatus::Accepted)
            .count(),
        1
    );
    assert_eq!(
        journal
            .results
            .iter()
            .filter(|r| r.status == BatchEntryStatus::Rejected)
            .count(),
        2
    );
    assert!(
        journal
            .results
            .iter()
            .filter_map(|r| r.problem.as_ref())
            .all(|p| p.code == "storage_quota_exceeded")
    );
    let before = observation(&store).await;
    assert_eq!(before.1.pending_acceptances, 0);
    assert_eq!(before.0.accepted_requests, 1);
    let replay = store
        .submit_batch(BatchSubmissionPlan {
            id: batch.id,
            expected_revision: batch.revision,
            start_mode: StartMode::Held,
            entries: vec![],
        })
        .await
        .unwrap();
    assert_eq!(replay.cursor, committed.cursor);
    assert_eq!(observation(&store).await, before);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(observation(&reopened).await, before);
    reopened.close().await.unwrap();
}

#[test]
fn every_metadata_column_is_guarded_at_exact_quota_and_plus_one_rolls_back() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let mut connection = open_database(&path).unwrap();
    let quotas = StorageQuotas {
        metadata_bytes: 65536,
        ..Default::default()
    };
    budget::set_quotas(&mut connection, quotas, None).unwrap();
    let before = usage::read(&mut connection).unwrap();
    let padding = 65536 - usize::try_from(before.metadata_bytes).unwrap() - 72;
    let id = Uuid::new_v4();
    let key = Uuid::new_v4();
    // Synthetic tombstone bypasses product's128B fingerprint limit so this
    // exercises the common final guard at an independently computed SQL byte.
    let tx = budget::BudgetTx::new(&mut connection, budget::Scope::Ordinary).unwrap();
    tx.execute(
        "INSERT INTO transfer_profiles(id,create_key,fingerprint,record) VALUES(?1,?2,?3,NULL)",
        params![id.to_string(), key.to_string(), "x".repeat(padding)],
    )
    .unwrap();
    tx.commit().unwrap();
    let exact = usage::read(&mut connection).unwrap();
    assert_eq!(exact.metadata_bytes, 65536);
    let tx = budget::BudgetTx::new(&mut connection, budget::Scope::Ordinary).unwrap();
    tx.execute(
        "UPDATE transfer_profiles SET fingerprint=fingerprint||'x' WHERE id=?1",
        [id.to_string()],
    )
    .unwrap();
    assert_eq!(tx.commit().unwrap_err().code, "storage_quota_exceeded");
    assert_eq!(usage::read(&mut connection).unwrap(), exact);
    usage::validate(&mut connection).unwrap();
    budget::validate(&mut connection).unwrap();
}

#[tokio::test]
async fn ledger_reserves_the_complete_destination_and_rejects_the_next_generation_atomically() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let first = sample();
    store
        .insert(first.clone(), Uuid::new_v4(), "first".into())
        .await
        .unwrap();
    let first = admit(&store, first).await;
    let count = 529;
    let exact = count * 124 + 60;
    let quotas = StorageQuotas {
        ledger_bytes: exact,
        ..Default::default()
    };
    store.set_storage_quotas(quotas, Some(0)).await.unwrap();
    store
        .reserve_ledger(
            first.job.id,
            first.job.generation,
            count * crate::block_ledger::BLOCK_BYTES,
        )
        .await
        .unwrap();
    assert_eq!(committed(&store).await.ledger_bytes, exact);
    let second = sample();
    store
        .insert(second.clone(), Uuid::new_v4(), "second".into())
        .await
        .unwrap();
    let second = admit(&store, second).await;
    let before = observation(&store).await;
    assert_eq!(
        store
            .reserve_ledger(second.job.id, second.job.generation, 1)
            .await
            .err()
            .unwrap()
            .code,
        "storage_quota_exceeded"
    );
    assert_eq!(observation(&store).await, before);
    store
        .reserve_ledger(
            first.job.id,
            first.job.generation,
            count * crate::block_ledger::BLOCK_BYTES,
        )
        .await
        .unwrap();
    assert_eq!(committed(&store).await.ledger_bytes, exact);
    store
        .release_execution(first.job.id, first.job.generation)
        .await
        .unwrap();
    store
        .reserve_ledger(second.job.id, second.job.generation, 1)
        .await
        .unwrap();
    assert_eq!(committed(&store).await.ledger_bytes, 184);
    store.close().await.unwrap();
}

#[tokio::test]
async fn migration_eighteen_keeps_exact_eight_mebibytes_and_fixed_stop_credit_after_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let mut record = sample();
    record.job.state = JobState::Failed;
    record = padded(record, 8 * 1024 * 1024);
    let raw = serde_json::to_string(&record).unwrap();
    let original = record.job.problem.clone();
    let mut connection = open_database(&path).unwrap();
    usage::remove_budget_for_legacy_fixture(&connection);
    let tx = connection.transaction().unwrap();
    tx.execute(
        "INSERT INTO jobs(id,record)VALUES(?1,?2)",
        params![record.job.id.to_string(), &raw],
    )
    .unwrap();
    catalog::sync_record(&tx, &record, raw.len()).unwrap();
    library::sync_index(&tx, &record.job).unwrap();
    tx.execute(
        "INSERT INTO requests(key,fingerprint,job_id)VALUES(?1,'legacy fixture',?2)",
        params![Uuid::new_v4().to_string(), record.job.id.to_string()],
    )
    .unwrap();
    tx.pragma_update(None, "user_version", 18).unwrap();
    tx.commit().unwrap();
    connection.close().unwrap();
    let store = Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        library::raw_job_json(&connection, record.job.id)
            .unwrap()
            .unwrap(),
        raw
    );
    assert_eq!(
        budget::limits(&connection, record.job.id).unwrap(),
        (8 * 1024 * 1024, MAX_LEGACY_RECORD_BYTES as u64)
    );
    drop(connection);
    assert_eq!(
        store
            .storage_budget()
            .await
            .unwrap()
            .legacy_transition_records,
        1
    );
    let quotas = StorageQuotas {
        job_json_bytes: 65536,
        ..Default::default()
    };
    store.set_storage_quotas(quotas, Some(0)).await.unwrap();
    let before = committed(&store).await;
    record.job.state = JobState::Cancelled;
    record.job.revision += 1;
    store.update_quiescent(record.clone()).await.unwrap();
    assert_eq!(record.job.problem, original);
    assert_eq!(
        committed(&store).await.job_json_bytes,
        before.job_json_bytes
    );
    let stopped = observation(&store).await;
    assert!(stopped.0.job_json_bytes > 8 * 1024 * 1024);
    let mut ratchet = record.clone();
    ratchet
        .job
        .problem
        .as_mut()
        .unwrap()
        .message
        .push_str(&"x".repeat(MAX_METADATA_TRANSITION_BYTES));
    assert_eq!(
        store.update_quiescent(ratchet).await.err().unwrap().code,
        "metadata_limit"
    );
    assert_eq!(observation(&store).await, stopped);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(observation(&reopened).await, stopped);
    let saved = reopened
        .retained_job(record.job.id)
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .unwrap();
    assert_eq!(saved.job.problem, original);
    assert_eq!(saved.job.state, JobState::Cancelled);
    reopened.close().await.unwrap();
    let backup = Connection::open_with_flags(
        path.with_extension("v18-backup.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    assert_eq!(
        library::raw_job_json(&backup, record.job.id)
            .unwrap()
            .unwrap(),
        raw
    );
    assert_eq!(
        backup
            .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
            .unwrap(),
        18
    );
}

#[tokio::test]
async fn event_byte_eviction_is_a_prefix_and_empty_history_keeps_the_highwater() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let record = sample();
    store
        .insert(record.clone(), Uuid::new_v4(), "events".into())
        .await
        .unwrap();
    let quotas = StorageQuotas {
        event_bytes: 65536,
        ..Default::default()
    };
    store.set_storage_quotas(quotas, Some(0)).await.unwrap();
    let mut old = record.job.clone();
    old.problem = Some(Problem::new("legacy", "", "x"));
    let base = serde_json::to_string(&old).unwrap().len();
    old.problem.as_mut().unwrap().message = "z".repeat(65536 - 8 - base);
    let raw = serde_json::to_string(&old).unwrap();
    assert_eq!(raw.len() + 8, 65536);
    // A synthetic historical public row intentionally exceeds today's public
    // projection. Actual production appends below are bounded before INSERT.
    let connection = Connection::open(&path).unwrap();
    connection.execute("DELETE FROM events", []).unwrap();
    connection
        .execute("INSERT INTO events(job)VALUES(?1)", [raw])
        .unwrap();
    drop(connection);
    let mut current = record.clone();
    current.job.revision += 1;
    let (_, sequence) = store.update(current).await.unwrap();
    let (u, _) = observation(&store).await;
    assert!(u.event_bytes <= 65536);
    assert_eq!(u.events, 1);
    let (cursor, reset, events) = store.events(0).await.unwrap();
    assert!(reset);
    assert_eq!(cursor, sequence);
    assert!(events.is_empty());
    let connection = Connection::open(&path).unwrap();
    connection.execute("DELETE FROM events", []).unwrap();
    drop(connection);
    assert_eq!(store.startup_catalog().await.unwrap().cursor, sequence);
    let (cursor, reset, events) = store.events(sequence - 1).await.unwrap();
    assert!(reset);
    assert_eq!(cursor, sequence);
    assert!(events.is_empty());
    store.close().await.unwrap();
}

#[test]
fn oversized_configuration_is_rejected_before_migration_or_backup_without_mutation() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let connection = open_database(&path).unwrap();
    usage::remove_budget_for_legacy_fixture(&connection);
    connection
        .execute(
            "UPDATE transfer_defaults SET record=CAST(zeroblob(?1)AS TEXT) WHERE id=1",
            [i64::try_from(MAX_LEGACY_RECORD_BYTES + 1).unwrap()],
        )
        .unwrap();
    connection.pragma_update(None, "user_version", 18).unwrap();
    connection.close().unwrap();
    let before = std::fs::read(&path).unwrap();
    let error = match open_database(&path) {
        Ok(_) => panic!("oversized configuration imported"),
        Err(e) => e,
    };
    assert_eq!(error.code, "metadata_limit");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!path.with_extension("v18-backup.sqlite").exists());
}

#[tokio::test]
async fn retired_legacy_replay_uses_its_derived_intent_credit_at_full_metadata_quota() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let destination = directory.path().join("legacy.bin");
    let intent = crate::legacy_add::Intent::new(
        StartMode::Held,
        "https://example.test/legacy".into(),
        destination.clone(),
        None,
        liquid_protocol::TransferPolicy::default(),
    )
    .unwrap();
    let (record, fingerprint) = intent.prepare(destination).unwrap();
    let key = Uuid::new_v4();
    store
        .insert(record.clone(), key, fingerprint)
        .await
        .unwrap();
    let mut cancelled = record.clone();
    cancelled.job.state = JobState::Cancelled;
    cancelled.job.revision += 1;
    store.update_quiescent(cancelled.clone()).await.unwrap();
    store
        .retire_job(record.job.id, cancelled.job.revision)
        .await
        .unwrap();
    assert_eq!(
        store
            .storage_budget()
            .await
            .unwrap()
            .legacy_intent_reservations,
        1
    );
    let quotas = StorageQuotas {
        metadata_bytes: 65536,
        ..Default::default()
    };
    store.set_storage_quotas(quotas, Some(0)).await.unwrap();
    let committed = committed(&store).await;
    let padding = usize::try_from(65536 - committed.metadata_bytes - 72).unwrap();
    let mut connection = Connection::open(&path).unwrap();
    let tx = budget::BudgetTx::new(&mut connection, budget::Scope::Ordinary).unwrap();
    tx.execute(
        "INSERT INTO transfer_profiles(id,create_key,fingerprint,record)VALUES(?1,?2,?3,NULL)",
        params![
            Uuid::new_v4().to_string(),
            Uuid::new_v4().to_string(),
            "x".repeat(padding)
        ],
    )
    .unwrap();
    tx.commit().unwrap();
    drop(connection);
    let before = observation(&store).await;
    assert_eq!(
        before.1.commitment(&before.0).unwrap().metadata_bytes,
        65536
    );
    assert!(matches!(
        store.probe_legacy_add(key, intent.clone()).await.unwrap(),
        LegacyAddProbe::Retired { .. }
    ));
    let enrolled = observation(&store).await;
    assert_eq!(enrolled.1.legacy_intent_reservations, 0);
    assert_eq!(enrolled.0.job_anchors, before.0.job_anchors);
    assert_eq!(enrolled.0.events, before.0.events);
    assert!(enrolled.1.commitment(&enrolled.0).unwrap().metadata_bytes < 65536);
    assert!(matches!(
        store.probe_legacy_add(key, intent).await.unwrap(),
        LegacyAddProbe::Retired { .. }
    ));
    assert_eq!(observation(&store).await, enrolled);
    store.close().await.unwrap();
}

#[tokio::test]
async fn empty_startup_reconciliation_is_exactly_inert_and_corrupt_credit_is_not_repaired() {
    for field in ["owner_json", "owner_ledger"] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let empty = observation(&store).await;
        store.clear_pending_acceptance().await.unwrap();
        store.reconcile_reservations().await.unwrap();
        assert_eq!(observation(&store).await, empty);
        let record = sample();
        store
            .insert(record.clone(), Uuid::new_v4(), "credit fixture".into())
            .await
            .unwrap();
        let record = admit(&store, record).await;
        store
            .reserve_ledger(record.job.id, record.job.generation, 1)
            .await
            .unwrap();
        let active = observation(&store).await;
        store.reconcile_reservations().await.unwrap();
        assert_eq!(observation(&store).await, active);
        store.close().await.unwrap();
        let mut connection = Connection::open(&path).unwrap();
        connection
            .execute(
                &format!("UPDATE storage_reservations SET {field}={field}-1 WHERE job_id=?1"),
                [record.job.id.to_string()],
            )
            .unwrap();
        let corrupted = usage::read(&mut connection).unwrap();
        let raw = library::raw_job_json(&connection, record.job.id)
            .unwrap()
            .unwrap();
        connection.close().unwrap();
        let original = std::fs::read(&path).unwrap();
        let error = match Store::open(&path) {
            Ok(_) => panic!("corrupt credit accepted"),
            Err(e) => e,
        };
        assert_eq!(error.code, "storage_budget_invalid");
        assert_eq!(std::fs::read(&path).unwrap(), original);
        let mut readonly =
            Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(usage::read(&mut readonly).unwrap(), corrupted);
        assert_eq!(
            library::raw_job_json(&readonly, record.job.id)
                .unwrap()
                .unwrap(),
            raw
        );
    }
}
