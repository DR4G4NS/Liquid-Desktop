//! Real range transport, positioned writes, SQLite block ledger and recovery.
//! All servers are bounded loopback fixtures, never service compatibility claims.
use liquid_core::{
    block_ledger::{BLOCK_BYTES, BlockRecord},
    service::Service,
    store::Store,
};
use liquid_protocol::{
    Command, GlobalLimits, Job, JobState, Reply, TransferMode, TransferPolicy, Uuid,
};
use std::{
    io::{Seek, SeekFrom, Write},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::{Notify, Semaphore},
    task::{JoinHandle, JoinSet},
    time::{sleep, timeout},
};

#[derive(Clone, Debug)]
struct Request {
    start: Option<u64>,
    end: Option<u64>,
    raw: String,
}
struct Fixture {
    url: String,
    requests: Arc<Mutex<Vec<Request>>>,
    peak: Arc<AtomicUsize>,
    hold_first: Arc<AtomicBool>,
    release: Arc<Notify>,
    task: JoinHandle<()>,
}

fn payload(start: u64, count: usize) -> Vec<u8> {
    (start..start + count as u64)
        .map(|value| ((value * 13) ^ (value >> 7)) as u8)
        .collect()
}

impl Fixture {
    // mode: 0 valid; 1 ignore every range; 2 wrong data interval;
    // 3 two 503 responses before the first data range succeeds.
    async fn start(total: u64, mode: u8, hold_first: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/fixture?token=private",
            listener.local_addr().unwrap()
        );
        let requests = Arc::new(Mutex::new(Vec::new()));
        let records = requests.clone();
        let peak = Arc::new(AtomicUsize::new(0));
        let high = peak.clone();
        let hold_first = Arc::new(AtomicBool::new(hold_first));
        let hold = hold_first.clone();
        let release = Arc::new(Notify::new());
        let wake = release.clone();
        let active = Arc::new(AtomicUsize::new(0));
        let failures = Arc::new(AtomicUsize::new(0));
        let task = tokio::spawn(async move {
            let permits = Arc::new(Semaphore::new(64));
            let mut children = JoinSet::new();
            for _ in 0..128 {
                let (mut socket, _) = listener.accept().await.unwrap();
                let permit = permits.clone().acquire_owned().await.unwrap();
                let records = records.clone();
                let high = high.clone();
                let hold = hold.clone();
                let wake = wake.clone();
                let active = active.clone();
                let failures = failures.clone();
                children.spawn(async move{
                    let _permit=permit;
                    let input=timeout(Duration::from_secs(2),async{
                        let mut bytes=Vec::new();while bytes.len()<16*1024 {bytes.push(socket.read_u8().await?);if bytes.ends_with(b"\r\n\r\n"){return String::from_utf8(bytes).map_err(std::io::Error::other);}}
                        Err(std::io::Error::other("fixture header limit"))
                    }).await;
                    let Ok(Ok(raw))=input else{return;};
                    let lower=raw.to_ascii_lowercase();
                    let range=lower.lines().find_map(|line|line.strip_prefix("range: bytes=")).map(|range|{let(start,end)=range.split_once('-').unwrap();(start.parse::<u64>().unwrap(),if end.is_empty(){total-1}else{end.parse().unwrap()})});
                    records.lock().unwrap().push(Request{start:range.map(|r|r.0),end:range.map(|r|r.1),raw});
                    let count=active.fetch_add(1,Ordering::SeqCst)+1;high.fetch_max(count,Ordering::SeqCst);
                    let serve=async{
                        let probe=range==Some((0,0));
                        if mode==3&&!probe&&failures.fetch_add(1,Ordering::SeqCst)<2{
                            return socket.write_all(b"HTTP/1.1 503 Service Unavailable\r\nRetry-After: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
                        }
                        let partial=range.is_some()&&mode!=1;
                        let(start,end)=if partial{range.unwrap()}else{(0,total-1)};
                        if start>end||end>=total{return Err(std::io::Error::other("invalid test request"));}
                        let range_header=if partial{format!("Content-Range: bytes {}-{end}/{total}\r\n",if mode==2&&!probe{start+1}else{start})}else{String::new()};
                        socket.write_all(format!("HTTP/1.1 {}\r\nETag: \"fixture-v1\"\r\n{range_header}Content-Length: {}\r\nConnection: close\r\n\r\n",if partial{"206 Partial Content"}else{"200 OK"},end-start+1).as_bytes()).await?;
                        if !probe&&start==0&&hold.load(Ordering::SeqCst){
                            timeout(Duration::from_secs(15),wake.notified()).await.map_err(std::io::Error::other)?;
                        }
                        for offset in (start..=end).step_by(32768){
                            let count=(end-offset+1).min(32768)as usize;
                            socket.write_all(&payload(offset,count)).await?;
                            if !probe{sleep(Duration::from_millis(1)).await;}
                        }
                        Ok::<(),std::io::Error>(())
                    }.await;
                    let _=serve;active.fetch_sub(1,Ordering::SeqCst);
                });
            }
            while children.join_next().await.is_some() {}
        });
        Self {
            url,
            requests,
            peak,
            hold_first,
            release,
            task,
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}

struct Running {
    service: Service,
    task: JoinHandle<Result<(), liquid_protocol::Problem>>,
}
impl Running {
    async fn start(store: Store) -> Self {
        let (service, task) = Service::start(store).await.unwrap();
        timeout(Duration::from_secs(20), async {
            loop {
                let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
                    panic!("recovery control snapshot")
                };
                if !snapshot.catalog.recovering {
                    assert_eq!(snapshot.catalog.recovery_pending, 0);
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("recovery must settle before explicit Resume");
        Self { service, task }
    }
    async fn stop(self) {
        self.service.call(Command::Shutdown).await;
        timeout(Duration::from_secs(15), self.task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
    }
}
fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected job, got {other:?}"),
    }
}
async fn wait(service: &Service, id: Uuid, predicate: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(25), async {
        loop {
            let current = job(service.call(Command::Inspect { id }).await);
            if predicate(&current) {
                return current;
            }
            assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
            assert_ne!(current.state, JobState::Completed, "unexpected completion");
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap()
}
async fn add(running: &Running, fixture: &Fixture, path: &Path, streams: u16) -> Job {
    job(running
        .service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            policy: TransferPolicy {
                mode: TransferMode::Manual,
                max_streams: streams,
                bytes_per_second: None,
            },
            url: fixture.url.clone(),
            destination: path.to_owned(),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: None,
        })
        .await)
}
async fn blocks(store: &Store, id: Uuid, generation: u64) -> Vec<BlockRecord> {
    let mut all = Vec::new();
    let mut after = None;
    loop {
        let page = store.blocks_page(id, generation, after).await.unwrap();
        if page.is_empty() {
            break;
        }
        after = page.last().map(|block| block.index);
        all.extend(page);
    }
    all
}

#[tokio::test]
async fn concurrent_ranges_complete_exactly_once_and_persist_block_hashes() {
    let total = 24 * 1024 * 1024 + 17;
    let fixture = Fixture::start(total, 0, false).await;
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("result.bin");
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let added = add(&running, &fixture, &destination, 4).await;
    let completed = wait(&running.service, added.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        payload(0, total as usize)
    );
    assert_eq!(completed.durable_bytes, total);
    let record = store.load().await.unwrap().0.remove(0);
    let point = record.checkpoint.unwrap();
    assert!(point.segmented);
    assert_eq!(point.ledger_generation, Some(completed.generation));
    let durable = blocks(&store, added.id, completed.generation).await;
    assert_eq!(durable.len(), total.div_ceil(BLOCK_BYTES) as usize);
    assert_eq!(
        durable
            .iter()
            .map(|block| u64::from(block.length))
            .sum::<u64>(),
        total
    );
    assert!(fixture.peak.load(Ordering::SeqCst) >= 2);
    {
        let requests = fixture.requests.lock().unwrap();
        assert_eq!((requests[0].start, requests[0].end), (Some(0), Some(0)));
        let mut intervals = requests[1..]
            .iter()
            .map(|request| {
                let (start, end) = (request.start.unwrap(), request.end.unwrap());
                assert!(end - start < 8 * 1024 * 1024);
                assert!(
                    request
                        .raw
                        .to_ascii_lowercase()
                        .contains("if-range: \"fixture-v1\"\r\n")
                );
                (start, end + 1)
            })
            .collect::<Vec<_>>();
        intervals.sort_unstable();
        assert_eq!(intervals[0].0, 0);
        assert_eq!(intervals.last().unwrap().1, total);
        assert!(intervals.windows(2).all(|pair| pair[0].1 == pair[1].0));
    }
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn arbitrary_coverage_survives_reopen_and_only_corrupt_or_missing_blocks_are_requested() {
    let total = 24 * 1024 * 1024;
    let fixture = Fixture::start(total, 0, true).await;
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("state.sqlite");
    let destination = dir.path().join("result.bin");
    let store = Store::open(&db).unwrap();
    let running = Running::start(store.clone()).await;
    let added = add(&running, &fixture, &destination, 3).await;
    wait(&running.service, added.id, |job| {
        job.durable_bytes >= 16 * 1024 * 1024
    })
    .await;
    job(running
        .service
        .call(Command::Pause {
            id: added.id,
            expected_revision: None,
        })
        .await);
    let paused = wait(&running.service, added.id, |job| {
        job.state == JobState::Paused
    })
    .await;
    assert_eq!(paused.durable_bytes, 16 * 1024 * 1024);
    assert!(!destination.exists());
    let record = store.load().await.unwrap().0.remove(0);
    let old_blocks = blocks(&store, added.id, paused.generation).await;
    assert_eq!(
        old_blocks
            .iter()
            .map(|block| block.index)
            .collect::<Vec<_>>(),
        [2, 3, 4, 5]
    );
    running.stop().await;
    store.close().await.unwrap();
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&record.temporary)
        .unwrap();
    file.seek(SeekFrom::Start(2 * BLOCK_BYTES + 73)).unwrap();
    file.write_all(&[payload(2 * BLOCK_BYTES + 73, 1)[0] ^ 0xff])
        .unwrap();
    file.sync_all().unwrap();
    drop(file);
    fixture.hold_first.store(false, Ordering::SeqCst);
    fixture.release.notify_waiters();
    let prior_requests = fixture.requests.lock().unwrap().len();
    let store = Store::open(&db).unwrap();
    let running = Running::start(store.clone()).await;
    let current = job(running
        .service
        .call(Command::Inspect { id: added.id })
        .await);
    job(running
        .service
        .call(Command::Resume {
            id: added.id,
            expected_revision: Some(current.revision),
        })
        .await);
    let completed = wait(&running.service, added.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert_eq!(completed.generation, paused.generation + 1);
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        payload(0, total as usize)
    );
    let durable = blocks(&store, added.id, completed.generation).await;
    assert_eq!(durable.len(), 6);
    {
        let requests = fixture.requests.lock().unwrap();
        let resumed = &requests[prior_requests..];
        assert_eq!((resumed[0].start, resumed[0].end), (Some(0), Some(0)));
        let mut ranges = resumed[1..]
            .iter()
            .map(|request| (request.start.unwrap(), request.end.unwrap() + 1))
            .collect::<Vec<_>>();
        ranges.sort_unstable();
        assert_eq!(
            ranges,
            [(0, 2 * BLOCK_BYTES), (2 * BLOCK_BYTES, 3 * BLOCK_BYTES)]
        );
    }
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn ignored_probe_falls_back_to_streaming_and_bad_data_range_never_commits_a_block() {
    for mode in [1, 2] {
        let total = 8 * 1024 * 1024;
        let fixture = Fixture::start(total, mode, false).await;
        let dir = tempfile::tempdir().unwrap();
        let destination = dir.path().join("result.bin");
        let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
        let running = Running::start(store.clone()).await;
        let added = add(&running, &fixture, &destination, 4).await;
        let expected = if mode == 1 {
            JobState::Completed
        } else {
            JobState::Failed
        };
        let finished = wait(&running.service, added.id, |job| job.state == expected).await;
        let record = store.load().await.unwrap().0.remove(0);
        if mode == 1 {
            assert_eq!(
                std::fs::read(&destination).unwrap(),
                payload(0, total as usize)
            );
            assert!(!record.checkpoint.unwrap().segmented);
            assert_eq!(fixture.requests.lock().unwrap().len(), 1);
        } else {
            assert_eq!(finished.durable_bytes, 0);
            assert_eq!(finished.problem.unwrap().code, "range_mismatch");
            assert!(!destination.exists());
            assert!(
                blocks(&store, added.id, finished.generation)
                    .await
                    .is_empty()
            );
        }
        running.stop().await;
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn retry_after_is_bounded_and_does_not_add_parallel_requests() {
    let total = 4 * 1024 * 1024;
    let fixture = Fixture::start(total, 3, false).await;
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("result.bin");
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let start = Instant::now();
    let added = add(&running, &fixture, &destination, 2).await;
    wait(&running.service, added.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert!(start.elapsed() >= Duration::from_millis(200));
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        payload(0, total as usize)
    );
    assert_eq!(fixture.requests.lock().unwrap().len(), 4);
    assert_eq!(fixture.peak.load(Ordering::SeqCst), 1);
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn global_stream_and_payload_limits_also_apply_to_sequential_jobs() {
    let total = 512 * 1024;
    let fixture = Fixture::start(total, 0, false).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let limits = GlobalLimits {
        global_streams: 1,
        global_bytes_per_second: Some(512 * 1024),
        ..Default::default()
    };
    assert!(!matches!(
        running
            .service
            .call(Command::SetLimits {
                limits,
                expected_revision: 0
            })
            .await,
        Reply::Error(_)
    ));
    let start = Instant::now();
    let one = add(&running, &fixture, &dir.path().join("one.bin"), 1).await;
    let two = add(&running, &fixture, &dir.path().join("two.bin"), 1).await;
    wait(&running.service, one.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    wait(&running.service, two.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert!(start.elapsed() >= Duration::from_millis(1500));
    assert_eq!(fixture.peak.load(Ordering::SeqCst), 1);
    assert_eq!(
        std::fs::read(dir.path().join("one.bin")).unwrap(),
        payload(0, total as usize)
    );
    assert_eq!(
        std::fs::read(dir.path().join("two.bin")).unwrap(),
        payload(0, total as usize)
    );
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn two_segmented_jobs_share_one_writer_and_stream_without_admission_deadlock() {
    let total = 8 * 1024 * 1024 + 17;
    let fixture = Fixture::start(total, 0, false).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let limits = GlobalLimits {
        global_streams: 1,
        host_streams: 1,
        volume_writers: 1,
        ..Default::default()
    };
    assert!(!matches!(
        running
            .service
            .call(Command::SetLimits {
                limits,
                expected_revision: 0
            })
            .await,
        Reply::Error(_)
    ));
    let one = add(&running, &fixture, &dir.path().join("one.bin"), 2).await;
    let two = add(&running, &fixture, &dir.path().join("two.bin"), 2).await;
    wait(&running.service, one.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    wait(&running.service, two.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert_eq!(fixture.peak.load(Ordering::SeqCst), 1);
    for name in ["one.bin", "two.bin"] {
        assert_eq!(
            std::fs::read(dir.path().join(name)).unwrap(),
            payload(0, total as usize)
        );
    }
    for record in store.load().await.unwrap().0 {
        assert!(record.checkpoint.unwrap().segmented);
    }
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn aborted_paged_replay_retains_the_complete_original_recovery_generation() {
    let total = 24 * 1024 * 1024;
    let fixture = Fixture::start(total, 0, true).await;
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("state.sqlite");
    let destination = dir.path().join("result.bin");
    let store = Store::open(&db).unwrap();
    let running = Running::start(store.clone()).await;
    let added = add(&running, &fixture, &destination, 3).await;
    wait(&running.service, added.id, |job| {
        job.durable_bytes == 16 * 1024 * 1024
    })
    .await;
    job(running
        .service
        .call(Command::Pause {
            id: added.id,
            expected_revision: None,
        })
        .await);
    let paused = wait(&running.service, added.id, |job| {
        job.state == JobState::Paused
    })
    .await;
    assert_eq!(paused.generation, 1);
    let original = store.load().await.unwrap().0.remove(0);
    let original_blocks = blocks(&store, added.id, 1).await;
    assert_eq!(
        original_blocks
            .iter()
            .map(|block| block.index)
            .collect::<Vec<_>>(),
        [2, 3, 4, 5]
    );
    fixture.hold_first.store(false, Ordering::SeqCst);
    fixture.release.notify_waiters();
    let connection = rusqlite::Connection::open(&db).unwrap();
    // Admit still carries the old checkpoint and must succeed. Only the second
    // replay page in generation 2 is rejected, after UPDATE jobs/ledger/counter.
    connection.execute_batch("CREATE TRIGGER fixture_abort_replay BEFORE INSERT ON events
        WHEN json_extract(NEW.job,'$.generation')=2
        AND json_extract(NEW.job,'$.durable_bytes')>8388608
        AND (SELECT json_extract(record,'$.checkpoint.recovery_generation') FROM jobs WHERE id=json_extract(NEW.job,'$.id'))=1
        BEGIN SELECT RAISE(ABORT,'fixture second replay page'); END;").unwrap();
    job(running
        .service
        .call(Command::Resume {
            id: added.id,
            expected_revision: Some(paused.revision),
        })
        .await);
    let error = timeout(Duration::from_secs(20), running.task)
        .await
        .unwrap()
        .unwrap()
        .unwrap_err();
    assert_eq!(error.code, "storage_failure");
    drop(running.service);
    let interrupted = store.load().await.unwrap().0.remove(0);
    assert_eq!(interrupted.job.state, JobState::Interrupted);
    let point = interrupted.checkpoint.as_ref().unwrap();
    assert_eq!(point.ledger_generation, Some(2));
    assert_eq!(point.recovery_generation, Some(1));
    assert_eq!(point.durable_bytes, 8 * 1024 * 1024);
    assert_eq!(blocks(&store, added.id, 1).await, original_blocks);
    assert_eq!(blocks(&store, added.id, 2).await.len(), 2);
    assert!(!destination.exists());
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    drop(options.open(&original.temporary).unwrap());
    connection
        .execute_batch("DROP TRIGGER fixture_abort_replay")
        .unwrap();
    connection.close().unwrap();
    store.close().await.unwrap();
    let previous_requests = fixture.requests.lock().unwrap().len();
    let store = Store::open(&db).unwrap();
    let running = Running::start(store.clone()).await;
    let current = job(running
        .service
        .call(Command::Inspect { id: added.id })
        .await);
    job(running
        .service
        .call(Command::Resume {
            id: added.id,
            expected_revision: Some(current.revision),
        })
        .await);
    let completed = wait(&running.service, added.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert_eq!(completed.generation, 3);
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        payload(0, total as usize)
    );
    let point = store.load().await.unwrap().0.remove(0).checkpoint.unwrap();
    assert_eq!(point.recovery_generation, None);
    let requests = fixture.requests.lock().unwrap()[previous_requests..].to_vec();
    assert_eq!(
        requests
            .iter()
            .map(|request| (request.start.unwrap(), request.end.unwrap() + 1))
            .collect::<Vec<_>>(),
        [(0, 1), (0, 8 * 1024 * 1024)]
    );
    assert!(blocks(&store, added.id, 2).await.is_empty());
    running.stop().await;
    store.close().await.unwrap();
}
