//! Actual SQL aborts, process termination and file replacement in segmented mode.
//! These are not power-loss, physical disk-error or remote-provider certificates.
#[path = "support/segmented_fixture.rs"]
mod fixture;

use fixture::{Fixture, payload};
use liquid_core::{
    block_ledger::{BLOCK_BYTES, BlockRecord},
    service::Service,
    store::{Store, StoredJob},
};
use liquid_protocol::{Command, Job, JobState, Reply, TransferMode, TransferPolicy, Uuid};
use std::{
    io::{Seek, SeekFrom, Write},
    path::Path,
    process::{Child, Command as ProcessCommand, Stdio},
    sync::atomic::Ordering,
    time::Duration,
};
use tokio::time::{sleep, timeout};

fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected job: {other:?}"),
    }
}
async fn add(service: &Service, url: String, destination: &Path) -> Job {
    job(service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            policy: TransferPolicy {
                mode: TransferMode::Manual,
                max_streams: 2,
                bytes_per_second: None,
            },
            url,
            destination: destination.to_owned(),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: None,
        })
        .await)
}
async fn wait(service: &Service, id: Uuid, predicate: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(25), async {
        loop {
            let current = job(service.call(Command::Inspect { id }).await);
            if predicate(&current) {
                return current;
            }
            assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
            assert_ne!(current.state, JobState::Completed, "unexpected publication");
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap()
}
async fn saved_blocks(store: &Store, id: Uuid, generation: u64) -> Vec<BlockRecord> {
    let mut blocks = Vec::new();
    let mut after = None;
    loop {
        let page = store.blocks_page(id, generation, after).await.unwrap();
        if page.is_empty() {
            break;
        }
        after = page.last().map(|block| block.index);
        blocks.extend(page);
    }
    blocks
}
fn exclusive(path: &Path) -> std::fs::File {
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    options.open(path).unwrap()
}

async fn ready(service: &Service) {
    timeout(Duration::from_secs(25), async {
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
async fn rejected_segment_checkpoint_rolls_back_every_ledger_row_and_drains_the_real_writer() {
    let total = 16 * 1024 * 1024;
    let fixture = Fixture::start(total, 0, true).await;
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("state.sqlite");
    let destination = dir.path().join("result.bin");
    let store = Store::open(&db).unwrap();
    let connection = rusqlite::Connection::open(&db).unwrap();
    connection.execute_batch("CREATE TRIGGER fixture_reject_segment BEFORE INSERT ON events WHEN json_extract(NEW.job,'$.durable_bytes')>4194304 BEGIN SELECT RAISE(ABORT,'fixture segmented checkpoint abort'); END;").unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let added = add(&service, fixture.url.clone(), &destination).await;
    let error = timeout(Duration::from_secs(25), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap_err();
    assert_eq!(error.code, "storage_failure");
    drop(service);
    let record = store.load().await.unwrap().0.remove(0);
    assert_eq!(record.job.state, JobState::Interrupted);
    assert_eq!(record.job.durable_bytes, BLOCK_BYTES);
    assert!(!destination.exists());
    let blocks = saved_blocks(&store, added.id, record.job.generation).await;
    assert_eq!(
        blocks.iter().map(|block| block.index).collect::<Vec<_>>(),
        [2]
    );
    assert_eq!(std::fs::metadata(&record.temporary).unwrap().len(), total);
    let aggregate: (i64, i64) = connection
        .query_row(
            "SELECT coverage,block_count FROM block_generations",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(aggregate, (BLOCK_BYTES as i64, 1));
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM events WHERE json_extract(job,'$.durable_bytes')>4194304",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    let mut file = exclusive(&record.temporary);
    file.seek(SeekFrom::Start(3 * BLOCK_BYTES + 73)).unwrap();
    file.write_all(&[payload(3 * BLOCK_BYTES + 73, 1)[0] ^ 0xff])
        .unwrap();
    file.sync_all().unwrap();
    drop(file);
    connection
        .execute_batch("DROP TRIGGER fixture_reject_segment")
        .unwrap();
    connection.close().unwrap();
    store.close().await.unwrap();
    fixture.hold_first.store(false, Ordering::SeqCst);
    fixture.release.notify_waiters();
    let prior = fixture.requests.lock().unwrap().len();
    let store = Store::open(&db).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    ready(&service).await;
    let interrupted = job(service.call(Command::Inspect { id: added.id }).await);
    assert_eq!(interrupted.state, JobState::Interrupted);
    job(service
        .call(Command::Resume {
            id: added.id,
            expected_revision: Some(interrupted.revision),
        })
        .await);
    wait(&service, added.id, |job| job.state == JobState::Completed).await;
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        payload(0, total as usize)
    );
    {
        let requests = fixture.requests.lock().unwrap();
        let mut ranges = requests[prior + 1..]
            .iter()
            .map(|request| (request.start.unwrap(), request.end.unwrap() + 1))
            .collect::<Vec<_>>();
        ranges.sort_unstable();
        assert_eq!(
            ranges,
            [(0, 2 * BLOCK_BYTES), (3 * BLOCK_BYTES, 4 * BLOCK_BYTES)]
        );
        assert!(requests[prior + 1..].iter().all(|request| {
            request
                .raw
                .to_ascii_lowercase()
                .contains("if-range: \"fixture-v1\"\r\n")
        }));
    }
    assert!(fixture.peak.load(Ordering::SeqCst) <= 4);
    service.call(Command::Shutdown).await;
    timeout(Duration::from_secs(15), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    store.close().await.unwrap();
}

struct OwnedChild(Option<Child>);
impl Drop for OwnedChild {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[test]
fn segmented_process_fixture_child() {
    // This entry point exists only in this test executable. Normal test runs
    // return immediately; the parent launches exactly this test with own paths.
    let Some(profile) = std::env::var_os("LIQUID_SEGMENT_TEST_CHILD_PROFILE") else {
        return;
    };
    let url = std::env::var("LIQUID_SEGMENT_TEST_CHILD_URL").unwrap();
    let parsed = url::Url::parse(&url).unwrap();
    assert_eq!(parsed.host_str(), Some("127.0.0.1"));
    assert_eq!(parsed.scheme(), "http");
    assert!(parsed.port().is_some());
    let profile = std::path::PathBuf::from(profile);
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let store = Store::open(&profile.join("state.sqlite")).unwrap();
            let (service, _task) = Service::start(store).await.unwrap();
            add(&service, url, &profile.join("result.bin")).await;
            std::future::pending::<()>().await;
        });
}

#[tokio::test]
async fn killed_segmented_process_recovers_only_confirmed_out_of_order_blocks() {
    let total = 16 * 1024 * 1024;
    let fixture = Fixture::start(total, 0, true).await;
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("state.sqlite");
    let destination = dir.path().join("result.bin");
    let child = ProcessCommand::new(std::env::current_exe().unwrap())
        .args(["--exact", "segmented_process_fixture_child", "--nocapture"])
        .env("LIQUID_SEGMENT_TEST_CHILD_PROFILE", dir.path())
        .env("LIQUID_SEGMENT_TEST_CHILD_URL", &fixture.url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut child = OwnedChild(Some(child));
    timeout(Duration::from_secs(25), async {
        loop {
            assert!(
                child.0.as_mut().unwrap().try_wait().unwrap().is_none(),
                "child exited before checkpoint"
            );
            if db.exists()
                && let Ok(connection) = rusqlite::Connection::open_with_flags(
                    &db,
                    rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
                )
                && let Ok(json) =
                    connection.query_row("SELECT record FROM jobs LIMIT 1", [], |row| {
                        row.get::<_, String>(0)
                    })
            {
                let record: StoredJob = serde_json::from_str(&json).unwrap();
                if record.job.durable_bytes >= BLOCK_BYTES {
                    break;
                }
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let process = child.0.as_mut().unwrap();
    process.kill().unwrap();
    assert!(!process.wait().unwrap().success());
    child.0 = None;
    // Kernel caches remain alive: this is a real process crash, not power loss.
    let store = Store::open(&db).unwrap();
    let record = store.load().await.unwrap().0.remove(0);
    assert!(!destination.exists());
    let prior_blocks = saved_blocks(
        &store,
        record.job.id,
        record
            .checkpoint
            .as_ref()
            .unwrap()
            .ledger_generation
            .unwrap(),
    )
    .await;
    assert!(!prior_blocks.is_empty());
    assert!(prior_blocks.iter().all(|block| block.index >= 2));
    assert_eq!(
        prior_blocks
            .iter()
            .map(|block| u64::from(block.length))
            .sum::<u64>(),
        record.job.durable_bytes
    );
    drop(exclusive(&record.temporary));
    fixture.hold_first.store(false, Ordering::SeqCst);
    fixture.release.notify_waiters();
    let previous_requests = fixture.requests.lock().unwrap().len();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    ready(&service).await;
    let interrupted = job(service.call(Command::Inspect { id: record.job.id }).await);
    assert_eq!(interrupted.state, JobState::Interrupted);
    assert_eq!(fixture.requests.lock().unwrap().len(), previous_requests);
    job(service
        .call(Command::Resume {
            id: record.job.id,
            expected_revision: Some(interrupted.revision),
        })
        .await);
    let completed = wait(&service, record.job.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert_eq!(completed.generation, interrupted.generation + 1);
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        payload(0, total as usize)
    );
    {
        let requests = fixture.requests.lock().unwrap();
        assert_eq!(
            (
                requests[previous_requests].start,
                requests[previous_requests].end
            ),
            (Some(0), Some(0))
        );
        for request in &requests[previous_requests + 1..] {
            for block in &prior_blocks {
                assert!(
                    request.end.unwrap() < block.offset()
                        || request.start.unwrap() >= block.offset() + u64::from(block.length)
                );
            }
        }
    }
    service.call(Command::Shutdown).await;
    timeout(Duration::from_secs(15), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn identical_copy_cannot_replace_the_file_identity_of_a_segmented_checkpoint() {
    let total = 16 * 1024 * 1024;
    let fixture = Fixture::start(total, 0, true).await;
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("result.bin");
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let added = add(&service, fixture.url.clone(), &destination).await;
    wait(&service, added.id, |job| {
        job.durable_bytes == 8 * 1024 * 1024
    })
    .await;
    job(service
        .call(Command::Pause {
            id: added.id,
            expected_revision: None,
        })
        .await);
    let paused = wait(&service, added.id, |job| job.state == JobState::Paused).await;
    let record = store.load().await.unwrap().0.remove(0);
    let before = std::fs::read(&record.temporary).unwrap();
    let preserved = record.temporary.with_extension("original");
    std::fs::rename(&record.temporary, &preserved).unwrap();
    std::fs::copy(&preserved, &record.temporary).unwrap();
    fixture.hold_first.store(false, Ordering::SeqCst);
    fixture.release.notify_waiters();
    job(service
        .call(Command::Resume {
            id: added.id,
            expected_revision: Some(paused.revision),
        })
        .await);
    let failed = wait(&service, added.id, |job| job.state == JobState::Failed).await;
    assert_eq!(failed.problem.unwrap().code, "temporary_identity_changed");
    assert_eq!(failed.durable_bytes, paused.durable_bytes);
    assert!(!destination.exists());
    assert_eq!(std::fs::read(&record.temporary).unwrap(), before);
    assert_eq!(std::fs::read(preserved).unwrap(), before);
    assert_eq!(
        store.load().await.unwrap().0[0].checkpoint,
        record.checkpoint
    );
    drop(exclusive(&record.temporary));
    service.call(Command::Shutdown).await;
    timeout(Duration::from_secs(15), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    store.close().await.unwrap();
}
