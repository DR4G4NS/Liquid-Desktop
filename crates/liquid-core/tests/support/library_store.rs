//! Real SQLite library/receipt tests. Synthetic identity and ledger rows are
//! labelled metadata fixtures; they do not attest physical-disk durability.
use super::tests::sample;
use super::*;
use liquid_protocol::library::{LibraryFilter, MAX_JOB_IDENTITIES};

fn query(filter: LibraryFilter) -> LibraryQuery {
    LibraryQuery {
        filter,
        ..Default::default()
    }
}
async fn page(store: &Store, query: LibraryQuery) -> LibraryPage {
    store.library_page(Uuid::new_v4(), query).await.unwrap()
}
fn live(value: RetainedJob) -> StoredJob {
    value.into_job().expect("live job required")
}

#[tokio::test]
async fn exact_uuid_search_recovers_minimal_receipt_after_restart_without_listing_receipts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    record.job.state = JobState::Cancelled;
    store
        .insert(record.clone(), Uuid::new_v4(), "receipt-search".into())
        .await
        .unwrap();
    let commit = store
        .retire_job(record.job.id, record.job.revision)
        .await
        .unwrap();
    store.close().await.unwrap();

    let store = Store::open(&path).unwrap();
    for filter in [LibraryFilter::Completed, LibraryFilter::History] {
        let lookup = LibraryQuery {
            search: format!(" {} ", record.job.id),
            ..query(filter)
        };
        let result = page(&store, lookup.clone()).await;
        assert!(result.matches(result.request_id, &lookup));
        assert_eq!(result.retired_record, Some(commit.receipt.clone()));
        assert_eq!(result.total, 0);
        assert!(result.entries.is_empty());
        assert!(result.older.is_none());
        let json = serde_json::to_value(&result).unwrap();
        assert_eq!(json["retired_record"].as_object().unwrap().len(), 4);
        assert!(!serde_json::to_string(&result).unwrap().contains("hidden"));
        let after = liquid_protocol::library::LibraryCursor {
            revision: result.revision,
            query_fingerprint: lookup.fingerprint(),
            edge_ordinal: 1,
            direction: liquid_protocol::catalog::PageDirection::Older,
        };
        assert_eq!(
            store
                .library_page(
                    Uuid::new_v4(),
                    LibraryQuery {
                        cursor: Some(after),
                        ..lookup
                    },
                )
                .await
                .err()
                .unwrap()
                .code,
            "invalid_library_query"
        );
    }
    for search in [
        String::new(),
        record.job.id.to_string()[..8].to_owned(),
        Uuid::new_v4().to_string(),
    ] {
        let result = page(
            &store,
            LibraryQuery {
                search,
                ..query(LibraryFilter::History)
            },
        )
        .await;
        assert_eq!(result.total, 0);
        assert!(result.entries.is_empty());
        assert!(result.retired_record.is_none());
        assert!(result.older.is_none());
    }
    assert!(store.load().await.unwrap().0.is_empty());
    store.close().await.unwrap();
}

#[tokio::test]
async fn exact_live_uuid_search_still_obeys_history_eligibility_and_completed_filter() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    for (index, state) in [JobState::Completed, JobState::Cancelled, JobState::Queued]
        .into_iter()
        .enumerate()
    {
        let mut record = sample();
        record.job.state = state.clone();
        store
            .insert(record.clone(), Uuid::new_v4(), format!("live-uuid-{index}"))
            .await
            .unwrap();
        for filter in [LibraryFilter::Completed, LibraryFilter::History] {
            let lookup = LibraryQuery {
                search: format!(" {} ", record.job.id.to_string().to_uppercase()),
                ..query(filter)
            };
            let result = page(&store, lookup.clone()).await;
            assert!(result.matches(result.request_id, &lookup));
            let expected = u64::from(
                state == JobState::Completed
                    || (filter == LibraryFilter::History && state == JobState::Cancelled),
            );
            assert_eq!(result.total, expected);
            assert_eq!(result.entries.len(), usize::try_from(expected).unwrap());
            assert!(result.retired_record.is_none());
            if expected == 1 {
                assert_eq!(result.entries[0].job.id, record.job.id);
            }
        }
    }
    store.close().await.unwrap();
}

#[tokio::test]
async fn artifact_capability_requires_completed_identity_and_checkpoint_does_not_block_retirement()
{
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let identity = crate::file_identity::LocalFileIdentity::Unix {
        device: 1,
        inode: 2,
    };
    let mut published = sample();
    published.job.state = JobState::Completed;
    published.publication = Some(PublicationArtifact {
        path: dir.path().join("identified-copy"),
        identity: identity.clone(),
    });
    store
        .insert(published.clone(), Uuid::new_v4(), "published".into())
        .await
        .unwrap();
    let mut checkpointed = sample();
    checkpointed.job.state = JobState::Completed;
    checkpointed.checkpoint = Some(crate::checkpoint::Checkpoint {
        segmented: false,
        ledger_generation: None,
        recovery_generation: None,
        file_identity: identity,
        durable_bytes: 1,
        prefix_sha256: "a".repeat(64),
        representation: Some(crate::representation::ObservedRepresentation {
            resource_url: checkpointed.url.clone(),
            metadata: crate::representation::Representation {
                strong_etag: "\"metadata-fixture\"".into(),
                total: 1,
            },
        }),
    });
    store
        .insert(checkpointed.clone(), Uuid::new_v4(), "checkpointed".into())
        .await
        .unwrap();
    let mut cancelled = published.clone();
    cancelled.job.id = Uuid::new_v4();
    cancelled.job.state = JobState::Cancelled;
    store
        .insert(cancelled.clone(), Uuid::new_v4(), "cancelled".into())
        .await
        .unwrap();
    let history = page(&store, query(LibraryFilter::History)).await;
    assert!(
        history
            .entries
            .iter()
            .find(|entry| entry.job.id == published.job.id)
            .unwrap()
            .can_open
    );
    assert!(
        history
            .entries
            .iter()
            .find(|entry| entry.job.id == checkpointed.job.id)
            .unwrap()
            .can_open
    );
    assert!(
        !history
            .entries
            .iter()
            .find(|entry| entry.job.id == cancelled.job.id)
            .unwrap()
            .can_open
    );
    store
        .retire_job(checkpointed.job.id, checkpointed.job.revision)
        .await
        .unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn missing_or_payload_bearing_retirement_anchors_are_corruption_never_a_live_replay() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    record.job.state = JobState::Cancelled;
    let key = Uuid::new_v4();
    store
        .insert(record.clone(), key, "anchor".into())
        .await
        .unwrap();
    store
        .retire_job(record.job.id, record.job.revision)
        .await
        .unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "UPDATE jobs SET record=?1 WHERE id=?2",
            params![
                serde_json::to_string(&record).unwrap(),
                record.job.id.to_string()
            ],
        )
        .unwrap();
    assert_eq!(store.load().await.err().unwrap().code, "storage_failure");
    assert_eq!(
        store
            .job_by_key(key, "anchor".into())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    let corrupted_raw = library::raw_job_json(&connection, record.job.id)
        .unwrap()
        .unwrap();
    let before_corrupt_update = store.storage_usage().await.unwrap();
    let corrupt_cursor = cursor(&connection).unwrap();
    assert_eq!(
        store.update(record.clone()).await.err().unwrap().code,
        "storage_failure"
    );
    assert_eq!(store.storage_usage().await.unwrap(), before_corrupt_update);
    assert_eq!(cursor(&connection).unwrap(), corrupt_cursor);
    assert_eq!(
        library::raw_job_json(&connection, record.job.id)
            .unwrap()
            .unwrap(),
        corrupted_raw
    );
    connection
        .execute(
            "UPDATE jobs SET record='{}' WHERE id=?1",
            [record.job.id.to_string()],
        )
        .unwrap();
    connection
        .execute(
            "DELETE FROM retired_jobs WHERE id=?1",
            [record.job.id.to_string()],
        )
        .unwrap();
    assert_eq!(store.load().await.err().unwrap().code, "storage_failure");
    assert_eq!(
        store
            .job_by_key(key, "anchor".into())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    let before_missing_receipt = store.storage_usage().await.unwrap();
    let missing_cursor = cursor(&connection).unwrap();
    assert_eq!(
        store.update(record.clone()).await.err().unwrap().code,
        "storage_failure"
    );
    assert_eq!(store.storage_usage().await.unwrap(), before_missing_receipt);
    assert_eq!(cursor(&connection).unwrap(), missing_cursor);
    assert_eq!(
        library::raw_job_json(&connection, record.job.id)
            .unwrap()
            .as_deref(),
        Some("{}")
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn pages_are_ordered_bounded_literal_search_and_only_visible_metadata_invalidates_cursors() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let mut records = Vec::new();
    for index in 0..67 {
        let mut record = sample();
        record.job.name = format!("File-{index:03}");
        record.job.state = match index % 4 {
            0 => JobState::Completed,
            1 => JobState::Cancelled,
            2 => JobState::Failed,
            _ => JobState::Interrupted,
        };
        store
            .insert(record.clone(), Uuid::new_v4(), format!("fixture-{index}"))
            .await
            .unwrap();
        records.push(record);
    }
    let first = page(&store, query(LibraryFilter::History)).await;
    assert_eq!(first.total, 67);
    assert_eq!(first.entries.len(), 32);
    assert!(
        first
            .entries
            .iter()
            .all(|entry| entry.recorded_at.is_some() && !entry.can_open)
    );
    for entry in &first.entries {
        assert_eq!(
            entry.can_retire,
            matches!(entry.job.state, JobState::Completed | JobState::Cancelled)
        );
    }
    let mut ids = first
        .entries
        .iter()
        .map(|entry| entry.job.id)
        .collect::<Vec<_>>();
    let mut ordinals = first
        .entries
        .iter()
        .map(|entry| entry.ordinal)
        .collect::<Vec<_>>();
    let mut next = first.older.clone();
    while let Some(cursor) = next {
        let result = page(
            &store,
            LibraryQuery {
                cursor: Some(cursor),
                ..query(LibraryFilter::History)
            },
        )
        .await;
        assert!(result.entries.len() <= 32);
        ids.extend(result.entries.iter().map(|entry| entry.job.id));
        ordinals.extend(result.entries.iter().map(|entry| entry.ordinal));
        next = result.older;
    }
    assert_eq!(ids.len(), 67);
    assert_eq!(
        ids.iter().collect::<std::collections::HashSet<_>>().len(),
        67
    );
    assert!(ordinals.windows(2).all(|pair| pair[0] > pair[1]));
    assert_eq!(
        page(
            &store,
            LibraryQuery {
                search: "fIlE-01".into(),
                ..query(LibraryFilter::History)
            }
        )
        .await
        .total,
        10
    );
    assert_eq!(
        page(
            &store,
            LibraryQuery {
                search: "%".into(),
                ..query(LibraryFilter::History)
            }
        )
        .await
        .total,
        0
    );
    assert_eq!(
        page(&store, query(LibraryFilter::Completed)).await.total,
        17
    );
    let mut active = sample();
    store
        .insert(active.clone(), Uuid::new_v4(), "active".into())
        .await
        .unwrap();
    active.job.state = JobState::Transferring;
    active.job.received = 123;
    active.job.metrics.useful_bytes_per_second = 44;
    store.update(active.clone()).await.unwrap();
    assert_eq!(
        page(&store, query(LibraryFilter::History)).await.revision,
        first.revision
    );
    let mut completed = records[0].clone();
    completed.job.metrics.useful_bytes_per_second = 999;
    store.update(completed.clone()).await.unwrap();
    assert_eq!(
        page(&store, query(LibraryFilter::History)).await.revision,
        first.revision
    );
    completed.job.received = 1;
    store.update(completed.clone()).await.unwrap();
    assert!(page(&store, query(LibraryFilter::History)).await.revision > first.revision);
    assert_eq!(
        store
            .library_page(
                Uuid::new_v4(),
                LibraryQuery {
                    cursor: first.older,
                    ..query(LibraryFilter::History)
                }
            )
            .await
            .err()
            .unwrap()
            .code,
        "library_cursor_stale"
    );
    let before = page(&store, query(LibraryFilter::History)).await;
    let mut cancelled = records[1].clone();
    cancelled.job.state = JobState::Queued;
    cancelled.job.revision += 1;
    store.update(cancelled).await.unwrap();
    let after = page(&store, query(LibraryFilter::History)).await;
    assert_eq!(after.total, before.total - 1);
    assert_eq!(after.revision, before.revision + 1);
    store.close().await.unwrap();
}

#[tokio::test]
async fn retirement_removes_payload_not_files_and_reconciles_keys_without_resurrecting_workers() {
    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().join("original");
    std::fs::create_dir(&parent).unwrap();
    let destination = parent.join("private-name.bin");
    let bytes = b"unchanged artifact";
    std::fs::write(&destination, bytes).unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let key = Uuid::new_v4();
    let raw = parent.join("alias").join("..").join("private-name.bin");
    let request = crate::legacy_add::Intent::new(
        StartMode::Held,
        "https://example.test/private?token=secret".into(),
        raw,
        None,
        Default::default(),
    )
    .unwrap();
    let fingerprint = request.fingerprint(&destination).unwrap();
    let mut prepared = request.prepare(destination.clone()).unwrap().0;
    prepared.job.placement.order = 11;
    let initial = store
        .commit_legacy_add(key, request.clone(), destination.clone(), Some(prepared))
        .await
        .unwrap();
    let mut completed = live(initial.outcome);
    completed.job.state = JobState::Queued;
    completed.job.revision += 1;
    store.update(completed.clone()).await.unwrap();
    completed = super::tests::admit_metadata_record(&store, completed).await;
    completed.job.state = JobState::Completed;
    completed.job.revision += 1;
    completed.job.total = Some(u64::try_from(bytes.len()).unwrap());
    completed.job.received = u64::try_from(bytes.len()).unwrap();
    store.update_quiescent(completed.clone()).await.unwrap();
    store
        .release_execution(completed.job.id, completed.job.generation)
        .await
        .unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "INSERT INTO blocks(job_id,generation,block_index,length,sha256)VALUES(?1,1,0,1,?2)",
            params![completed.job.id.to_string(), "a".repeat(64)],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO block_generations(job_id,generation,coverage,block_count)VALUES(?1,1,1,1)",
            [completed.job.id.to_string()],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO events(job)VALUES(?1)",
            [serde_json::to_string(&EventChange::Job {
                job: Box::new(completed.job.clone()),
            })
            .unwrap()],
        )
        .unwrap();
    let retired = store
        .retire_job(completed.job.id, completed.job.revision)
        .await
        .unwrap();
    assert!(
        retired
            .receipt
            .matches(completed.job.id, completed.job.revision)
    );
    assert_eq!(std::fs::read(&destination).unwrap(), bytes);
    assert!(store.load().await.unwrap().0.is_empty());
    assert_eq!(page(&store, query(LibraryFilter::History)).await.total, 0);
    assert_eq!(store.max_enqueue_order().await.unwrap(), 11);
    assert_eq!(
        connection
            .query_row(
                "SELECT record FROM jobs WHERE id=?1",
                [completed.job.id.to_string()],
                |row| row.get::<_, String>(0)
            )
            .unwrap(),
        "{}"
    );
    for table in ["blocks", "block_generations", "request_intents"] {
        assert_eq!(
            connection
                .query_row(&format!("SELECT COUNT(*)FROM {table}"), [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    assert_eq!(
        connection
            .query_row(
                "SELECT raw_digest FROM retired_legacy WHERE request_key=?1",
                [key.to_string()],
                |row| row.get::<_, String>(0)
            )
            .unwrap(),
        request.raw_digest()
    );
    assert!(
        matches!(store.job_by_key(key,fingerprint.clone()).await.unwrap(),Some(RetainedJob::Retired(ref receipt))if receipt==&retired.receipt)
    );
    assert_eq!(
        store
            .job_by_key(key, "changed".into())
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    assert_eq!(
        store.update(completed.clone()).await.err().unwrap().code,
        "record_retired"
    );
    assert_eq!(
        store
            .update_blocks(completed.clone(), Vec::new(), false)
            .await
            .err()
            .unwrap()
            .code,
        "record_retired"
    );
    assert_eq!(
        store
            .insert(completed.clone(), key, fingerprint)
            .await
            .err()
            .unwrap()
            .code,
        "record_retired"
    );
    let mut other = sample();
    other.job.state = JobState::Cancelled;
    store
        .insert(other, Uuid::new_v4(), "other".into())
        .await
        .unwrap();
    let current_cursor = store.load().await.unwrap().1;
    let same = store
        .retire_job(completed.job.id, completed.job.revision)
        .await
        .unwrap();
    assert_eq!(same.receipt, retired.receipt);
    assert_eq!(same.cursor, current_cursor);
    assert!(same.cursor > same.receipt.sequence);
    let events = store.events(retired.receipt.sequence - 1).await.unwrap().2;
    assert!(matches!(&events[0].change,EventChange::Retired{receipt}if receipt==&retired.receipt));
    assert!(
        events
            .iter()
            .filter_map(DurableEvent::job)
            .all(|job| job.id != completed.job.id)
    );
    store.close().await.unwrap();
    connection.close().unwrap();
    std::fs::rename(&parent, dir.path().join("renamed")).unwrap();
    let store = Store::open(&path).unwrap();
    assert!(
        matches!(store.probe_legacy_add(key,request.clone()).await.unwrap(),LegacyAddProbe::Retired{ref receipt,..}if receipt==&retired.receipt)
    );
    assert_eq!(store.max_enqueue_order().await.unwrap(), 11);
    let accepted = store
        .commit_legacy_add(key, request, destination.clone(), None)
        .await
        .unwrap();
    assert!(!accepted.created);
    assert!(matches!(accepted.outcome, RetainedJob::Retired(_)));
    assert_eq!(accepted.cursor, current_cursor);
    assert_eq!(store.retired_jobs().await.unwrap(), vec![retired.receipt]);
    store.close().await.unwrap();
}

#[tokio::test]
async fn retired_batch_references_preserve_journal_and_never_start_or_reaccept_the_job() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let mut batch = crate::batch::create(
        "https://example.test/first.bin\nhttps://example.test/pending.bin".into(),
        dir.path().to_path_buf(),
        "Separate intention".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    batch.entries[1].selected = false;
    let batch = store.create_batch(batch).await.unwrap();
    let mut plan = crate::batch::plan(&batch, &[], batch.revision, StartMode::Held).unwrap();
    for entry in &mut plan.entries {
        if let BatchPlannedEntry::New { record, .. } = entry {
            record.job.placement.order = 80;
        }
    }
    let accepted = store.submit_batch(plan).await.unwrap();
    let old = accepted.jobs[0].clone();
    let mut cancelled = old.clone();
    cancelled.job.state = JobState::Cancelled;
    cancelled.job.revision += 1;
    store.update(cancelled.clone()).await.unwrap();
    let journal = serde_json::to_string(&accepted.batch.last_submission).unwrap();
    let receipt = store
        .retire_job(cancelled.job.id, cancelled.job.revision)
        .await
        .unwrap()
        .receipt;
    let unchanged = store.load_batches().await.unwrap().remove(0);
    assert_eq!(
        serde_json::to_string(&unchanged.last_submission).unwrap(),
        journal
    );
    assert_eq!(unchanged.entries[0].job_id, Some(receipt.id));
    assert!(unchanged.entries[0].url.contains("first.bin"));
    let replay = store
        .submit_batch(BatchSubmissionPlan {
            id: batch.id,
            expected_revision: batch.revision,
            start_mode: StartMode::Held,
            entries: Vec::new(),
        })
        .await
        .unwrap();
    assert!(replay.jobs.is_empty());
    assert_eq!(
        serde_json::to_string(&replay.batch.last_submission).unwrap(),
        journal
    );
    assert_eq!(
        store
            .submit_batch(BatchSubmissionPlan {
                id: batch.id,
                expected_revision: accepted.batch.revision,
                start_mode: StartMode::Immediate,
                entries: vec![BatchPlannedEntry::Start {
                    entry_id: 1,
                    record: Box::new(old)
                }]
            })
            .await
            .err()
            .unwrap()
            .code,
        "record_retired"
    );
    let mut selected =
        crate::batch::plan(&unchanged, &[], unchanged.revision, StartMode::Immediate).unwrap();
    assert!(matches!(
        selected.entries[0],
        BatchPlannedEntry::Existing { .. }
    ));
    selected.start_mode = StartMode::Held;
    let result = store.submit_batch(selected).await.unwrap();
    assert!(result.jobs.is_empty());
    assert_eq!(
        result.batch.last_submission.as_ref().unwrap().results[0].job_id,
        Some(receipt.id)
    );
    assert_eq!(
        result.batch.last_submission.as_ref().unwrap().results[0].status,
        BatchEntryStatus::AlreadyAccepted
    );
    assert_eq!(result.batch.entries[1].job_id, None);
    assert!(store.load().await.unwrap().0.is_empty());
    store.close().await.unwrap();
}

#[tokio::test]
async fn schema_fourteen_migration_seeds_undated_history_preserving_all_original_payload_and_backup()
 {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let destination = dir.path().join("original.bin");
    let (key, _) = super::legacy_add_tests::seed_schema_thirteen(&path, &destination);
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TABLE request_intents(request_key TEXT PRIMARY KEY NOT NULL REFERENCES requests(key),kind INTEGER NOT NULL CHECK(kind=1),raw_digest TEXT NOT NULL CHECK(length(raw_digest)=64 AND raw_digest NOT GLOB '*[^0-9a-f]*'),canonical_destination TEXT NOT NULL CHECK(length(CAST(canonical_destination AS BLOB)) BETWEEN 1 AND 1024),evidence INTEGER NOT NULL CHECK(evidence IN(1,2)));PRAGMA user_version=14;").unwrap();
    let intent = crate::legacy_add::Intent::new(
        StartMode::Held,
        "https://example.test/legacy.bin?signature=private&b=%2F".into(),
        destination.clone(),
        None,
        Default::default(),
    )
    .unwrap();
    connection.execute("INSERT INTO request_intents(request_key,kind,raw_digest,canonical_destination,evidence)VALUES(?1,1,?2,?3,1)",params![key.to_string(),intent.raw_digest(),destination.to_str().unwrap()]).unwrap();
    let mut completed = sample();
    completed.job.state = JobState::Completed;
    completed.job.name = "Undated legacy".into();
    completed.job.placement.order = 1000;
    let literal = serde_json::to_string_pretty(&completed).unwrap();
    connection
        .execute(
            "INSERT INTO jobs(id,record)VALUES(?1,?2)",
            params![completed.job.id.to_string(), literal],
        )
        .unwrap();
    let baseline = super::legacy_add_tests::schema_thirteen_rows(&connection);
    let before_intent: (String, String) = connection
        .query_row(
            "SELECT raw_digest,canonical_destination FROM request_intents",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    connection.close().unwrap();
    let store = Store::open(&path).unwrap();
    let history = page(&store, query(LibraryFilter::History)).await;
    assert_eq!(history.total, 1);
    assert_eq!(history.entries[0].job.id, completed.job.id);
    assert_eq!(history.entries[0].recorded_at, None);
    assert!(!history.entries[0].can_open);
    assert!(history.entries[0].can_retire);
    assert_eq!(store.max_enqueue_order().await.unwrap(), 1000);
    assert!(store.retired_jobs().await.unwrap().is_empty());
    assert_eq!(store.load().await.unwrap().1, 1);
    store.close().await.unwrap();
    let backup = path.with_extension("v14-backup.sqlite");
    let bytes = std::fs::read(&backup).unwrap();
    for (file, version, new_tables) in [(&path, SCHEMA_VERSION, 5), (&backup, 14, 0)] {
        let connection =
            Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            version
        );
        assert_eq!(
            super::legacy_add_tests::schema_thirteen_rows(&connection),
            baseline
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT raw_digest,canonical_destination FROM request_intents",
                    [],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                )
                .unwrap(),
            before_intent
        );
        assert_eq!(connection.query_row("SELECT COUNT(*)FROM sqlite_master WHERE type='table' AND name IN('retired_jobs','retired_legacy','library_items','library_revision','library_state')",[],|row|row.get::<_,i64>(0)).unwrap(),new_tables);
        assert_eq!(
            connection
                .query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
        let violations = connection
            .prepare("PRAGMA foreign_key_check")
            .unwrap()
            .query_map([], |_| Ok(()))
            .unwrap()
            .count();
        assert_eq!(violations, 0);
    }
    let store = Store::open(&path).unwrap();
    store.close().await.unwrap();
    assert_eq!(std::fs::read(&backup).unwrap(), bytes);
}

fn rows(connection: &Connection) -> Vec<Vec<String>> {
    [
        "jobs",
        "requests",
        "request_intents",
        "retired_jobs",
        "retired_legacy",
        "blocks",
        "block_generations",
        "events",
        "library_items",
        "library_revision",
        "library_state",
        "job_catalog",
        "catalog_state",
    ]
    .into_iter()
    .map(|table| {
        let sql = format!("SELECT * FROM {table} ORDER BY rowid");
        let mut stmt = connection.prepare(&sql).unwrap();
        let columns = stmt.column_count();
        stmt.query_map([], |row| {
            Ok((0..columns)
                .map(|index| format!("{:?}", row.get_ref(index).unwrap()))
                .collect::<Vec<_>>()
                .join("|"))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
    })
    .collect()
}

#[tokio::test]
async fn retiring_at_the_live_budget_releases_one_slot_without_releasing_its_key() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut first = sample();
    first.job.state = JobState::Cancelled;
    let key = Uuid::new_v4();
    store
        .insert(first.clone(), key, "first".into())
        .await
        .unwrap();
    store.close().await.unwrap();
    super::capacity_policy_tests::seed_jobs(&path, crate::service::MAX_JOBS - 1, false);
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store
            .insert(sample(), Uuid::new_v4(), "over-live-budget".into())
            .await
            .err()
            .unwrap()
            .code,
        "profile_capacity"
    );
    let retired = store
        .retire_job(first.job.id, first.job.revision)
        .await
        .unwrap();
    store
        .insert(sample(), Uuid::new_v4(), "replacement".into())
        .await
        .unwrap();
    assert_eq!(
        store.startup_catalog().await.unwrap().counts.records,
        crate::service::MAX_JOBS as u64
    );
    assert_eq!(store.retired_jobs().await.unwrap(), vec![retired.receipt]);
    assert!(matches!(
        store.job_by_key(key, "first".into()).await.unwrap(),
        Some(RetainedJob::Retired(_))
    ));
    store.close().await.unwrap();
}

#[tokio::test]
async fn every_retirement_failure_rolls_back_anchor_evidence_events_index_and_ledgers() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let destination = dir.path().join("retire.bin");
    let request = crate::legacy_add::Intent::new(
        StartMode::Held,
        "https://example.test/private?key=secret".into(),
        destination.clone(),
        None,
        Default::default(),
    )
    .unwrap();
    let key = Uuid::new_v4();
    let prepared = request.prepare(destination.clone()).unwrap().0;
    let mut record = live(
        store
            .commit_legacy_add(key, request.clone(), destination, Some(prepared))
            .await
            .unwrap()
            .outcome,
    );
    record.job.state = JobState::Cancelled;
    record.job.revision += 1;
    store.update(record.clone()).await.unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "INSERT INTO blocks(job_id,generation,block_index,length,sha256)VALUES(?1,1,0,1,?2)",
            params![record.job.id.to_string(), "a".repeat(64)],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO block_generations(job_id,generation,coverage,block_count)VALUES(?1,1,1,1)",
            [record.job.id.to_string()],
        )
        .unwrap();
    let baseline = rows(&connection);
    for action in [
        "BEFORE INSERT ON retired_legacy",
        "BEFORE DELETE ON request_intents",
        "BEFORE DELETE ON blocks",
        "BEFORE DELETE ON job_catalog",
        "BEFORE UPDATE ON catalog_state",
        "BEFORE UPDATE ON jobs",
        "BEFORE UPDATE ON library_revision",
        "BEFORE INSERT ON events",
        "BEFORE INSERT ON retired_jobs",
    ] {
        connection.execute_batch(&format!("CREATE TRIGGER injected {action} BEGIN SELECT RAISE(ABORT,'injected failure'); END;")).unwrap();
        assert_eq!(
            store
                .retire_job(record.job.id, record.job.revision)
                .await
                .err()
                .unwrap()
                .code,
            "storage_failure"
        );
        connection.execute_batch("DROP TRIGGER injected").unwrap();
        assert_eq!(rows(&connection), baseline);
        assert!(store.retired_jobs().await.unwrap().is_empty());
    }
    store
        .retire_job(record.job.id, record.job.revision)
        .await
        .unwrap();
    assert!(store.probe_legacy_add(key, request).await.is_ok());
    store.close().await.unwrap();
}

#[tokio::test]
async fn identity_budget_preserves_retired_keys_and_only_retirable_states_release_live_slots() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    let key = Uuid::new_v4();
    record.job.state = JobState::Interrupted;
    store
        .insert(record.clone(), key, "original".into())
        .await
        .unwrap();
    assert_eq!(
        store
            .retire_job(record.job.id, record.job.revision)
            .await
            .err()
            .unwrap()
            .code,
        "record_not_retirable"
    );
    record.job.state = JobState::Cancelled;
    record.job.revision += 1;
    store.update(record.clone()).await.unwrap();
    store.close().await.unwrap();
    let mut connection = Connection::open(&path).unwrap();
    let tx = connection.transaction().unwrap();
    for index in 1..MAX_JOB_IDENTITIES {
        let id = Uuid::new_v4();
        tx.execute(
            "INSERT INTO jobs(id,record)VALUES(?1,'{}')",
            [id.to_string()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO retired_jobs(id,previous_revision,revision,sequence)VALUES(?1,1,2,?2)",
            params![id.to_string(), 10000 + i64::try_from(index).unwrap()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO requests(key,fingerprint,job_id)VALUES(?1,'retained-fixture',?2)",
            params![Uuid::new_v4().to_string(), id.to_string()],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    connection.close().unwrap();
    let store = Store::open(&path).unwrap();
    assert!(
        store
            .job_by_key(key, "original".into())
            .await
            .unwrap()
            .unwrap()
            .as_job()
            .is_some()
    );
    assert_eq!(
        store
            .insert(sample(), Uuid::new_v4(), "new".into())
            .await
            .err()
            .unwrap()
            .code,
        "job_identity_capacity"
    );
    let retired = store
        .retire_job(record.job.id, record.job.revision)
        .await
        .unwrap();
    assert_eq!(
        store.retired_jobs().await.unwrap().len(),
        MAX_JOB_IDENTITIES
    );
    assert!(
        matches!(store.job_by_key(key,"original".into()).await.unwrap(),Some(RetainedJob::Retired(receipt))if receipt==retired.receipt)
    );
    assert_eq!(
        store
            .insert(sample(), Uuid::new_v4(), "still-full".into())
            .await
            .err()
            .unwrap()
            .code,
        "job_identity_capacity"
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn sqlite_integer_boundaries_preserve_counts_keys_and_atomic_index_updates() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    assert_eq!(page(&store, query(LibraryFilter::History)).await.total, 0);
    let mut record = sample();
    record.job.state = JobState::Cancelled;
    record.job.placement.order = u64::try_from(i64::MAX).unwrap();
    store
        .insert(record.clone(), Uuid::new_v4(), "integer-boundary".into())
        .await
        .unwrap();
    assert_eq!(
        store.max_enqueue_order().await.unwrap(),
        record.job.placement.order
    );
    assert_eq!(page(&store, query(LibraryFilter::History)).await.total, 1);
    let connection = Connection::open(&path).unwrap();
    for table in ["jobs", "requests", "events", "library_items"] {
        let count: i64 = connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(u64::try_from(count).unwrap(), 1);
    }
    let before = rows(&connection);
    let key = Uuid::new_v4();
    let mut too_large = sample();
    too_large.job.state = JobState::Completed;
    too_large.job.placement.order = record.job.placement.order.checked_add(1).unwrap();
    assert_eq!(
        store
            .insert(too_large, key, "too-large".into())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(rows(&connection), before);
    assert!(
        store
            .job_by_key(key, "too-large".into())
            .await
            .unwrap()
            .is_none()
    );
    connection
        .execute(
            "UPDATE library_revision SET revision=?1 WHERE id=1",
            [i64::MAX],
        )
        .unwrap();
    let before = rows(&connection);
    record.job.revision += 1;
    record.job.received += 1;
    assert_eq!(
        store.update(record).await.err().unwrap().code,
        "storage_failure"
    );
    assert_eq!(rows(&connection), before);
    store.close().await.unwrap();
}

#[tokio::test]
async fn negative_library_ordinals_dates_revisions_and_order_are_corruption() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    record.job.state = JobState::Cancelled;
    store
        .insert(record.clone(), Uuid::new_v4(), "negative-metadata".into())
        .await
        .unwrap();
    let original = page(&store, query(LibraryFilter::History)).await;
    let ordinal = i64::try_from(original.entries[0].ordinal).unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .pragma_update(None, "ignore_check_constraints", true)
        .unwrap();
    for invalid in [-1, 0] {
        connection
            .execute("UPDATE library_items SET ordinal=?1", [invalid])
            .unwrap();
        assert_eq!(
            store
                .library_page(Uuid::new_v4(), query(LibraryFilter::History))
                .await
                .err()
                .unwrap()
                .code,
            "storage_failure"
        );
        connection
            .execute("UPDATE library_items SET ordinal=?1", [ordinal])
            .unwrap();
    }
    connection
        .execute("UPDATE library_items SET recorded_at=-1", [])
        .unwrap();
    assert_eq!(
        store
            .library_page(Uuid::new_v4(), query(LibraryFilter::History))
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    connection
        .execute("UPDATE library_items SET recorded_at=NULL", [])
        .unwrap();
    connection
        .execute("UPDATE library_revision SET revision=-1 WHERE id=1", [])
        .unwrap();
    assert_eq!(
        store
            .library_page(Uuid::new_v4(), query(LibraryFilter::History))
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    let before = rows(&connection);
    record.job.revision += 1;
    assert_eq!(
        store.update(record).await.err().unwrap().code,
        "storage_failure"
    );
    assert_eq!(rows(&connection), before);
    connection
        .execute(
            "UPDATE library_revision SET revision=?1 WHERE id=1",
            [i64::try_from(original.revision).unwrap()],
        )
        .unwrap();
    connection
        .execute(
            "UPDATE library_state SET max_enqueue_order=-1 WHERE id=1",
            [],
        )
        .unwrap();
    assert_eq!(
        store.max_enqueue_order().await.err().unwrap().code,
        "storage_failure"
    );
    let before = rows(&connection);
    assert_eq!(
        store
            .insert(sample(), Uuid::new_v4(), "corrupt-order".into())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(rows(&connection), before);
    store.close().await.unwrap();
}

#[tokio::test]
async fn retirement_rejects_negative_receipt_fields_and_sequence_overflow_atomically() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut first = sample();
    first.job.state = JobState::Cancelled;
    let key = Uuid::new_v4();
    store
        .insert(first.clone(), key, "negative-receipt".into())
        .await
        .unwrap();
    let receipt = store
        .retire_job(first.job.id, first.job.revision)
        .await
        .unwrap()
        .receipt;
    let connection = Connection::open(&path).unwrap();
    connection
        .pragma_update(None, "ignore_check_constraints", true)
        .unwrap();
    for (column, original) in [
        ("previous_revision", receipt.previous_revision),
        ("revision", receipt.revision),
        ("sequence", receipt.sequence),
    ] {
        connection
            .execute(&format!("UPDATE retired_jobs SET {column}=-1"), [])
            .unwrap();
        assert_eq!(
            store.retired_jobs().await.err().unwrap().code,
            "storage_failure"
        );
        assert_eq!(
            store
                .job_by_key(key, "negative-receipt".into())
                .await
                .err()
                .unwrap()
                .code,
            "storage_failure"
        );
        connection
            .execute(
                &format!("UPDATE retired_jobs SET {column}=?1"),
                [i64::try_from(original).unwrap()],
            )
            .unwrap();
    }
    let mut second = sample();
    second.job.state = JobState::Cancelled;
    store
        .insert(second.clone(), Uuid::new_v4(), "sequence-boundary".into())
        .await
        .unwrap();
    let previous: i64 = connection
        .query_row(
            "SELECT seq FROM sqlite_sequence WHERE name='events'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    for invalid in [-1, i64::MAX] {
        connection
            .execute(
                "UPDATE sqlite_sequence SET seq=?1 WHERE name='events'",
                [invalid],
            )
            .unwrap();
        let before = rows(&connection);
        assert_eq!(
            store
                .retire_job(second.job.id, second.job.revision)
                .await
                .err()
                .unwrap()
                .code,
            "storage_failure"
        );
        assert_eq!(rows(&connection), before);
        assert_eq!(
            connection
                .query_row(
                    "SELECT seq FROM sqlite_sequence WHERE name='events'",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
            invalid
        );
    }
    connection
        .execute(
            "UPDATE sqlite_sequence SET seq=?1 WHERE name='events'",
            [previous],
        )
        .unwrap();
    store
        .retire_job(second.job.id, second.job.revision)
        .await
        .unwrap();
    store.close().await.unwrap();
}

#[test]
fn schema_fourteen_migration_rejects_unrepresentable_fifo_order_without_partial_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    super::legacy_add_tests::seed_schema_thirteen(&path, &dir.path().join("original.bin"));
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TABLE request_intents(request_key TEXT PRIMARY KEY NOT NULL REFERENCES requests(key),kind INTEGER NOT NULL CHECK(kind=1),raw_digest TEXT NOT NULL CHECK(length(raw_digest)=64 AND raw_digest NOT GLOB '*[^0-9a-f]*'),canonical_destination TEXT NOT NULL CHECK(length(CAST(canonical_destination AS BLOB)) BETWEEN 1 AND 1024),evidence INTEGER NOT NULL CHECK(evidence IN(1,2)));PRAGMA user_version=14;").unwrap();
    let mut record = sample();
    record.job.state = JobState::Completed;
    record.job.placement.order = u64::try_from(i64::MAX).unwrap().checked_add(1).unwrap();
    connection
        .execute(
            "INSERT INTO jobs(id,record) VALUES(?1,?2)",
            params![
                record.job.id.to_string(),
                serde_json::to_string(&record).unwrap()
            ],
        )
        .unwrap();
    let before = super::legacy_add_tests::schema_thirteen_rows(&connection);
    connection.close().unwrap();
    assert_eq!(Store::open(&path).err().unwrap().code, "storage_failure");
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        14
    );
    assert_eq!(
        super::legacy_add_tests::schema_thirteen_rows(&connection),
        before
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name LIKE 'library_%'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    assert!(path.with_extension("v14-backup.sqlite").is_file());
}

#[tokio::test]
async fn two_library_edges_cross_313_single_row_pages_without_breadcrumbs_and_retire_invalidates_both()
 {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let mut ids = Vec::new();
    for index in 0..313 {
        let mut record = sample();
        record.job.state = JobState::Cancelled;
        record.job.name = format!("edges-{index:03}.bin");
        ids.push(record.job.id);
        store
            .insert(record, Uuid::new_v4(), format!("edges-{index}"))
            .await
            .unwrap();
    }
    let before_usage = store.storage_usage().await.unwrap();
    let before_budget = store.storage_budget().await.unwrap();
    let mut q = LibraryQuery {
        filter: LibraryFilter::History,
        limit: 1,
        ..Default::default()
    };
    let mut current = page(&store, q.clone()).await;
    assert!(current.matches(current.request_id, &q));
    assert_eq!((current.offset, current.total), (0, 313));
    assert_eq!(current.entries[0].job.id, ids[312]);
    assert!(current.newer.is_none());
    let mut seen = std::collections::HashSet::from([current.entries[0].job.id]);
    for offset in 1..313 {
        q.cursor = current.older.clone();
        assert!(q.cursor.is_some());
        current = page(&store, q.clone()).await;
        assert!(current.matches(current.request_id, &q));
        assert_eq!(current.offset, offset as u64);
        assert_eq!(current.entries[0].job.id, ids[312 - offset]);
        assert!(seen.insert(current.entries[0].job.id));
    }
    assert_eq!(seen.len(), 313);
    assert!(current.older.is_none());
    for offset in (0..312).rev() {
        q.cursor = current.newer.clone();
        assert!(q.cursor.is_some());
        current = page(&store, q.clone()).await;
        assert!(current.matches(current.request_id, &q));
        assert_eq!(current.offset, offset as u64);
        assert_eq!(current.entries[0].job.id, ids[312 - offset]);
    }
    assert!(current.newer.is_none());
    assert_eq!(store.storage_usage().await.unwrap(), before_usage);
    assert_eq!(store.storage_budget().await.unwrap(), before_budget);
    q.cursor = current.older;
    let second = page(&store, q.clone()).await;
    let old_revision = second.revision;
    let retired = second.entries[0].job.clone();
    store
        .retire_job(retired.id, retired.revision)
        .await
        .unwrap();
    for cursor in [second.older, second.newer] {
        let q = LibraryQuery {
            cursor,
            ..q.clone()
        };
        assert_eq!(
            store
                .library_page(Uuid::new_v4(), q)
                .await
                .err()
                .unwrap()
                .code,
            "library_cursor_stale"
        );
    }
    let receipt_query = LibraryQuery {
        search: format!(" {} ", retired.id),
        ..LibraryQuery::default()
    };
    let receipt = page(&store, receipt_query.clone()).await;
    assert!(receipt.matches(receipt.request_id, &receipt_query));
    assert!(receipt.revision > old_revision);
    assert_eq!((receipt.offset, receipt.total), (0, 0));
    assert!(receipt.entries.is_empty() && receipt.older.is_none() && receipt.newer.is_none());
    assert_eq!(receipt.retired_record.unwrap().id, retired.id);
    store.close().await.unwrap();
}
