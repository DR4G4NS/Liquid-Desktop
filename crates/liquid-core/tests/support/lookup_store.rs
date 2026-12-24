//! Real SQLite lookup tests. Jobs are labelled metadata fixtures, not completed
//! transfers or a benchmark. No lookup may touch their artifact paths or URLs.
use super::tests::sample;
use super::*;

fn live(record: RetainedJob) -> StoredJob {
    record.into_job().expect("live metadata fixture")
}

#[tokio::test]
async fn point_and_batch_reads_preserve_typed_identity_across_restart_without_artifact_access() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let untouched = directory.path().join("owned-sentinel.bin");
    std::fs::write(&untouched, b"owned sentinel; not a transfer").unwrap();
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    record.job.name = "metadata 日本語, fixture.bin".into();
    record.job.destination = directory.path().join("absent/subdirectory/fixture.bin");
    record.temporary = directory.path().join("absent/fixture.part");
    record.url = "http://127.0.0.1:9/metadata-only?token=not-a-real-credential".into();
    let expected = serde_json::to_vec(&record).unwrap();
    store
        .insert(record.clone(), Uuid::new_v4(), "lookup-live".into())
        .await
        .unwrap();
    let mut cancelled = sample();
    cancelled.job.state = JobState::Cancelled;
    store
        .insert(cancelled.clone(), Uuid::new_v4(), "lookup-retired".into())
        .await
        .unwrap();
    let receipt = store
        .retire_job(cancelled.job.id, cancelled.job.revision)
        .await
        .unwrap()
        .receipt;
    let before_cursor = store.load().await.unwrap().1;
    let before_order = store.max_enqueue_order().await.unwrap();
    store.close().await.unwrap();
    let database_before = std::fs::read(&path).unwrap();

    let store = Store::open(&path).unwrap();
    assert_eq!(
        serde_json::to_vec(&live(
            store.retained_job(record.job.id).await.unwrap().unwrap()
        ))
        .unwrap(),
        expected
    );
    assert!(matches!(
        store.retained_job(receipt.id).await.unwrap(),
        Some(RetainedJob::Retired(seen)) if seen == receipt
    ));
    let missing = Uuid::new_v4();
    assert!(store.retained_job(missing).await.unwrap().is_none());
    let records = store
        .batch_references(vec![receipt.id, record.job.id, receipt.id, record.job.id])
        .await
        .unwrap();
    assert_eq!(records.len(), 2);
    assert!(matches!(&records[0], RetainedJob::Retired(seen) if *seen == receipt));
    assert_eq!(records[1].id(), record.job.id);
    let error = store
        .batch_references(vec![record.job.id, missing, receipt.id])
        .await
        .err()
        .unwrap();
    assert_eq!(error.code, "batch_reference_missing");
    assert!(error.message.contains(&missing.to_string()));
    assert!(!error.action.is_empty());
    assert_eq!(store.load().await.unwrap().1, before_cursor);
    assert_eq!(store.max_enqueue_order().await.unwrap(), before_order);
    store.close().await.unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), database_before);
    assert_eq!(
        std::fs::read(&untouched).unwrap(),
        b"owned sentinel; not a transfer"
    );
    assert!(!record.job.destination.exists());
    assert!(!record.temporary.exists());
    assert!(!directory.path().join("absent").exists());
}

#[tokio::test]
async fn batch_reference_budget_is_enforced_before_channel_and_again_inside_worker() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut ids = Vec::new();
    for index in 0..MAX_BATCH_ENTRIES {
        let record = sample();
        ids.push(record.job.id);
        store
            .insert(record, Uuid::new_v4(), format!("lookup-budget-{index}"))
            .await
            .unwrap();
    }
    let records = store.batch_references(ids.clone()).await.unwrap();
    assert_eq!(records.iter().map(RetainedJob::id).collect::<Vec<_>>(), ids);
    assert!(store.batch_references(vec![]).await.unwrap().is_empty());
    let repeated = store
        .batch_references(vec![ids[0]; MAX_BATCH_ENTRIES])
        .await
        .unwrap();
    assert_eq!(repeated.len(), 1);
    assert_eq!(repeated[0].id(), ids[0]);
    let mut oversized = ids.clone();
    oversized.push(Uuid::new_v4());
    assert_eq!(
        store
            .batch_references(oversized.clone())
            .await
            .err()
            .unwrap()
            .code,
        "invalid_batch_references"
    );
    assert_eq!(
        store
            .batch_references(vec![ids[0]; MAX_BATCH_ENTRIES + 1])
            .await
            .err()
            .unwrap()
            .code,
        "invalid_batch_references"
    );
    // Bypassing the public guard still cannot send an oversized operation to
    // the SQL read. This is the actual worker dispatch, not a mock validator.
    assert_eq!(
        store
            .call(Operation::BatchReferences(oversized.clone()))
            .await
            .err()
            .unwrap()
            .code,
        "invalid_batch_references"
    );
    store.close().await.unwrap();
    // A closed channel would produce storage_failure if the public guard were
    // only in the worker. Invalid input must be rejected before enqueueing.
    assert_eq!(
        store.batch_references(oversized).await.err().unwrap().code,
        "invalid_batch_references"
    );
}

#[tokio::test]
async fn point_reads_are_selective_and_corruption_never_becomes_missing_or_partial_batch() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let good = sample();
    let bad = sample();
    for (record, key) in [(&good, "good"), (&bad, "bad")] {
        store
            .insert(record.clone(), Uuid::new_v4(), key.into())
            .await
            .unwrap();
    }
    store.close().await.unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "UPDATE jobs SET record='{}' WHERE id=?1",
            [bad.job.id.to_string()],
        )
        .unwrap();
    drop(connection);
    let database_before = std::fs::read(&path).unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store.retained_job(good.job.id).await.unwrap().unwrap().id(),
        good.job.id
    );
    assert_eq!(
        store
            .batch_references(vec![good.job.id])
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(store.load().await.err().unwrap().code, "storage_failure");
    assert_eq!(
        store.retained_job(bad.job.id).await.err().unwrap().code,
        "storage_failure"
    );
    assert_eq!(
        store
            .batch_references(vec![good.job.id, bad.job.id])
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    store.close().await.unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), database_before);
}

#[tokio::test]
async fn point_and_batch_reads_validate_retired_anchors_and_requested_job_identity() {
    for corrupted_receipt in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let mut record = sample();
        record.job.state = JobState::Cancelled;
        store
            .insert(record.clone(), Uuid::new_v4(), "identity".into())
            .await
            .unwrap();
        if corrupted_receipt {
            store
                .retire_job(record.job.id, record.job.revision)
                .await
                .unwrap();
        }
        store.close().await.unwrap();
        let connection = Connection::open(&path).unwrap();
        if corrupted_receipt {
            connection
                .execute(
                    "UPDATE retired_jobs SET revision=-1 WHERE id=?1",
                    [record.job.id.to_string()],
                )
                .unwrap();
        } else {
            connection
                .execute(
                    "UPDATE jobs SET record=json_set(record,'$.job.id',?2) WHERE id=?1",
                    params![record.job.id.to_string(), Uuid::new_v4().to_string()],
                )
                .unwrap();
        }
        drop(connection);
        let database_before = std::fs::read(&path).unwrap();
        let store = Store::open(&path).unwrap();
        assert_eq!(
            store.retained_job(record.job.id).await.err().unwrap().code,
            "storage_failure"
        );
        assert_eq!(
            store
                .batch_references(vec![record.job.id])
                .await
                .err()
                .unwrap()
                .code,
            "storage_failure"
        );
        store.close().await.unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), database_before);
    }
}

#[test]
fn lookup_helpers_run_on_query_only_connection_without_logical_or_file_changes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let mut connection = open_database(&path).unwrap();
    let record = sample();
    execute(
        &mut connection,
        Operation::Insert {
            record: record.clone(),
            key: Uuid::new_v4(),
            fingerprint: "query-only".into(),
        },
    )
    .unwrap();
    connection
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);PRAGMA query_only=ON;")
        .unwrap();
    let database_before = std::fs::read(&path).unwrap();
    let changes = connection.total_changes();
    assert!(
        matches!(execute(&mut connection, Operation::RetainedJob(record.job.id)).unwrap(),Output::MaybeJob(Some(RetainedJob::Job(seen))) if seen.job.id==record.job.id)
    );
    assert!(
        matches!(execute(&mut connection, Operation::BatchReferences(vec![record.job.id])).unwrap(),Output::RetainedJobs(records) if records.len()==1&&records[0].id()==record.job.id)
    );
    assert_eq!(connection.total_changes(), changes);
    connection.close().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), database_before);
}

#[tokio::test]
async fn accepted_batch_references_share_one_sqlite_snapshot_during_bounded_metadata_updates() {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    };
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut ids = Vec::new();
    for index in 0..16 {
        let record = sample();
        ids.push(record.job.id);
        store
            .insert(record, Uuid::new_v4(), format!("snapshot-{index}"))
            .await
            .unwrap();
    }
    let stop = Arc::new(AtomicBool::new(false));
    let writes = Arc::new(AtomicU64::new(0));
    struct Writer {
        stop: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }
    impl Writer {
        fn finish(&mut self) -> std::thread::Result<()> {
            self.stop.store(true, Ordering::SeqCst);
            self.handle.take().map_or(Ok(()), |handle| handle.join())
        }
    }
    impl Drop for Writer {
        fn drop(&mut self) {
            // A failing assertion still stops/joins the finite fixture thread;
            // do not cause a second panic during unwinding.
            let _ = self.finish();
        }
    }
    let (ready, receiver) = std::sync::mpsc::sync_channel(1);
    let writer_path = path.clone();
    let writer_stop = stop.clone();
    let writer_writes = writes.clone();
    let mut writer = Writer {
        stop,
        handle: Some(std::thread::spawn(move || {
            // Deliberate metadata fixture writer, not a product control path. One
            // transaction changes every revision together; readers must not mix it.
            let mut connection = Connection::open(writer_path).unwrap();
            connection
                .busy_timeout(std::time::Duration::from_secs(3))
                .unwrap();
            for revision in 2..=513_u64 {
                if writer_stop.load(Ordering::SeqCst) {
                    break;
                }
                let tx = connection.transaction().unwrap();
                tx.execute(
                    "UPDATE jobs SET record=json_set(record,'$.job.revision',?1)",
                    [i64::try_from(revision).unwrap()],
                )
                .unwrap();
                // Keep the projection valid in this synthetic SQL writer; a
                // revision-only mutation does not change filter epochs.
                tx.execute(
                    "UPDATE job_catalog SET revision=?1,json_bytes=(SELECT length(CAST(record AS BLOB))FROM jobs WHERE id=job_id)",
                    [i64::try_from(revision).unwrap()],
                )
                .unwrap();
                tx.execute(
                    "UPDATE catalog_state SET metadata_bytes=(SELECT COALESCE(SUM(json_bytes),0)FROM job_catalog)",
                    [],
                )
                .unwrap();
                tx.commit().unwrap();
                writer_writes.fetch_add(1, Ordering::SeqCst);
                if revision == 2 {
                    ready.send(()).unwrap();
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        })),
    };
    receiver
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    for _ in 0..32 {
        let records = store.batch_references(ids.clone()).await.unwrap();
        assert_eq!(records.len(), ids.len());
        let revision = records[0].as_job().unwrap().job.revision;
        assert!(revision >= 2);
        assert!(
            records
                .iter()
                .all(|record| record.as_job().unwrap().job.revision == revision)
        );
        tokio::task::yield_now().await;
    }
    assert!(writes.load(Ordering::SeqCst) > 0);
    writer.finish().unwrap();
    store.close().await.unwrap();
}
