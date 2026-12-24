//! HTTP range ownership and bounded resource policies. No network or disk I/O.
//!
//! A range lease survives task cancellation: only the caller that has joined
//! its writer and completed the write/sync/checkpoint barrier may acknowledge
//! it. Resource permits likewise belong to the joined transfer/writer scope,
//! not to a detached I/O future. These policies do not themselves prove disk
//! durability, representation identity, or a measured speed improvement.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{sync::Notify, time::Instant};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub const BUFFER_BYTES: usize = 128 * 1024;
pub const BLOCK_BYTES: u64 = 4 * 1024 * 1024;
pub const NETWORK_RANGE_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_LEDGER_BLOCKS: usize = 65_536;
pub const MAX_STREAMS: u16 = 64;
pub const DEFAULT_PAYLOAD_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_WAITERS: usize = 1024;
pub const MAX_SCOPE_OVERRIDES: usize = 1024;
pub const MAX_BURST_BYTES: u64 = 1024 * 1024;
pub const SAMPLE_WINDOW: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum SchedulerError {
    #[error("a byte range must be nonempty and increasing")]
    InvalidRange,
    #[error("the block ledger is too large; use sequential transfer")]
    SequentialRequired,
    #[error("the lease does not belong to this active generation")]
    StaleLease,
    #[error("outstanding leases require an acknowledged write barrier")]
    OutstandingLeases,
    #[error("durable coverage must contain complete, aligned blocks of this range")]
    InvalidCoverage,
    #[error("the scheduler configuration or request exceeds a bounded limit")]
    InvalidLimit,
    #[error("the bounded admission queue is full")]
    QueueFull,
    #[error("payload rate scopes are occupied by active bodies or outstanding credit deficits")]
    RateScopesFull,
    #[error("the body references a queue absent from the live catalog")]
    QueueMissing,
    #[error("cancelled while waiting for scheduler admission")]
    Cancelled,
}

/// Half-open bytes, so an HTTP inclusive end is `end() - 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteRange {
    start: u64,
    end: u64,
}

impl ByteRange {
    pub fn new(start: u64, end: u64) -> Result<Self, SchedulerError> {
        if start >= end {
            return Err(SchedulerError::InvalidRange);
        }
        Ok(Self { start, end })
    }

    pub fn start(self) -> u64 {
        self.start
    }

    pub fn end(self) -> u64 {
        self.end
    }

    pub fn len(self) -> u64 {
        self.end - self.start
    }

    pub fn is_empty(self) -> bool {
        false
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Planning {
    Blocks { count: usize },
    SequentialTooLarge,
}

pub fn planning(total: u64) -> Planning {
    let count = total.div_ceil(BLOCK_BYTES);
    if count > MAX_LEDGER_BLOCKS as u64 {
        Planning::SequentialTooLarge
    } else {
        Planning::Blocks {
            count: count as usize,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RangeLease {
    generation: u64,
    serial: u64,
    range: ByteRange,
}

impl RangeLease {
    pub fn generation(self) -> u64 {
        self.generation
    }

    pub fn range(self) -> ByteRange {
        self.range
    }
}

/// Bounded coverage bitmap plus at most 64 active leases. No progress counter
/// is interpreted as durable coverage. The last block may be shorter than 4 MiB.
pub struct RangeLedger {
    total: u64,
    generation: u64,
    next_serial: u64,
    search_from: usize,
    durable_bytes: u64,
    durable: Vec<bool>,
    leases: Vec<RangeLease>,
}

impl RangeLedger {
    pub fn new(total: u64, generation: u64) -> Result<Self, SchedulerError> {
        let Planning::Blocks { count } = planning(total) else {
            return Err(SchedulerError::SequentialRequired);
        };
        Ok(Self {
            total,
            generation,
            next_serial: 0,
            search_from: 0,
            durable_bytes: 0,
            durable: vec![false; count],
            leases: Vec::with_capacity(MAX_STREAMS as usize),
        })
    }

    fn block(&self, index: usize) -> ByteRange {
        ByteRange {
            start: index as u64 * BLOCK_BYTES,
            end: ((index as u64 + 1) * BLOCK_BYTES).min(self.total),
        }
    }

    fn available(&self, index: usize) -> bool {
        !self.durable[index]
            && !self
                .leases
                .iter()
                .any(|lease| lease.range.overlaps(self.block(index)))
    }

    /// Chooses only unowned blocks; never splits or steals an active lease.
    pub fn lease_next(&mut self) -> Result<Option<RangeLease>, SchedulerError> {
        if self.leases.len() >= MAX_STREAMS as usize {
            return Ok(None);
        }
        let Some(first) = (self.search_from..self.durable.len()).find(|&i| self.available(i))
        else {
            return Ok(None);
        };
        let mut last = first;
        let blocks_per_range = (NETWORK_RANGE_BYTES / BLOCK_BYTES) as usize;
        while last + 1 < self.durable.len()
            && last + 1 - first < blocks_per_range
            && self.available(last + 1)
        {
            last += 1;
        }
        self.next_serial = self
            .next_serial
            .checked_add(1)
            .ok_or(SchedulerError::InvalidLimit)?;
        let lease = RangeLease {
            generation: self.generation,
            serial: self.next_serial,
            range: ByteRange {
                start: self.block(first).start,
                end: self.block(last).end,
            },
        };
        self.leases.push(lease);
        self.search_from = last + 1;
        Ok(Some(lease))
    }

    fn coverage_indices(&self, blocks: &[ByteRange]) -> Result<Vec<usize>, SchedulerError> {
        if blocks.len() > self.durable.len() {
            return Err(SchedulerError::InvalidCoverage);
        }
        let mut indices = Vec::with_capacity(blocks.len());
        for block in blocks {
            let index = (block.start / BLOCK_BYTES) as usize;
            if index >= self.durable.len() || self.block(index) != *block {
                return Err(SchedulerError::InvalidCoverage);
            }
            indices.push(index);
        }
        indices.sort_unstable();
        if indices.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(SchedulerError::InvalidCoverage);
        }
        Ok(indices)
    }

    /// Caller must first revalidate local identity and each block hash. This
    /// restores trusted metadata only; it does not read or verify the file.
    pub fn restore_verified_blocks(&mut self, blocks: &[ByteRange]) -> Result<(), SchedulerError> {
        if !self.leases.is_empty() {
            return Err(SchedulerError::OutstandingLeases);
        }
        let indices = self.coverage_indices(blocks)?;
        for index in indices {
            if !self.durable[index] {
                self.durable_bytes += self.block(index).len();
                self.durable[index] = true;
            }
        }
        Ok(())
    }

    /// The caller explicitly acknowledges that this generation's worker and
    /// all its writes have joined. `durable_blocks` must additionally have
    /// completed write -> sync -> checkpoint commit. Empty coverage releases
    /// a cancelled/failed range for retry, but still requires the joined barrier.
    pub fn acknowledge_barrier(
        &mut self,
        lease: RangeLease,
        durable_blocks: &[ByteRange],
    ) -> Result<(), SchedulerError> {
        let position = self
            .leases
            .iter()
            .position(|current| *current == lease && lease.generation == self.generation)
            .ok_or(SchedulerError::StaleLease)?;
        if durable_blocks
            .iter()
            .any(|block| block.start < lease.range.start || block.end > lease.range.end)
        {
            return Err(SchedulerError::InvalidCoverage);
        }
        let indices = self.coverage_indices(durable_blocks)?;
        for index in indices {
            if !self.durable[index] {
                self.durable_bytes += self.block(index).len();
                self.durable[index] = true;
            }
        }
        self.leases.swap_remove(position);
        let first = (lease.range.start / BLOCK_BYTES) as usize;
        let end = lease.range.end.div_ceil(BLOCK_BYTES) as usize;
        if let Some(missing) = (first..end).find(|&index| !self.durable[index]) {
            self.search_from = self.search_from.min(missing);
        }
        Ok(())
    }

    pub fn begin_generation(&mut self, generation: u64) -> Result<(), SchedulerError> {
        if !self.leases.is_empty() {
            return Err(SchedulerError::OutstandingLeases);
        }
        if generation <= self.generation {
            return Err(SchedulerError::StaleLease);
        }
        self.generation = generation;
        Ok(())
    }

    pub fn durable_bytes(&self) -> u64 {
        self.durable_bytes
    }

    pub fn complete(&self) -> bool {
        self.leases.is_empty() && self.durable_bytes == self.total
    }

    pub fn active_leases(&self) -> usize {
        self.leases.len()
    }
}

/// Opaque scheduler identity. Do not use credentials, signed URLs, or account
/// names as keys. The owner groups equivalent host/provider/account contexts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScopeKey(pub Uuid);

#[derive(Clone, Debug)]
pub struct BudgetConfig {
    pub global_streams: u16,
    pub payload_bytes: u64,
    pub host_streams: u16,
    pub job_streams: u16,
    pub provider_streams: u16,
    pub account_streams: u16,
    pub volume_writers: u16,
    pub host_limits: HashMap<ScopeKey, u16>,
    pub job_limits: HashMap<ScopeKey, u16>,
    pub provider_limits: HashMap<ScopeKey, u16>,
    pub account_limits: HashMap<ScopeKey, u16>,
    pub volume_limits: HashMap<ScopeKey, u16>,
}

impl Default for BudgetConfig {
    fn default() -> Self {
        Self {
            global_streams: MAX_STREAMS,
            payload_bytes: DEFAULT_PAYLOAD_BYTES,
            host_streams: 8,
            job_streams: MAX_STREAMS,
            provider_streams: MAX_STREAMS,
            account_streams: MAX_STREAMS,
            volume_writers: 4,
            host_limits: HashMap::new(),
            job_limits: HashMap::new(),
            provider_limits: HashMap::new(),
            account_limits: HashMap::new(),
            volume_limits: HashMap::new(),
        }
    }
}

impl BudgetConfig {
    fn validate(&self) -> Result<(), SchedulerError> {
        let limits = [
            self.global_streams,
            self.host_streams,
            self.job_streams,
            self.provider_streams,
            self.account_streams,
            self.volume_writers,
        ];
        let maps = [
            &self.host_limits,
            &self.job_limits,
            &self.provider_limits,
            &self.account_limits,
            &self.volume_limits,
        ];
        if limits
            .iter()
            .any(|&limit| limit == 0 || limit > MAX_STREAMS)
            || self.payload_bytes < BUFFER_BYTES as u64
            || self.payload_bytes > DEFAULT_PAYLOAD_BYTES
            || maps.iter().any(|map| {
                map.len() > MAX_SCOPE_OVERRIDES
                    || map.values().any(|&limit| limit == 0 || limit > MAX_STREAMS)
            })
        {
            return Err(SchedulerError::InvalidLimit);
        }
        Ok(())
    }

    fn limits_for(&self, request: &AdmissionRequest) -> [u16; 5] {
        [
            *self
                .host_limits
                .get(&request.host)
                .unwrap_or(&self.host_streams),
            *self
                .job_limits
                .get(&request.job)
                .unwrap_or(&self.job_streams),
            request
                .provider
                .and_then(|key| self.provider_limits.get(&key).copied())
                .unwrap_or(self.provider_streams),
            request
                .account
                .and_then(|key| self.account_limits.get(&key).copied())
                .unwrap_or(self.account_streams),
            *self
                .volume_limits
                .get(&request.volume)
                .unwrap_or(&self.volume_writers),
        ]
    }
}

#[derive(Clone, Debug)]
pub struct AdmissionRequest {
    pub job: ScopeKey,
    pub host: ScopeKey,
    pub provider: Option<ScopeKey>,
    pub account: Option<ScopeKey>,
    pub volume: ScopeKey,
    /// One per active HTTP range, not one per socket. A writer-only reservation
    /// may use zero streams, avoiding charging its slot once per network range.
    pub streams: u16,
    /// 128-KiB payload buffers, including producer, queues, and pending writes.
    pub buffers: u16,
    pub writers: u16,
}

impl AdmissionRequest {
    fn payload_bytes(&self) -> u64 {
        u64::from(self.buffers) * BUFFER_BYTES as u64
    }

    fn validate(&self, config: &BudgetConfig) -> Result<(), SchedulerError> {
        let limits = config.limits_for(self);
        if (self.streams == 0 && self.buffers == 0 && self.writers == 0)
            || self.streams > config.global_streams
            || self.streams > limits[0]
            || self.streams > limits[1]
            || (self.provider.is_some() && self.streams > limits[2])
            || (self.account.is_some() && self.streams > limits[3])
            || self.writers > limits[4]
            || self.payload_bytes() > config.payload_bytes
        {
            return Err(SchedulerError::InvalidLimit);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BudgetUsage {
    pub streams: u16,
    pub writers: u16,
    pub payload_bytes: u64,
    pub active_permits: usize,
    pub queued: usize,
}

struct BudgetState {
    config: BudgetConfig,
    usage: BudgetUsage,
    hosts: HashMap<ScopeKey, u16>,
    jobs: HashMap<ScopeKey, u16>,
    providers: HashMap<ScopeKey, u16>,
    accounts: HashMap<ScopeKey, u16>,
    volumes: HashMap<ScopeKey, u16>,
    // Writers and network requests have independent admission queues. A live
    // writer must be able to acquire its next stream while another job waits
    // for that writer slot; one shared queue creates a hold-and-wait cycle.
    queues: [VecDeque<BudgetRequest>; 2],
    next_ticket: u64,
}

struct BudgetRequest {
    ticket: u64,
    request: AdmissionRequest,
}

fn used(map: &HashMap<ScopeKey, u16>, key: ScopeKey) -> u16 {
    map.get(&key).copied().unwrap_or(0)
}

fn adjust(map: &mut HashMap<ScopeKey, u16>, key: ScopeKey, count: u16, add: bool) {
    if count == 0 {
        return;
    }
    let value = used(map, key);
    let next = if add { value + count } else { value - count };
    if next == 0 {
        map.remove(&key);
    } else {
        map.insert(key, next);
    }
}

impl BudgetState {
    fn fits(&self, request: &AdmissionRequest) -> bool {
        let [host, job, provider, account, volume] = self.config.limits_for(request);
        // A lowered cap fences new owners, not complementary resources needed
        // by existing owners to drain. In particular, writers may outlive many
        // leases: refusing their streams while writer usage exceeds a lowered
        // volume cap would prevent those writers from ever releasing it.
        self.usage.payload_bytes + request.payload_bytes() <= self.config.payload_bytes
            && (request.writers == 0
                || (self.usage.writers + request.writers <= MAX_STREAMS
                    && used(&self.volumes, request.volume) + request.writers <= volume))
            && (request.streams == 0
                || (self.usage.streams + request.streams <= self.config.global_streams
                    && used(&self.hosts, request.host) + request.streams <= host
                    && used(&self.jobs, request.job) + request.streams <= job
                    && request.provider.is_none_or(|key| {
                        used(&self.providers, key) + request.streams <= provider
                    })
                    && request
                        .account
                        .is_none_or(|key| used(&self.accounts, key) + request.streams <= account)))
    }

    /// Keep FIFO among ready competitors, and reserve a deficient shared
    /// resource for its oldest waiter. An unrelated full host/volume does not
    /// reserve otherwise available global capacity; a two-stream global deficit
    /// does, so younger one-stream requests cannot starve that reservation.
    fn blocks_younger(&self, older: &AdmissionRequest, younger: &AdmissionRequest) -> bool {
        let ready = self.fits(older);
        let [host, job, provider, account, volume] = self.config.limits_for(older);
        if older.buffers > 0
            && younger.buffers > 0
            && (ready
                || self.usage.payload_bytes + older.payload_bytes() > self.config.payload_bytes)
        {
            return true;
        }
        if older.writers > 0
            && younger.writers > 0
            && (ready
                || self.usage.writers + older.writers > MAX_STREAMS
                || (older.volume == younger.volume
                    && used(&self.volumes, older.volume) + older.writers > volume))
        {
            return true;
        }
        older.streams > 0
            && younger.streams > 0
            && (ready
                || self.usage.streams + older.streams > self.config.global_streams
                || (older.host == younger.host
                    && used(&self.hosts, older.host) + older.streams > host)
                || (older.job == younger.job && used(&self.jobs, older.job) + older.streams > job)
                || older.provider.is_some_and(|key| {
                    younger.provider == Some(key)
                        && used(&self.providers, key) + older.streams > provider
                })
                || older.account.is_some_and(|key| {
                    younger.account == Some(key)
                        && used(&self.accounts, key) + older.streams > account
                }))
    }

    fn admits(&self, class: usize, ticket: u64, request: &AdmissionRequest) -> bool {
        if !self.fits(request) {
            return false;
        }
        for older in &self.queues[class] {
            if older.ticket == ticket {
                return true;
            }
            // Reconfiguration wakes invalid waiters to remove themselves. Their
            // stale reservations must not obstruct valid requests in the interim.
            if older.request.validate(&self.config).is_ok()
                && self.blocks_younger(&older.request, request)
            {
                return false;
            }
        }
        false
    }

    fn account(&mut self, request: &AdmissionRequest, add: bool) {
        if add {
            self.usage.streams += request.streams;
            self.usage.writers += request.writers;
            self.usage.payload_bytes += request.payload_bytes();
            self.usage.active_permits += 1;
        } else {
            self.usage.streams -= request.streams;
            self.usage.writers -= request.writers;
            self.usage.payload_bytes -= request.payload_bytes();
            self.usage.active_permits -= 1;
        }
        #[cfg(all(target_os = "linux", feature = "payload-fixtures"))]
        crate::payload_fixture::budget(self.usage, self.config.payload_bytes);
        adjust(&mut self.hosts, request.host, request.streams, add);
        adjust(&mut self.jobs, request.job, request.streams, add);
        if let Some(key) = request.provider {
            adjust(&mut self.providers, key, request.streams, add);
        }
        if let Some(key) = request.account {
            adjust(&mut self.accounts, key, request.streams, add);
        }
        adjust(&mut self.volumes, request.volume, request.writers, add);
    }
}

struct BudgetInner {
    state: Mutex<BudgetState>,
    changed: Notify,
}

/// Atomic all-or-nothing admission with FIFO among ready competitors and oldest
/// reservation of deficient shared resources inside each of two classes:
/// writer requests (`writers > 0`) and network/buffer requests (`writers == 0`).
/// Both classes share every resource counter. A request reserving writers AND
/// streams belongs to the writer class and acquires both atomically; callers
/// must not hold a complementary resource needed by that class while waiting.
/// The engine reserves writer buffers once (3 per job, <=64 jobs) and one buffer
/// per stream (<=64): at most256 slots fit the 512-slot default budget.
/// Keeping this headroom avoids creating a second cycle through payload memory.
#[derive(Clone)]
pub struct ResourceBudget(Arc<BudgetInner>);

impl ResourceBudget {
    pub fn new(config: BudgetConfig) -> Result<Self, SchedulerError> {
        config.validate()?;
        Ok(Self(Arc::new(BudgetInner {
            state: Mutex::new(BudgetState {
                config,
                usage: BudgetUsage::default(),
                hosts: HashMap::new(),
                jobs: HashMap::new(),
                providers: HashMap::new(),
                accounts: HashMap::new(),
                volumes: HashMap::new(),
                queues: [VecDeque::new(), VecDeque::new()],
                next_ticket: 0,
            }),
            changed: Notify::new(),
        })))
    }

    /// Existing permits remain owned until their writer barriers finish. A
    /// lowered cap stops new admission immediately; caller must separately
    /// quiesce active workers if an immediate strict cap reduction is needed.
    pub fn reconfigure(&self, config: BudgetConfig) -> Result<(), SchedulerError> {
        config.validate()?;
        self.0.state.lock().expect("budget lock poisoned").config = config;
        self.0.changed.notify_waiters();
        Ok(())
    }

    pub fn usage(&self) -> BudgetUsage {
        let state = self.0.state.lock().expect("budget lock poisoned");
        BudgetUsage {
            queued: state.queues.iter().map(VecDeque::len).sum(),
            ..state.usage
        }
    }

    pub async fn acquire(
        &self,
        request: AdmissionRequest,
        cancel: &CancellationToken,
    ) -> Result<ResourcePermit, SchedulerError> {
        if cancel.is_cancelled() {
            return Err(SchedulerError::Cancelled);
        }
        #[cfg(all(target_os = "linux", feature = "payload-fixtures"))]
        let (admission_start, mut memory_blocked) = (Instant::now(), false);
        let class = usize::from(request.writers > 0);
        let ticket = {
            let mut state = self.0.state.lock().expect("budget lock poisoned");
            request.validate(&state.config)?;
            if state.queues.iter().map(VecDeque::len).sum::<usize>() >= MAX_WAITERS {
                return Err(SchedulerError::QueueFull);
            }
            state.next_ticket = state
                .next_ticket
                .checked_add(1)
                .ok_or(SchedulerError::InvalidLimit)?;
            let ticket = state.next_ticket;
            state.queues[class].push_back(BudgetRequest {
                ticket,
                request: request.clone(),
            });
            ticket
        };
        let mut waiting = BudgetWaiter {
            inner: self.0.clone(),
            ticket,
            class,
            queued: true,
        };
        loop {
            // Register before inspecting state to avoid losing a release or
            // reconfiguration notification between inspection and await.
            let changed = self.0.changed.notified();
            tokio::pin!(changed);
            changed.as_mut().enable();
            {
                let mut state = self.0.state.lock().expect("budget lock poisoned");
                if cancel.is_cancelled() {
                    return Err(SchedulerError::Cancelled);
                }
                request.validate(&state.config)?;
                #[cfg(all(target_os = "linux", feature = "payload-fixtures"))]
                {
                    memory_blocked |= state.usage.payload_bytes + request.payload_bytes()
                        > state.config.payload_bytes;
                }
                if state.admits(class, ticket, &request) {
                    state.queues[class].retain(|waiting| waiting.ticket != ticket);
                    state.account(&request, true);
                    #[cfg(all(target_os = "linux", feature = "payload-fixtures"))]
                    crate::payload_fixture::admitted(
                        request.payload_bytes(),
                        admission_start.elapsed(),
                        memory_blocked,
                    );
                    waiting.queued = false;
                    self.0.changed.notify_waiters();
                    return Ok(ResourcePermit {
                        inner: self.0.clone(),
                        request,
                    });
                }
            }
            tokio::select! {
                biased;
                _ = cancel.cancelled() => return Err(SchedulerError::Cancelled),
                _ = &mut changed => {}
            }
        }
    }
}

struct BudgetWaiter {
    inner: Arc<BudgetInner>,
    ticket: u64,
    class: usize,
    queued: bool,
}

impl Drop for BudgetWaiter {
    fn drop(&mut self) {
        if self.queued {
            self.inner
                .state
                .lock()
                .expect("budget lock poisoned")
                .queues[self.class]
                .retain(|waiting| waiting.ticket != self.ticket);
            self.inner.changed.notify_waiters();
        }
    }
}

/// Hold this through queued writes and their joined barrier, including during
/// cancellation. Drop releases every scope together. It does not cancel I/O.
pub struct ResourcePermit {
    inner: Arc<BudgetInner>,
    request: AdmissionRequest,
}

impl ResourcePermit {
    pub fn payload_bytes(&self) -> u64 {
        self.request.payload_bytes()
    }
}

impl Drop for ResourcePermit {
    fn drop(&mut self) {
        self.inner
            .state
            .lock()
            .expect("budget lock poisoned")
            .account(&self.request, false);
        self.inner.changed.notify_waiters();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdaptiveReason {
    StartingSequential,
    SampleTooShort,
    MeasuringBaseline,
    Exploring { from: u16, to: u16 },
    GainConfirmed,
    NoMeasuredGain,
    Errors,
    WriterPressureObserved,
    DiskBackpressure,
    RateLimited,
    ResourceLimit,
    InsufficientRemaining,
    ManualCeiling,
    CoolingDown,
}

#[derive(Clone, Copy, Debug)]
pub struct AdaptiveSample {
    pub elapsed: Duration,
    /// Unique useful bytes in this window, after deduplication by the engine;
    /// retries and duplicate bytes must not count as progress or goodput.
    pub unique_bytes: u64,
    pub remaining_bytes: u64,
    pub errors: u32,
    /// At least one producer waited on the full writer queue for a sustained
    /// portion of this window. Waits include write/sync/checkpoint ACK and
    /// scheduling delays. Only consecutive pressure windows trigger backoff.
    pub disk_backpressure: bool,
    pub throttled: bool,
    /// Effective resource/provider ceiling, including already owned streams.
    pub available_streams: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdaptiveDecision {
    pub streams: u16,
    pub reason: AdaptiveReason,
    pub useful_bytes_per_second: u64,
}

struct Exploration {
    previous: u16,
    baseline: u64,
    windows: u8,
    passing: u8,
    rates: u128,
}

pub struct AdaptivePolicy {
    ceiling: u16,
    streams: u16,
    baseline: u64,
    baseline_windows: u8,
    exploration: Option<Exploration>,
    cooldown: u8,
    writer_pressure_windows: u8,
}

impl AdaptivePolicy {
    pub fn new(manual_ceiling: u16) -> Result<Self, SchedulerError> {
        if !(1..=MAX_STREAMS).contains(&manual_ceiling) {
            return Err(SchedulerError::InvalidLimit);
        }
        Ok(Self {
            ceiling: manual_ceiling,
            streams: 1,
            baseline: 0,
            baseline_windows: 0,
            exploration: None,
            cooldown: 0,
            writer_pressure_windows: 0,
        })
    }

    pub fn initial(&self) -> AdaptiveDecision {
        self.decision(AdaptiveReason::StartingSequential, 0)
    }

    fn decision(&self, reason: AdaptiveReason, rate: u64) -> AdaptiveDecision {
        AdaptiveDecision {
            streams: self.streams,
            reason,
            useful_bytes_per_second: rate,
        }
    }

    fn reset(&mut self, streams: u16) {
        self.streams = streams.max(1);
        self.baseline = 0;
        self.baseline_windows = 0;
        self.exploration = None;
        self.cooldown = 4;
        self.writer_pressure_windows = 0;
    }

    pub fn observe(&mut self, sample: AdaptiveSample) -> AdaptiveDecision {
        let rate = (u128::from(sample.unique_bytes) * 1_000_000_000
            / sample.elapsed.as_nanos().max(1))
        .min(u128::from(u64::MAX)) as u64;
        if sample.errors != 0 {
            self.reset(self.streams / 2);
            return self.decision(AdaptiveReason::Errors, rate);
        }
        if sample.throttled {
            self.reset(1);
            return self.decision(AdaptiveReason::RateLimited, rate);
        }
        let resources = sample
            .available_streams
            .clamp(1, MAX_STREAMS)
            .min(self.ceiling);
        let work =
            (sample.remaining_bytes / NETWORK_RANGE_BYTES).clamp(1, u64::from(MAX_STREAMS)) as u16;
        if self.streams > resources {
            self.reset(1 << resources.ilog2());
            return self.decision(AdaptiveReason::ResourceLimit, rate);
        }
        if self.streams > work {
            self.reset(1 << work.ilog2());
            return self.decision(AdaptiveReason::InsufficientRemaining, rate);
        }
        if sample.elapsed < SAMPLE_WINDOW {
            return self.decision(AdaptiveReason::SampleTooShort, rate);
        }
        // A single delayed queue send can be a sync/commit or scheduler outlier.
        // Preserve the experiment until another full window confirms pressure.
        // Errors, quotas and effective resource/work ceilings still take effect
        // immediately above, including when a sample is too short to count.
        if sample.disk_backpressure {
            self.writer_pressure_windows += 1;
            if self.writer_pressure_windows >= 2 {
                self.reset(self.streams / 2);
                return self.decision(AdaptiveReason::DiskBackpressure, rate);
            }
            return self.decision(AdaptiveReason::WriterPressureObserved, rate);
        }
        self.writer_pressure_windows = 0;
        if let Some(exploration) = &mut self.exploration {
            exploration.windows += 1;
            exploration.rates += u128::from(rate);
            if u128::from(rate) * 100 >= u128::from(exploration.baseline) * 112 && rate != 0 {
                exploration.passing += 1;
            }
            if exploration.windows < 2 {
                let reason = AdaptiveReason::Exploring {
                    from: exploration.previous,
                    to: self.streams,
                };
                return self.decision(reason, rate);
            }
            let exploration = self.exploration.take().unwrap();
            if exploration.passing == 2 {
                self.baseline = (exploration.rates / 2) as u64;
                self.baseline_windows = 2;
                return self.decision(AdaptiveReason::GainConfirmed, rate);
            }
            self.streams = exploration.previous;
            self.baseline = exploration.baseline;
            self.baseline_windows = 2;
            self.cooldown = 4;
            return self.decision(AdaptiveReason::NoMeasuredGain, rate);
        }
        self.baseline = if self.baseline_windows == 0 {
            rate
        } else {
            ((u128::from(self.baseline) + u128::from(rate)) / 2) as u64
        };
        self.baseline_windows = (self.baseline_windows + 1).min(2);
        if self.cooldown != 0 {
            self.cooldown -= 1;
            return self.decision(AdaptiveReason::CoolingDown, rate);
        }
        if self.baseline_windows < 2 || self.baseline == 0 {
            return self.decision(AdaptiveReason::MeasuringBaseline, rate);
        }
        let next = self.streams.saturating_mul(2);
        if next > self.ceiling {
            return self.decision(AdaptiveReason::ManualCeiling, rate);
        }
        if next > resources {
            return self.decision(AdaptiveReason::ResourceLimit, rate);
        }
        if next > work {
            return self.decision(AdaptiveReason::InsufficientRemaining, rate);
        }
        self.exploration = Some(Exploration {
            previous: self.streams,
            baseline: self.baseline,
            windows: 0,
            passing: 0,
            rates: 0,
        });
        let from = self.streams;
        self.streams = next;
        self.decision(AdaptiveReason::Exploring { from, to: next }, rate)
    }
}

/// Payload bytes per second with a finite explicit burst; excludes TLS/TCP
/// overhead and traffic from backends that do not traverse this limiter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayloadRate {
    bytes_per_second: u64,
    burst_bytes: u64,
}

impl PayloadRate {
    pub fn new(bytes_per_second: u64, burst_bytes: u64) -> Result<Self, SchedulerError> {
        if bytes_per_second == 0 || burst_bytes == 0 || burst_bytes > MAX_BURST_BYTES {
            return Err(SchedulerError::InvalidLimit);
        }
        Ok(Self {
            bytes_per_second,
            burst_bytes,
        })
    }

    pub fn bytes_per_second(self) -> u64 {
        self.bytes_per_second
    }
    pub fn burst_bytes(self) -> u64 {
        self.burst_bytes
    }
}

#[derive(Clone, Debug, Default)]
pub struct RateConfig {
    pub global: Option<PayloadRate>,
    pub hosts: HashMap<ScopeKey, PayloadRate>,
    pub jobs: HashMap<ScopeKey, PayloadRate>,
}

impl RateConfig {
    fn validate(&self) -> Result<(), SchedulerError> {
        if self.hosts.len() > MAX_SCOPE_OVERRIDES || self.jobs.len() > MAX_SCOPE_OVERRIDES {
            return Err(SchedulerError::InvalidLimit);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PayloadRequest {
    pub host: ScopeKey,
    pub job: ScopeKey,
    /// Actual payload, including repeated bytes. At most one 128-KiB buffer.
    pub bytes: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ThrottleWait {
    /// Local admission/throttle wait, not evidence of a network stall.
    pub waited: Duration,
    /// False for a charge admitted immediately, even though its call has a
    /// small execution duration. Feed this flag to the adaptive controller.
    pub throttled: bool,
}

const TOKEN_SCALE: u128 = 1_000_000_000;

struct Bucket {
    rate: PayloadRate,
    credit: u128,
    updated: Instant,
}

impl Bucket {
    fn new(rate: PayloadRate, now: Instant) -> Self {
        Self {
            rate,
            credit: u128::from(rate.burst_bytes) * TOKEN_SCALE,
            updated: now,
        }
    }

    fn credit_at(&self, now: Instant) -> u128 {
        self.credit
            .saturating_add(
                now.saturating_duration_since(self.updated)
                    .as_nanos()
                    .saturating_mul(u128::from(self.rate.bytes_per_second)),
            )
            .min(u128::from(self.rate.burst_bytes) * TOKEN_SCALE)
    }

    fn refill(&mut self, now: Instant) {
        self.credit = self.credit_at(now);
        // A waiter or reconfiguration may have sampled its clock before
        // another thread took the lock. Never earn that interval twice.
        self.updated = self.updated.max(now);
    }

    fn reconfigure(&mut self, rate: PayloadRate, now: Instant) {
        self.refill(now);
        self.rate = rate;
        self.credit = self.credit.min(u128::from(rate.burst_bytes) * TOKEN_SCALE);
    }

    fn delay(&mut self, bytes: u32, now: Instant) -> Result<Duration, SchedulerError> {
        if u64::from(bytes) > self.rate.burst_bytes {
            return Err(SchedulerError::InvalidLimit);
        }
        self.refill(now);
        let deficit = (u128::from(bytes) * TOKEN_SCALE).saturating_sub(self.credit);
        let nanos = deficit.div_ceil(u128::from(self.rate.bytes_per_second));
        Ok(Duration::from_nanos(nanos.min(u128::from(u64::MAX)) as u64))
    }

    fn consume(&mut self, bytes: u32) {
        self.credit -= u128::from(bytes) * TOKEN_SCALE;
    }
}

struct RateState {
    // Metadata probes delegated to another process cannot charge our byte buckets.
    external_metadata: CancellationToken,
    external_rates: CancellationToken,
    last_external_rate: Option<u64>,
    global: Option<Bucket>,
    hosts: HashMap<ScopeKey, Bucket>,
    jobs: HashMap<ScopeKey, Bucket>,
    /// HTTP bodies pin their effective host and job even while unlimited so a
    /// live cap can apply to the next charge, including queued charges.
    active_jobs: HashMap<ScopeKey, ScopeKey>, // job -> queue for this generation
    active_hosts: HashMap<ScopeKey, u16>,
    queues: HashMap<ScopeKey, Option<Bucket>>,
    default_host: Option<PayloadRate>,
    queue: VecDeque<PayloadWaiter>,
    next_ticket: u64,
}

#[derive(Clone, Copy)]
struct PayloadWaiter {
    ticket: u64,
    request: PayloadRequest,
    blocked: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum PayloadWaitReason {
    Queue,
    Shared,
}
impl PayloadWaitReason {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Queue => "queue_payload_wait",
            Self::Shared => "payload_budget_wait",
        }
    }
}

impl RateState {
    fn metadata_is_capped(&self) -> bool {
        self.global.is_some()
            || self.default_host.is_some()
            || !self.hosts.is_empty()
            || self
                .queues
                .get(&ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID))
                .is_none_or(Option::is_some)
    }

    fn external_rate(&self) -> Option<u64> {
        let queue = self
            .queues
            .get(&ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID))
            .and_then(Option::as_ref);
        [
            self.global.as_ref().map(|b| b.rate),
            self.default_host,
            queue.map(|b| b.rate),
        ]
        .into_iter()
        .flatten()
        .map(|r| r.bytes_per_second())
        .min()
    }
    fn enforce_metadata_cap(&mut self) {
        let rate = self.external_rate();
        if rate != self.last_external_rate {
            self.external_rates.cancel();
            self.external_rates = CancellationToken::new();
            self.last_external_rate = rate;
        }
        if self.metadata_is_capped() {
            self.external_metadata.cancel();
        }
    }
    fn install_queue_rates(&mut self, rates: HashMap<ScopeKey, Option<PayloadRate>>, now: Instant) {
        // The actor passed a prevalidated complete catalog, max MAX_QUEUES.
        // Remove only retired/unlimited queues. Existing buckets keep credit
        // and settle elapsed time at their previous rate under the same lock.
        self.queues.retain(|key, _| rates.contains_key(key));
        for (key, rate) in rates {
            let slot = self.queues.entry(key).or_default();
            match (slot.as_mut(), rate) {
                (Some(bucket), Some(rate)) => bucket.reconfigure(rate, now),
                (_, rate) => *slot = rate.map(|r| Bucket::new(r, now)),
            }
        }
    }
    fn visit_buckets(
        &mut self,
        request: PayloadRequest,
        mut visit: impl FnMut(&mut Bucket) -> Result<(), SchedulerError>,
    ) -> Result<(), SchedulerError> {
        if let Some(queue) = self.active_jobs.get(&request.job)
            && let Some(bucket) = self
                .queues
                .get_mut(queue)
                .ok_or(SchedulerError::QueueMissing)?
                .as_mut()
        {
            visit(bucket)?;
        }
        if let Some(global) = &mut self.global {
            visit(global)?;
        }
        if let Some(host) = self.hosts.get_mut(&request.host) {
            visit(host)?;
        }
        if let Some(job) = self.jobs.get_mut(&request.job) {
            visit(job)?;
        }
        Ok(())
    }

    fn delay(&mut self, request: PayloadRequest, now: Instant) -> Result<Duration, SchedulerError> {
        let mut delay = Duration::ZERO;
        self.visit_buckets(request, |bucket| {
            delay = delay.max(bucket.delay(request.bytes, now)?);
            Ok(())
        })?;
        Ok(delay)
    }

    /// Reserve a deficient shared bucket for its oldest competing request.
    /// A request blocked only by its own job/host quota does not reserve an
    /// otherwise ready global bucket for hours while independent jobs wait.
    fn shared_delay(
        &mut self,
        older: PayloadRequest,
        candidate: PayloadRequest,
        now: Instant,
    ) -> Result<Option<Duration>, SchedulerError> {
        let mut shared = None;
        let mut visit = |bucket: &mut Bucket| -> Result<(), SchedulerError> {
            let delay = bucket.delay(older.bytes, now)?;
            shared = Some(shared.unwrap_or(Duration::ZERO).max(delay));
            Ok(())
        };
        if let Some(global) = &mut self.global {
            visit(global)?;
        }
        if older.host == candidate.host
            && let Some(host) = self.hosts.get_mut(&older.host)
        {
            visit(host)?;
        }
        if older.job == candidate.job
            && let Some(job) = self.jobs.get_mut(&older.job)
        {
            visit(job)?;
        }
        if let Some(queue) = self.active_jobs.get(&older.job)
            && self.active_jobs.get(&candidate.job) == Some(queue)
            && let Some(bucket) = self.queues.get_mut(queue).and_then(Option::as_mut)
        {
            visit(bucket)?;
        }
        Ok(shared)
    }

    /// Returns admission and the next useful timer. FIFO applies to ready
    /// competitors and deficient shared buckets, not unrelated quota waits.
    fn admission(
        &mut self,
        ticket: u64,
        request: PayloadRequest,
        now: Instant,
    ) -> Result<(bool, Option<Duration>), SchedulerError> {
        let own_delay = self.delay(request, now)?;
        let mut blocked = false;
        let mut retry = (!own_delay.is_zero()).then_some(own_delay);
        for index in 0..self.queue.len() {
            let older = self.queue[index];
            if older.ticket == ticket {
                break;
            }
            // Reconfiguration can invalidate an older waiter. Its owner will
            // remove it on the same notification; it must not block others.
            let Ok(older_delay) = self.delay(older.request, now) else {
                continue;
            };
            let Some(shared_delay) = self.shared_delay(older.request, request, now)? else {
                continue;
            };
            if older_delay.is_zero() || !shared_delay.is_zero() {
                blocked = true;
                if !shared_delay.is_zero() {
                    retry = Some(retry.map_or(shared_delay, |delay| delay.min(shared_delay)));
                }
            }
        }
        Ok((own_delay.is_zero() && !blocked, retry))
    }
}

struct RateInner {
    charged_bytes: std::sync::atomic::AtomicU64,
    retransmitted: std::sync::atomic::AtomicU64,
    state: Mutex<RateState>,
    changed: Notify,
}

/// Atomic global/host/job payload caps, FIFO among ready competitors and with
/// oldest-waiter reservation of deficient shared buckets. Independent ready
/// quotas may advance without waiting behind an unrelated job or host cap.
/// Charge each actual payload buffer
/// once (including retries), outside the HTTP read-stall timeout. Waiting holds
/// its accounted memory permit and produces backpressure. A request must fit
/// every applicable burst; the engine may split a buffer into smaller charges.
#[derive(Clone)]
pub struct PayloadLimiter(Arc<RateInner>);

/// Cloned by range producers. A body may be cancelled, but its scopes remain
/// pinned until the last task that could still charge that body has dropped.
pub(crate) struct PayloadBody {
    limiter: PayloadLimiter,
    host: ScopeKey,
    job: ScopeKey,
}

impl PayloadBody {
    pub(crate) fn retransmitted(&self, bytes: u64) {
        self.limiter
            .0
            .retransmitted
            .fetch_add(bytes, std::sync::atomic::Ordering::Relaxed);
    }
    pub(crate) async fn charge(
        &self,
        bytes: u32,
        cancel: &CancellationToken,
    ) -> Result<ThrottleWait, SchedulerError> {
        let wait = self
            .limiter
            .wait_for_payload(
                PayloadRequest {
                    host: self.host,
                    job: self.job,
                    bytes,
                },
                cancel,
            )
            .await?;
        self.limiter
            .0
            .charged_bytes
            .fetch_add(u64::from(bytes), std::sync::atomic::Ordering::Relaxed);
        Ok(wait)
    }
}
impl Drop for PayloadBody {
    fn drop(&mut self) {
        let mut state = self.limiter.0.state.lock().expect("rate lock poisoned");
        state.active_jobs.remove(&self.job);
        let count = state
            .active_hosts
            .get_mut(&self.host)
            .expect("registered host");
        *count -= 1;
        if *count == 0 {
            state.active_hosts.remove(&self.host);
        }
        drop(state);
        self.limiter.0.changed.notify_waiters();
    }
}

// Recreating a bucket is equivalent only once all its credit has returned.
// An unavailable slot is a retryable admission failure, never permission to
// evict debt, drop a live cap, or admit one half of a host/job pair.
fn reclaim_candidate<T>(
    buckets: &HashMap<ScopeKey, Bucket>,
    active: &HashMap<ScopeKey, T>,
    new_key: ScopeKey,
    rate: Option<PayloadRate>,
    now: Instant,
) -> Result<Option<ScopeKey>, SchedulerError> {
    if rate.is_none() || buckets.contains_key(&new_key) || buckets.len() < MAX_SCOPE_OVERRIDES {
        return Ok(None);
    }
    buckets
        .iter()
        .find_map(|(key, bucket)| {
            let earned = now
                .saturating_duration_since(bucket.updated)
                .as_nanos()
                .saturating_mul(u128::from(bucket.rate.bytes_per_second));
            (!active.contains_key(key)
                && bucket.credit.saturating_add(earned)
                    >= u128::from(bucket.rate.burst_bytes) * TOKEN_SCALE)
                .then_some(*key)
        })
        .map(Some)
        .ok_or(SchedulerError::RateScopesFull)
}
fn set_scope_rate(
    buckets: &mut HashMap<ScopeKey, Bucket>,
    key: ScopeKey,
    rate: Option<PayloadRate>,
    now: Instant,
) {
    if let Some(rate) = rate {
        buckets
            .entry(key)
            .and_modify(|bucket| bucket.reconfigure(rate, now))
            .or_insert_with(|| Bucket::new(rate, now));
    } else {
        buckets.remove(&key);
    }
}

impl PayloadLimiter {
    pub(crate) fn totals(&self) -> (u64, u64) {
        use std::sync::atomic::Ordering::Relaxed;
        (
            self.0.charged_bytes.load(Relaxed),
            self.0.retransmitted.load(Relaxed),
        )
    }
    pub(crate) fn reset_totals(&self) {
        use std::sync::atomic::Ordering::Relaxed;
        self.0.charged_bytes.store(0, Relaxed);
        self.0.retransmitted.store(0, Relaxed);
    }
    pub(crate) fn external_rate(&self) -> (Option<u64>, CancellationToken) {
        let s = self.0.state.lock().expect("rate lock poisoned");
        (s.external_rate(), s.external_rates.child_token())
    }
    pub(crate) fn external_metadata_until_capped(&self) -> Option<CancellationToken> {
        let mut state = self.0.state.lock().expect("rate lock poisoned");
        if state.metadata_is_capped() {
            return None;
        }
        if state.external_metadata.is_cancelled() {
            state.external_metadata = CancellationToken::new();
        }
        Some(state.external_metadata.child_token())
    }

    #[cfg(test)]
    pub(crate) fn last_queue_credit_bytes(&self, queue: ScopeKey) -> Option<u64> {
        // Passive test observation at the last charge, without a clock refill.
        let state = self.0.state.lock().unwrap();
        Some((state.queues.get(&queue)?.as_ref()?.credit / TOKEN_SCALE) as u64)
    }
    pub(crate) fn knows_queue(&self, queue: ScopeKey) -> bool {
        self.0
            .state
            .lock()
            .expect("rate lock poisoned")
            .queues
            .contains_key(&queue)
    }
    pub(crate) fn register_body(
        &self,
        host: ScopeKey,
        job: ScopeKey,
        queue: ScopeKey,
        job_rate: Option<PayloadRate>,
    ) -> Result<Arc<PayloadBody>, SchedulerError> {
        let mut state = self.0.state.lock().expect("rate lock poisoned");
        if !state.queues.contains_key(&queue) {
            return Err(SchedulerError::QueueMissing);
        }
        if state.active_jobs.contains_key(&job) {
            return Err(SchedulerError::OutstandingLeases);
        }
        if state.active_jobs.len() >= usize::from(MAX_STREAMS) {
            return Err(SchedulerError::RateScopesFull);
        }
        let now = Instant::now();
        let host_rate = state.default_host;
        let old_host = reclaim_candidate(&state.hosts, &state.active_hosts, host, host_rate, now)?;
        let old_job = reclaim_candidate(&state.jobs, &state.active_jobs, job, job_rate, now)?;
        if let Some(key) = old_host {
            state.hosts.remove(&key);
        }
        if let Some(key) = old_job {
            state.jobs.remove(&key);
        }
        set_scope_rate(&mut state.hosts, host, host_rate, now);
        set_scope_rate(&mut state.jobs, job, job_rate, now);
        state.active_jobs.insert(job, queue);
        *state.active_hosts.entry(host).or_default() += 1;
        Ok(Arc::new(PayloadBody {
            limiter: self.clone(),
            host,
            job,
        }))
    }

    /// Global and uniform per-host limits used by the HTTP engine. Both
    /// registration and live updates take this lock; registration cannot
    /// publish an outdated copy of a host policy after an update.
    pub(crate) fn set_http_rates(&self, global: Option<PayloadRate>, host: Option<PayloadRate>) {
        let mut state = self.0.state.lock().expect("rate lock poisoned");
        let now = Instant::now();
        match (state.global.as_mut(), global) {
            (Some(bucket), Some(rate)) => bucket.reconfigure(rate, now),
            (_, rate) => state.global = rate.map(|rate| Bucket::new(rate, now)),
        }
        if let Some(rate) = host {
            if state.default_host.is_none() {
                // Unlimited hosts have no bucket; only active bodies need one.
                let active: Vec<_> = state.active_hosts.keys().copied().collect();
                for key in active {
                    set_scope_rate(&mut state.hosts, key, host, now);
                }
            } else {
                for bucket in state.hosts.values_mut() {
                    bucket.reconfigure(rate, now);
                }
            }
        } else {
            state.hosts.clear();
        }
        state.default_host = host;
        state.enforce_metadata_cap();
        drop(state);
        self.0.changed.notify_waiters();
    }
    pub(crate) fn set_queue_rates(&self, rates: HashMap<ScopeKey, Option<PayloadRate>>) {
        let mut state = self.0.state.lock().expect("rate lock poisoned");
        let now = Instant::now();
        state.install_queue_rates(rates, now);
        state.enforce_metadata_cap();
        drop(state);
        self.0.changed.notify_waiters();
    }
    pub fn new(config: RateConfig) -> Result<Self, SchedulerError> {
        config.validate()?;
        let now = Instant::now();
        Ok(Self(Arc::new(RateInner {
            charged_bytes: Default::default(),
            retransmitted: Default::default(),
            state: Mutex::new(RateState {
                external_metadata: CancellationToken::new(),
                external_rates: CancellationToken::new(),
                last_external_rate: config.global.map(|r| r.bytes_per_second()),
                global: config.global.map(|rate| Bucket::new(rate, now)),
                hosts: config
                    .hosts
                    .into_iter()
                    .map(|(key, rate)| (key, Bucket::new(rate, now)))
                    .collect(),
                jobs: config
                    .jobs
                    .into_iter()
                    .map(|(key, rate)| (key, Bucket::new(rate, now)))
                    .collect(),
                queue: VecDeque::new(),
                next_ticket: 0,
                active_jobs: HashMap::new(),
                active_hosts: HashMap::new(),
                queues: HashMap::from([(
                    ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID),
                    None,
                )]),
                default_host: None,
            }),
            changed: Notify::new(),
        })))
    }

    /// Preserve existing credit, clamped to the new burst: changing a cap does
    /// not mint another burst for a bucket already in use.
    pub fn reconfigure(&self, config: RateConfig) -> Result<(), SchedulerError> {
        config.validate()?;
        let now = Instant::now();
        let mut state = self.0.state.lock().expect("rate lock poisoned");
        match (state.global.as_mut(), config.global) {
            (Some(bucket), Some(rate)) => bucket.reconfigure(rate, now),
            (_, rate) => state.global = rate.map(|rate| Bucket::new(rate, now)),
        }
        fn update(
            map: &mut HashMap<ScopeKey, Bucket>,
            rates: HashMap<ScopeKey, PayloadRate>,
            now: Instant,
        ) {
            map.retain(|key, _| rates.contains_key(key));
            for (key, rate) in rates {
                if let Some(bucket) = map.get_mut(&key) {
                    bucket.reconfigure(rate, now);
                } else {
                    map.insert(key, Bucket::new(rate, now));
                }
            }
        }
        update(&mut state.hosts, config.hosts, now);
        update(&mut state.jobs, config.jobs, now);
        state.enforce_metadata_cap();
        drop(state);
        self.0.changed.notify_waiters();
        Ok(())
    }

    /// Snapshot of actual blocked charges; observing never refills or spends credit.
    pub(crate) fn wait_reasons(&self) -> HashMap<Uuid, PayloadWaitReason> {
        let state = self.0.state.lock().expect("rate lock poisoned");
        let now = Instant::now();
        let mut reasons = HashMap::new();
        for waiter in state.queue.iter().filter(|w| w.blocked) {
            let r = waiter.request;
            let Some(queue) = state.active_jobs.get(&r.job) else {
                continue;
            };
            let deficit = state
                .queues
                .get(queue)
                .and_then(Option::as_ref)
                .is_some_and(|b| b.credit_at(now) < u128::from(r.bytes) * TOKEN_SCALE);
            let entry = reasons.entry(r.job.0).or_insert(PayloadWaitReason::Shared);
            if deficit {
                *entry = PayloadWaitReason::Queue;
            }
        }
        reasons
    }

    pub(crate) fn is_waiting(&self, job: ScopeKey) -> bool {
        self.0
            .state
            .lock()
            .expect("rate lock poisoned")
            .queue
            .iter()
            .any(|w| w.blocked && w.request.job == job)
    }

    pub fn queued(&self) -> usize {
        self.0.state.lock().expect("rate lock poisoned").queue.len()
    }

    pub async fn wait_for_payload(
        &self,
        request: PayloadRequest,
        cancel: &CancellationToken,
    ) -> Result<ThrottleWait, SchedulerError> {
        if request.bytes == 0 || request.bytes as usize > BUFFER_BYTES {
            return Err(SchedulerError::InvalidLimit);
        }
        if cancel.is_cancelled() {
            return Err(SchedulerError::Cancelled);
        }
        let start = Instant::now();
        let mut throttled = false;
        let ticket = {
            let mut state = self.0.state.lock().expect("rate lock poisoned");
            state.delay(request, start)?;
            if state.queue.len() >= MAX_WAITERS {
                return Err(SchedulerError::QueueFull);
            }
            state.next_ticket = state
                .next_ticket
                .checked_add(1)
                .ok_or(SchedulerError::InvalidLimit)?;
            let ticket = state.next_ticket;
            state.queue.push_back(PayloadWaiter {
                ticket,
                request,
                blocked: false,
            });
            ticket
        };
        let mut waiting = RateWaiter {
            inner: self.0.clone(),
            ticket,
            queued: true,
        };
        loop {
            let changed = self.0.changed.notified();
            tokio::pin!(changed);
            changed.as_mut().enable();
            let delay = {
                let mut state = self.0.state.lock().expect("rate lock poisoned");
                if cancel.is_cancelled() {
                    return Err(SchedulerError::Cancelled);
                }
                let now = Instant::now();
                let (admitted, retry) = state.admission(ticket, request, now)?;
                if admitted {
                    state.visit_buckets(request, |bucket| {
                        bucket.consume(request.bytes);
                        Ok(())
                    })?;
                    #[cfg(all(target_os = "linux", feature = "payload-fixtures"))]
                    crate::payload_fixture::charge(
                        now,
                        request,
                        state.active_jobs.get(&request.job).copied(),
                        now.saturating_duration_since(start),
                        throttled,
                    );
                    state.queue.retain(|waiter| waiter.ticket != ticket);
                    waiting.queued = false;
                    self.0.changed.notify_waiters();
                    return Ok(ThrottleWait {
                        waited: start.elapsed(),
                        throttled,
                    });
                }
                if !throttled
                    && let Some(waiter) = state.queue.iter_mut().find(|w| w.ticket == ticket)
                {
                    waiter.blocked = true;
                }
                retry
            };
            throttled = true;
            // A shared bucket can become available before an older request's
            // unrelated quota, so non-head waiters may also need a timer.
            let wake = async {
                if let Some(delay) = delay {
                    tokio::time::sleep(delay).await;
                } else {
                    std::future::pending::<()>().await;
                }
            };
            tokio::select! {
                biased;
                _ = cancel.cancelled() => return Err(SchedulerError::Cancelled),
                _ = &mut changed => {},
                _ = wake => {},
            }
        }
    }
}

struct RateWaiter {
    inner: Arc<RateInner>,
    ticket: u64,
    queued: bool,
}

impl Drop for RateWaiter {
    fn drop(&mut self) {
        if self.queued {
            self.inner
                .state
                .lock()
                .expect("rate lock poisoned")
                .queue
                .retain(|waiter| waiter.ticket != self.ticket);
            self.inner.changed.notify_waiters();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::timeout;

    fn key(value: u128) -> ScopeKey {
        ScopeKey(Uuid::from_u128(value))
    }

    fn request() -> AdmissionRequest {
        AdmissionRequest {
            job: key(1),
            host: key(2),
            provider: Some(key(3)),
            account: Some(key(4)),
            volume: key(5),
            streams: 1,
            buffers: 4,
            writers: 1,
        }
    }

    async fn wait_for_queue(budget: &ResourceBudget, count: usize) {
        timeout(Duration::from_secs(2), async {
            while budget.usage().queued != count {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("admission queue did not reach expected length");
    }

    fn blocks(range: ByteRange) -> Vec<ByteRange> {
        (range.start..range.end)
            .step_by(BLOCK_BYTES as usize)
            .map(|start| ByteRange::new(start, (start + BLOCK_BYTES).min(range.end)).unwrap())
            .collect()
    }

    #[test]
    fn half_open_ranges_and_ledger_size_are_checked_without_overflow() {
        assert_eq!(ByteRange::new(4, 4), Err(SchedulerError::InvalidRange));
        assert_eq!(ByteRange::new(5, 4), Err(SchedulerError::InvalidRange));
        let last = ByteRange::new(u64::MAX - 1, u64::MAX).unwrap();
        assert_eq!(last.len(), 1);
        assert!(
            !ByteRange::new(0, 4)
                .unwrap()
                .overlaps(ByteRange::new(4, 8).unwrap())
        );
        let limit = MAX_LEDGER_BLOCKS as u64 * BLOCK_BYTES;
        assert_eq!(
            planning(limit),
            Planning::Blocks {
                count: MAX_LEDGER_BLOCKS
            }
        );
        assert_eq!(planning(limit + 1), Planning::SequentialTooLarge);
        assert_eq!(planning(u64::MAX), Planning::SequentialTooLarge);
        assert!(RangeLedger::new(0, 1).unwrap().complete());
        assert_eq!(
            RangeLedger::new(limit, 1).unwrap().durable.len(),
            MAX_LEDGER_BLOCKS
        );
    }

    #[test]
    fn only_an_explicit_barrier_releases_a_range_or_advances_generation() {
        let mut ledger = RangeLedger::new(NETWORK_RANGE_BYTES, 7).unwrap();
        let lease = ledger.lease_next().unwrap().unwrap();
        // Losing/dropping a worker's copy does not release a lease implicitly.
        assert!(ledger.lease_next().unwrap().is_none());
        assert_eq!(
            ledger.begin_generation(8),
            Err(SchedulerError::OutstandingLeases)
        );
        assert_eq!(
            ledger.restore_verified_blocks(&blocks(lease.range())),
            Err(SchedulerError::OutstandingLeases)
        );
        assert_eq!(
            ledger.acknowledge_barrier(lease, &[ByteRange::new(1, BLOCK_BYTES).unwrap()]),
            Err(SchedulerError::InvalidCoverage)
        );
        assert_eq!(ledger.active_leases(), 1);
        assert_eq!(ledger.durable_bytes(), 0);
        ledger.acknowledge_barrier(lease, &[]).unwrap();
        ledger.begin_generation(8).unwrap();
        let replacement = ledger.lease_next().unwrap().unwrap();
        assert_eq!(replacement.range(), lease.range());
        assert_eq!(
            ledger.acknowledge_barrier(lease, &blocks(lease.range())),
            Err(SchedulerError::StaleLease)
        );
        assert_eq!(ledger.active_leases(), 1);
        ledger
            .acknowledge_barrier(replacement, &blocks(replacement.range()))
            .unwrap();
        assert!(ledger.complete());
    }

    #[test]
    fn partial_barrier_reuses_only_missing_blocks_and_rejects_duplicates() {
        let mut ledger = RangeLedger::new(BLOCK_BYTES * 3 + 7, 1).unwrap();
        let first = ledger.lease_next().unwrap().unwrap();
        let first_block = ByteRange::new(0, BLOCK_BYTES).unwrap();
        assert_eq!(
            ledger.acknowledge_barrier(first, &[first_block, first_block]),
            Err(SchedulerError::InvalidCoverage)
        );
        ledger.acknowledge_barrier(first, &[first_block]).unwrap();
        assert_eq!(ledger.durable_bytes(), BLOCK_BYTES);
        let replacement = ledger.lease_next().unwrap().unwrap();
        assert_eq!(
            replacement.range(),
            ByteRange::new(BLOCK_BYTES, BLOCK_BYTES * 3).unwrap()
        );
        let tail = ledger.lease_next().unwrap().unwrap();
        assert_eq!(tail.range().len(), 7);
        assert!(!tail.range().overlaps(replacement.range()));
        ledger
            .acknowledge_barrier(tail, &blocks(tail.range()))
            .unwrap();
        assert!(!ledger.complete());
        ledger
            .acknowledge_barrier(replacement, &blocks(replacement.range()))
            .unwrap();
        assert!(ledger.complete());
        assert_eq!(ledger.durable_bytes(), BLOCK_BYTES * 3 + 7);
    }

    #[test]
    fn seeded_range_plans_cover_exactly_once_across_holes_and_completion_order() {
        let mut seed = 0x4c49_5155_4944u64;
        for case in 0..128u64 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let total = seed % (BLOCK_BYTES * 130) + 1;
            let count = total.div_ceil(BLOCK_BYTES) as usize;
            let mut ledger = RangeLedger::new(total, case + 1).unwrap();
            let restored: Vec<_> = (0..count)
                .filter(|i| (i + case as usize).is_multiple_of(7))
                .map(|i| ledger.block(i))
                .collect();
            ledger.restore_verified_blocks(&restored).unwrap();
            let mut covered = vec![false; count];
            for block in restored {
                covered[(block.start() / BLOCK_BYTES) as usize] = true;
            }
            let mut active: Vec<RangeLease> = Vec::new();
            while !ledger.complete() {
                while let Some(lease) = ledger.lease_next().unwrap() {
                    assert!(lease.range().len() <= NETWORK_RANGE_BYTES);
                    assert!(
                        active
                            .iter()
                            .all(|other| !other.range().overlaps(lease.range()))
                    );
                    active.push(lease);
                }
                assert!(!active.is_empty());
                assert!(active.len() <= MAX_STREAMS as usize);
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let lease = active.swap_remove(seed as usize % active.len());
                let completed = blocks(lease.range());
                for block in &completed {
                    let index = (block.start() / BLOCK_BYTES) as usize;
                    assert!(!covered[index], "block was assigned twice: case {case}");
                    covered[index] = true;
                }
                ledger.acknowledge_barrier(lease, &completed).unwrap();
            }
            assert!(covered.iter().all(|covered| *covered));
            assert_eq!(ledger.durable_bytes(), total);
        }
    }

    #[tokio::test]
    async fn all_hierarchical_scopes_hold_admission_until_release() {
        for scope in 0..5 {
            let first = request();
            let mut config = BudgetConfig::default();
            match scope {
                0 => {
                    config.host_limits.insert(first.host, 1);
                }
                1 => {
                    config.job_limits.insert(first.job, 1);
                }
                2 => {
                    config.provider_limits.insert(first.provider.unwrap(), 1);
                }
                3 => {
                    config.account_limits.insert(first.account.unwrap(), 1);
                }
                _ => {
                    config.volume_limits.insert(first.volume, 1);
                }
            }
            let budget = ResourceBudget::new(config).unwrap();
            let permit = budget
                .acquire(first.clone(), &CancellationToken::new())
                .await
                .unwrap();
            let mut second = AdmissionRequest {
                job: key(11),
                host: key(12),
                provider: Some(key(13)),
                account: Some(key(14)),
                volume: key(15),
                ..first.clone()
            };
            match scope {
                0 => second.host = first.host,
                1 => second.job = first.job,
                2 => second.provider = first.provider,
                3 => second.account = first.account,
                _ => second.volume = first.volume,
            }
            let worker_budget = budget.clone();
            let waiting = tokio::spawn(async move {
                worker_budget
                    .acquire(second, &CancellationToken::new())
                    .await
                    .unwrap()
            });
            wait_for_queue(&budget, 1).await;
            assert_eq!(budget.usage().active_permits, 1);
            drop(permit);
            let granted = timeout(Duration::from_secs(2), waiting)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(budget.usage().active_permits, 1);
            drop(granted);
            assert_eq!(budget.usage(), BudgetUsage::default());
            let state = budget.0.state.lock().unwrap();
            assert!(
                state.hosts.is_empty()
                    && state.jobs.is_empty()
                    && state.providers.is_empty()
                    && state.accounts.is_empty()
                    && state.volumes.is_empty()
            );
        }
    }

    #[tokio::test]
    async fn memory_budget_counts_every_buffer_and_cancelled_or_dropped_waiters_release() {
        let budget = ResourceBudget::new(BudgetConfig::default()).unwrap();
        let all_memory = AdmissionRequest {
            streams: 0,
            writers: 0,
            buffers: 512,
            ..request()
        };
        let held = budget
            .acquire(all_memory, &CancellationToken::new())
            .await
            .unwrap();
        assert_eq!(held.payload_bytes(), DEFAULT_PAYLOAD_BYTES);
        let cancel = CancellationToken::new();
        let worker_cancel = cancel.clone();
        let worker_budget = budget.clone();
        let waiting = tokio::spawn(async move {
            worker_budget
                .acquire(
                    AdmissionRequest {
                        streams: 0,
                        writers: 0,
                        buffers: 1,
                        ..request()
                    },
                    &worker_cancel,
                )
                .await
        });
        wait_for_queue(&budget, 1).await;
        assert_eq!(budget.usage().payload_bytes, DEFAULT_PAYLOAD_BYTES);
        cancel.cancel();
        assert!(matches!(
            waiting.await.unwrap(),
            Err(SchedulerError::Cancelled)
        ));
        assert_eq!(budget.usage().queued, 0);
        let worker_budget = budget.clone();
        let dropped = tokio::spawn(async move {
            worker_budget
                .acquire(request(), &CancellationToken::new())
                .await
        });
        wait_for_queue(&budget, 1).await;
        dropped.abort();
        assert!(matches!(dropped.await, Err(error) if error.is_cancelled()));
        assert_eq!(budget.usage().queued, 0);
        assert_eq!(budget.usage().payload_bytes, DEFAULT_PAYLOAD_BYTES);
        drop(held);
        assert_eq!(budget.usage(), BudgetUsage::default());
    }

    #[tokio::test]
    async fn a_full_host_does_not_block_an_independent_host_with_free_global_capacity() {
        let budget = ResourceBudget::new(BudgetConfig {
            global_streams: 4,
            host_streams: 1,
            ..BudgetConfig::default()
        })
        .unwrap();
        let stream_request = AdmissionRequest {
            streams: 1,
            buffers: 1,
            writers: 0,
            ..request()
        };
        let active = budget
            .acquire(stream_request.clone(), &CancellationToken::new())
            .await
            .unwrap();
        let older_budget = budget.clone();
        let older_request = stream_request.clone();
        let older = tokio::spawn(async move {
            older_budget
                .acquire(older_request, &CancellationToken::new())
                .await
                .unwrap()
        });
        wait_for_queue(&budget, 1).await;
        let younger_budget = budget.clone();
        let younger_request = stream_request.clone();
        let younger = tokio::spawn(async move {
            younger_budget
                .acquire(younger_request, &CancellationToken::new())
                .await
                .unwrap()
        });
        wait_for_queue(&budget, 2).await;
        let independent = timeout(
            Duration::from_secs(2),
            budget.acquire(
                AdmissionRequest {
                    host: key(200),
                    job: key(201),
                    ..stream_request
                },
                &CancellationToken::new(),
            ),
        )
        .await
        .expect("a saturated host blocked an independent host")
        .unwrap();
        assert_eq!(budget.usage().streams, 2);
        assert_eq!(budget.usage().queued, 2);
        drop(active);
        let first = timeout(Duration::from_secs(2), older)
            .await
            .unwrap()
            .unwrap();
        assert!(!younger.is_finished());
        drop(first);
        let second = timeout(Duration::from_secs(2), younger)
            .await
            .unwrap()
            .unwrap();
        drop(second);
        drop(independent);
        assert_eq!(budget.usage(), BudgetUsage::default());
    }

    #[tokio::test]
    async fn oldest_larger_request_reserves_its_deficient_global_or_host_capacity() {
        for global_streams in [2, 4] {
            let budget = ResourceBudget::new(BudgetConfig {
                global_streams,
                host_streams: 2,
                ..BudgetConfig::default()
            })
            .unwrap();
            let stream_request = AdmissionRequest {
                streams: 1,
                buffers: 1,
                writers: 0,
                ..request()
            };
            let active = budget
                .acquire(stream_request.clone(), &CancellationToken::new())
                .await
                .unwrap();
            let older_budget = budget.clone();
            let older_request = stream_request.clone();
            let older = tokio::spawn(async move {
                older_budget
                    .acquire(
                        AdmissionRequest {
                            streams: 2,
                            buffers: 2,
                            ..older_request
                        },
                        &CancellationToken::new(),
                    )
                    .await
                    .unwrap()
            });
            wait_for_queue(&budget, 1).await;
            let younger_budget = budget.clone();
            let younger = tokio::spawn(async move {
                younger_budget
                    .acquire(stream_request, &CancellationToken::new())
                    .await
                    .unwrap()
            });
            // One stream would fit, but must not repeatedly steal the capacity
            // needed by the older two-stream request (global or same-host cap).
            wait_for_queue(&budget, 2).await;
            assert_eq!(budget.usage().streams, 1);
            assert!(!younger.is_finished());
            drop(active);
            let admitted = timeout(Duration::from_secs(2), older)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(budget.usage().streams, 2);
            assert!(!younger.is_finished());
            drop(admitted);
            let next = timeout(Duration::from_secs(2), younger)
                .await
                .unwrap()
                .unwrap();
            drop(next);
            assert_eq!(budget.usage(), BudgetUsage::default());
        }
    }

    #[tokio::test]
    async fn cancelled_or_reconfigured_reservations_do_not_obstruct_younger_waiters() {
        for cancel_older in [true, false] {
            let config = BudgetConfig {
                global_streams: 2,
                host_streams: 2,
                ..BudgetConfig::default()
            };
            let budget = ResourceBudget::new(config.clone()).unwrap();
            let stream_request = AdmissionRequest {
                streams: 1,
                buffers: 1,
                writers: 0,
                ..request()
            };
            let active = budget
                .acquire(stream_request.clone(), &CancellationToken::new())
                .await
                .unwrap();
            let token = CancellationToken::new();
            let older_token = token.clone();
            let older_budget = budget.clone();
            let older_request = stream_request.clone();
            let older = tokio::spawn(async move {
                older_budget
                    .acquire(
                        AdmissionRequest {
                            streams: 2,
                            buffers: 2,
                            ..older_request
                        },
                        &older_token,
                    )
                    .await
            });
            wait_for_queue(&budget, 1).await;
            let younger_budget = budget.clone();
            let younger = tokio::spawn(async move {
                younger_budget
                    .acquire(
                        AdmissionRequest {
                            host: key(200),
                            job: key(201),
                            ..stream_request
                        },
                        &CancellationToken::new(),
                    )
                    .await
                    .unwrap()
            });
            wait_for_queue(&budget, 2).await;
            if cancel_older {
                token.cancel();
            } else {
                budget
                    .reconfigure(BudgetConfig {
                        global_streams: 1,
                        ..config
                    })
                    .unwrap();
            }
            let rejected = timeout(Duration::from_secs(2), older)
                .await
                .unwrap()
                .unwrap();
            assert!(
                matches!(
                    rejected,
                    Err(SchedulerError::Cancelled) if cancel_older
                ) || matches!(rejected, Err(SchedulerError::InvalidLimit) if !cancel_older)
            );
            if !cancel_older {
                assert!(!younger.is_finished());
            }
            drop(active);
            let next = timeout(Duration::from_secs(2), younger)
                .await
                .unwrap()
                .unwrap();
            drop(next);
            assert_eq!(budget.usage(), BudgetUsage::default());
        }
    }

    #[tokio::test]
    async fn fifo_admits_fifty_jobs_without_overtaking_or_partial_reservations() {
        let config = BudgetConfig {
            global_streams: 1,
            ..BudgetConfig::default()
        };
        let budget = ResourceBudget::new(config).unwrap();
        let held = budget
            .acquire(request(), &CancellationToken::new())
            .await
            .unwrap();
        let (send, mut received) = tokio::sync::mpsc::channel(50);
        let mut tasks = Vec::new();
        for index in 0..50 {
            let worker_budget = budget.clone();
            let send = send.clone();
            tasks.push(tokio::spawn(async move {
                let _permit = worker_budget
                    .acquire(
                        AdmissionRequest {
                            job: key(100 + index),
                            ..request()
                        },
                        &CancellationToken::new(),
                    )
                    .await
                    .unwrap();
                send.send(index).await.unwrap();
            }));
            wait_for_queue(&budget, index as usize + 1).await;
        }
        assert_eq!(budget.usage().streams, 1);
        assert_eq!(budget.usage().payload_bytes, 4 * BUFFER_BYTES as u64);
        drop(held);
        for index in 0..50 {
            assert_eq!(
                timeout(Duration::from_secs(2), received.recv())
                    .await
                    .unwrap(),
                Some(index)
            );
        }
        for task in tasks {
            task.await.unwrap();
        }
        assert_eq!(budget.usage(), BudgetUsage::default());
    }

    #[tokio::test]
    async fn waiting_writer_cannot_block_the_stream_needed_to_finish_the_active_writer() {
        let budget = ResourceBudget::new(BudgetConfig {
            global_streams: 1,
            volume_writers: 1,
            ..BudgetConfig::default()
        })
        .unwrap();
        let writer_request = AdmissionRequest {
            streams: 0,
            buffers: 3,
            writers: 1,
            ..request()
        };
        let first_writer = budget
            .acquire(writer_request.clone(), &CancellationToken::new())
            .await
            .unwrap();
        let other_budget = budget.clone();
        let second_writer = tokio::spawn(async move {
            other_budget
                .acquire(
                    AdmissionRequest {
                        job: key(99),
                        ..writer_request
                    },
                    &CancellationToken::new(),
                )
                .await
                .unwrap()
        });
        wait_for_queue(&budget, 1).await;
        // J2 is older in its own writer queue, but must not prevent J1 from
        // obtaining the network stream required to reach its writer barrier.
        let first_stream = timeout(
            Duration::from_secs(2),
            budget.acquire(
                AdmissionRequest {
                    streams: 1,
                    buffers: 1,
                    writers: 0,
                    ..request()
                },
                &CancellationToken::new(),
            ),
        )
        .await
        .expect("writer/stream admission deadlocked")
        .unwrap();
        assert_eq!(budget.usage().queued, 1);
        assert_eq!(budget.usage().streams, 1);
        assert_eq!(budget.usage().writers, 1);
        drop(first_stream);
        assert!(!second_writer.is_finished());
        drop(first_writer);
        let next = timeout(Duration::from_secs(2), second_writer)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(budget.usage().streams, 0);
        assert_eq!(budget.usage().writers, 1);
        drop(next);
        assert_eq!(budget.usage(), BudgetUsage::default());
    }

    #[tokio::test]
    async fn lowering_writer_limit_allows_existing_writers_to_drain_before_new_admission() {
        let config = BudgetConfig {
            global_streams: 1,
            volume_writers: 2,
            ..BudgetConfig::default()
        };
        let budget = ResourceBudget::new(config.clone()).unwrap();
        let writer_request = AdmissionRequest {
            streams: 0,
            buffers: 3,
            writers: 1,
            ..request()
        };
        let first_writer = budget
            .acquire(writer_request.clone(), &CancellationToken::new())
            .await
            .unwrap();
        let second_writer = budget
            .acquire(
                AdmissionRequest {
                    job: key(20),
                    ..writer_request.clone()
                },
                &CancellationToken::new(),
            )
            .await
            .unwrap();
        budget
            .reconfigure(BudgetConfig {
                volume_writers: 1,
                ..config
            })
            .unwrap();
        let waiting_budget = budget.clone();
        let new_writer = tokio::spawn(async move {
            waiting_budget
                .acquire(
                    AdmissionRequest {
                        job: key(30),
                        ..writer_request
                    },
                    &CancellationToken::new(),
                )
                .await
                .unwrap()
        });
        wait_for_queue(&budget, 1).await;
        let stream_request = AdmissionRequest {
            streams: 1,
            buffers: 1,
            writers: 0,
            ..request()
        };
        let first_stream = timeout(
            Duration::from_secs(2),
            budget.acquire(stream_request.clone(), &CancellationToken::new()),
        )
        .await
        .expect("lowered writer cap prevented an existing writer from draining")
        .unwrap();
        assert_eq!(budget.usage().writers, 2);
        assert_eq!(budget.usage().streams, 1);
        assert!(!new_writer.is_finished());
        drop(first_stream);
        drop(first_writer);
        let second_stream = timeout(
            Duration::from_secs(2),
            budget.acquire(
                AdmissionRequest {
                    job: key(20),
                    ..stream_request
                },
                &CancellationToken::new(),
            ),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(budget.usage().writers, 1);
        assert_eq!(budget.usage().queued, 1);
        assert!(!new_writer.is_finished());
        drop(second_stream);
        drop(second_writer);
        let admitted = timeout(Duration::from_secs(2), new_writer)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(budget.usage().writers, 1);
        drop(admitted);
        assert_eq!(budget.usage(), BudgetUsage::default());
    }

    #[tokio::test]
    async fn lowered_stream_cap_does_not_block_a_reservation_that_adds_no_streams() {
        let config = BudgetConfig {
            global_streams: 2,
            host_streams: 2,
            ..BudgetConfig::default()
        };
        let budget = ResourceBudget::new(config.clone()).unwrap();
        let streams = budget
            .acquire(
                AdmissionRequest {
                    streams: 2,
                    buffers: 2,
                    writers: 0,
                    ..request()
                },
                &CancellationToken::new(),
            )
            .await
            .unwrap();
        budget
            .reconfigure(BudgetConfig {
                global_streams: 1,
                host_streams: 1,
                ..config
            })
            .unwrap();
        let writer = timeout(
            Duration::from_secs(2),
            budget.acquire(
                AdmissionRequest {
                    streams: 0,
                    buffers: 3,
                    writers: 1,
                    ..request()
                },
                &CancellationToken::new(),
            ),
        )
        .await
        .expect("a writer-only reservation cannot increase stream usage")
        .unwrap();
        assert_eq!(budget.usage().streams, 2);
        assert_eq!(budget.usage().writers, 1);
        drop(writer);
        drop(streams);
        assert_eq!(budget.usage(), BudgetUsage::default());
    }

    #[tokio::test]
    async fn lowered_limits_reject_oversized_waiter_and_do_not_revoke_owned_resources() {
        let config = BudgetConfig {
            global_streams: 2,
            ..BudgetConfig::default()
        };
        let budget = ResourceBudget::new(config.clone()).unwrap();
        let held = budget
            .acquire(request(), &CancellationToken::new())
            .await
            .unwrap();
        let worker_budget = budget.clone();
        let waiting = tokio::spawn(async move {
            worker_budget
                .acquire(
                    AdmissionRequest {
                        streams: 2,
                        ..request()
                    },
                    &CancellationToken::new(),
                )
                .await
        });
        wait_for_queue(&budget, 1).await;
        budget
            .reconfigure(BudgetConfig {
                global_streams: 1,
                ..config
            })
            .unwrap();
        assert!(matches!(
            timeout(Duration::from_secs(2), waiting)
                .await
                .unwrap()
                .unwrap(),
            Err(SchedulerError::InvalidLimit)
        ));
        assert_eq!(budget.usage().active_permits, 1);
        drop(held);
        assert_eq!(budget.usage(), BudgetUsage::default());
    }

    #[tokio::test]
    async fn absent_provider_does_not_inherit_an_unrelated_provider_cap() {
        let config = BudgetConfig {
            provider_streams: 1,
            account_streams: 1,
            ..BudgetConfig::default()
        };
        let budget = ResourceBudget::new(config).unwrap();
        let owned = budget
            .acquire(
                AdmissionRequest {
                    provider: None,
                    account: None,
                    streams: 2,
                    ..request()
                },
                &CancellationToken::new(),
            )
            .await
            .unwrap();
        assert_eq!(budget.usage().streams, 2);
        drop(owned);
    }

    fn sample(rate: u64) -> AdaptiveSample {
        AdaptiveSample {
            elapsed: SAMPLE_WINDOW,
            unique_bytes: rate * 2,
            remaining_bytes: 1024 * NETWORK_RANGE_BYTES,
            errors: 0,
            disk_backpressure: false,
            throttled: false,
            available_streams: MAX_STREAMS,
        }
    }

    #[test]
    fn automatic_mode_requires_two_repeated_twelve_percent_gains() {
        let mut policy = AdaptivePolicy::new(64).unwrap();
        assert_eq!(policy.initial().streams, 1);
        assert_eq!(
            policy.observe(sample(1000)).reason,
            AdaptiveReason::MeasuringBaseline
        );
        assert_eq!(
            policy.observe(sample(1000)).reason,
            AdaptiveReason::Exploring { from: 1, to: 2 }
        );
        assert!(matches!(
            policy.observe(sample(1120)).reason,
            AdaptiveReason::Exploring { .. }
        ));
        assert_eq!(
            policy.observe(sample(1119)).reason,
            AdaptiveReason::NoMeasuredGain
        );
        assert_eq!(policy.initial().streams, 1);
        for _ in 0..4 {
            assert_eq!(
                policy.observe(sample(1000)).reason,
                AdaptiveReason::CoolingDown
            );
        }
        assert!(matches!(
            policy.observe(sample(1000)).reason,
            AdaptiveReason::Exploring { .. }
        ));
        policy.observe(sample(1120));
        assert_eq!(
            policy.observe(sample(1120)).reason,
            AdaptiveReason::GainConfirmed
        );
        assert_eq!(policy.initial().streams, 2);
    }

    #[test]
    fn adaptive_policy_explores_powers_of_two_to_sixty_four_only_with_measured_gain() {
        let mut policy = AdaptivePolicy::new(64).unwrap();
        let mut rate = 1000;
        policy.observe(sample(rate));
        for expected in [2, 4, 8, 16, 32, 64] {
            assert_eq!(policy.observe(sample(rate)).streams, expected);
            rate *= 2;
            policy.observe(sample(rate));
            assert_eq!(
                policy.observe(sample(rate)).reason,
                AdaptiveReason::GainConfirmed
            );
        }
        assert_eq!(
            policy.observe(sample(rate)).reason,
            AdaptiveReason::ManualCeiling
        );
        let pressure = AdaptiveSample {
            disk_backpressure: true,
            ..sample(rate)
        };
        assert_eq!(
            policy.observe(pressure).reason,
            AdaptiveReason::WriterPressureObserved
        );
        let decision = policy.observe(pressure);
        assert_eq!(
            (decision.streams, decision.reason),
            (32, AdaptiveReason::DiskBackpressure)
        );
        assert_eq!(
            policy
                .observe(AdaptiveSample {
                    errors: 1,
                    ..sample(rate)
                })
                .streams,
            16
        );
        assert_eq!(
            policy
                .observe(AdaptiveSample {
                    throttled: true,
                    ..sample(rate)
                })
                .streams,
            1
        );
    }

    fn four_confirmed_streams() -> AdaptivePolicy {
        let mut policy = AdaptivePolicy::new(4).unwrap();
        policy.observe(sample(1000));
        assert_eq!(policy.observe(sample(1000)).streams, 2);
        policy.observe(sample(2000));
        assert_eq!(
            policy.observe(sample(2000)).reason,
            AdaptiveReason::GainConfirmed
        );
        assert_eq!(policy.observe(sample(2000)).streams, 4);
        policy.observe(sample(4000));
        assert_eq!(
            policy.observe(sample(4000)).reason,
            AdaptiveReason::GainConfirmed
        );
        policy
    }

    #[test]
    fn isolated_writer_pressure_preserves_gain_and_only_two_full_windows_reduce_streams() {
        let mut policy = four_confirmed_streams();
        let pressure = AdaptiveSample {
            disk_backpressure: true,
            ..sample(1)
        };
        let observed = policy.observe(pressure);
        assert_eq!(
            (
                observed.streams,
                observed.reason,
                observed.useful_bytes_per_second
            ),
            (4, AdaptiveReason::WriterPressureObserved, 1)
        );
        // One healthy full window breaks the pressure streak and keeps the
        // confirmed concurrency. It does not start a cooldown or new baseline.
        let healthy = policy.observe(sample(4000));
        assert_eq!(
            (healthy.streams, healthy.reason),
            (4, AdaptiveReason::ManualCeiling)
        );
        let observed = policy.observe(pressure);
        assert_eq!(
            (observed.streams, observed.reason),
            (4, AdaptiveReason::WriterPressureObserved)
        );
        let reduced = policy.observe(pressure);
        assert_eq!(
            (reduced.streams, reduced.reason),
            (2, AdaptiveReason::DiskBackpressure)
        );
        assert_eq!(
            policy.observe(sample(2000)).reason,
            AdaptiveReason::CoolingDown
        );
    }

    #[test]
    fn writer_pressure_grace_preserves_baseline_and_an_in_progress_gain_measurement() {
        let pressure = AdaptiveSample {
            disk_backpressure: true,
            ..sample(1)
        };
        let mut policy = AdaptivePolicy::new(4).unwrap();
        policy.observe(sample(1000));
        assert_eq!(
            policy.observe(pressure).reason,
            AdaptiveReason::WriterPressureObserved
        );
        // The baseline window before the outlier still participates.
        assert_eq!(
            policy.observe(sample(1000)).reason,
            AdaptiveReason::Exploring { from: 1, to: 2 }
        );
        assert_eq!(
            policy.observe(sample(1120)).reason,
            AdaptiveReason::Exploring { from: 1, to: 2 }
        );
        assert_eq!(policy.observe(pressure).streams, 2);
        // The noisy window neither rejects nor confirms the experiment. The
        // second useful window must still meet the original twelve-percent gate.
        assert_eq!(
            policy.observe(sample(1120)).reason,
            AdaptiveReason::GainConfirmed
        );

        let mut rejected = AdaptivePolicy::new(4).unwrap();
        rejected.observe(sample(1000));
        rejected.observe(sample(1000));
        rejected.observe(sample(1120));
        rejected.observe(pressure);
        let decision = rejected.observe(sample(1119));
        assert_eq!(
            (decision.streams, decision.reason),
            (1, AdaptiveReason::NoMeasuredGain)
        );
        assert_eq!(
            rejected.observe(pressure).reason,
            AdaptiveReason::WriterPressureObserved
        );
        for _ in 0..4 {
            assert_eq!(
                rejected.observe(sample(1000)).reason,
                AdaptiveReason::CoolingDown
            );
        }
        assert_eq!(
            rejected.observe(sample(1000)).reason,
            AdaptiveReason::Exploring { from: 1, to: 2 }
        );
    }

    #[test]
    fn short_samples_neither_count_nor_interrupt_full_writer_pressure_windows() {
        let mut policy = four_confirmed_streams();
        let short = AdaptiveSample {
            elapsed: Duration::from_millis(100),
            disk_backpressure: true,
            ..sample(4000)
        };
        for _ in 0..10 {
            let decision = policy.observe(short);
            assert_eq!(
                (decision.streams, decision.reason),
                (4, AdaptiveReason::SampleTooShort)
            );
        }
        let full = AdaptiveSample {
            disk_backpressure: true,
            ..sample(4000)
        };
        assert_eq!(
            policy.observe(full).reason,
            AdaptiveReason::WriterPressureObserved
        );
        assert_eq!(policy.observe(short).reason, AdaptiveReason::SampleTooShort);
        assert_eq!(
            policy
                .observe(AdaptiveSample {
                    disk_backpressure: false,
                    ..short
                })
                .reason,
            AdaptiveReason::SampleTooShort
        );
        let decision = policy.observe(full);
        assert_eq!(
            (decision.streams, decision.reason),
            (2, AdaptiveReason::DiskBackpressure)
        );
    }

    #[test]
    fn writer_pressure_grace_never_delays_errors_quotas_or_effective_resource_and_work_limits() {
        for (constraint, streams, reason) in [
            (
                AdaptiveSample {
                    errors: 1,
                    ..sample(4000)
                },
                2,
                AdaptiveReason::Errors,
            ),
            (
                AdaptiveSample {
                    throttled: true,
                    ..sample(4000)
                },
                1,
                AdaptiveReason::RateLimited,
            ),
            (
                AdaptiveSample {
                    available_streams: 2,
                    ..sample(4000)
                },
                2,
                AdaptiveReason::ResourceLimit,
            ),
            (
                AdaptiveSample {
                    remaining_bytes: NETWORK_RANGE_BYTES,
                    ..sample(4000)
                },
                1,
                AdaptiveReason::InsufficientRemaining,
            ),
        ] {
            // Establish a fresh grace period, then deliver the constraint in
            // a too-short pressure sample. It must still take effect immediately.
            let mut policy = four_confirmed_streams();
            assert_eq!(
                policy
                    .observe(AdaptiveSample {
                        disk_backpressure: true,
                        ..sample(4000)
                    })
                    .reason,
                AdaptiveReason::WriterPressureObserved
            );
            let decision = policy.observe(AdaptiveSample {
                elapsed: Duration::from_millis(100),
                disk_backpressure: true,
                ..constraint
            });
            assert_eq!((decision.streams, decision.reason), (streams, reason));
            // reset() also clears the old pressure streak.
            assert_eq!(
                policy
                    .observe(AdaptiveSample {
                        disk_backpressure: true,
                        ..sample(4000)
                    })
                    .reason,
                AdaptiveReason::WriterPressureObserved
            );
        }
    }

    #[test]
    fn short_windows_small_files_and_resource_caps_cannot_trigger_exploration() {
        let mut policy = AdaptivePolicy::new(64).unwrap();
        for _ in 0..20 {
            let decision = policy.observe(AdaptiveSample {
                elapsed: Duration::from_millis(100),
                ..sample(1000)
            });
            assert_eq!(decision.reason, AdaptiveReason::SampleTooShort);
            assert_eq!(decision.streams, 1);
        }
        policy.observe(sample(1000));
        assert_eq!(
            policy
                .observe(AdaptiveSample {
                    remaining_bytes: NETWORK_RANGE_BYTES,
                    ..sample(1000)
                })
                .reason,
            AdaptiveReason::InsufficientRemaining
        );
        assert_eq!(
            policy
                .observe(AdaptiveSample {
                    available_streams: 1,
                    ..sample(1000)
                })
                .reason,
            AdaptiveReason::ResourceLimit
        );
    }

    #[test]
    fn a_waiter_timestamp_taken_before_the_lock_cannot_restore_spent_credit() {
        let initial = Instant::now();
        let charged = initial + Duration::from_secs(1);
        let mut bucket = Bucket::new(PayloadRate::new(100, 100).unwrap(), initial);
        assert_eq!(bucket.delay(100, charged).unwrap(), Duration::ZERO);
        bucket.consume(100);
        // A contender was descheduled between sampling start and acquiring the
        // rate lock. At the instant of the charge no refill time has elapsed.
        assert_eq!(bucket.delay(100, initial).unwrap(), Duration::from_secs(1));
        assert_eq!(bucket.delay(100, charged).unwrap(), Duration::from_secs(1));
    }

    #[test]
    fn extractor_metadata_stops_when_a_shared_cap_is_enabled() {
        let limiter = PayloadLimiter::new(RateConfig::default()).unwrap();
        let original = limiter.external_metadata_until_capped().unwrap();
        let queue = ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID);
        let rate = PayloadRate::new(512 * 1024, BUFFER_BYTES as u64).unwrap();
        limiter.set_queue_rates(HashMap::from([(queue, Some(rate))]));
        assert!(original.is_cancelled());
        assert!(limiter.external_metadata_until_capped().is_none());
        limiter.set_queue_rates(HashMap::from([(queue, None)]));
        let fresh = limiter.external_metadata_until_capped().unwrap();
        assert!(!fresh.is_cancelled());
        limiter.set_http_rates(None, Some(rate));
        assert!(fresh.is_cancelled());
        assert!(limiter.external_metadata_until_capped().is_none());
    }

    #[test]
    fn reconfiguration_cannot_earn_earlier_time_again_at_the_new_rate() {
        let sampled = Instant::now();
        let charged = sampled + Duration::from_secs(1);
        let mut bucket = Bucket::new(PayloadRate::new(100, 100).unwrap(), sampled);
        assert_eq!(bucket.delay(100, charged).unwrap(), Duration::ZERO);
        bucket.consume(100);
        bucket.reconfigure(PayloadRate::new(200, 100).unwrap(), sampled);
        assert_eq!(
            bucket.delay(100, charged).unwrap(),
            Duration::from_millis(500)
        );
        assert_eq!(
            bucket
                .delay(100, charged + Duration::from_millis(500))
                .unwrap(),
            Duration::ZERO
        );
    }

    #[test]
    fn bucket_has_bounded_burst_and_reconfiguration_does_not_mint_credit() {
        let now = Instant::now();
        let mut bucket = Bucket::new(PayloadRate::new(100, 100).unwrap(), now);
        assert_eq!(bucket.delay(100, now).unwrap(), Duration::ZERO);
        bucket.consume(100);
        assert_eq!(
            bucket.delay(100, now + Duration::from_millis(500)).unwrap(),
            Duration::from_millis(500)
        );
        bucket.reconfigure(
            PayloadRate::new(50, 100).unwrap(),
            now + Duration::from_millis(500),
        );
        assert_eq!(
            bucket.delay(100, now + Duration::from_millis(500)).unwrap(),
            Duration::from_secs(1)
        );
        bucket.refill(now + Duration::from_secs(60));
        assert_eq!(bucket.credit, 100 * TOKEN_SCALE);
        assert_eq!(
            bucket.delay(101, now + Duration::from_secs(60)),
            Err(SchedulerError::InvalidLimit)
        );
        assert_eq!(PayloadRate::new(0, 100), Err(SchedulerError::InvalidLimit));
        assert_eq!(
            PayloadRate::new(100, MAX_BURST_BYTES + 1),
            Err(SchedulerError::InvalidLimit)
        );
    }

    fn payload() -> PayloadRequest {
        PayloadRequest {
            host: key(2),
            job: key(1),
            bytes: 100,
        }
    }

    #[tokio::test]
    async fn queue_rate_integral_and_oldest_competitor_share_one_burst_across_hosts() {
        let limiter = PayloadLimiter::new(RateConfig::default()).unwrap();
        let a = key(41);
        let b = key(42);
        let slow = PayloadRate::new(100, 100).unwrap();
        let fast = PayloadRate::new(200, 100).unwrap();
        limiter.set_queue_rates(HashMap::from([(a, Some(slow)), (b, None)]));
        let _one = limiter.register_body(key(1), key(11), a, None).unwrap();
        let _two = limiter.register_body(key(2), key(12), a, None).unwrap();
        let _other = limiter.register_body(key(2), key(13), b, None).unwrap();
        let one = PayloadRequest {
            host: key(1),
            job: key(11),
            bytes: 100,
        };
        let two = PayloadRequest {
            host: key(2),
            job: key(12),
            bytes: 1,
        };
        let other = PayloadRequest {
            job: key(13),
            ..two
        };
        let mut state = limiter.0.state.lock().unwrap();
        let t = Instant::now();
        assert!(state.delay(one, t).unwrap().is_zero());
        state
            .visit_buckets(one, |bucket| {
                bucket.consume(100);
                Ok(())
            })
            .unwrap();
        state.queue.push_back(PayloadWaiter {
            ticket: 1,
            request: one,
            blocked: true,
        });
        let at = t + Duration::from_millis(250);
        // 25 bytes have accrued, enough for the smaller request, but it must
        // not consume the larger predecessor's deficient shared queue.
        assert!(state.delay(two, at).unwrap().is_zero());
        assert_eq!(
            state.admission(2, two, at).unwrap(),
            (false, Some(Duration::from_millis(750)))
        );
        assert_eq!(state.admission(3, other, at).unwrap(), (true, None));
        state.install_queue_rates(HashMap::from([(a, Some(fast)), (b, None)]), at);
        assert_eq!(state.delay(one, at).unwrap(), Duration::from_millis(375));
        state.install_queue_rates(HashMap::from([(a, Some(fast)), (b, None)]), at);
        let ready = at + Duration::from_millis(375);
        assert!(
            !state
                .admission(1, one, ready - Duration::from_nanos(1))
                .unwrap()
                .0
        );
        assert!(state.admission(1, one, ready).unwrap().0);
        state
            .visit_buckets(one, |bucket| {
                bucket.consume(100);
                Ok(())
            })
            .unwrap();
        assert_eq!(state.delay(two, ready).unwrap(), Duration::from_millis(5));
    }

    #[tokio::test]
    async fn clearing_a_queue_rate_keeps_shared_host_limits_and_cancel_spends_no_credit() {
        let limiter = PayloadLimiter::new(RateConfig::default()).unwrap();
        let a = key(41);
        let b = key(42);
        let rate = PayloadRate::new(1, 100).unwrap();
        limiter.set_http_rates(None, Some(rate));
        limiter.set_queue_rates(HashMap::from([(a, Some(rate)), (b, None)]));
        let cancel = CancellationToken::new();
        let first = limiter.register_body(key(1), key(11), a, None).unwrap();
        let second = limiter.register_body(key(2), key(12), a, None).unwrap();
        let other = limiter.register_body(key(2), key(13), b, None).unwrap();
        first.charge(100, &cancel).await.unwrap();
        let token = CancellationToken::new();
        let waiting = {
            let s = second.clone();
            let t = token.clone();
            tokio::spawn(async move { s.charge(100, &t).await })
        };
        wait_for_payload_queue(&limiter, 1).await;
        token.cancel();
        assert!(matches!(
            waiting.await.unwrap(),
            Err(SchedulerError::Cancelled)
        ));
        other.charge(100, &cancel).await.unwrap(); // host 2 was not charged by cancellation
        limiter.set_queue_rates(HashMap::from([(a, None), (b, None)]));
        assert!(
            tokio::time::timeout(Duration::from_millis(20), second.charge(100, &cancel))
                .await
                .is_err()
        );
        limiter.set_queue_rates(HashMap::from([(b, None), (key(43), Some(rate))]));
        assert!(matches!(
            second.charge(1, &cancel).await,
            Err(SchedulerError::QueueMissing)
        ));
        assert!(matches!(
            limiter.register_body(key(4), key(14), a, None),
            Err(SchedulerError::QueueMissing)
        ));
        let fresh = limiter
            .register_body(key(4), key(14), key(43), None)
            .unwrap();
        fresh.charge(100, &cancel).await.unwrap();
    }

    #[tokio::test]
    async fn exhausted_job_scopes_refuse_atomically_but_existing_debt_remains_usable() {
        let limiter = PayloadLimiter::new(RateConfig::default()).unwrap();
        let rate = PayloadRate::new(1, BUFFER_BYTES as u64).unwrap();
        let cancel = CancellationToken::new();
        for ordinal in 1..=MAX_SCOPE_OVERRIDES {
            let lease = limiter
                .register_body(
                    key(0),
                    key(ordinal as u128),
                    ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID),
                    Some(rate),
                )
                .unwrap();
            lease.charge(BUFFER_BYTES as u32, &cancel).await.unwrap();
        }
        limiter.set_http_rates(None, Some(rate));
        let new_host = key(9_000);
        assert!(matches!(
            limiter.register_body(
                new_host,
                key(9_001),
                ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID),
                Some(rate)
            ),
            Err(SchedulerError::RateScopesFull)
        ));
        {
            let state = limiter.0.state.lock().unwrap();
            assert!(
                state.hosts.is_empty()
                    && state.active_jobs.is_empty()
                    && state.active_hosts.is_empty()
            );
            assert_eq!(state.jobs.len(), MAX_SCOPE_OVERRIDES);
        }
        let existing = limiter
            .register_body(
                new_host,
                key(1),
                ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID),
                Some(rate),
            )
            .unwrap();
        assert!(
            tokio::time::timeout(
                Duration::from_millis(20),
                existing.charge(BUFFER_BYTES as u32, &cancel)
            )
            .await
            .is_err()
        );
        assert_eq!(limiter.queued(), 0);
        // A fresh *uncapped* job on the same host still receives the host's
        // full burst: the failed and timed-out charges spent no shared credit.
        let other = limiter
            .register_body(
                new_host,
                key(9_001),
                ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID),
                None,
            )
            .unwrap();
        other.charge(BUFFER_BYTES as u32, &cancel).await.unwrap();
    }

    #[tokio::test]
    async fn full_buckets_churn_beyond_both_bounds_without_evicting_a_live_scope() {
        let limiter = PayloadLimiter::new(RateConfig::default()).unwrap();
        let rate = PayloadRate::new(1, BUFFER_BYTES as u64).unwrap();
        limiter.set_http_rates(None, Some(rate));
        let cancel = CancellationToken::new();
        let pinned = limiter
            .register_body(
                key(0),
                key(0),
                ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID),
                Some(rate),
            )
            .unwrap();
        let producer = pinned.clone();
        drop(pinned);
        for ordinal in 1..=MAX_SCOPE_OVERRIDES * 2 {
            let fresh = key(ordinal as u128);
            drop(
                limiter
                    .register_body(
                        fresh,
                        fresh,
                        ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID),
                        Some(rate),
                    )
                    .unwrap(),
            );
        }
        {
            let state = limiter.0.state.lock().unwrap();
            assert!(
                state.hosts.len() <= MAX_SCOPE_OVERRIDES && state.jobs.len() <= MAX_SCOPE_OVERRIDES
            );
            assert!(state.hosts.contains_key(&key(0)) && state.jobs.contains_key(&key(0)));
            assert_eq!(state.active_jobs.len(), 1);
        }
        producer.charge(BUFFER_BYTES as u32, &cancel).await.unwrap();
        drop(producer);
        limiter.set_http_rates(
            None,
            Some(PayloadRate::new(2, BUFFER_BYTES as u64).unwrap()),
        );
        let resumed = limiter
            .register_body(
                key(0),
                key(9999),
                ScopeKey(liquid_protocol::queues::GENERAL_QUEUE_ID),
                None,
            )
            .unwrap();
        assert!(
            tokio::time::timeout(
                Duration::from_millis(20),
                resumed.charge(BUFFER_BYTES as u32, &cancel)
            )
            .await
            .is_err()
        );
    }

    async fn wait_for_payload_queue(limiter: &PayloadLimiter, count: usize) {
        timeout(Duration::from_secs(2), async {
            while limiter.queued() != count {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn exhausted_job_quota_does_not_block_an_independent_ready_job() {
        for global in [None, Some(PayloadRate::new(1000, 100).unwrap())] {
            let mut config = RateConfig {
                global,
                ..RateConfig::default()
            };
            config
                .jobs
                .insert(key(1), PayloadRate::new(1, 100).unwrap());
            let limiter = PayloadLimiter::new(config).unwrap();
            limiter
                .wait_for_payload(payload(), &CancellationToken::new())
                .await
                .unwrap();
            let cancel = CancellationToken::new();
            let worker_cancel = cancel.clone();
            let worker = limiter.clone();
            let slow =
                tokio::spawn(
                    async move { worker.wait_for_payload(payload(), &worker_cancel).await },
                );
            wait_for_payload_queue(&limiter, 1).await;
            let ready = timeout(
                Duration::from_secs(2),
                limiter.wait_for_payload(
                    PayloadRequest {
                        job: key(99),
                        ..payload()
                    },
                    &CancellationToken::new(),
                ),
            )
            .await
            .expect("an unrelated exhausted job cap blocked payload")
            .unwrap();
            assert!(ready.waited < Duration::from_secs(1));
            assert!(
                !slow.is_finished(),
                "the 1B/s job cannot refill 100 bytes yet"
            );
            cancel.cancel();
            assert!(matches!(
                slow.await.unwrap(),
                Err(SchedulerError::Cancelled)
            ));
            assert_eq!(limiter.queued(), 0);
        }
    }

    #[tokio::test]
    async fn oldest_competitor_reserves_a_shared_global_bucket_against_small_requests() {
        let limiter = PayloadLimiter::new(RateConfig {
            global: Some(PayloadRate::new(100, 100).unwrap()),
            ..RateConfig::default()
        })
        .unwrap();
        limiter
            .wait_for_payload(payload(), &CancellationToken::new())
            .await
            .unwrap();
        let (send, mut receive) = tokio::sync::mpsc::channel(2);
        let first = limiter.clone();
        let first_send = send.clone();
        let oldest = tokio::spawn(async move {
            let result = first
                .wait_for_payload(payload(), &CancellationToken::new())
                .await
                .unwrap();
            first_send.send(1).await.unwrap();
            result
        });
        wait_for_payload_queue(&limiter, 1).await;
        let second = limiter.clone();
        let smallest = tokio::spawn(async move {
            let result = second
                .wait_for_payload(
                    PayloadRequest {
                        job: key(99),
                        bytes: 1,
                        ..payload()
                    },
                    &CancellationToken::new(),
                )
                .await
                .unwrap();
            send.send(2).await.unwrap();
            result
        });
        wait_for_payload_queue(&limiter, 2).await;
        assert_eq!(
            timeout(Duration::from_secs(3), receive.recv())
                .await
                .unwrap(),
            Some(1)
        );
        assert_eq!(
            timeout(Duration::from_secs(3), receive.recv())
                .await
                .unwrap(),
            Some(2)
        );
        assert!(oldest.await.unwrap().throttled);
        assert!(smallest.await.unwrap().throttled);
        assert_eq!(limiter.queued(), 0);
    }

    #[tokio::test]
    async fn payload_wait_applies_global_host_and_job_caps_without_blocking_executor() {
        let mut config = RateConfig {
            global: Some(PayloadRate::new(1000, 100).unwrap()),
            ..RateConfig::default()
        };
        config
            .hosts
            .insert(key(2), PayloadRate::new(500, 100).unwrap());
        config
            .jobs
            .insert(key(1), PayloadRate::new(250, 100).unwrap());
        let limiter = PayloadLimiter::new(config).unwrap();
        let first = limiter
            .wait_for_payload(payload(), &CancellationToken::new())
            .await
            .unwrap();
        assert!(!first.throttled);
        let second = timeout(
            Duration::from_secs(3),
            limiter.wait_for_payload(payload(), &CancellationToken::new()),
        )
        .await
        .unwrap()
        .unwrap();
        assert!(second.throttled);
        assert!(second.waited >= Duration::from_millis(350), "{second:?}");
        assert_eq!(limiter.queued(), 0);
    }

    #[tokio::test]
    async fn payload_cancel_and_future_drop_remove_queue_entries_without_refunding_a_burst() {
        let limiter = PayloadLimiter::new(RateConfig {
            global: Some(PayloadRate::new(1, 100).unwrap()),
            ..RateConfig::default()
        })
        .unwrap();
        limiter
            .wait_for_payload(payload(), &CancellationToken::new())
            .await
            .unwrap();
        let cancel = CancellationToken::new();
        let worker_cancel = cancel.clone();
        let worker_limiter = limiter.clone();
        let waiting = tokio::spawn(async move {
            worker_limiter
                .wait_for_payload(payload(), &worker_cancel)
                .await
        });
        timeout(Duration::from_secs(2), async {
            while limiter.queued() != 1 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        cancel.cancel();
        assert!(matches!(
            waiting.await.unwrap(),
            Err(SchedulerError::Cancelled)
        ));
        assert_eq!(limiter.queued(), 0);
        let worker_limiter = limiter.clone();
        let dropped = tokio::spawn(async move {
            worker_limiter
                .wait_for_payload(payload(), &CancellationToken::new())
                .await
        });
        timeout(Duration::from_secs(2), async {
            while limiter.queued() != 1 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        dropped.abort();
        assert!(dropped.await.unwrap_err().is_cancelled());
        assert_eq!(limiter.queued(), 0);
        assert!(
            limiter
                .0
                .state
                .lock()
                .unwrap()
                .global
                .as_ref()
                .unwrap()
                .credit
                < 100 * TOKEN_SCALE
        );
    }

    #[tokio::test]
    async fn rate_change_wakes_waiters_and_removes_invalid_requests_from_fifo() {
        let limiter = PayloadLimiter::new(RateConfig {
            global: Some(PayloadRate::new(1, 100).unwrap()),
            ..RateConfig::default()
        })
        .unwrap();
        limiter
            .wait_for_payload(payload(), &CancellationToken::new())
            .await
            .unwrap();
        let worker_limiter = limiter.clone();
        let waiting = tokio::spawn(async move {
            worker_limiter
                .wait_for_payload(payload(), &CancellationToken::new())
                .await
        });
        timeout(Duration::from_secs(2), async {
            while limiter.queued() != 1 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        limiter
            .reconfigure(RateConfig {
                global: Some(PayloadRate::new(1, 50).unwrap()),
                ..RateConfig::default()
            })
            .unwrap();
        assert!(matches!(
            timeout(Duration::from_secs(2), waiting)
                .await
                .unwrap()
                .unwrap(),
            Err(SchedulerError::InvalidLimit)
        ));
        assert_eq!(limiter.queued(), 0);
    }
}
