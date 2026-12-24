//! Real SQLite transaction rejection, not a mocked Store result or power-loss test.
#[path = "support/mod.rs"]
mod support;

use liquid_core::{engine::CHECKPOINT_BYTES, service::Service, store::Store};
use liquid_protocol::{Command, Job, JobState, Reply, Uuid};
use std::{
    fs::OpenOptions,
    io::{Seek, SeekFrom, Write},
    time::Duration,
};
use support::{Fixture, payload};
use tokio::time::{sleep, timeout};

fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        reply => panic!("expected job, got {reply:?}"),
    }
}

async fn ready(service: &Service) {
    timeout(Duration::from_secs(20), async {
        loop {
            let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
                panic!("recovery control snapshot")
            };
            if !snapshot.catalog.recovering {
                assert_eq!(snapshot.catalog.recovery_pending, 0);
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("recovery must settle before explicit Resume");
}

#[tokio::test]
async fn sqlite_checkpoint_abort_rolls_back_coverage_drains_writer_and_resumes_from_prior_commit() {
    let size = 16 * 1024 * 1024;
    let fixture = Fixture::start(size).await;
    let directory = tempfile::tempdir().unwrap();
    let db = directory.path().join("state.sqlite");
    let destination = directory.path().join("result.bin");
    let store = Store::open(&db).unwrap();
    // Inject only into this disposable database. UPDATE jobs occurs before
    // append_event inside the same production transaction: aborting the event
    // must roll back that preceding UPDATE as well.
    let connection = rusqlite::Connection::open(&db).unwrap();
    connection
        .execute_batch(
            "CREATE TRIGGER fixture_reject_checkpoint BEFORE INSERT ON events
         WHEN json_extract(NEW.job, '$.durable_bytes') > 4194304
         BEGIN SELECT RAISE(ABORT, 'fixture checkpoint transaction failure'); END;",
        )
        .unwrap();
    connection.close().unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let added = job(service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            policy: liquid_protocol::TransferPolicy {
                mode: liquid_protocol::TransferMode::Sequential,
                ..Default::default()
            },
            url: fixture.url.clone(),
            destination: destination.clone(),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: None,
        })
        .await);
    let error = timeout(Duration::from_secs(20), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap_err();
    assert_eq!(error.code, "storage_failure");
    drop(service);

    let (records, failed_cursor) = store.load().await.unwrap();
    let record = &records[0];
    let temporary = record.temporary.clone();
    assert_eq!(record.job.id, added.id);
    assert_eq!(record.job.durable_bytes, CHECKPOINT_BYTES);
    let checkpoint = record.checkpoint.as_ref().unwrap();
    assert_eq!(checkpoint.durable_bytes, CHECKPOINT_BYTES);
    assert!(!destination.exists());
    // CP8 reached real disk and sync but its transaction was rejected. Nothing
    // after it may continue writing once the actor's task has returned.
    assert_eq!(
        std::fs::metadata(&temporary).unwrap().len(),
        2 * CHECKPOINT_BYTES
    );
    let mut options = OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0); // Fails if an old writer/reader still owns a handle.
    }
    let mut file = options.open(&temporary).unwrap();
    let unconfirmed_offset = CHECKPOINT_BYTES + 73;
    file.seek(SeekFrom::Start(unconfirmed_offset)).unwrap();
    file.write_all(&[payload(unconfirmed_offset as usize, 1)[0] ^ 0xff])
        .unwrap();
    file.sync_all().unwrap();
    drop(file);
    store.close().await.unwrap();

    let connection = rusqlite::Connection::open(&db).unwrap();
    let forbidden_events: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM events WHERE json_extract(job, '$.durable_bytes') > 4194304",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(forbidden_events, 0);
    let disk_cursor: i64 = connection
        .query_row("SELECT MAX(sequence) FROM events", [], |row| row.get(0))
        .unwrap();
    assert_eq!(u64::try_from(disk_cursor).unwrap(), failed_cursor);
    let integrity: String = connection
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
    connection
        .execute_batch("DROP TRIGGER fixture_reject_checkpoint;")
        .unwrap();
    connection.close().unwrap();

    let store = Store::open(&db).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    ready(&service).await;
    let interrupted = job(service.call(Command::Inspect { id: added.id }).await);
    assert_eq!(interrupted.state, JobState::Interrupted);
    assert_eq!(interrupted.durable_bytes, CHECKPOINT_BYTES);
    assert!(interrupted.resumable);
    assert_eq!(fixture.requests.lock().unwrap().len(), 1);
    assert!(!destination.exists());
    job(service
        .call(Command::Resume {
            id: added.id,
            expected_revision: Some(interrupted.revision),
        })
        .await);
    let completed = timeout(Duration::from_secs(20), async {
        loop {
            let current = job(service.call(Command::Inspect { id: added.id }).await);
            if current.state == JobState::Completed {
                break current;
            }
            assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(completed.generation, interrupted.generation + 1);
    assert_eq!(completed.durable_bytes, size as u64);
    assert_eq!(std::fs::read(&destination).unwrap(), payload(0, size));
    {
        let requests = fixture.requests.lock().unwrap();
        assert_eq!(requests.len(), 2);
        let resumed = requests[1].to_ascii_lowercase();
        assert!(resumed.contains(&format!("range: bytes={CHECKPOINT_BYTES}-\r\n")));
        assert!(resumed.contains("if-range: \"v1\"\r\n"));
    }
    service.call(Command::Shutdown).await;
    timeout(Duration::from_secs(10), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    store.close().await.unwrap();
}
