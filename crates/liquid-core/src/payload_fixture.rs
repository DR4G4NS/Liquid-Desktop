//! Opt-in Linux laboratory trace. Only opaque local scope IDs, resource counts and
//! integer monotonic timestamps are recorded. Normal builds exclude this module.
use crate::scheduler::{BUFFER_BYTES, BudgetUsage, PayloadRequest, ScopeKey};
use std::{
    fs::{File, OpenOptions},
    io::{BufWriter, Write},
    ops::{Deref, DerefMut},
    os::unix::fs::OpenOptionsExt,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

struct Trace {
    epoch: Instant,
    epoch_ns: u64,
    delay: Duration,
    writer: Mutex<(BufWriter<File>, u64)>,
}

fn trace() -> Option<&'static Trace> {
    static INSTANCE: OnceLock<Option<Trace>> = OnceLock::new();
    INSTANCE
        .get_or_init(|| {
            if std::env::var_os("LIQUID_PRIVATE_PAYLOAD_FIXTURE").as_deref() != Some("1".as_ref()) {
                return None;
            }
            let path = std::env::var_os("LIQUID_PAYLOAD_TRACE").expect("fixture trace path");
            let file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(path)
                .expect("new private payload trace");
            let delay_ms: u64 = std::env::var("LIQUID_PAYLOAD_WRITE_DELAY_MS")
                .unwrap_or_else(|_| "0".into())
                .parse()
                .expect("numeric fixture write delay");
            assert!(delay_ms <= 10);
            // Pair std/Tokio Instant with the same CLOCK_MONOTONIC used by the
            // external Linux observer. Store the bracket for cross-process joins.
            let before = monotonic_ns();
            let epoch = Instant::now();
            let after = monotonic_ns();
            let mut writer = BufWriter::new(file);
            writeln!(writer, "clock,{before},{after},{delay_ms}").unwrap();
            writer.flush().unwrap();
            Some(Trace {
                epoch,
                epoch_ns: before + (after - before) / 2,
                delay: Duration::from_millis(delay_ms),
                writer: Mutex::new((writer, 0)),
            })
        })
        .as_ref()
}

fn monotonic_ns() -> u64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // Valid writable timespec, no retained pointer.
    assert_eq!(
        unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut time) },
        0
    );
    time.tv_sec as u64 * 1_000_000_000 + time.tv_nsec as u64
}

impl Trace {
    fn timestamp(&self, at: Instant) -> u64 {
        if at >= self.epoch {
            self.epoch_ns + (at - self.epoch).as_nanos() as u64
        } else {
            self.epoch_ns - (self.epoch - at).as_nanos() as u64
        }
    }
    fn record(&self, event: std::fmt::Arguments<'_>, flush: bool) {
        let mut output = self.writer.lock().expect("fixture trace lock");
        assert!(output.1 < 1_000_000, "payload fixture event budget");
        output.1 += 1;
        writeln!(output.0, "{event}").expect("fixture trace write");
        if flush {
            output.0.flush().expect("fixture trace flush");
        }
    }
}

pub(crate) fn budget(usage: BudgetUsage, cap: u64) {
    if let Some(t) = trace() {
        t.record(
            format_args!(
                "budget,{},{},{},{},{},{}",
                monotonic_ns(),
                usage.payload_bytes,
                cap,
                usage.streams,
                usage.writers,
                usage.active_permits
            ),
            usage.active_permits == 0,
        );
    }
}
pub(crate) fn admitted(bytes: u64, wait: Duration, memory_blocked: bool) {
    if let Some(t) = trace() {
        t.record(
            format_args!(
                "admit,{},{},{},{}",
                monotonic_ns(),
                bytes,
                wait.as_nanos(),
                u8::from(memory_blocked)
            ),
            false,
        );
    }
}

pub(crate) struct WriterWindow {
    pub job: uuid::Uuid,
    pub elapsed: Duration,
    pub blocked: Duration,
    pub longest: Duration,
    pub waits_started: u64,
    pub useful_bytes: u64,
    pub retries: u32,
    pub active: u64,
    pub desired: u16,
}

impl WriterWindow {
    pub(crate) fn record(&self) {
        if let Some(trace) = trace() {
            trace.record(
                format_args!(
                    "writer_window,{},{},{},{},{},{},{},{},{},{}",
                    monotonic_ns(),
                    self.job,
                    self.elapsed.as_nanos(),
                    self.blocked.as_nanos(),
                    self.longest.as_nanos(),
                    self.waits_started,
                    self.useful_bytes,
                    self.retries,
                    self.active,
                    self.desired
                ),
                false,
            );
        }
    }
}

pub(crate) fn charge(
    at: tokio::time::Instant,
    request: PayloadRequest,
    queue: Option<ScopeKey>,
    wait: Duration,
    throttled: bool,
) {
    if let Some(t) = trace() {
        let queue = queue.map(|q| q.0).unwrap_or_default();
        t.record(
            format_args!(
                "charge,{},{},{},{},{},{},{}",
                t.timestamp(at.into_std()),
                request.bytes,
                request.job.0,
                request.host.0,
                queue,
                wait.as_nanos(),
                u8::from(throttled)
            ),
            false,
        );
    }
}

/// The trace encloses the allocation lifetime; truncating a partial final
/// read does not release its capacity. Ownership moves with the queue message.
#[derive(Debug)]
pub(crate) struct Buffer(Vec<u8>);
pub(crate) fn new_buffer() -> Buffer {
    if let Some(t) = trace() {
        t.record(
            format_args!("allocate,{},{}", monotonic_ns(), BUFFER_BYTES),
            false,
        );
    }
    Buffer(vec![0; BUFFER_BYTES])
}
impl Deref for Buffer {
    type Target = Vec<u8>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Buffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl Drop for Buffer {
    fn drop(&mut self) {
        let capacity = self.0.capacity();
        drop(std::mem::take(&mut self.0));
        if let Some(t) = trace() {
            t.record(format_args!("free,{},{}", monotonic_ns(), capacity), false);
        }
    }
}
pub(crate) fn writer_delay() {
    if let Some(t) = trace()
        && !t.delay.is_zero()
    {
        std::thread::sleep(t.delay);
    }
}
