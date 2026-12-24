//! Sixty-four real HTTP owners, with controlled civil time and real pause
//! barriers. This is an integrity/capacity test, not a throughput, memory,
//! suspend or cross-platform support measurement.
#![cfg(feature = "bench-fixtures")]

use futures_util::FutureExt;
use liquid_core::{engine::Engine, service::Service, store::Store};
use liquid_protocol::{
    Command, FoldPolicy, GapPolicy, GlobalLimits, Job, JobState, MisfirePolicy, ProfileControl,
    ProfileControlPhase, Reply, ScheduleChange, ScheduleResult, ScheduleState, Snapshot, StartMode,
    TransferMode, TransferPolicy, Uuid, Verification, WeeklySchedule,
};
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read},
    panic::AssertUnwindSafe,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    task::{JoinHandle, JoinSet},
    time::{sleep, timeout},
};
use tokio_util::sync::CancellationToken;

const OWNERS: usize = 64;
const SIZE: usize = 256 * 1024;
const PREFIX: usize = 64 * 1024;
const MAX_REQUESTS: usize = 320;
const MAX_HEADERS: usize = 16 * 1024;
const MAX_PAYLOAD: usize = 64 * 1024 * 1024;
const ETAG: &str = "\"cohort-64-v1\"";
// Independently generated with Python hashlib over ((i * 29) ^ (i >> 7)) & 255,
// i=0..262143. The server and final verifier also check every byte by offset.
const REFERENCE: &str = "2bab056ea2d5f57ae65a725c5060015ed16d847cceed15a0cf2361915850f8e4";

#[derive(Clone, Debug)]
struct RequestRow {
    index: usize,
    method: String,
    range: Option<(usize, usize)>, // exclusive end
    if_range: Option<String>,
}

struct FixtureStats {
    requests: AtomicUsize,
    sockets: AtomicUsize,
    peak_sockets: AtomicUsize,
    body_bytes: AtomicUsize,
    probe_bytes: AtomicUsize,
    prefixes: [AtomicBool; OWNERS],
    closed: [AtomicBool; OWNERS],
    rows: Mutex<Vec<RequestRow>>,
    errors: Mutex<Vec<String>>,
}
impl FixtureStats {
    fn new() -> Self {
        Self {
            requests: AtomicUsize::new(0),
            sockets: AtomicUsize::new(0),
            peak_sockets: AtomicUsize::new(0),
            body_bytes: AtomicUsize::new(0),
            probe_bytes: AtomicUsize::new(0),
            prefixes: std::array::from_fn(|_| AtomicBool::new(false)),
            closed: std::array::from_fn(|_| AtomicBool::new(false)),
            rows: Mutex::new(Vec::with_capacity(MAX_REQUESTS)),
            errors: Mutex::new(Vec::with_capacity(8)),
        }
    }
    fn error(&self, value: impl ToString) {
        let mut errors = self.errors.lock().unwrap();
        if errors.len() < 8 {
            errors.push(value.to_string().chars().take(512).collect());
        }
    }
    fn assert_healthy(&self) {
        let errors = self.errors.lock().unwrap();
        assert!(errors.is_empty(), "fixture errors: {errors:?}");
        assert!(self.requests.load(Ordering::SeqCst) <= MAX_REQUESTS);
        assert!(self.peak_sockets.load(Ordering::SeqCst) <= OWNERS);
        assert!(self.body_bytes.load(Ordering::SeqCst) <= MAX_PAYLOAD);
        assert!(self.probe_bytes.load(Ordering::SeqCst) <= MAX_REQUESTS);
    }
    fn prefixes(&self) -> usize {
        self.prefixes
            .iter()
            .filter(|v| v.load(Ordering::SeqCst))
            .count()
    }
}

struct SocketGuard(Arc<FixtureStats>);
impl Drop for SocketGuard {
    fn drop(&mut self) {
        self.0.sockets.fetch_sub(1, Ordering::SeqCst);
    }
}

struct Fixture {
    origin: String,
    stats: Arc<FixtureStats>,
    cancel: CancellationToken,
    task: Option<JoinHandle<()>>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(task) = self.task.take() {
            task.abort(); // failure fallback; the normal path joins below
        }
    }
}
impl Fixture {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let stats = Arc::new(FixtureStats::new());
        let cancel = CancellationToken::new();
        let task_stats = stats.clone();
        let task_cancel = cancel.clone();
        let task = tokio::spawn(async move {
            let permits = Arc::new(Semaphore::new(OWNERS));
            let mut children = JoinSet::new();
            loop {
                while let Some(result) = children.try_join_next() {
                    if let Err(error) = result {
                        task_stats.error(error);
                    }
                }
                // Acquire before accept: at most64 accepted fixture sockets,
                // including sockets whose request headers have not arrived.
                let permit = tokio::select! {
                    _ = task_cancel.cancelled() => break,
                    permit = permits.clone().acquire_owned() => permit.unwrap(),
                };
                let accepted = tokio::select! {
                    _ = task_cancel.cancelled() => break,
                    accepted = listener.accept() => accepted,
                };
                let (socket, _) = match accepted {
                    Ok(value) => value,
                    Err(error) => {
                        task_stats.error(error);
                        break;
                    }
                };
                let count = task_stats.requests.fetch_add(1, Ordering::SeqCst) + 1;
                if count > MAX_REQUESTS {
                    task_stats.error("request budget exhausted");
                    drop(socket);
                    break;
                }
                let active = task_stats.sockets.fetch_add(1, Ordering::SeqCst) + 1;
                task_stats.peak_sockets.fetch_max(active, Ordering::SeqCst);
                let stats = task_stats.clone();
                let cancel = task_cancel.clone();
                children.spawn(async move {
                    let _permit = permit;
                    let _socket = SocketGuard(stats.clone());
                    if let Err(error) = handle(socket, &stats, &cancel).await
                        && !cancel.is_cancelled()
                    {
                        stats.error(error);
                    }
                });
            }
            // Each handler observes cancellation, including a retained prefix.
            task_cancel.cancel();
            while let Some(result) = children.join_next().await {
                if let Err(error) = result {
                    task_stats.error(error);
                }
            }
        });
        Self {
            origin,
            stats,
            cancel,
            task: Some(task),
        }
    }
    fn url(&self, index: usize) -> String {
        format!("{}/job/{index}", self.origin)
    }
    async fn finish(&mut self) -> Result<(), String> {
        self.cancel.cancel();
        let Some(mut task) = self.task.take() else {
            return Ok(());
        };
        match timeout(Duration::from_secs(7), &mut task).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => Err(error.to_string()),
            Err(_) => {
                task.abort();
                let _ = task.await;
                Err("fixture failed to join within7s".into())
            }
        }
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
fn byte_at(offset: usize) -> u8 {
    ((offset * 29) ^ (offset >> 7)) as u8
}
async fn body(
    socket: &mut TcpStream,
    stats: &FixtureStats,
    start: usize,
    end: usize,
    probe: bool,
) -> io::Result<()> {
    let budget = if probe {
        &stats.probe_bytes
    } else {
        &stats.body_bytes
    };
    let max = if probe { MAX_REQUESTS } else { MAX_PAYLOAD };
    let bytes = end - start;
    budget
        .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |old| {
            old.checked_add(bytes).filter(|next| *next <= max)
        })
        .map_err(|_| invalid("fixture body budget exhausted"))?;
    let mut buffer = [0_u8; 16 * 1024];
    let mut offset = start;
    while offset < end {
        let take = buffer.len().min(end - offset);
        for (relative, byte) in buffer[..take].iter_mut().enumerate() {
            *byte = byte_at(offset + relative);
        }
        timeout(Duration::from_secs(5), socket.write_all(&buffer[..take]))
            .await
            .map_err(|_| invalid("fixture write timeout"))??;
        offset += take;
    }
    Ok(())
}
async fn handle(
    mut socket: TcpStream,
    stats: &FixtureStats,
    cancel: &CancellationToken,
) -> io::Result<()> {
    socket.set_nodelay(true)?;
    let headers = tokio::select! {
        _ = cancel.cancelled() => return Ok(()),
        result = timeout(Duration::from_secs(5), async {
            let mut headers = Vec::with_capacity(1024);
            while headers.len() < MAX_HEADERS {
                headers.push(socket.read_u8().await?);
                if headers.ends_with(b"\r\n\r\n") { return Ok(headers); }
            }
            Err(invalid("request headers exceed16KiB"))
        }) => result.map_err(|_| invalid("request header timeout"))??,
    };
    let headers = String::from_utf8(headers).map_err(|_| invalid("non-UTF8 headers"))?;
    let mut lines = headers.split("\r\n");
    let mut request = lines
        .next()
        .ok_or_else(|| invalid("missing request"))?
        .split_whitespace();
    let method = request.next().ok_or_else(|| invalid("missing method"))?;
    if !matches!(method, "GET" | "HEAD") {
        return Err(invalid("unexpected method"));
    }
    let index = request
        .next()
        .and_then(|path| path.strip_prefix("/job/"))
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|index| *index < OWNERS)
        .ok_or_else(|| invalid("unexpected fixture path"))?;
    let mut range = None;
    let mut if_range = None;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if name.eq_ignore_ascii_case("range") {
            if range.is_some() {
                return Err(invalid("duplicate range"));
            }
            let (start, end) = value
                .strip_prefix("bytes=")
                .and_then(|v| v.split_once('-'))
                .ok_or_else(|| invalid("invalid range"))?;
            let start = start
                .parse::<usize>()
                .map_err(|_| invalid("invalid range start"))?;
            let end = if end.is_empty() {
                SIZE
            } else {
                end.parse::<usize>()
                    .ok()
                    .and_then(|v| v.checked_add(1))
                    .ok_or_else(|| invalid("invalid range end"))?
            };
            if start >= end || end > SIZE {
                return Err(invalid("range outside fixture"));
            }
            range = Some((start, end));
        } else if name.eq_ignore_ascii_case("if-range")
            && if_range.replace(value.to_owned()).is_some()
        {
            return Err(invalid("duplicate If-Range"));
        }
    }
    let probe = range == Some((0, 1));
    if method == "GET" && range.is_some() && !probe && if_range.as_deref() != Some(ETAG) {
        return Err(invalid("resume lacks exact If-Range validator"));
    }
    {
        let mut rows = stats.rows.lock().unwrap();
        if rows.len() >= MAX_REQUESTS {
            return Err(invalid("request record budget exhausted"));
        }
        if method == "GET"
            && range.is_none()
            && rows
                .iter()
                .any(|row| row.index == index && row.method == "GET" && row.range.is_none())
        {
            return Err(invalid("duplicate initial GET; resume must use a range"));
        }
        rows.push(RequestRow {
            index,
            method: method.into(),
            range,
            if_range,
        });
    }
    let (start, end) = range.unwrap_or((0, SIZE));
    let status = if range.is_some() {
        "206 Partial Content"
    } else {
        "200 OK"
    };
    let content_range = if range.is_some() {
        format!("Content-Range: bytes {start}-{}/{SIZE}\r\n", end - 1)
    } else {
        String::new()
    };
    let response = format!(
        "HTTP/1.1 {status}\r\nETag: {ETAG}\r\nAccept-Ranges: bytes\r\n{content_range}Content-Length: {}\r\nConnection: close\r\n\r\n",
        end - start
    );
    timeout(
        Duration::from_secs(5),
        socket.write_all(response.as_bytes()),
    )
    .await
    .map_err(|_| invalid("response header timeout"))??;
    if method == "HEAD" {
        return Ok(());
    }
    if range.is_some() {
        return body(&mut socket, stats, start, end, probe).await;
    }
    body(&mut socket, stats, 0, PREFIX, false).await?;
    stats.prefixes[index].store(true, Ordering::SeqCst);
    // The response remains incomplete until the real engine cancels it. The
    // controlled Close is advanced before its unchanged30s stall timeout.
    let mut extra = [0_u8; 1];
    tokio::select! {
        _ = cancel.cancelled() => Ok(()),
        result = timeout(Duration::from_secs(45), socket.read(&mut extra)) => {
            match result {
                Ok(Ok(0)) => { stats.closed[index].store(true, Ordering::SeqCst); Ok(()) },
                Ok(Ok(_)) => Err(invalid("unexpected request body on retained response")),
                Ok(Err(error)) if matches!(error.kind(), io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted) => {
                    stats.closed[index].store(true, Ordering::SeqCst); Ok(())
                },
                Ok(Err(error)) => Err(error),
                Err(_) => Err(invalid("retained response did not close within45s")),
            }
        }
    }
}

fn ms(value: &str) -> i64 {
    value.parse::<jiff::Timestamp>().unwrap().as_millisecond()
}
fn spec() -> WeeklySchedule {
    WeeklySchedule {
        days: 127,
        start_minute: 721,
        end_minute: 722,
        zone: "UTC".into(),
        gap: GapPolicy::SkipWindow,
        fold: FoldPolicy::Earlier,
        misfire: MisfirePolicy::ReconcileLatest,
    }
}
fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(value) => value,
        other => panic!("expected Job: {other:?}"),
    }
}
fn state(reply: Reply) -> ScheduleState {
    match reply {
        Reply::Schedule(value) => value,
        other => panic!("expected Schedule: {other:?}"),
    }
}
async fn snapshot(service: &Service) -> Snapshot {
    match service.call(Command::List).await {
        Reply::Snapshot(value) => value,
        other => panic!("expected Snapshot: {other:?}"),
    }
}
async fn control(service: &Service) -> ProfileControl {
    match service.call(Command::GetProfileControl).await {
        Reply::ProfileControl(value) => value,
        other => panic!("expected control: {other:?}"),
    }
}
async fn jobs(service: &Service, ids: &[Uuid]) -> Vec<Job> {
    let mut jobs = Vec::with_capacity(ids.len());
    for &id in ids {
        let value = job(service.call(Command::Inspect { id }).await);
        assert!(
            !matches!(value.state, JobState::Failed | JobState::Cancelled),
            "{value:?}"
        );
        jobs.push(value);
    }
    jobs
}
async fn configure(service: &Service) -> ScheduleState {
    let saved = state(
        service
            .call(Command::UpdateSchedule {
                request_id: Uuid::new_v4(),
                expected_revision: 0,
                change: ScheduleChange::Save { spec: spec() },
            })
            .await,
    );
    assert!(!saved.enabled);
    let preview = match service
        .call(Command::PreviewSchedule {
            request_id: Uuid::new_v4(),
            spec: spec(),
            limit: 4,
        })
        .await
    {
        Reply::SchedulePreview(value) => value,
        other => panic!("expected preview: {other:?}"),
    };
    assert!(preview.current.allowed);
    let current = control(service).await;
    state(
        service
            .call(Command::UpdateSchedule {
                request_id: Uuid::new_v4(),
                expected_revision: saved.revision,
                change: ScheduleChange::Enable {
                    expected_profile_revision: current.revision,
                    preview_stamp: preview.stamp,
                },
            })
            .await,
    )
}

/// One opened descriptor and a fixed64KiB buffer; no whole-file allocation.
/// On Windows share_mode(0)+write access also rejects a surviving worker handle
/// (the engine opens its partial with FILE_SHARE_READ). Other OSes only claim
/// content/length checks, alongside the separately observed TCP/actor drain.
fn verify_file(path: &Path, length: u64, partial: bool) -> io::Result<String> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    if partial {
        options.write(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(0);
        }
    }
    let mut file = options.open(path)?;
    let before = file.metadata()?;
    if !before.is_file() || before.len() != length {
        return Err(invalid("unexpected artifact length/type"));
    }
    let mut buffer = [0_u8; 64 * 1024];
    let mut offset = 0;
    let mut digest = Sha256::new();
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        if offset + count > length as usize {
            return Err(invalid("artifact grew while reading"));
        }
        if buffer[..count]
            .iter()
            .enumerate()
            .any(|(i, byte)| *byte != byte_at(offset + i))
        {
            return Err(invalid(
                "artifact differs from deterministic representation",
            ));
        }
        digest.update(&buffer[..count]);
        offset += count;
    }
    let after = file.metadata()?;
    if offset as u64 != length
        || before.len() != after.len()
        || before.modified()? != after.modified()?
    {
        return Err(invalid("artifact changed during verification"));
    }
    Ok(digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn schedule_closes_sixty_four_real_owners_and_continues_only_sixty_three() {
    let mut fixture = Fixture::start().await;
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let clock = Arc::new(AtomicI64::new(ms("2026-11-02T12:01:30Z")));
    let (service, mut task) =
        Service::start_with_test_clock(store.clone(), Engine::new().unwrap(), clock.clone())
            .await
            .unwrap();
    let scenario = AssertUnwindSafe(async {
        let limits = GlobalLimits {
            active_jobs: 64, global_streams: 64, host_streams: 64, volume_writers: 64,
            global_bytes_per_second: None, host_bytes_per_second: None,
        };
        assert!(matches!(service.call(Command::SetLimits {
            limits, expected_revision: 0,
        }).await, Reply::Limits { .. }));
        let initial = snapshot(&service).await;
        assert_eq!(initial.limits.active_jobs, 64);
        assert_eq!(initial.limits.global_streams, 64);
        assert_eq!(initial.limits.host_streams, 64);
        assert_eq!(initial.limits.volume_writers, 64);
        assert_eq!(initial.queues.len(), 1);
        assert_eq!(initial.queues[0].queue.config.active_jobs, 64, "General queue must admit all64 owners");
        let configured = configure(&service).await;
        assert!(configured.enabled);
        assert!(configured.owned_pause.is_none());
        assert!(!control(&service).await.admission_paused);

        let mut held = Vec::with_capacity(OWNERS);
        for index in 0..OWNERS {
            held.push(job(service.call(Command::Add {
                url: fixture.url(index),
                destination: directory.path().join(format!("owner-{index:02}.bin")),
                start_mode: StartMode::Held, idempotency_key: Uuid::new_v4(),
                expected_sha256: Some(REFERENCE.into()),
                policy: TransferPolicy {
                    mode: TransferMode::Sequential, max_streams: 1,
                    bytes_per_second: None,
                },
            }).await));
        }
        assert_eq!(fixture.stats.requests.load(Ordering::SeqCst), 0);
        let ids: Vec<_> = held.iter().map(|job| job.id).collect();
        // All64 jobs already exist before the first stalled body. This bound
        // advances civil time before the unchanged30s HTTP stall watchdog.
        timeout(Duration::from_secs(20), async {
            for value in &held {
                job(service.call(Command::Start {
                    id: value.id, expected_revision: Some(value.revision),
                }).await);
            }
            loop {
                fixture.stats.assert_healthy();
                let active = jobs(&service, &ids).await;
                if fixture.stats.prefixes() == OWNERS && active.iter().all(|value| {
                    value.state == JobState::Transferring
                        && value.received >= PREFIX as u64 && value.received < SIZE as u64
                }) {
                    assert_eq!(snapshot(&service).await.catalog.active, OWNERS as u16);
                    break;
                }
                sleep(Duration::from_millis(25)).await;
            }
        }).await.unwrap_or_else(|_| panic!(
            "64 real transferring owners not admitted before stall budget: prefixes={}, requests={}, peak={}",
            fixture.stats.prefixes(), fixture.stats.requests.load(Ordering::SeqCst),
            fixture.stats.peak_sockets.load(Ordering::SeqCst),
        ));
        assert_eq!(fixture.stats.peak_sockets.load(Ordering::SeqCst), OWNERS);
        clock.store(ms("2026-11-02T12:02:05Z"), Ordering::SeqCst);

        // Capture the durable policy receipt; a fast barrier may already be
        // Paused when sampled, so this never requires a painted Pausing frame.
        let accepted = timeout(Duration::from_secs(10), async {
            loop {
                let value = snapshot(&service).await;
                if value.profile_control.admission_paused {
                    assert_eq!(value.profile_control.cohort_total, OWNERS as u16);
                    let owner = value.schedule.owned_pause.as_ref().expect("automatic pause owns its cohort");
                    assert_eq!(Some(owner.request_id), value.profile_control.request_id);
                    assert_eq!(owner.profile_revision, value.profile_control.revision);
                    assert_eq!(owner.epoch, value.profile_control.epoch);
                    return value.profile_control;
                }
                sleep(Duration::from_millis(10)).await;
            }
        }).await.expect("Close receipt bounded");
        let settled = timeout(Duration::from_secs(15), async {
            loop {
                fixture.stats.assert_healthy();
                let value = snapshot(&service).await;
                if value.profile_control.phase == ProfileControlPhase::Paused
                    && value.schedule.last_result == ScheduleResult::Paused
                    && fixture.stats.sockets.load(Ordering::SeqCst) == 0 {
                    return value;
                }
                sleep(Duration::from_millis(10)).await;
            }
        }).await.expect("64 real pause barriers and sockets drain bounded");
        assert_eq!(settled.catalog.active, 0);
        assert_eq!(settled.profile_control.revision, accepted.revision);
        assert_eq!(settled.profile_control.epoch, accepted.epoch);
        assert_eq!(settled.profile_control.request_id, accepted.request_id);
        assert_eq!(settled.profile_control.pending, 0);
        assert_eq!(settled.profile_control.paused, 64);
        assert_eq!(settled.profile_control.skipped, 0);
        assert_eq!(settled.profile_control.continued, 0);
        assert!(fixture.stats.closed.iter().all(|value| value.load(Ordering::SeqCst)));

        let paused = jobs(&service, &ids).await;
        let mut partials: Vec<(PathBuf, u64)> = Vec::with_capacity(OWNERS);
        for value in &paused {
            assert_eq!(value.state, JobState::Paused);
            assert!(value.resumable);
            assert!(value.durable_bytes >= PREFIX as u64 && value.durable_bytes < SIZE as u64);
            assert_eq!(value.received, value.durable_bytes);
            assert!(!value.destination.exists());
            let record = store.retained_job(value.id).await.unwrap().unwrap().into_job().unwrap();
            assert!(record.checkpoint.is_some());
            partials.push((record.temporary, value.durable_bytes));
        }
        timeout(Duration::from_secs(10), tokio::task::spawn_blocking(move || {
            for (path, length) in partials { verify_file(&path, length, true).unwrap(); }
        })).await.unwrap().unwrap();

        // Even idempotent individual Pause excludes an alreadyPaused member.
        // It must not open the global gate or adopt/replace automatic provenance.
        let excluded = job(service.call(Command::Pause {
            id: paused[0].id, expected_revision: Some(paused[0].revision),
        }).await);
        assert_eq!(serde_json::to_value(&excluded).unwrap(), serde_json::to_value(&paused[0]).unwrap());
        let after_manual = snapshot(&service).await;
        assert_eq!(after_manual.profile_control.revision, accepted.revision);
        assert_eq!(after_manual.profile_control.epoch, accepted.epoch);
        assert_eq!(after_manual.profile_control.request_id, accepted.request_id);
        assert_eq!(after_manual.profile_control.cohort_total, 64);
        assert_eq!(after_manual.profile_control.paused, 63);
        assert_eq!(after_manual.profile_control.skipped, 1);
        assert_eq!(after_manual.profile_control.pending, 0);
        assert_eq!(after_manual.schedule.owned_pause, settled.schedule.owned_pause);
        assert_eq!(after_manual.schedule.revision, configured.revision);

        clock.store(ms("2026-11-03T12:01:30Z"), Ordering::SeqCst);
        let continued = timeout(Duration::from_secs(15), async {
            loop {
                let value = snapshot(&service).await;
                if value.schedule.last_result == ScheduleResult::Continued {
                    return value;
                }
                fixture.stats.assert_healthy();
                sleep(Duration::from_millis(10)).await;
            }
        }).await.expect("automatic Continue63 bounded");
        assert_eq!(continued.profile_control.phase, ProfileControlPhase::Running);
        assert!(!continued.profile_control.admission_paused);
        assert_eq!(continued.profile_control.epoch, accepted.epoch);
        assert_eq!(continued.profile_control.revision, accepted.revision + 1);
        assert_eq!(continued.profile_control.cohort_total, 64);
        assert_eq!(continued.profile_control.continued, 63);
        assert_eq!(continued.profile_control.skipped, 1);
        assert_eq!(continued.profile_control.pending, 0);
        assert_eq!(continued.profile_control.paused, 0);
        assert_eq!(continued.schedule.revision, configured.revision);
        assert!(continued.schedule.owned_pause.is_none());

        let complete = timeout(Duration::from_secs(45), async {
            loop {
                fixture.stats.assert_healthy();
                let values = jobs(&service, &ids).await;
                assert_eq!(serde_json::to_value(&values[0]).unwrap(), serde_json::to_value(&excluded).unwrap());
                if values[1..].iter().all(|value| value.state == JobState::Completed)
                    && fixture.stats.sockets.load(Ordering::SeqCst) == 0 {
                    return values;
                }
                sleep(Duration::from_millis(25)).await;
            }
        }).await.expect("63 resumed files complete within bounded functional wait");
        let mut outputs = Vec::with_capacity(OWNERS - 1);
        for (before, after) in paused[1..].iter().zip(&complete[1..]) {
            assert_eq!(after.generation, before.generation + 1);
            assert_eq!(after.verification, Verification::Matched);
            assert_eq!(after.expected_sha256.as_deref(), Some(REFERENCE));
            assert_eq!(after.local_sha256.as_deref(), Some(REFERENCE));
            assert_eq!(after.received, SIZE as u64);
            outputs.push(after.destination.clone());
        }
        timeout(Duration::from_secs(15), tokio::task::spawn_blocking(move || {
            for path in outputs {
                assert_eq!(verify_file(&path, SIZE as u64, false).unwrap(), REFERENCE);
            }
        })).await.unwrap().unwrap();
        assert!(!excluded.destination.exists());
        assert_eq!(snapshot(&service).await.catalog.active, 0);
        fixture.stats.assert_healthy();
        let rows = fixture.stats.rows.lock().unwrap();
        assert_eq!(rows.iter().filter(|row| row.method == "GET" && row.range.is_none()).count(), OWNERS);
        assert!(!rows.iter().any(|row| row.index == 0 && row.method == "GET"
            && row.range.is_some() && row.range != Some((0, 1))));
        for (index, before) in paused.iter().enumerate().skip(1) {
            let resumed: Vec<_> = rows.iter().filter(|row| row.index == index && row.method == "GET"
                && row.range.is_some() && row.range != Some((0, 1))).collect();
            assert_eq!(resumed.len(), 1, "exactly one real resume for owner{index}: {resumed:?}");
            assert_eq!(resumed[0].range, Some((before.durable_bytes as usize, SIZE)));
            assert_eq!(resumed[0].if_range.as_deref(), Some(ETAG));
        }
    }).catch_unwind().await;

    // Cleanup also runs after an assertion, keeping failures from leaving a
    // daemon or fixture behind. The original failure remains the primary one.
    let cleanup = async {
        match timeout(Duration::from_secs(10), service.call(Command::Shutdown)).await {
            Ok(Reply::Accepted) => (),
            other => return Err(format!("shutdown reply: {other:?}")),
        }
        match timeout(Duration::from_secs(20), &mut task).await {
            Ok(Ok(Ok(()))) => (),
            other => return Err(format!("daemon join: {other:?}")),
        }
        timeout(Duration::from_secs(10), store.close())
            .await
            .map_err(|_| "store close timed out".to_owned())?
            .map_err(|error| format!("store close: {error:?}"))?;
        Ok::<(), String>(())
    }
    .await;
    if !task.is_finished() {
        task.abort();
        let _ = task.await;
    }
    let fixture_cleanup = fixture.finish().await;
    if let Err(payload) = scenario {
        if cleanup.is_err() || fixture_cleanup.is_err() {
            eprintln!("cleanup after original failure: {cleanup:?}; fixture={fixture_cleanup:?}");
        }
        std::panic::resume_unwind(payload);
    }
    cleanup.unwrap();
    fixture_cleanup.unwrap();
    fixture.stats.assert_healthy();
    assert_eq!(fixture.stats.sockets.load(Ordering::SeqCst), 0);
}
