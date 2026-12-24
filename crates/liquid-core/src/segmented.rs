//! Bounded HTTP ranges, one positioned disk writer and durable block deltas.
use super::*;
use crate::{
    block_ledger::{BLOCK_BYTES, BlockRecord, MAX_BLOCKS},
    representation::ContentRange,
    scheduler::{
        AdaptivePolicy, AdaptiveSample, AdmissionRequest, ByteRange, PayloadBody, PayloadRate,
        Planning, RangeLease, RangeLedger, ScopeKey, planning,
    },
};
use std::{
    collections::HashMap,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::Instant,
};
use tokio::task::JoinSet;
#[path = "writer_pressure.rs"]
mod writer_pressure;

pub(super) enum Attempt {
    Finished(TransferOutcome),
    Fallback(Option<BudgetedResponse>),
}

pub(super) fn payload_rate(rate: Option<u64>) -> Result<Option<PayloadRate>, Problem> {
    rate.map(|rate| PayloadRate::new(rate, BUFFER_BYTES as u64).map_err(|_| worker_failed()))
        .transpose()
}

fn scope(value: &[u8]) -> ScopeKey {
    let hash = Sha256::digest(value);
    let mut bytes = [0_u8; 16];
    bytes.copy_from_slice(&hash[..16]);
    ScopeKey(Uuid::from_bytes(bytes))
}

fn volume_scope(path: &std::path::Path) -> ScopeKey {
    // Match ordinary HTTP writes. Unix conservatively shares the root scope.
    let root = path
        .components()
        .next()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .unwrap_or_default();
    #[cfg(windows)]
    let root = root.to_ascii_lowercase();
    scope(root.as_bytes())
}

fn scheduler_problem() -> Problem {
    Problem::new(
        "range_scheduler",
        "No se pudo asignar un intervalo seguro",
        "Conserva el temporal y vuelve a intentar",
    )
}

fn check_preparation_cancel(cancel: &CancellationToken) -> Result<(), Problem> {
    if cancel.is_cancelled() {
        Err(Problem::new(
            "preparation_cancelled",
            "Se canceló la revalidación local",
            "El checkpoint anterior se conserva",
        ))
    } else {
        Ok(())
    }
}

impl Engine {
    pub(super) async fn transfer_segmented(
        &self,
        request: &TransferRequest,
        cancel: &CancellationToken,
        progress: &watch::Sender<Progress>,
    ) -> Result<Attempt, Problem> {
        let observed = request
            .resume
            .as_ref()
            .and_then(|point| point.representation.as_ref());
        let Some(response) = self
            .open_http_headers(
                Url::parse(&request.url).map_err(|_| invalid_url())?,
                observed,
                Some((0, Some(1))),
                cancel,
                None,
                Some((request, DownloadScope::Direct)),
            )
            .await?
        else {
            return Ok(Attempt::Finished(cancelled_before_start(
                request.resume.as_ref(),
            )));
        };
        if response.status() == StatusCode::OK && request.resume.is_none() {
            return Ok(Attempt::Fallback(Some(response)));
        }
        if response.status() != StatusCode::PARTIAL_CONTENT {
            if request.resume.is_some() {
                return Err(Problem::new(
                    "range_not_honored",
                    "El servidor no respetó el rango de recuperación",
                    "Conserva los bloques y reinicia por separado",
                ));
            }
            return Ok(Attempt::Fallback(None));
        }
        let mut ranges = response.headers().get_all(header::CONTENT_RANGE).iter();
        let range = ContentRange::parse(
            ranges
                .next()
                .and_then(|value| value.to_str().ok())
                .ok_or_else(body_problem)?,
        )?;
        if ranges.next().is_some() || range.start != 0 || range.end != 0 {
            return Err(body_problem());
        }
        // Content-Range supplies the representation's total, while the actual
        // one-byte Content-Length is checked by validate_range_response below.
        let mut headers = response.headers().clone();
        headers.remove(header::CONTENT_RANGE);
        headers.insert(
            header::CONTENT_LENGTH,
            header::HeaderValue::from_str(&range.total.to_string()).map_err(|_| body_problem())?,
        );
        let Some(metadata) = Representation::from_full_response(StatusCode::OK, &headers)? else {
            if request.resume.is_some() {
                return Err(resume_unavailable());
            }
            return Ok(Attempt::Fallback(None));
        };
        metadata.validate_range_response(0, 1, response.status(), response.headers())?;
        let identity = ObservedRepresentation {
            resource_url: response.url().as_str().to_owned(),
            metadata,
        };
        let admission = self.admission_for(request, &identity.resource_url, 0, 0, 0)?;
        let rate_scope = self.register_body(&admission, request)?;
        let uses_ledger = planning(identity.metadata.total) != Planning::SequentialTooLarge
            && !(request.resume.is_none()
                && request.policy.mode == TransferMode::Auto
                && identity.metadata.total < 16 * 1024 * 1024);
        if uses_ledger
            && !request
                .checkpoints
                .as_ref()
                .ok_or_else(invalid_checkpoint)?
                .reserve_ledger(identity.metadata.total, cancel)
                .await?
        {
            return Ok(Attempt::Finished(cancelled_before_start(
                request.resume.as_ref(),
            )));
        }
        let BudgetedResponse {
            response,
            permit: probe_permit,
        } = response;
        let mut probe = StreamReader::new(response.bytes_stream().map_err(io::Error::other));
        let checked = async {
            let mut byte = [0_u8; 1];
            probe
                .read_exact(&mut byte)
                .await
                .map_err(body_read_problem)?;
            if probe.read(&mut byte).await.map_err(body_read_problem)? != 0 {
                return Err(body_problem());
            }
            Ok::<(), Problem>(())
        };
        tokio::select! {biased; _=cancel.cancelled()=>return Ok(Attempt::Finished(cancelled_before_start(request.resume.as_ref()))), result=timeout(self.timeouts.stall,checked)=>result.map_err(|_|body_timeout())??};
        drop(probe);
        drop(probe_permit);
        match rate_scope.charge(1, cancel).await {
            Ok(_) => {}
            Err(_) if cancel.is_cancelled() => {
                return Ok(Attempt::Finished(cancelled_before_start(
                    request.resume.as_ref(),
                )));
            }
            Err(crate::scheduler::SchedulerError::QueueMissing) => return Err(queue_missing()),
            Err(_) => return Err(scheduler_problem()),
        }
        if observed.is_some_and(|old| *old != identity) {
            return Err(representation_changed());
        }
        let total = identity.metadata.total;
        if planning(total) == Planning::SequentialTooLarge
            || (request.resume.is_none()
                && request.policy.mode == TransferMode::Auto
                && total < 16 * 1024 * 1024)
        {
            return Ok(Attempt::Fallback(None));
        }
        // The top-level transfer already owns its writer/queue reservation.

        let mut saved = Vec::new();
        if let Some(point) = &request.resume {
            if !point.segmented {
                return Err(invalid_checkpoint());
            }
            let generation = point
                .recovery_generation
                .or(point.ledger_generation)
                .ok_or_else(invalid_checkpoint)?;
            let store = request.store.as_ref().ok_or_else(invalid_checkpoint)?;
            let mut after = None;
            loop {
                if cancel.is_cancelled() {
                    return Ok(Attempt::Finished(cancelled_before_start(
                        request.resume.as_ref(),
                    )));
                }
                let page = store.blocks_page(request.id, generation, after).await?;
                if page.is_empty() {
                    break;
                }
                after = page.last().map(|block| block.index);
                saved.extend(page);
                if saved.len() > MAX_BLOCKS as usize {
                    return Err(invalid_checkpoint());
                }
            }
        }
        self.run_ranges(
            request,
            cancel,
            progress,
            identity,
            saved,
            RangeBudget {
                admission,
                rate_scope,
            },
        )
        .await
    }

    pub(super) fn admission_for(
        &self,
        request: &TransferRequest,
        url: &str,
        streams: u16,
        buffers: u16,
        writers: u16,
    ) -> Result<AdmissionRequest, Problem> {
        let url = Url::parse(url).map_err(|_| invalid_url())?;
        Ok(Self::scoped_admission(
            request.id,
            &url,
            &request.temporary,
            streams,
            buffers,
            writers,
        ))
    }

    pub(crate) fn backend_admission(
        &self,
        id: Uuid,
        url: &Url,
        path: &std::path::Path,
        buffers: u16,
        writers: u16,
    ) -> Result<AdmissionRequest, Problem> {
        if !url.has_host() {
            return Err(invalid_url());
        }
        let mut request = Self::scoped_admission(id, url, path, 1, buffers, writers);
        if !matches!(url.scheme(), "http" | "https") {
            request.host = scope(
                format!(
                    "{}://{}:{}",
                    url.scheme(),
                    url.host_str().unwrap_or_default(),
                    url.port_or_known_default()
                        .or(match url.scheme() {
                            "sftp" => Some(22),
                            "ftps" => Some(990),
                            _ => None,
                        })
                        .unwrap_or(0)
                )
                .as_bytes(),
            );
        }
        Ok(request)
    }
    pub(crate) fn media_admission(
        &self,
        id: Uuid,
        url: &Url,
        temporary: &std::path::Path,
        buffers: u16,
    ) -> Result<AdmissionRequest, Problem> {
        if !matches!(url.scheme(), "http" | "https") {
            return Err(invalid_url());
        }
        Ok(Self::scoped_admission(id, url, temporary, 1, buffers, 1))
    }

    pub(crate) async fn media_disk_writers(
        &self,
        id: Uuid,
        stage: &std::path::Path,
        destination: &std::path::Path,
        cancel: &CancellationToken,
    ) -> Result<Vec<crate::scheduler::ResourcePermit>, Problem> {
        // Recovery markers live in the stage; FFmpeg writes beside the output.
        // Acquire each distinct volume once, in the same order for every job.
        let mut volumes = vec![volume_scope(stage), volume_scope(destination)];
        volumes.sort_by_key(|key| key.0);
        volumes.dedup();
        let mut permits = Vec::with_capacity(volumes.len());
        for volume in volumes {
            let request = AdmissionRequest {
                job: ScopeKey(id),
                host: ScopeKey(id),
                provider: None,
                account: None,
                volume,
                streams: 0,
                writers: 1,
                buffers: u16::from(permits.is_empty()),
            };
            permits.push(
                self.budget
                    .acquire(request, cancel)
                    .await
                    .map_err(|_| scheduler_problem())?,
            );
        }
        Ok(permits)
    }

    fn scoped_admission(
        id: Uuid,
        url: &Url,
        temporary: &std::path::Path,
        streams: u16,
        buffers: u16,
        writers: u16,
    ) -> AdmissionRequest {
        let host = scope(url.origin().ascii_serialization().as_bytes());
        let job = ScopeKey(id);
        let volume = volume_scope(temporary);
        AdmissionRequest {
            job,
            host,
            provider: None,
            account: None,
            volume,
            streams,
            buffers,
            writers,
        }
    }

    pub(super) fn register_body(
        &self,
        admission: &AdmissionRequest,
        request: &TransferRequest,
    ) -> Result<Arc<PayloadBody>, Problem> {
        self.limiter.register_body(admission.host,admission.job,ScopeKey(request.queue_id),payload_rate(request.policy.bytes_per_second)?).map_err(|error|match error {
            crate::scheduler::SchedulerError::RateScopesFull => Problem::new("rate_scope_capacity","No hay espacio para otro límite de transferencia","Espera a que terminen las transferencias o se recarguen sus presupuestos de velocidad antes de reintentar"),
            crate::scheduler::SchedulerError::OutstandingLeases => Problem::new("rate_scope_in_use","El trabajo conserva un lector activo","Espera a que termine la operación anterior antes de reintentar"),
            crate::scheduler::SchedulerError::QueueMissing => queue_missing(),
            _ => worker_failed(),
        })
    }

    async fn run_ranges(
        &self,
        request: &TransferRequest,
        cancel: &CancellationToken,
        progress: &watch::Sender<Progress>,
        identity: ObservedRepresentation,
        saved: Vec<BlockRecord>,
        budget: RangeBudget,
    ) -> Result<Attempt, Problem> {
        let total = identity.metadata.total;
        let (writer, restored) = match SegmentWriter::start(
            request,
            identity.clone(),
            saved,
            cancel.clone(),
            #[cfg(test)]
            self.io_fault.clone(),
        )
        .await
        {
            Ok(writer) => writer,
            Err(problem) if problem.code == "preparation_cancelled" && cancel.is_cancelled() => {
                return Ok(Attempt::Finished(cancelled_before_start(
                    request.resume.as_ref(),
                )));
            }
            Err(problem) => return Err(problem),
        };
        let internal_cancel = cancel.child_token();
        let mut tasks = JoinSet::new();
        let counters = Arc::new(Counters::for_size(total));
        let work=async {
        let mut ledger = RangeLedger::new(total,request.generation).map_err(|_|scheduler_problem())?;
        ledger.restore_verified_blocks(&restored).map_err(|_|scheduler_problem())?;
        let restored_bytes = ledger.durable_bytes();
        let mut policy = AdaptivePolicy::new(request.policy.max_streams).map_err(|_|scheduler_problem())?;
        let manual = request.policy.mode != TransferMode::Auto;
        let mut desired = if request.policy.mode == TransferMode::Sequential {1} else if manual {request.policy.max_streams} else {1};
        let mut interval = tokio::time::interval(Duration::from_millis(250));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // Publish byte counts independently of the adaptive policy clock.
        let mut progress_tick = tokio::time::interval(Duration::from_millis(125));
        progress_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let publish_progress = || {
            let received = restored_bytes.saturating_add(counters.received.load(Ordering::Relaxed));
            progress.send_replace(Progress { received: received.min(total), total: Some(total) });
        };
        let mut window = Instant::now();
        let mut previous_received = 0;
        let mut failed = None;
        let mut retries = 0;
        let mut sampled_retries = 0;
        let mut throttled = false;
        progress.send_replace(Progress { received:ledger.durable_bytes(),total:Some(total) });
        loop {
            while !internal_cancel.is_cancelled() && tasks.len() < usize::from(desired) {
                let Some(lease) = ledger.lease_next().map_err(|_|scheduler_problem())? else { break; };
                let engine = self.clone();
                let representation = identity.clone();
                let sender = writer.sender.clone();
                let token = internal_cancel.clone();
                let mut budget = budget.clone();
                let counters=counters.clone();
                budget.admission.streams = 1;
                budget.admission.writers = 0;
                budget.admission.buffers = 1;
                tasks.spawn(async move { engine.fetch_range(lease,representation,sender,budget,token,counters).await });
            }
            if tasks.is_empty() { break; }
            tokio::select! {
                joined = tasks.join_next() => {
                    match joined {
                        Some(Ok(done)) => {
                            throttled |= done.throttled;
                            ledger.acknowledge_barrier(done.lease,&done.confirmed).map_err(|_|scheduler_problem())?;
                            if let Some(problem) = done.error {
                                retries += 1;
                                if retries < 3 && matches!(problem.code.as_str(),"body_incomplete"|"body_timeout"|"header_timeout"|"connection_failed") && !internal_cancel.is_cancelled() {
                                    desired = 1;
                                    tokio::select!{biased; _=internal_cancel.cancelled()=>(), _=tokio::time::sleep(Duration::from_secs(u64::from(retries)))=>()};
                                } else if !internal_cancel.is_cancelled() {
                                    failed = Some(problem); internal_cancel.cancel();
                                }
                            }
                        }
                        Some(Err(_)) => { failed = Some(worker_failed()); internal_cancel.cancel(); },
                        None => (),
                    }
                    publish_progress();
                }
                _ = progress_tick.tick() => publish_progress(),
                _ = interval.tick() => {
                    if let Some(metrics) = &request.metrics { metrics.send_modify(|value| value.active_streams = counters.active.load(Ordering::Relaxed) as u16); }
                    let elapsed = window.elapsed();
                    if elapsed >= Duration::from_secs(2) {
                        let received=counters.received.load(Ordering::Relaxed);
                        // Per-block high-water counters exclude repeated partial
                        // payload; only errors in this window reset exploration.
                        let (sampled_at, writer_wait) = counters.writer_pressure.sample();
                        let elapsed = sampled_at.duration_since(window);
                        let unique = received.saturating_sub(previous_received);
                        let window_errors = retries - sampled_retries;
                        let limits = self.limits.lock().map_err(|_|worker_failed())?.clone();
                        let ceiling = request.policy.max_streams.min(limits.host_streams).min(limits.global_streams);
                        let decision = policy.observe(AdaptiveSample {elapsed,unique_bytes:unique,remaining_bytes:total-ledger.durable_bytes(),errors:window_errors,disk_backpressure:writer_wait.sustained(elapsed),throttled:counters.throttled.swap(false,Ordering::Relaxed)||throttled||self.limiter.is_waiting(ScopeKey(request.id)),available_streams:ceiling});
                        if !manual { desired = decision.streams; } else { desired = ceiling.max(1); }
                        if let Some(metrics) = &request.metrics { metrics.send_replace(TransferMetrics {useful_bytes_per_second:decision.useful_bytes_per_second,eta_seconds:(decision.useful_bytes_per_second>0).then(||(total-ledger.durable_bytes()).div_ceil(decision.useful_bytes_per_second)),active_streams:counters.active.load(Ordering::Relaxed) as u16,reason:if manual{"manual_ceiling".into()}else{format!("{:?}",decision.reason)}}); }
                        #[cfg(all(target_os="linux",feature="payload-fixtures"))]
                        crate::payload_fixture::WriterWindow {
                            job: request.id,
                            elapsed,
                            blocked: writer_wait.blocked,
                            longest: writer_wait.longest_completed,
                            waits_started: writer_wait.started,
                            useful_bytes: unique,
                            retries: window_errors,
                            active: counters.active.load(Ordering::Relaxed),
                            desired,
                        }.record();
                        previous_received = received; sampled_retries = retries; window = sampled_at; throttled=false;
                    }
                }
            }
        }
        if let Some(problem)=failed{return Err(problem);}
        if !cancel.is_cancelled()&&!ledger.complete(){return Err(body_problem());}
        Ok::<(),Problem>(())
        }.await;
        if work.is_err() {
            internal_cancel.cancel();
        }
        while tasks.join_next().await.is_some() {}
        // All producers have joined. Closing the sole writer's queue is the
        // final write/sync/commit/handle-close barrier even on cancellation.
        let written = writer.finish().await?;
        work?;
        let cancelled = cancel.is_cancelled();
        Ok(Attempt::Finished(TransferOutcome {
            received: written.received,
            total: Some(total),
            local_sha256: written.local_sha256,
            cancelled,
            representation: Some(identity),
            checkpoint: Some(written.checkpoint),
        }))
    }

    async fn fetch_range(
        &self,
        lease: RangeLease,
        identity: ObservedRepresentation,
        sender: mpsc::Sender<DiskMessage>,
        budget: RangeBudget,
        cancel: CancellationToken,
        counters: Arc<Counters>,
    ) -> RangeFinished {
        let mut throttled = false;
        let permit = self.budget.acquire(budget.admission, &cancel).await;
        let active = permit.is_ok().then(|| {
            counters.active.fetch_add(1, Ordering::Relaxed);
            ActiveStream(counters.clone())
        });
        let transfer = async {
            if permit.is_err(){return Err(scheduler_problem());}
            let range=lease.range();
            let Some(response)=self.open_http_headers(Url::parse(&identity.resource_url).map_err(|_|invalid_url())?,Some(&identity),Some((range.start(),Some(range.end()))),&cancel,Some(&counters.throttled),None).await?else{return Ok(());};
            if response.url().as_str()!=identity.resource_url {return Err(representation_changed());}
            identity.metadata.validate_range_response(range.start(),range.end(),response.status(),response.headers())?;
            let mut reader=StreamReader::new(response.response.bytes_stream().map_err(io::Error::other));
            let mut offset=range.start();
            loop {
                let mut buffer=new_buffer();
                let count=tokio::select! {biased; _=cancel.cancelled()=>return Ok(()), result=timeout(self.timeouts.stall,reader.read(&mut buffer))=>result.map_err(|_|body_timeout())?.map_err(body_read_problem)?};
                if count==0 { if offset!=range.end(){return Err(body_problem());} break; }
                let next=offset.checked_add(count as u64).filter(|end| *end<=range.end()).ok_or_else(body_problem)?;
                buffer.truncate(count);
                let wait=budget.rate_scope.charge(count as u32,&cancel).await.map_err(|error|match error {
                    crate::scheduler::SchedulerError::QueueMissing=>queue_missing(), _=>scheduler_problem()
                })?;
                throttled |= wait.throttled;
                if wait.throttled{counters.throttled.store(true,Ordering::Relaxed);}
                if cancel.is_cancelled() {
                    return Ok(());
                }
                let data = DiskMessage::Data { lease, offset, bytes: buffer };
                match sender.try_send(data) {
                    Ok(()) => (),
                    Err(mpsc::error::TrySendError::Closed(_)) => return Err(worker_failed()),
                    Err(mpsc::error::TrySendError::Full(data)) => {
                        let _wait = counters.writer_pressure.waiting();
                        tokio::select! {
                            biased;
                            _ = cancel.cancelled() => return Ok(()),
                            result = sender.send(data) => result.map_err(|_| worker_failed())?,
                        }
                    }
                }
                budget.rate_scope.retransmitted(counters.add_novel(offset,count));
                offset=next;
            }
            Ok(())
        }.await;
        // Keep ownership until every queued byte for this lease has drained.
        let (ack, barrier) = oneshot::channel();
        let barrier_result = if sender
            .send(DiskMessage::Barrier { lease, ack })
            .await
            .is_ok()
        {
            barrier
                .await
                .map_err(|_| worker_failed())
                .and_then(|result| result)
        } else {
            Err(worker_failed())
        };
        drop(active);
        drop(permit);
        let (confirmed, error) = match barrier_result {
            Ok(blocks) => (blocks, transfer.err()),
            Err(problem) => (Vec::new(), Some(problem)),
        };
        RangeFinished {
            lease,
            confirmed,
            error,
            throttled,
        }
    }
}

#[derive(Clone)]
struct RangeBudget {
    admission: AdmissionRequest,
    rate_scope: Arc<PayloadBody>,
}

struct RangeFinished {
    lease: RangeLease,
    confirmed: Vec<ByteRange>,
    error: Option<Problem>,
    throttled: bool,
}
#[derive(Default)]
struct Counters {
    seen: Vec<std::sync::atomic::AtomicU32>,
    active: AtomicU64,
    received: AtomicU64,
    throttled: AtomicBool,
    writer_pressure: writer_pressure::WriterPressure,
}
impl Counters {
    fn for_size(total: u64) -> Self {
        Self {
            seen: (0..total.div_ceil(BLOCK_BYTES))
                .map(|_| std::sync::atomic::AtomicU32::new(0))
                .collect(),
            ..Self::default()
        }
    }
    fn add_novel(&self, mut offset: u64, mut count: usize) -> u64 {
        let mut repeated = 0;
        while count > 0 {
            let index = (offset / BLOCK_BYTES) as usize;
            let start = offset % BLOCK_BYTES;
            let length = (count as u64).min(BLOCK_BYTES - start);
            let end = (start + length) as u32;
            let previous = self.seen[index].fetch_max(end, Ordering::Relaxed);
            repeated += length - u64::from(end.saturating_sub(previous)).min(length);
            self.received
                .fetch_add(u64::from(end.saturating_sub(previous)), Ordering::Relaxed);
            offset += length;
            count -= length as usize;
        }
        repeated
    }
}
struct ActiveStream(Arc<Counters>);
impl Drop for ActiveStream {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod accounting_tests {
    use super::*;
    #[test]
    fn retried_prefixes_and_buffers_crossing_blocks_count_only_new_payload() {
        let counters = Counters::for_size(2 * BLOCK_BYTES);
        counters.add_novel(0, (BLOCK_BYTES - 32) as usize);
        counters.add_novel(BLOCK_BYTES - 32, 64);
        assert_eq!(counters.received.load(Ordering::Relaxed), BLOCK_BYTES + 32);
        counters.add_novel(0, 128 * 1024);
        counters.add_novel(BLOCK_BYTES - 32, 64);
        assert_eq!(counters.received.load(Ordering::Relaxed), BLOCK_BYTES + 32);
        counters.add_novel(BLOCK_BYTES + 32, 16);
        assert_eq!(counters.received.load(Ordering::Relaxed), BLOCK_BYTES + 48);
    }
}
enum DiskMessage {
    Data {
        lease: RangeLease,
        offset: u64,
        bytes: PayloadBuffer,
    },
    Barrier {
        lease: RangeLease,
        ack: oneshot::Sender<Result<Vec<ByteRange>, Problem>>,
    },
}
struct SegmentWriter {
    sender: mpsc::Sender<DiskMessage>,
    done: oneshot::Receiver<Result<Written, Problem>>,
}
struct PartialBlock {
    next: u64,
    hasher: Sha256,
    confirmed: Vec<ByteRange>,
}
struct DiskState {
    file: File,
    identity: LocalFileIdentity,
    representation: ObservedRepresentation,
    coverage: u64,
    complete: Vec<bool>,
    generation: u64,
    recovery_generation: Option<u64>,
    sink: CheckpointSink,
    partials: HashMap<u64, PartialBlock>,
    #[cfg(test)]
    io_fault: Option<Arc<io_fault::IoFault>>,
}

impl SegmentWriter {
    async fn start(
        request: &TransferRequest,
        identity: ObservedRepresentation,
        saved: Vec<BlockRecord>,
        cancel: CancellationToken,
        #[cfg(test)] io_fault: Option<Arc<io_fault::IoFault>>,
    ) -> Result<(Self, Vec<ByteRange>), Problem> {
        let request = request.clone();
        let (sender, mut receiver) = mpsc::channel(WRITE_QUEUE_BUFFERS);
        let (ready_sender, ready) = oneshot::channel::<Result<Vec<ByteRange>, Problem>>();
        let (done_sender, done) = oneshot::channel();
        std::thread::Builder::new()
            .name(format!(
                "liquid-ranges-{}-{}",
                request.id, request.generation
            ))
            .spawn(move || {
                let result = (|| {
                    let (mut state, restored) = DiskState::prepare(
                        &request,
                        identity,
                        saved,
                        &cancel,
                        #[cfg(test)]
                        io_fault,
                    )?;
                    let _ = ready_sender.send(Ok(restored));
                    while let Some(message) = receiver.blocking_recv() {
                        match message {
                            DiskMessage::Data {
                                lease,
                                offset,
                                bytes,
                            } => {
                                #[cfg(all(target_os = "linux", feature = "payload-fixtures"))]
                                crate::payload_fixture::writer_delay();
                                state.write(lease, offset, &bytes)?
                            }
                            DiskMessage::Barrier { lease, ack } => {
                                let blocks = state
                                    .partials
                                    .remove(&lease.range().start())
                                    .map(|partial| partial.confirmed)
                                    .unwrap_or_default();
                                let _ = ack.send(Ok(blocks));
                            }
                        }
                    }
                    sync_segment_file(
                        &state.file,
                        state.coverage,
                        #[cfg(test)]
                        state.io_fault.as_deref(),
                    )
                    .map_err(disk_problem)?;
                    let hash = if state.coverage == state.representation.metadata.total {
                        state.file.set_len(state.coverage).map_err(disk_problem)?;
                        state.file.seek(SeekFrom::Start(0)).map_err(disk_problem)?;
                        let mut hasher = Sha256::new();
                        let mut buffer = [0_u8; BUFFER_BYTES];
                        let mut left = state.coverage;
                        while left > 0 {
                            if cancel.is_cancelled() {
                                break;
                            }
                            let count = left.min(BUFFER_BYTES as u64) as usize;
                            state
                                .file
                                .read_exact(&mut buffer[..count])
                                .map_err(disk_problem)?;
                            hasher.update(&buffer[..count]);
                            left -= count as u64;
                        }
                        if left == 0 {
                            digest_hex(hasher)
                        } else {
                            digest_hex(Sha256::new())
                        }
                    } else {
                        digest_hex(Sha256::new())
                    };
                    let point = state.point(hash.clone());
                    state.sink.commit_blocks(point.clone(), Vec::new(), false)?;
                    let received = state.coverage;
                    drop(state);
                    Ok(Written {
                        decryptor: None,
                        received,
                        local_sha256: hash,
                        checkpoint: point,
                    })
                })();
                drop(receiver);
                let _ = done_sender.send(result);
            })
            .map_err(|_| worker_failed())?;
        match ready.await {
            Ok(Ok(restored)) => Ok((Self { sender, done }, restored)),
            _ => {
                drop(sender);
                match done.await {
                    Ok(Err(problem)) => Err(problem),
                    _ => Err(worker_failed()),
                }
            }
        }
    }
    async fn finish(self) -> Result<Written, Problem> {
        drop(self.sender);
        self.done.await.map_err(|_| worker_failed())?
    }
}

impl DiskState {
    fn prepare(
        request: &TransferRequest,
        representation: ObservedRepresentation,
        saved: Vec<BlockRecord>,
        cancel: &CancellationToken,
        #[cfg(test)] io_fault: Option<Arc<io_fault::IoFault>>,
    ) -> Result<(Self, Vec<ByteRange>), Problem> {
        check_preparation_cancel(cancel)?;
        let mut file = if request.resume.is_some() {
            open_existing_for_resume(&request.temporary)?
        } else {
            let mut options = OpenOptions::new();
            options.read(true).write(true).create_new(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
                options.share_mode(FILE_SHARE_READ);
            }
            options.open(&request.temporary).map_err(disk_problem)?
        };
        let identity = file_identity::identify(&file).map_err(disk_problem)?;
        if request
            .resume
            .as_ref()
            .is_some_and(|point| point.file_identity != identity)
        {
            return Err(Problem::new(
                "temporary_identity_changed",
                "El temporal fue sustituido",
                "Conserva los archivos y reinicia",
            ));
        }
        let total = representation.metadata.total;
        let length = file.metadata().map_err(disk_problem)?.len();
        let mut valid = Vec::new();
        let mut buffer = [0_u8; BUFFER_BYTES];
        for block in saved {
            check_preparation_cancel(cancel)?;
            if !block.valid_for(total) {
                return Err(invalid_checkpoint());
            }
            if block.offset() + u64::from(block.length) > length {
                continue;
            }
            file.seek(SeekFrom::Start(block.offset()))
                .map_err(disk_problem)?;
            let mut left = u64::from(block.length);
            let mut hash = Sha256::new();
            while left > 0 {
                check_preparation_cancel(cancel)?;
                let count = left.min(BUFFER_BYTES as u64) as usize;
                file.read_exact(&mut buffer[..count])
                    .map_err(disk_problem)?;
                hash.update(&buffer[..count]);
                left -= count as u64;
            }
            if digest_hex(hash) == block.sha256 {
                valid.push(block);
            }
        }
        // All old blocks have now been checked on this same handle. A missing
        // or corrupt block becomes pending; a different file identity never does.
        check_preparation_cancel(cancel)?;
        if length > total {
            file.set_len(total).map_err(disk_problem)?;
        }
        sync_segment_file(
            &file,
            0,
            #[cfg(test)]
            io_fault.as_deref(),
        )
        .map_err(disk_problem)?;
        if request.resume.is_none() {
            sync_parent(&request.temporary)?;
        }
        let mut state = Self {
            file,
            identity,
            representation,
            coverage: 0,
            complete: vec![false; total.div_ceil(BLOCK_BYTES) as usize],
            generation: request.generation,
            recovery_generation: request
                .resume
                .as_ref()
                .and_then(|point| point.recovery_generation.or(point.ledger_generation)),
            sink: request.checkpoints.clone().ok_or_else(invalid_checkpoint)?,
            partials: HashMap::new(),
            #[cfg(test)]
            io_fault,
        };
        check_preparation_cancel(cancel)?;
        state
            .sink
            .commit_blocks(state.point(digest_hex(Sha256::new())), Vec::new(), true)?;
        let mut restored = Vec::new();
        for page in valid.chunks(2) {
            // Once reset is committed, cancellation must return the NEW partial
            // ledger with its recovery source, never the prior checkpoint.
            if cancel.is_cancelled() {
                return Ok((state, restored));
            }
            for block in page {
                state.coverage += u64::from(block.length);
                state.complete[block.index as usize] = true;
                restored.push(
                    ByteRange::new(block.offset(), block.offset() + u64::from(block.length))
                        .map_err(|_| scheduler_problem())?,
                );
            }
            state.sink.commit_blocks(
                state.point(digest_hex(Sha256::new())),
                page.to_vec(),
                false,
            )?;
            #[cfg(test)]
            if let Some(fault) = &state.io_fault {
                fault
                    .after_replay_commit(state.coverage)
                    .map_err(disk_problem)?;
            }
        }
        if cancel.is_cancelled() {
            return Ok((state, restored));
        }
        // Only now is the new ledger a complete account of every valid source
        // block. Until this commit, restarts revalidate the preserved source.
        if state.recovery_generation.take().is_some() {
            state
                .sink
                .commit_blocks(state.point(digest_hex(Sha256::new())), Vec::new(), false)?;
        }
        Ok((state, restored))
    }
    fn point(&self, hash: String) -> Checkpoint {
        Checkpoint {
            segmented: true,
            ledger_generation: Some(self.generation),
            recovery_generation: self.recovery_generation,
            file_identity: self.identity.clone(),
            durable_bytes: self.coverage,
            prefix_sha256: hash,
            representation: Some(self.representation.clone()),
        }
    }
    fn write(&mut self, lease: RangeLease, offset: u64, bytes: &[u8]) -> Result<(), Problem> {
        if lease.generation() != self.generation {
            return Err(invalid_checkpoint());
        }
        let range = lease.range();
        if offset < range.start()
            || offset
                .checked_add(bytes.len() as u64)
                .is_none_or(|end| end > range.end())
        {
            return Err(body_problem());
        }
        let partial = self
            .partials
            .entry(range.start())
            .or_insert_with(|| PartialBlock {
                next: range.start(),
                hasher: Sha256::new(),
                confirmed: Vec::new(),
            });
        if partial.next != offset {
            return Err(body_problem());
        }
        let mut consumed = 0;
        while consumed < bytes.len() {
            let index = (partial.next / BLOCK_BYTES) as usize;
            if self.complete[index] {
                return Err(invalid_checkpoint());
            }
            let end = ((index as u64 + 1) * BLOCK_BYTES).min(self.representation.metadata.total);
            let count = (bytes.len() - consumed).min((end - partial.next) as usize);
            write_segment_file(
                &self.file,
                partial.next,
                &bytes[consumed..consumed + count],
                #[cfg(test)]
                self.io_fault.as_deref(),
            )
            .map_err(disk_problem)?;
            partial.hasher.update(&bytes[consumed..consumed + count]);
            partial.next += count as u64;
            consumed += count;
            if partial.next == end {
                sync_segment_file(
                    &self.file,
                    end,
                    #[cfg(test)]
                    self.io_fault.as_deref(),
                )
                .map_err(disk_problem)?;
                let block = BlockRecord {
                    index: index as u32,
                    length: (end - index as u64 * BLOCK_BYTES) as u32,
                    sha256: digest_hex(std::mem::take(&mut partial.hasher)),
                };
                self.coverage += u64::from(block.length);
                let point = Checkpoint {
                    segmented: true,
                    ledger_generation: Some(self.generation),
                    recovery_generation: self.recovery_generation,
                    file_identity: self.identity.clone(),
                    durable_bytes: self.coverage,
                    prefix_sha256: digest_hex(Sha256::new()),
                    representation: Some(self.representation.clone()),
                };
                self.sink.commit_blocks(point, vec![block], false)?;
                self.complete[index] = true;
                partial.confirmed.push(
                    ByteRange::new(index as u64 * BLOCK_BYTES, end)
                        .map_err(|_| scheduler_problem())?,
                );
            }
        }
        Ok(())
    }
}

fn write_segment_file(
    file: &File,
    offset: u64,
    bytes: &[u8],
    #[cfg(test)] fault: Option<&io_fault::IoFault>,
) -> io::Result<()> {
    #[cfg(test)]
    if let Some(fault) = fault {
        return fault.write_with(offset, bytes, |offset, bytes| {
            write_positioned(file, offset, bytes)
        });
    }
    write_positioned(file, offset, bytes)
}

fn sync_segment_file(
    file: &File,
    position: u64,
    #[cfg(test)] fault: Option<&io_fault::IoFault>,
) -> io::Result<()> {
    #[cfg(test)]
    if let Some(fault) = fault {
        return fault.sync_all(file, position);
    }
    #[cfg(not(test))]
    let _ = position;
    file.sync_all()
}

fn write_positioned(file: &File, mut offset: u64, mut bytes: &[u8]) -> io::Result<()> {
    while !bytes.is_empty() {
        #[cfg(windows)]
        let written = {
            use std::os::windows::fs::FileExt;
            file.seek_write(bytes, offset)
        };
        #[cfg(unix)]
        let written = {
            use std::os::unix::fs::FileExt;
            file.write_at(bytes, offset)
        };
        let count = match written {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        offset = offset
            .checked_add(count as u64)
            .ok_or_else(|| io::Error::other("file offset overflow"))?;
        bytes = &bytes[count..];
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/support/segmented_fixture.rs"]
mod writer_fixture;

#[cfg(test)]
mod writer_fault_tests {
    use super::*;
    use crate::{service::Service, store::Store};
    use liquid_protocol::{Command, Job, JobState, Reply};
    use writer_fixture::{Fixture, payload};

    fn job(reply: Reply) -> Job {
        match reply {
            Reply::Job(job) => job,
            other => panic!("expected job: {other:?}"),
        }
    }
    fn engine(fault: Option<Arc<io_fault::IoFault>>) -> Engine {
        let mut engine = Engine::build(Timeouts::default(), true).unwrap();
        engine.io_fault = fault;
        engine
    }
    async fn add(service: &Service, fixture: &Fixture, destination: &Path) -> Job {
        job(service
            .call(Command::Add {
                start_mode: liquid_protocol::StartMode::Immediate,
                policy: TransferPolicy {
                    mode: TransferMode::Manual,
                    max_streams: 2,
                    bytes_per_second: None,
                },
                url: fixture.url.clone(),
                destination: destination.to_owned(),
                idempotency_key: Uuid::new_v4(),
                expected_sha256: None,
            })
            .await)
    }
    async fn state(service: &Service, id: Uuid, expected: JobState) -> Job {
        timeout(Duration::from_secs(20), async {
            loop {
                let current = job(service.call(Command::Inspect { id }).await);
                if current.state == expected {
                    return current;
                }
                assert_ne!(current.state, JobState::Completed, "unexpected publication");
                if expected != JobState::Failed {
                    assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap()
    }
    fn exclusive(path: &Path) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.read(true).write(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(0);
        }
        options.open(path)
    }

    #[tokio::test]
    async fn positioned_partial_write_and_sync_failure_never_credit_the_failed_block() {
        let total = 4 * BLOCK_BYTES;
        for (fault, physical_size, code) in [
            (
                io_fault::IoFault::partial_write(3 * BLOCK_BYTES + 17),
                3 * BLOCK_BYTES + 17,
                "disk_full",
            ),
            (
                io_fault::IoFault::sync(4 * BLOCK_BYTES),
                4 * BLOCK_BYTES,
                "disk_worker_failed",
            ),
        ] {
            // Range 0 remains on the server. Only the out-of-order range8..16M
            // reaches the positioned writer, making the fault boundary exact.
            let fixture = Fixture::start(total, 0, true).await;
            let dir = tempfile::tempdir().unwrap();
            let db = dir.path().join("state.sqlite");
            let destination = dir.path().join("result.bin");
            let store = Store::open(&db).unwrap();
            let (service, task) =
                Service::start_with_engine(store.clone(), engine(Some(fault.clone())))
                    .await
                    .unwrap();
            let added = add(&service, &fixture, &destination).await;
            timeout(Duration::from_secs(10), fault.reached())
                .await
                .unwrap();
            let failed = state(&service, added.id, JobState::Failed).await;
            assert_eq!(failed.problem.as_ref().unwrap().code, code);
            assert_eq!(failed.durable_bytes, BLOCK_BYTES);
            assert!(!destination.exists());
            let record = store.load().await.unwrap().0.remove(0);
            let blocks = store
                .blocks_page(added.id, failed.generation, None)
                .await
                .unwrap();
            assert_eq!(
                blocks.iter().map(|block| block.index).collect::<Vec<_>>(),
                [2]
            );
            assert_eq!(
                std::fs::metadata(&record.temporary).unwrap().len(),
                physical_size
            );
            let (_, _, events) = store.events(0).await.unwrap();
            assert!(
                events
                    .iter()
                    .all(
                        |event| event.job().expect("job event").state != JobState::Completed
                            && event.job().expect("job event").durable_bytes <= BLOCK_BYTES
                    )
            );
            // Failed must follow file closure. Corrupt only the unconfirmed
            // block: recovery must request it again, never adopt its tail.
            let mut file = exclusive(&record.temporary).unwrap();
            file.seek(SeekFrom::Start(3 * BLOCK_BYTES + 3)).unwrap();
            file.write_all(&[payload(3 * BLOCK_BYTES + 3, 1)[0] ^ 0xff])
                .unwrap();
            file.sync_all().unwrap();
            drop(file);
            service.call(Command::Shutdown).await;
            timeout(Duration::from_secs(10), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            drop(service);
            store.close().await.unwrap();
            fixture.hold_first.store(false, Ordering::SeqCst);
            fixture.release.notify_waiters();
            let previous = fixture.requests.lock().unwrap().len();
            let store = Store::open(&db).unwrap();
            let (service, task) = Service::start_with_engine(store.clone(), engine(None))
                .await
                .unwrap();
            let current = job(service.call(Command::Inspect { id: added.id }).await);
            job(service
                .call(Command::Resume {
                    id: added.id,
                    expected_revision: Some(current.revision),
                })
                .await);
            let completed = state(&service, added.id, JobState::Completed).await;
            assert_eq!(completed.generation, failed.generation + 1);
            assert_eq!(
                std::fs::read(&destination).unwrap(),
                payload(0, total as usize)
            );
            {
                let requests = fixture.requests.lock().unwrap();
                let mut ranges = requests[previous + 1..]
                    .iter()
                    .map(|request| (request.start.unwrap(), request.end.unwrap() + 1))
                    .collect::<Vec<_>>();
                ranges.sort_unstable();
                assert_eq!(
                    ranges,
                    [(0, 2 * BLOCK_BYTES), (3 * BLOCK_BYTES, 4 * BLOCK_BYTES)]
                );
                assert!(requests[previous + 1..].iter().all(|request| {
                    request
                        .raw
                        .to_ascii_lowercase()
                        .contains("if-range: \"fixture-v1\"\r\n")
                }));
            }
            assert!(fixture.peak.load(Ordering::SeqCst) <= 4);
            service.call(Command::Shutdown).await;
            timeout(Duration::from_secs(10), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            store.close().await.unwrap();
        }
    }

    #[tokio::test]
    async fn initial_segment_sync_failure_creates_no_checkpoint_or_ledger_coverage() {
        let fixture = Fixture::start(4 * BLOCK_BYTES, 0, false).await;
        let dir = tempfile::tempdir().unwrap();
        let destination = dir.path().join("result.bin");
        let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
        let (service, task) =
            Service::start_with_engine(store.clone(), engine(Some(io_fault::IoFault::sync(0))))
                .await
                .unwrap();
        let added = add(&service, &fixture, &destination).await;
        let failed = state(&service, added.id, JobState::Failed).await;
        assert_eq!(failed.durable_bytes, 0);
        assert!(!failed.resumable);
        assert!(!destination.exists());
        let record = store.load().await.unwrap().0.remove(0);
        assert!(record.checkpoint.is_none());
        assert!(
            store
                .blocks_page(added.id, failed.generation, None)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(std::fs::metadata(&record.temporary).unwrap().len(), 0);
        drop(exclusive(&record.temporary).unwrap());
        assert_eq!(fixture.requests.lock().unwrap().len(), 1);
        service.call(Command::Shutdown).await;
        timeout(Duration::from_secs(10), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        store.close().await.unwrap();
    }

    #[tokio::test]
    async fn pause_and_cancel_wait_for_an_in_progress_positioned_write() {
        for cancel in [false, true] {
            let total = 4 * BLOCK_BYTES;
            let fixture = Fixture::start(total, 0, true).await;
            let dir = tempfile::tempdir().unwrap();
            let destination = dir.path().join("result.bin");
            let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
            let (fault, release) = io_fault::IoFault::blocked_write(3 * BLOCK_BYTES + 17);
            let (service, task) =
                Service::start_with_engine(store.clone(), engine(Some(fault.clone())))
                    .await
                    .unwrap();
            let added = add(&service, &fixture, &destination).await;
            timeout(Duration::from_secs(10), fault.reached())
                .await
                .unwrap();
            let command = if cancel {
                Command::Cancel {
                    id: added.id,
                    expected_revision: None,
                }
            } else {
                Command::Pause {
                    id: added.id,
                    expected_revision: None,
                }
            };
            let pending = job(service.call(command).await);
            let pending_state = if cancel {
                JobState::Cancelling
            } else {
                JobState::Pausing
            };
            let final_state = if cancel {
                JobState::Cancelled
            } else {
                JobState::Paused
            };
            assert_eq!(pending.state, pending_state);
            tokio::time::sleep(Duration::from_millis(50)).await;
            let blocked = job(service.call(Command::Inspect { id: added.id }).await);
            assert_eq!(blocked.state, pending_state);
            assert_eq!(blocked.durable_bytes, BLOCK_BYTES);
            assert!(matches!(
                service
                    .call(Command::Resume {
                        id: added.id,
                        expected_revision: None
                    })
                    .await,
                Reply::Error(_)
            ));
            let record = store.load().await.unwrap().0.remove(0);
            assert_eq!(
                std::fs::metadata(&record.temporary).unwrap().len(),
                3 * BLOCK_BYTES + 17
            );
            assert!(!destination.exists());
            #[cfg(windows)]
            assert!(exclusive(&record.temporary).is_err());
            let (_, _, events) = store.events(0).await.unwrap();
            assert!(
                events
                    .iter()
                    .all(|event| event.job().expect("job event").state != final_state
                        && event.job().expect("job event").state != JobState::Completed)
            );
            release.send(()).unwrap();
            let stopped = state(&service, added.id, final_state).await;
            assert_eq!(stopped.generation, pending.generation);
            assert_eq!(stopped.durable_bytes, BLOCK_BYTES);
            assert_eq!(stopped.received, stopped.durable_bytes);
            drop(exclusive(&record.temporary).unwrap());
            assert!(!destination.exists());
            let length = std::fs::metadata(&record.temporary).unwrap().len();
            assert!(length > 3 * BLOCK_BYTES);
            assert!(length <= 3 * BLOCK_BYTES + 4 * BUFFER_BYTES as u64);
            assert_eq!(
                store
                    .blocks_page(added.id, stopped.generation, None)
                    .await
                    .unwrap()
                    .iter()
                    .map(|block| block.index)
                    .collect::<Vec<_>>(),
                [2]
            );
            if !cancel {
                fixture.hold_first.store(false, Ordering::SeqCst);
                fixture.release.notify_waiters();
                job(service
                    .call(Command::Resume {
                        id: added.id,
                        expected_revision: Some(stopped.revision),
                    })
                    .await);
                let completed = state(&service, added.id, JobState::Completed).await;
                assert_eq!(completed.generation, stopped.generation + 1);
                assert_eq!(
                    std::fs::read(&destination).unwrap(),
                    payload(0, total as usize)
                );
            }
            service.call(Command::Shutdown).await;
            timeout(Duration::from_secs(10), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            store.close().await.unwrap();
        }
    }

    #[tokio::test]
    async fn pause_between_replay_pages_preserves_the_new_checkpoint_and_original_source() {
        let total = 6 * BLOCK_BYTES;
        let fixture = Fixture::start(total, 0, true).await;
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("state.sqlite");
        let destination = dir.path().join("result.bin");
        let store = Store::open(&db).unwrap();
        let (service, task) = Service::start_with_engine(store.clone(), engine(None))
            .await
            .unwrap();
        let added = add(&service, &fixture, &destination).await;
        timeout(Duration::from_secs(15), async {
            loop {
                let current = job(service.call(Command::Inspect { id: added.id }).await);
                assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
                if current.durable_bytes == 4 * BLOCK_BYTES {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        job(service
            .call(Command::Pause {
                id: added.id,
                expected_revision: None,
            })
            .await);
        let initial = state(&service, added.id, JobState::Paused).await;
        assert_eq!(initial.durable_bytes, 4 * BLOCK_BYTES);
        service.call(Command::Shutdown).await;
        timeout(Duration::from_secs(10), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        drop(service);
        store.close().await.unwrap();
        fixture.hold_first.store(false, Ordering::SeqCst);
        fixture.release.notify_waiters();
        let store = Store::open(&db).unwrap();
        let (fault, release) = io_fault::IoFault::replay_after(2 * BLOCK_BYTES);
        let (service, task) =
            Service::start_with_engine(store.clone(), engine(Some(fault.clone())))
                .await
                .unwrap();
        let current = job(service.call(Command::Inspect { id: added.id }).await);
        job(service
            .call(Command::Resume {
                id: added.id,
                expected_revision: Some(current.revision),
            })
            .await);
        timeout(Duration::from_secs(10), fault.reached())
            .await
            .unwrap();
        let pending = job(service
            .call(Command::Pause {
                id: added.id,
                expected_revision: None,
            })
            .await);
        assert_eq!(pending.state, JobState::Pausing);
        let record = store.load().await.unwrap().0.remove(0);
        let point = record.checkpoint.as_ref().unwrap();
        assert_eq!(point.ledger_generation, Some(initial.generation + 1));
        assert_eq!(point.recovery_generation, Some(initial.generation));
        assert_eq!(point.durable_bytes, 2 * BLOCK_BYTES);
        #[cfg(windows)]
        assert!(exclusive(&record.temporary).is_err());
        release.send(()).unwrap();
        let paused = state(&service, added.id, JobState::Paused).await;
        assert_eq!(paused.generation, initial.generation + 1);
        assert_eq!(paused.durable_bytes, 2 * BLOCK_BYTES);
        assert_eq!(paused.received, paused.durable_bytes);
        assert!(!destination.exists());
        drop(exclusive(&record.temporary).unwrap());
        assert_eq!(
            store
                .blocks_page(added.id, initial.generation, None)
                .await
                .unwrap()
                .len(),
            4
        );
        assert_eq!(
            store
                .blocks_page(added.id, paused.generation, None)
                .await
                .unwrap()
                .len(),
            2
        );
        let previous = fixture.requests.lock().unwrap().len();
        job(service
            .call(Command::Resume {
                id: added.id,
                expected_revision: Some(paused.revision),
            })
            .await);
        let completed = state(&service, added.id, JobState::Completed).await;
        assert_eq!(completed.generation, paused.generation + 1);
        assert_eq!(
            std::fs::read(&destination).unwrap(),
            payload(0, total as usize)
        );
        {
            let requests = fixture.requests.lock().unwrap();
            assert_eq!(
                requests[previous..]
                    .iter()
                    .map(|request| (request.start.unwrap(), request.end.unwrap() + 1))
                    .collect::<Vec<_>>(),
                [(0, 1), (0, 2 * BLOCK_BYTES)]
            );
        }
        assert!(
            store.load().await.unwrap().0[0]
                .checkpoint
                .as_ref()
                .unwrap()
                .recovery_generation
                .is_none()
        );
        service.call(Command::Shutdown).await;
        timeout(Duration::from_secs(10), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        store.close().await.unwrap();
    }
}
