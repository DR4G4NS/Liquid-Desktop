//! Real loopback HTTP/SQLite coverage of the configurable active-job budget.
use super::*;
use crate::{scheduler::DEFAULT_PAYLOAD_BYTES, service::Service, store::Store};
use liquid_protocol::{Command, Job, JobState, Reply};
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::Semaphore;
use tokio::{io::AsyncWriteExt, net::TcpListener, task::JoinSet, time::sleep};

const FILE_BYTES: usize = 257 * 1024 + 33;
const FIXTURE_JOBS: usize = 64;

fn payload(index: usize, offset: usize, count: usize) -> Vec<u8> {
    (offset..offset + count)
        .map(|byte| ((byte * 13) ^ (byte >> 7) ^ index) as u8)
        .collect()
}

struct HeldHttp {
    base: String,
    release: Arc<Vec<Semaphore>>,
    accepted: Arc<Mutex<Vec<usize>>>,
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    task: tokio::task::JoinHandle<()>,
}

struct ActiveHttp(Arc<AtomicUsize>);
impl Drop for ActiveHttp {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl HeldHttp {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let release = Arc::new(
            (0..FIXTURE_JOBS)
                .map(|_| Semaphore::new(0))
                .collect::<Vec<_>>(),
        );
        let accepted = Arc::new(Mutex::new(Vec::new()));
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let gates = release.clone();
        let records = accepted.clone();
        let alive = active.clone();
        let high = peak.clone();
        let task = tokio::spawn(async move {
            let permits = Arc::new(Semaphore::new(FIXTURE_JOBS));
            let mut tasks = JoinSet::new();
            // Explicit connection/task/header/time budgets, including fixture failures.
            for _ in 0..FIXTURE_JOBS {
                let (mut socket, _) = listener.accept().await.unwrap();
                let permit = permits.clone().acquire_owned().await.unwrap();
                let gates = gates.clone();
                let records = records.clone();
                let alive = alive.clone();
                let high = high.clone();
                tasks.spawn(async move {
                    let _permit = permit;
                    let read_headers = async {
                        let mut headers = Vec::new();
                        while headers.len() < 16 * 1024 {
                            headers.push(socket.read_u8().await?);
                            if headers.ends_with(b"\r\n\r\n") {
                                return String::from_utf8(headers).map_err(io::Error::other);
                            }
                        }
                        Err(io::Error::other("fixture header budget"))
                    };
                    let headers = timeout(Duration::from_secs(5), read_headers)
                        .await.unwrap().unwrap();
                    let path = headers.split_whitespace().nth(1).unwrap();
                    let index: usize = path.strip_prefix('/').unwrap().parse().unwrap();
                    assert!(index < FIXTURE_JOBS);
                    assert!(!headers.to_ascii_lowercase().contains("range:"));
                    let count = alive.fetch_add(1, Ordering::SeqCst) + 1;
                    let _active = ActiveHttp(alive);
                    high.fetch_max(count, Ordering::SeqCst);
                    socket.write_all(format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {FILE_BYTES}\r\nETag: \"job-{index}\"\r\nConnection: close\r\n\r\n"
                    ).as_bytes()).await.unwrap();
                    records.lock().unwrap().push(index);
                    let allowed = timeout(Duration::from_secs(30), gates[index].acquire())
                        .await.unwrap().unwrap();
                    allowed.forget();
                    for offset in (0..FILE_BYTES).step_by(32768) {
                        socket.write_all(&payload(index, offset, (FILE_BYTES-offset).min(32768)))
                            .await.unwrap();
                    }
                    socket.shutdown().await.unwrap();
                });
            }
            while let Some(result) = tasks.join_next().await {
                result.unwrap();
            }
        });
        Self {
            base,
            release,
            accepted,
            active,
            peak,
            task,
        }
    }

    fn release(&self, index: usize) {
        self.release[index].add_permits(1);
    }
    fn count(&self) -> usize {
        self.accepted.lock().unwrap().len()
    }
}
impl Drop for HeldHttp {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn until(mut ready: impl FnMut() -> bool) {
    timeout(Duration::from_secs(20), async {
        while !ready() {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
}

async fn set_limits(service: &Service, active_jobs: u16) {
    let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
        panic!()
    };
    let limits = GlobalLimits {
        active_jobs,
        global_streams: 64,
        host_streams: 64,
        volume_writers: 64,
        ..Default::default()
    };
    assert!(matches!(
        service
            .call(Command::SetLimits {
                limits,
                expected_revision: snapshot.limits_revision,
            })
            .await,
        Reply::Limits { .. }
    ));
}

async fn add(service: &Service, fixture: &HeldHttp, directory: &Path, index: usize) -> Job {
    let Reply::Job(job) = service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            url: format!("{}/{index}", fixture.base),
            destination: directory.join(format!("job-{index}.bin")),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: None,
            policy: TransferPolicy {
                mode: TransferMode::Sequential,
                ..Default::default()
            },
        })
        .await
    else {
        panic!()
    };
    job
}

async fn completed(service: &Service, jobs: &[Job]) {
    use tokio::time::{Instant, timeout_at};

    let start = Instant::now();
    // Small owner-drain checks keep their existing deadline. For the 50-way
    // release, allow time for multiple rounds of writes/syncs, but never grant
    // another 20 s merely because a poll succeeded.
    let stall = Duration::from_secs(20);
    let hard = start + if jobs.len() == 50 { 3 * stall } else { stall };
    let mut changed = start;
    let mut max_gap = Duration::ZERO;
    let mut progress = vec![None; jobs.len()];
    let mut sweeps = 0;
    loop {
        sweeps += 1;
        let mut query = liquid_protocol::catalog::JobQuery::default();
        let mut seen = vec![false; jobs.len()];
        for page_number in 1..=4 {
            let request_id = Uuid::new_v4();
            let deadline = hard.min(changed + stall);
            let reply = timeout_at(
                deadline,
                service.call(Command::ListJobs {
                    request_id,
                    query: query.clone(),
                }),
            )
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "catalog sweep {sweeps} page {page_number}: elapsed={:?}, unchanged={:?}, \
                     last observed (state, durable bytes) by input index: {progress:?}",
                    start.elapsed(),
                    changed.elapsed()
                )
            });
            let page = match reply {
                Reply::Jobs(page) => page,
                Reply::Error(problem) => {
                    panic!("catalog sweep {sweeps} page {page_number}: {problem:?}")
                }
                _ => panic!("unexpected catalog reply on sweep {sweeps} page {page_number}"),
            };
            assert!(page.matches(request_id, &query));
            for entry in page.entries {
                let current = entry.job;
                assert_ne!(current.state, JobState::Failed, "{current:?}");
                if let Some(index) = jobs.iter().position(|job| job.id == current.id) {
                    assert!(!seen[index], "duplicate catalog entry for input {index}");
                    seen[index] = true;
                    let sample = Some((current.state, current.durable_bytes));
                    if sample != progress[index] {
                        max_gap = max_gap.max(changed.elapsed());
                        changed = Instant::now();
                        progress[index] = sample;
                    }
                }
            }
            query.cursor = page.older;
            if query.cursor.is_none() {
                break;
            }
        }
        assert!(
            query.cursor.is_none(),
            "fixture catalog exceeded four pages"
        );
        assert!(
            seen.iter().all(|found| *found),
            "fixture catalog lost an input"
        );
        if progress
            .iter()
            .all(|job| matches!(job, Some((JobState::Completed, _))))
        {
            break;
        }
        assert!(
            Instant::now() < hard.min(changed + stall),
            "completion sweep {sweeps}: elapsed={:?}, unchanged={:?}, \
             last observed (state, durable bytes) by input index: {progress:?}",
            start.elapsed(),
            changed.elapsed()
        );
        sleep(Duration::from_millis(100)).await;
    }
    let Reply::Snapshot(settled) =
        timeout_at(hard.min(changed + stall), service.call(Command::List))
            .await
            .expect("control snapshot did not settle after completion")
    else {
        panic!("control snapshot")
    };
    assert!(
        settled
            .jobs
            .iter()
            .all(|current| current.state != JobState::Failed)
    );
    assert!(
        settled
            .jobs
            .iter()
            .all(|current| !jobs.iter().any(|job| job.id == current.id))
    );
    assert_eq!(settled.catalog.resident, settled.catalog.active);
    eprintln!(
        "capacity completion: jobs={} sweeps={sweeps} elapsed_ms={} max_observed_progress_gap_ms={}",
        jobs.len(),
        start.elapsed().as_millis(),
        max_gap.as_millis()
    );
}

async fn close(service: Service, task: tokio::task::JoinHandle<Result<(), Problem>>, store: Store) {
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn fifty_real_jobs_share_one_volume_and_release_every_payload_and_stream_permit() {
    let directory = tempfile::tempdir().unwrap();
    let fixture = HeldHttp::start().await;
    let engine = Engine::build(Timeouts::default(), true).unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let (service, task) = Service::start_with_engine(store.clone(), engine.clone())
        .await
        .unwrap();
    let Reply::Snapshot(initial) = service.call(Command::List).await else {
        panic!()
    };
    assert_eq!(initial.limits.active_jobs, 4);
    set_limits(&service, 50).await;
    let mut jobs = Vec::new();
    for index in 0..50 {
        jobs.push(add(&service, &fixture, directory.path(), index).await);
    }
    until(|| fixture.count() == 50 && engine.budget.usage().streams == 50).await;
    let usage = engine.budget.usage();
    assert_eq!(fixture.active.load(Ordering::SeqCst), 50);
    assert_eq!(fixture.peak.load(Ordering::SeqCst), 50);
    assert_eq!(usage.writers, 50);
    assert_eq!(usage.payload_bytes, 50 * 4 * BUFFER_BYTES as u64);
    assert!(usage.payload_bytes <= DEFAULT_PAYLOAD_BYTES);
    for index in 0..50 {
        fixture.release(index);
    }
    completed(&service, &jobs).await;
    for (index, job) in jobs.iter().enumerate() {
        assert_eq!(
            std::fs::read(&job.destination).unwrap(),
            payload(index, 0, FILE_BYTES)
        );
    }
    until(|| {
        engine.budget.usage().active_permits == 0 && fixture.active.load(Ordering::SeqCst) == 0
    })
    .await;
    let released = engine.budget.usage();
    assert_eq!(released.streams, 0);
    assert_eq!(released.writers, 0);
    assert_eq!(released.payload_bytes, 0);
    assert_eq!(released.queued, 0);
    close(service, task, store).await;
}

#[tokio::test]
async fn lowering_active_jobs_drains_existing_owners_and_applies_after_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let fixture = HeldHttp::start().await;
    let store = Store::open(&path).unwrap();
    let engine = Engine::build(Timeouts::default(), true).unwrap();
    let (service, task) = Service::start_with_engine(store.clone(), engine.clone())
        .await
        .unwrap();
    set_limits(&service, 4).await;
    let mut jobs = Vec::new();
    for index in 0..6 {
        jobs.push(add(&service, &fixture, directory.path(), index).await);
    }
    until(|| fixture.count() == 4 && engine.budget.usage().writers == 4).await;
    set_limits(&service, 2).await;
    for index in 0..2 {
        fixture.release(index);
        completed(&service, &jobs[index..index + 1]).await;
        // Completed is a committed transition; another actor round must still
        // leave the two queued jobs unadmitted while >=2 old owners remain.
        let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
            panic!()
        };
        assert_eq!(fixture.count(), 4);
        assert_eq!(
            snapshot
                .queues
                .iter()
                .map(|queue| usize::from(queue.waiting))
                .sum::<usize>(),
            2
        );
        assert!(
            snapshot
                .jobs
                .iter()
                .filter(|job| job.state == JobState::Transferring)
                .all(|job| job.generation == 1)
        );
    }
    fixture.release(2);
    completed(&service, &jobs[2..3]).await;
    until(|| fixture.count() == 5).await;
    assert!(fixture.accepted.lock().unwrap().contains(&4));
    for index in 3..6 {
        fixture.release(index);
    }
    completed(&service, &jobs).await;
    until(|| engine.budget.usage().active_permits == 0).await;
    close(service, task, store).await;

    let store = Store::open(&path).unwrap();
    let engine = Engine::build(Timeouts::default(), true).unwrap();
    let (service, task) = Service::start_with_engine(store.clone(), engine.clone())
        .await
        .unwrap();
    let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
        panic!()
    };
    assert_eq!(snapshot.limits.active_jobs, 2);
    let mut reopened = Vec::new();
    for index in 6..9 {
        reopened.push(add(&service, &fixture, directory.path(), index).await);
    }
    until(|| fixture.count() == 8 && engine.budget.usage().streams == 2).await;
    let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
        panic!()
    };
    assert_eq!(
        snapshot
            .queues
            .iter()
            .map(|queue| usize::from(queue.waiting))
            .sum::<usize>(),
        1
    );
    for index in 6..9 {
        fixture.release(index);
    }
    completed(&service, &reopened).await;
    for (index, job) in jobs.iter().chain(&reopened).enumerate() {
        assert_eq!(
            std::fs::read(&job.destination).unwrap(),
            payload(index, 0, FILE_BYTES)
        );
    }
    until(|| engine.budget.usage().active_permits == 0).await;
    close(service, task, store).await;
}
