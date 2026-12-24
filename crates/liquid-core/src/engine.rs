//! Sequential HTTP byte transport. Publication and durable job state belong to the service.
//!
//! Each admitted sequential transfer owns one file writer and at most four 128-KiB
//! application payload buffers (producer, two queued, writer). The daemon applies
//! the profile's active-job limit; this transport also retains a hard ceiling of 64.
//! HTTP/TLS flow-control and library buffers are additional and are not an RSS promise.
//! Cancellation is cooperative: callers must cancel the token and await `transfer`,
//! never abort its task and then reuse its temporary file.

use crate::{
    checkpoint::{Checkpoint, CheckpointSink},
    file_identity::{self, LocalFileIdentity},
    representation::{ObservedRepresentation, Representation},
};
use futures_util::TryStreamExt;
use liquid_protocol::{GlobalLimits, Problem, TransferMetrics, TransferMode, TransferPolicy};
use reqwest::{Client, StatusCode, header, redirect};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    io::AsyncReadExt,
    sync::{mpsc, oneshot, watch},
    time::timeout,
};
use tokio_util::{io::StreamReader, sync::CancellationToken};
use url::Url;
use uuid::Uuid;

#[cfg(test)]
#[path = "../tests/support/job_capacity.rs"]
mod capacity_tests;
mod gofile;
mod hosting;
#[cfg(test)]
#[path = "io_fault.rs"]
mod io_fault;
mod mega;
#[cfg(test)]
#[path = "../tests/support/http_metadata.rs"]
mod metadata_tests;
mod microsoft;
mod onefichier;
#[path = "segmented.rs"]
mod segmented;
mod shared_link;
use hosting::{DownloadScope, HostedFile};
pub(crate) use hosting::{preview_mega, preview_public_name, validate_fragment};

pub const BUFFER_BYTES: usize = 128 * 1024;
pub const WRITE_QUEUE_BUFFERS: usize = 2;

#[cfg(all(target_os = "linux", feature = "payload-fixtures"))]
use crate::payload_fixture::{Buffer as PayloadBuffer, new_buffer};
#[cfg(not(all(target_os = "linux", feature = "payload-fixtures")))]
type PayloadBuffer = Vec<u8>;
#[cfg(not(all(target_os = "linux", feature = "payload-fixtures")))]
fn new_buffer() -> PayloadBuffer {
    vec![0; BUFFER_BYTES]
}
pub const MAX_ACTIVE_TRANSFERS: usize = 64;

/// Complete live catalog, validated before the actor commits its corresponding
/// queue mutation. Installing it never performs I/O and cannot reject a policy.
pub struct QueuePayloadCaps(
    std::collections::HashMap<crate::scheduler::ScopeKey, Option<crate::scheduler::PayloadRate>>,
);
impl QueuePayloadCaps {
    pub fn new(queues: impl IntoIterator<Item = (Uuid, Option<u64>)>) -> Result<Self, Problem> {
        let mut values = std::collections::HashMap::new();
        for (id, rate) in queues {
            if values.len() >= liquid_protocol::queues::MAX_QUEUES {
                return Err(Problem::new(
                    "queue_capacity",
                    "El perfil ha alcanzado el máximo de colas",
                    "Retira una cola sin trabajos ni referencias antes de crear otra",
                ));
            }
            if id.is_nil()
                || !liquid_protocol::valid_rate(rate)
                || values
                    .insert(
                        crate::scheduler::ScopeKey(id),
                        segmented::payload_rate(rate)?,
                    )
                    .is_some()
            {
                return Err(Problem::new(
                    "invalid_queue_cap",
                    "La configuración de tasas de cola no es válida",
                    "Revisa los identificadores de las colas y sus límites antes de guardar",
                ));
            }
        }
        Ok(Self(values))
    }
}
pub const CHECKPOINT_BYTES: u64 = 4 * 1024 * 1024;
// Includes the entry request, preserving the former previous().len() >= 10 limit.
const MAX_REDIRECT_REQUESTS: usize = 10;

/// Owned by the engine of one profile. A tracker stops counting a worker
/// on return, panic or cancellation, including cancellation before first poll.
#[derive(Clone, Default)]
pub(crate) struct BackgroundTransfers {
    pub(crate) media: tokio_util::task::TaskTracker,
    pub(crate) torrents: tokio_util::task::TaskTracker,
    pub(crate) files: tokio_util::task::TaskTracker,
    pub(crate) uploads: tokio_util::task::TaskTracker,
    pub(crate) sharing: tokio_util::task::TaskTracker,
}

impl BackgroundTransfers {
    pub(crate) fn counts(&self) -> Option<liquid_protocol::BackgroundTransfers> {
        Some(liquid_protocol::BackgroundTransfers {
            media: self.media.len().try_into().ok()?,
            torrents: self.torrents.len().try_into().ok()?,
            files: self.files.len().try_into().ok()?,
            uploads: self.uploads.len().try_into().ok()?,
            sharing: self.sharing.len().try_into().ok()?,
        })
    }
}

#[derive(Clone)]
pub struct Engine {
    pub(crate) background: BackgroundTransfers,
    loopback_only: bool,
    fixture_scheme: &'static str,
    client: Client,
    admission: crate::job_admission::JobAdmission,
    timeouts: Timeouts,
    budget: crate::scheduler::ResourceBudget,
    limiter: crate::scheduler::PayloadLimiter,
    limits: Arc<Mutex<GlobalLimits>>,
    environment_cap: Arc<std::sync::atomic::AtomicU64>,
    #[cfg(test)]
    io_fault: Option<Arc<io_fault::IoFault>>,
}

#[derive(Clone, Copy)]
struct Timeouts {
    connect: Duration,
    headers: Duration,
    stall: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            connect: Duration::from_secs(10),
            headers: Duration::from_secs(30),
            stall: Duration::from_secs(30),
        }
    }
}

#[derive(Clone)]
pub struct TransferRequest {
    /// The actor's placement for this generation, independent of inherited policy.
    pub queue_id: Uuid,
    pub policy: TransferPolicy,
    pub store: Option<crate::store::Store>,
    pub metrics: Option<watch::Sender<TransferMetrics>>,
    pub id: Uuid,
    pub generation: u64,
    pub url: String,
    /// A unique, generation-specific path on the final destination's volume.
    /// Existing paths are accepted only with a verified resume checkpoint.
    pub temporary: PathBuf,
    pub resume: Option<Checkpoint>,
    pub checkpoints: Option<CheckpointSink>,
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    /// Bytes accepted into the bounded writer queue, NOT a durable checkpoint.
    pub received: u64,
    pub total: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct TransferOutcome {
    pub received: u64,
    pub total: Option<u64>,
    /// Fingerprint of the bytes written. This is not external verification.
    pub local_sha256: String,
    pub cancelled: bool,
    pub representation: Option<ObservedRepresentation>,
    pub checkpoint: Option<Checkpoint>,
}

pub(crate) struct ExternalJobPermit {
    pub rate: Option<u64>,
    pub changed: CancellationToken,
    _job: crate::job_admission::JobPermit,
}
impl Engine {
    pub fn new() -> Result<Self, Problem> {
        Self::build(Timeouts::default(), false)
    }

    fn build(timeouts: Timeouts, no_proxy: bool) -> Result<Self, Problem> {
        Self::build_transport(timeouts, no_proxy, false, None)
    }

    /// Only built for local fixture drivers; ordinary clients never enable h2c.
    #[cfg(feature = "bench-fixtures")]
    pub fn new_loopback_h2() -> Result<Self, Problem> {
        Self::build_transport(Timeouts::default(), true, true, None)
    }

    /// Extra trust is local to this fixture-only client; system trust is unchanged.
    #[cfg(feature = "bench-fixtures")]
    pub fn new_loopback_tls(pem: &[u8]) -> Result<Self, Problem> {
        if pem.len() > 64 * 1024 {
            return Err(invalid_url());
        }
        let certificate = reqwest::tls::Certificate::from_pem(pem).map_err(|_| {
            Problem::new(
                "fixture_certificate",
                "El certificado de fixture no es válido",
                "Usa únicamente la CA local de pruebas",
            )
        })?;
        Self::build_transport(Timeouts::default(), true, false, Some(certificate))
    }

    fn build_transport(
        timeouts: Timeouts,
        no_proxy: bool,
        h2c_loopback: bool,
        certificate: Option<reqwest::tls::Certificate>,
    ) -> Result<Self, Problem> {
        let tls_fixture = certificate.is_some();
        let mut builder = Client::builder()
            .connect_timeout(timeouts.connect)
            // Build each GET ourselves: a persisted opaque validator belongs
            // only to its exact effective URL, including across same-origin hops.
            .redirect(redirect::Policy::none())
            .retry(reqwest::retry::never())
            .referer(false)
            .no_gzip()
            .no_brotli()
            .no_deflate()
            .no_zstd()
            .pool_max_idle_per_host(4)
            .pool_idle_timeout(Duration::from_secs(30))
            .http2_adaptive_window(false)
            .http2_initial_stream_window_size(256 * 1024)
            .http2_initial_connection_window_size(1024 * 1024)
            .http2_max_frame_size(16 * 1024)
            .http2_max_header_list_size(32 * 1024)
            .user_agent("Liquid/0.1");
        if no_proxy {
            builder = builder.no_proxy();
        }
        if h2c_loopback {
            builder = builder.http2_prior_knowledge();
        }
        if let Some(certificate) = certificate {
            builder = builder.tls_certs_merge([certificate]);
        }
        let client = builder.build().map_err(|_| {
            Problem::new(
                "http_initialization",
                "No se pudo preparar el cliente HTTP seguro",
                "Comprueba la configuración de red y certificados",
            )
        })?;
        Ok(Self {
            loopback_only: h2c_loopback || tls_fixture,
            fixture_scheme: if tls_fixture { "https" } else { "http" },
            client,
            background: Default::default(),
            admission: crate::job_admission::JobAdmission::new(MAX_ACTIVE_TRANSFERS),
            timeouts,
            budget:
                crate::scheduler::ResourceBudget::new(crate::scheduler::BudgetConfig::default())
                    .map_err(|_| worker_failed())?,
            limiter: crate::scheduler::PayloadLimiter::new(crate::scheduler::RateConfig::default())
                .map_err(|_| worker_failed())?,
            limits: Arc::new(Mutex::new(GlobalLimits::default())),
            environment_cap: Default::default(),
            #[cfg(test)]
            io_fault: None,
        })
    }

    pub(crate) fn backend_budget(
        &self,
    ) -> (
        crate::scheduler::ResourceBudget,
        crate::scheduler::PayloadLimiter,
    ) {
        self.media_budget()
    }
    pub(crate) async fn backend_job_permit(
        &self,
        cancel: &CancellationToken,
    ) -> Result<crate::job_admission::JobPermit, Problem> {
        self.media_job_permit(cancel).await
    }
    pub(crate) async fn external_job_permit(
        &self,
        cancel: &CancellationToken,
    ) -> Result<ExternalJobPermit, Problem> {
        loop {
            let (rate, changed) = self.limiter.external_rate();
            let acquisition = self.admission.acquire_mode(cancel, rate.is_some());
            let job = tokio::select! { biased; _=cancel.cancelled()=>return Err(worker_failed()), _=changed.cancelled()=>continue, grant=acquisition=>grant.ok_or_else(worker_failed)? };
            if !changed.is_cancelled() {
                return Ok(ExternalJobPermit {
                    rate,
                    changed,
                    _job: job,
                });
            }
        }
    }
    pub(crate) fn media_budget(
        &self,
    ) -> (
        crate::scheduler::ResourceBudget,
        crate::scheduler::PayloadLimiter,
    ) {
        (self.budget.clone(), self.limiter.clone())
    }

    pub(crate) fn external_metadata_until_capped(&self) -> Result<CancellationToken, Problem> {
        self.limiter.external_metadata_until_capped().ok_or_else(|| Problem::new(
            "media_extractor_rate_limit",
            "El extractor externo requiere consultar metadatos fuera del limitador de caudal",
            "Introduce directamente el manifiesto HLS o DASH para respetar el límite del perfil",
        ))
    }

    pub(crate) async fn media_job_permit(
        &self,
        cancel: &CancellationToken,
    ) -> Result<crate::job_admission::JobPermit, Problem> {
        self.admission.acquire(cancel).await.ok_or_else(|| {
            Problem::new(
                "media_paused",
                "La descarga se ha detenido",
                "Reanuda para continuar",
            )
        })
    }

    pub(crate) fn payload_totals(&self) -> (u64, u64) {
        self.limiter.totals()
    }
    pub(crate) fn reset_payload_totals(&self) {
        self.limiter.reset_totals();
    }
    pub(crate) fn set_environment_cap(&self, cap: Option<u64>) -> Result<(), Problem> {
        let policy = self.limits.lock().map_err(|_| worker_failed())?;
        if self
            .environment_cap
            .swap(cap.unwrap_or(0), std::sync::atomic::Ordering::Relaxed)
            != cap.unwrap_or(0)
        {
            self.install_rates(&policy)?;
        }
        Ok(())
    }
    fn effective_global_rate(&self, limits: &GlobalLimits) -> Option<u64> {
        let env = self
            .environment_cap
            .load(std::sync::atomic::Ordering::Relaxed);
        limits
            .global_bytes_per_second
            .into_iter()
            .chain((env != 0).then_some(env))
            .min()
    }
    pub(crate) fn effective_limits(&self) -> Result<GlobalLimits, Problem> {
        let published = self.limits.lock().map_err(|_| worker_failed())?;
        let mut observed = published.clone();
        observed.global_bytes_per_second = self.effective_global_rate(&published);
        Ok(observed)
    }
    fn install_rates(&self, limits: &GlobalLimits) -> Result<(), Problem> {
        let global = self.effective_global_rate(limits);
        self.limiter.set_http_rates(
            segmented::payload_rate(global)?,
            segmented::payload_rate(limits.host_bytes_per_second)?,
        );
        Ok(())
    }
    pub fn set_limits(&self, limits: &GlobalLimits) -> Result<(), Problem> {
        limits.validate()?;
        let mut published = self.limits.lock().map_err(|_| worker_failed())?;
        self.budget
            .reconfigure(crate::scheduler::BudgetConfig {
                global_streams: limits.global_streams,
                host_streams: limits.host_streams,
                volume_writers: limits.volume_writers,
                ..Default::default()
            })
            .map_err(|_| worker_failed())?;
        self.install_rates(limits)?;
        self.admission.resize(usize::from(limits.active_jobs));
        *published = limits.clone();
        Ok(())
    }
    pub(crate) fn payload_waits(
        &self,
    ) -> std::collections::HashMap<Uuid, crate::scheduler::PayloadWaitReason> {
        self.limiter.wait_reasons()
    }

    pub fn set_queue_caps(&self, caps: QueuePayloadCaps) {
        self.limiter.set_queue_rates(caps.0);
    }

    /// Returns only after queued writes, file synchronization and handle closure.
    /// On error the temporary remains available for diagnosis, never publication.
    pub async fn transfer(
        &self,
        request: TransferRequest,
        cancel: CancellationToken,
        progress: watch::Sender<Progress>,
    ) -> Result<TransferOutcome, Problem> {
        request.policy.validate()?;
        if !self
            .limiter
            .knows_queue(crate::scheduler::ScopeKey(request.queue_id))
        {
            return Err(queue_missing());
        }
        if request.url.len() > liquid_protocol::storage::MAX_HTTP_URL_BYTES {
            return Err(liquid_protocol::storage::metadata_limit());
        }
        let url = Url::parse(&request.url).map_err(|_| invalid_url())?;
        validate_url(&url)?;
        self.validate_fixture_scope(&url)?;
        let Some(_permit) = self.admission.acquire(&cancel).await else {
            return Ok(cancelled_before_start(request.resume.as_ref()));
        };
        if request.resume.is_none() {
            let path = request.temporary.clone();
            tokio::task::spawn_blocking(move || match std::fs::symlink_metadata(path) {
                Ok(_) => Err(disk_problem(io::ErrorKind::AlreadyExists.into())),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(disk_problem(error)),
            })
            .await
            .map_err(|_| worker_failed())??;
        }
        // Reserve the writer before any request. Holding a response stream while
        // waiting for another transfer's writer would deadlock at global cap=1.
        let writer_admission = self.admission_for(&request, &request.url, 0, 3, 1)?;
        let _writer_resources = match self.budget.acquire(writer_admission, &cancel).await {
            Ok(permit) => permit,
            Err(_) if cancel.is_cancelled() => {
                return Ok(cancelled_before_start(request.resume.as_ref()));
            }
            Err(_) => return Err(worker_failed()),
        };
        let hosted = HostedFile::parse(&url)?;
        if hosted.is_some() && request.resume.as_ref().is_some_and(|point| point.segmented) {
            return Err(representation_changed());
        }
        let mut fallback = None;
        if hosted.is_none()
            && request.store.is_some()
            && request.checkpoints.is_some()
            && (request.resume.as_ref().is_some_and(|point| point.segmented)
                || (request.resume.is_none()
                    && request.policy.mode != TransferMode::Sequential
                    && !(request.policy.mode == TransferMode::Manual
                        && request.policy.max_streams == 1)))
        {
            match self
                .transfer_segmented(&request, &cancel, &progress)
                .await?
            {
                segmented::Attempt::Finished(outcome) => return Ok(outcome),
                segmented::Attempt::Fallback(response) => fallback = response,
            }
        }
        // A share page is never a byte range. Resolve it once per attempt,
        // with the user's original URL kept as the durable job source.
        let mut decryptor = None;
        let response = if let Some(hosted) = hosted {
            match hosted {
                HostedFile::Mega(mega) => {
                    let Some((response, decoder)) =
                        self.open_mega(&mega, &request, &cancel).await?
                    else {
                        return Ok(cancelled_before_start(request.resume.as_ref()));
                    };
                    decryptor = Some(Box::new(decoder));
                    Some(response)
                }
                HostedFile::Shared(link, first) => {
                    self.open_response(first, &request, &cancel, Some(link))
                        .await?
                }
            }
        } else if let Some(response) = fallback {
            let metadata =
                Representation::from_full_response(response.status(), response.headers())?;
            Some(ValidatedResponse {
                representation: metadata.map(|metadata| ObservedRepresentation {
                    resource_url: response.url().as_str().to_owned(),
                    metadata,
                }),
                total: response.content_length(),
                response,
                already_complete: false,
            })
        } else {
            self.open_response(url, &request, &cancel, None).await?
        };
        let Some(response) = response else {
            return Ok(cancelled_before_start(request.resume.as_ref()));
        };
        if cancel.is_cancelled() {
            return Ok(cancelled_before_start(request.resume.as_ref()));
        }
        let start = request
            .resume
            .as_ref()
            .map_or(0, |point| point.durable_bytes);
        let total = response.total;
        // The response owns its stream/producer buffer; writer resources were
        // acquired before headers. This value supplies only actual rate scopes.
        let admission = self.admission_for(&request, response.response.url().as_str(), 0, 0, 0)?;
        let representation = response.representation.clone();
        let complete = response.already_complete;
        let BudgetedResponse {
            response: raw_response,
            permit: _response_permit,
        } = response.response;
        // Drop an unneeded full body before hashing a completed local prefix.
        let body = if complete {
            drop(raw_response);
            None
        } else {
            Some((raw_response, self.register_body(&admission, &request)?))
        };
        let writer = DiskWriter::start(
            &request,
            representation.clone(),
            decryptor,
            #[cfg(test)]
            self.io_fault.clone(),
        )
        .await?;
        progress.send_replace(Progress {
            received: start,
            total,
        });
        let transfer = if let Some((body, rate_scope)) = body {
            self.receive(
                body,
                ReceiveContext {
                    start,
                    total,
                    writer: &writer.sender,
                    cancel: &cancel,
                    progress: &progress,
                    rate_scope: &rate_scope,
                    metrics: request.metrics.as_ref(),
                },
            )
            .await
        } else {
            Ok(Received {
                received: start,
                cancelled: false,
            })
        };
        // Closing this sender drains the bounded queue before the worker syncs.
        // No cancellation select is allowed around this barrier.
        let written = writer.finish().await?;
        let received = transfer?;
        let cancelled = received.cancelled || cancel.is_cancelled();
        if written.received != received.received {
            return Err(Problem::new(
                "write_accounting",
                "La escritura no coincide con los bytes recibidos",
                "Conserva el temporal y vuelve a iniciar la descarga",
            ));
        }
        if !cancelled && let Some(decoder) = written.decryptor {
            // Includes a revalidated local prefix, even after a crash at EOF.
            decoder.finish()?;
        }
        progress.send_replace(Progress {
            received: written.received,
            total,
        });
        Ok(TransferOutcome {
            received: written.received,
            total,
            local_sha256: written.local_sha256,
            cancelled,
            representation,
            checkpoint: Some(written.checkpoint),
        })
    }

    async fn open_response(
        &self,
        mut url: Url,
        request: &TransferRequest,
        cancel: &CancellationToken,
        mut shared: Option<shared_link::SharedLink>,
    ) -> Result<Option<ValidatedResponse>, Problem> {
        let mut already_complete = false;
        if let Some(point) = &request.resume {
            let observed = point
                .representation
                .as_ref()
                .ok_or_else(resume_unavailable)?;
            validate_persisted_identity(observed)?;
            if point.durable_bytes > observed.metadata.total {
                return Err(invalid_checkpoint());
            }
            already_complete = point.durable_bytes == observed.metadata.total;
        }
        // A single deadline and cancellation scope cover the entire chain,
        // including every connect and header wait. No redirect body is consumed.
        let observed = request
            .resume
            .as_ref()
            .and_then(|point| point.representation.as_ref());
        let range = request
            .resume
            .as_ref()
            .filter(|_| !already_complete)
            .map(|point| (point.durable_bytes, None));
        let mut pages = 0;
        let mut post_delay = None;
        let response = loop {
            let mut scope = shared
                .as_ref()
                .map_or(DownloadScope::Direct, DownloadScope::Shared);
            if let Some(shared_link::SharedLink::OneFichier(file)) = shared.as_ref()
                && let Some(delay) = post_delay.take()
            {
                // No network permit or response is held during the site's timer.
                tokio::select! {
                    biased;
                    _ = cancel.cancelled() => return Ok(None),
                    _ = tokio::time::sleep(delay) => {}
                }
                scope = DownloadScope::GuestForm(file);
            }
            let Some(response) = self
                .open_http_headers(url, observed, range, cancel, None, Some((request, scope)))
                .await?
            else {
                return Ok(None);
            };
            let Some(mut link) = shared.take() else {
                break response;
            };
            if !response.status().is_success() {
                return Err(status_problem(response.status()));
            }
            if !hosting::is_html(response.headers()) {
                if !link.accepts_file(response.url(), response.headers()) {
                    return Err(hosting::unavailable());
                }
                break response;
            }
            if pages >= 2 {
                return Err(hosting::unavailable());
            }
            pages += 1;
            let page = response.url().clone();
            let limit = if matches!(&link, shared_link::SharedLink::OneFichier(_)) {
                128 * 1024
            } else {
                1024 * 1024
            };
            let Some(bytes) = self.read_metadata(response, request, cancel, limit).await? else {
                return Ok(None);
            };
            let (mut link, next) = tokio::task::spawn_blocking(move || {
                let next = match &mut link {
                    shared_link::SharedLink::OneFichier(file) => file.follow_html(&page, &bytes),
                    link => link.follow_html(&page, &bytes),
                };
                (link, next)
            })
            .await
            .map_err(|_| worker_failed())?;
            url = next?;
            if let shared_link::SharedLink::OneFichier(file) = &mut link {
                post_delay = file.take_post_delay();
            }
            shared = Some(link);
        };
        let (representation, total) = if let Some(point) = &request.resume {
            let observed = point
                .representation
                .as_ref()
                .ok_or_else(resume_unavailable)?;
            if response.url().as_str() != observed.resource_url {
                return Err(representation_changed());
            }
            if already_complete {
                if response.status() == StatusCode::PRECONDITION_FAILED {
                    return Err(representation_changed());
                }
                let current =
                    Representation::from_full_response(response.status(), response.headers())?
                        .ok_or_else(resume_unavailable)?;
                if current != observed.metadata {
                    return Err(representation_changed());
                }
            } else {
                observed.metadata.validate_resume_response(
                    point.durable_bytes,
                    response.status(),
                    response.headers(),
                )?;
            }
            (Some(observed.clone()), Some(observed.metadata.total))
        } else {
            if response.status() != StatusCode::OK {
                return Err(status_problem(response.status()));
            }
            let metadata =
                Representation::from_full_response(response.status(), response.headers())?;
            let representation = metadata.map(|metadata| ObservedRepresentation {
                resource_url: response.url().as_str().to_owned(),
                metadata,
            });
            (representation, response.content_length())
        };
        Ok(Some(ValidatedResponse {
            response,
            representation,
            total,
            already_complete,
        }))
    }

    async fn open_http_headers(
        &self,
        initial: Url,
        observed: Option<&ObservedRepresentation>,
        range: Option<(u64, Option<u64>)>,
        cancel: &CancellationToken,
        throttled: Option<&std::sync::atomic::AtomicBool>,
        reservation: Option<(&TransferRequest, DownloadScope<'_>)>,
    ) -> Result<Option<BudgetedResponse>, Problem> {
        for attempt in 0..3 {
            let response = tokio::select! {biased; _=cancel.cancelled()=>return Ok(None), result=self.send_http(initial.clone(),observed,range,reservation,cancel)=>result?};
            // Never retry a submitted form on 429/503 or transport failures.
            if matches!(reservation, Some((_, DownloadScope::GuestForm(_)))) {
                return Ok(Some(response));
            }
            if !matches!(
                response.status(),
                StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE
            ) {
                return Ok(Some(response));
            }
            if let Some(throttled) = throttled {
                throttled.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            let delay = retry_after(response.headers())?;
            drop(response);
            if attempt == 2 {
                return Err(Problem::new(
                    "rate_limited",
                    "El servidor mantiene una restricción temporal",
                    "Espera antes de reanudar; no se aumentará la concurrencia ni se usará otro mirror",
                ));
            }
            // The server wait is neither connection time nor a stalled read.
            // No body/offset has been accepted for this response.
            tokio::select! {biased; _=cancel.cancelled()=>return Ok(None), _=tokio::time::sleep(delay)=>()};
        }
        Err(worker_failed())
    }

    async fn send_http(
        &self,
        initial: Url,
        observed: Option<&ObservedRepresentation>,
        range: Option<(u64, Option<u64>)>,
        reservation: Option<(&TransferRequest, DownloadScope<'_>)>,
        cancel: &CancellationToken,
    ) -> Result<BudgetedResponse, Problem> {
        if let Some(observed) = observed {
            validate_identity_sizes(observed)?;
        }
        let mut current = initial.clone();
        let mut seen_https = initial.scheme() == "https";
        let mut network_elapsed = Duration::ZERO;
        let mut redirect_cookie = None;
        for request_count in 1..=MAX_REDIRECT_REQUESTS {
            validate_url(&current)?;
            let permit = if let Some((request, scope)) = reservation {
                scope.check(&current)?;
                let admission = self.admission_for(request, current.as_str(), 1, 1, 0)?;
                Some(
                    self.budget
                        .acquire(admission, cancel)
                        .await
                        .map_err(|_| worker_failed())?,
                )
            } else {
                None
            }; // A range caller already holds its resource permit.
            let form = match (request_count, reservation) {
                (1, Some((_, DownloadScope::GuestForm(file)))) => Some(file),
                _ => None,
            };
            let mut builder = match form {
                Some(file) => file.guest_request(&self.client, &current)?,
                None => self.client.get(current.clone()),
            }
            .header(header::ACCEPT_ENCODING, "identity");
            if matches!(
                reservation,
                Some((
                    _,
                    DownloadScope::Shared(shared_link::SharedLink::Microsoft(_))
                ))
            ) {
                // The public OneDrive front end rejects the abbreviated agent.
                builder = builder.header(header::USER_AGENT, microsoft::USER_AGENT);
            }
            if let Some(cookie) = redirect_cookie.take() {
                builder = builder.header(header::COOKIE, cookie);
            }
            let matching_checkpoint =
                observed.filter(|observed| current.as_str() == observed.resource_url);
            if form.is_none() && (observed.is_none() || matching_checkpoint.is_some()) {
                if let Some((start, end)) = range {
                    let value = end.map_or_else(
                        || format!("bytes={start}-"),
                        |end| format!("bytes={start}-{}", end - 1),
                    );
                    builder = builder.header(header::RANGE, value);
                    if let Some(observed) = matching_checkpoint {
                        builder = builder.header(header::IF_RANGE, &observed.metadata.strong_etag);
                    }
                } else if let Some(observed) = matching_checkpoint {
                    builder = builder.header(header::IF_MATCH, &observed.metadata.strong_etag);
                }
            }
            let remaining = self
                .timeouts
                .headers
                .checked_sub(network_elapsed)
                .filter(|duration| !duration.is_zero())
                .ok_or_else(header_timeout)?;
            let sent = std::time::Instant::now();
            let response = timeout(remaining, builder.send())
                .await
                .map_err(|_| header_timeout())?
                .map_err(request_problem)?;
            network_elapsed += sent.elapsed();
            if !matches!(
                response.status(),
                StatusCode::MOVED_PERMANENTLY
                    | StatusCode::FOUND
                    | StatusCode::SEE_OTHER
                    | StatusCode::TEMPORARY_REDIRECT
                    | StatusCode::PERMANENT_REDIRECT
            ) {
                return Ok(BudgetedResponse { response, permit });
            }
            if form.is_some()
                && matches!(
                    response.status(),
                    StatusCode::TEMPORARY_REDIRECT | StatusCode::PERMANENT_REDIRECT
                )
            {
                return Err(redirect_rejected());
            }
            let target = redirect_target(&current, response.headers())?;
            // A relative Location can expand beyond the supplied header. Do
            // not contact or persist that target and never shorten its identity.
            if target.as_str().len() > liquid_protocol::storage::MAX_HTTP_URL_BYTES {
                return Err(liquid_protocol::storage::metadata_limit());
            }
            self.validate_fixture_scope(&target)?;
            // Once the persisted resource is reached, a move changes identity.
            // Do not even contact its proposed replacement with a fresh GET.
            if matching_checkpoint.is_some() && target != current {
                return Err(representation_changed());
            }
            if request_count >= MAX_REDIRECT_REQUESTS
                || validate_url(&target).is_err()
                || (seen_https && target.scheme() != "https")
                // Explicit LAN entries remain allowed; redirects cannot silently
                // introduce another literal private/loopback host.
                || (private_literal(&target) && initial.host_str() != target.host_str())
            {
                return Err(redirect_rejected());
            }
            if let Some((_, DownloadScope::Shared(shared_link::SharedLink::Microsoft(link)))) =
                reservation
            {
                redirect_cookie = link.redirect_cookie(&current, &target, response.headers());
            }
            seen_https |= target.scheme() == "https";
            drop(response);
            current = target;
        }
        Err(redirect_rejected())
    }

    fn validate_fixture_scope(&self, url: &Url) -> Result<(), Problem> {
        if self.loopback_only
            && (url.scheme() != self.fixture_scheme
                || !match url.host() {
                    Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
                    Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
                    _ => false,
                })
        {
            return Err(invalid_url());
        }
        Ok(())
    }

    async fn receive(
        &self,
        response: reqwest::Response,
        context: ReceiveContext<'_>,
    ) -> Result<Received, Problem> {
        let ReceiveContext {
            start,
            total,
            writer,
            cancel,
            progress,
            rate_scope,
            metrics,
        } = context;
        // StreamReader retains at most one transport frame. Application buffers
        // stay fixed-size; no response.bytes() or proportional file allocation.
        let stream = response.bytes_stream().map_err(io::Error::other);
        let mut reader = StreamReader::new(stream);
        let mut received = start;
        let mut sampled = start;
        let mut window = std::time::Instant::now();
        loop {
            let mut buffer = new_buffer();
            let size = tokio::select! {
                biased;
                _ = cancel.cancelled() => return Ok(Received { received, cancelled: true }),
                result = timeout(self.timeouts.stall, reader.read(&mut buffer)) => {
                    result.map_err(|_| body_timeout())?.map_err(body_read_problem)?
                }
            };
            if size == 0 {
                if total.is_some_and(|expected| received != expected) {
                    return Err(body_problem());
                }
                return Ok(Received {
                    received,
                    cancelled: false,
                });
            }
            let next = received.checked_add(size as u64).ok_or_else(body_problem)?;
            if total.is_some_and(|expected| next > expected) {
                return Err(body_problem());
            }
            buffer.truncate(size);
            let throttled = match rate_scope.charge(size as u32, cancel).await {
                Ok(wait) => wait.throttled,
                Err(_) if cancel.is_cancelled() => {
                    return Ok(Received {
                        received,
                        cancelled: true,
                    });
                }
                Err(crate::scheduler::SchedulerError::QueueMissing) => return Err(queue_missing()),
                Err(_) => return Err(worker_failed()),
            };
            tokio::select! {
                biased;
                _ = cancel.cancelled() => return Ok(Received { received, cancelled: true }),
                result = writer.send(buffer) => result.map_err(|_| worker_failed())?,
            }
            received = next;
            progress.send_replace(Progress { received, total });
            if window.elapsed() >= Duration::from_millis(250) {
                let rate = ((received - sampled) as u128 * 1_000_000_000
                    / window.elapsed().as_nanos()) as u64;
                if let Some(metrics) = metrics {
                    metrics.send_replace(TransferMetrics {
                        useful_bytes_per_second: rate,
                        eta_seconds: total
                            .filter(|_| rate > 0)
                            .map(|total| (total - received).div_ceil(rate)),
                        active_streams: 1,
                        reason: if throttled {
                            "rate_limited"
                        } else {
                            "sequential"
                        }
                        .into(),
                    });
                }
                sampled = received;
                window = std::time::Instant::now();
            }
        }
    }
}

struct ReceiveContext<'a> {
    start: u64,
    total: Option<u64>,
    writer: &'a mpsc::Sender<PayloadBuffer>,
    cancel: &'a CancellationToken,
    progress: &'a watch::Sender<Progress>,
    rate_scope: &'a crate::scheduler::PayloadBody,
    metrics: Option<&'a watch::Sender<TransferMetrics>>,
}
struct Received {
    received: u64,
    cancelled: bool,
}

struct ValidatedResponse {
    response: BudgetedResponse,
    total: Option<u64>,
    representation: Option<ObservedRepresentation>,
    already_complete: bool,
}

struct BudgetedResponse {
    response: reqwest::Response,
    permit: Option<crate::scheduler::ResourcePermit>,
}
impl std::ops::Deref for BudgetedResponse {
    type Target = reqwest::Response;
    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

struct DiskWriter {
    sender: mpsc::Sender<PayloadBuffer>,
    done: oneshot::Receiver<Result<Written, Problem>>,
}

struct Written {
    received: u64,
    local_sha256: String,
    checkpoint: Checkpoint,
    decryptor: Option<Box<mega::Decryptor>>,
}

impl DiskWriter {
    async fn start(
        request: &TransferRequest,
        representation: Option<ObservedRepresentation>,
        mut decryptor: Option<Box<mega::Decryptor>>,
        #[cfg(test)] io_fault: Option<Arc<io_fault::IoFault>>,
    ) -> Result<Self, Problem> {
        let (sender, mut receiver) = mpsc::channel::<PayloadBuffer>(WRITE_QUEUE_BUFFERS);
        let (ready_sender, ready) = oneshot::channel();
        let (done_sender, done) = oneshot::channel();
        let request = request.clone();
        let name = format!("liquid-disk-{}-{}", request.id, request.generation);
        std::thread::Builder::new()
            .name(name)
            .spawn(move || {
                let mut state = match WriterState::prepare(
                    &request,
                    representation,
                    decryptor.as_deref_mut(),
                    #[cfg(test)]
                    io_fault,
                ) {
                    Ok(state) => state,
                    Err(problem) => {
                        let _ = ready_sender.send(Err(problem.clone()));
                        let _ = done_sender.send(Err(problem));
                        return;
                    }
                };
                // Fresh checkpoint 0 (or the revalidated resume prefix) is
                // accepted only after file sync and the actor's durable ACK.
                let mut checkpoint = match state.checkpoint(request.checkpoints.as_ref()) {
                    Ok(point) => point,
                    Err(problem) => {
                        drop(state);
                        let _ = ready_sender.send(Err(problem.clone()));
                        let _ = done_sender.send(Err(problem));
                        return;
                    }
                };
                let _ = ready_sender.send(Ok(()));
                let mut failure = None;
                let mut commit_available = true;
                'buffers: while let Some(mut buffer) = receiver.blocking_recv() {
                    // Authenticate and hash plaintext on the admitted disk
                    // worker. The network task never allocates a second copy.
                    if let Some(decoder) = &mut decryptor {
                        decoder.update(&mut buffer);
                    }
                    #[cfg(all(target_os = "linux", feature = "payload-fixtures"))]
                    crate::payload_fixture::writer_delay();
                    let mut offset = 0;
                    while offset < buffer.len() {
                        // TCP/H2 framing must not shift the durable byte budget.
                        // Split a borrowed slice at the checkpoint boundary; the
                        // same fixed-size buffer remains owned by this worker.
                        let budget = CHECKPOINT_BYTES - (state.received - checkpoint.durable_bytes);
                        let count = (buffer.len() - offset).min(budget as usize);
                        let Some(next) = state.received.checked_add(count as u64) else {
                            failure = Some(body_problem());
                            break 'buffers;
                        };
                        let bytes = &buffer[offset..offset + count];
                        if let Err(error) = state.write_all(bytes) {
                            failure = Some(disk_problem(error));
                            break 'buffers;
                        }
                        state.hasher.update(bytes);
                        state.received = next;
                        offset += count;
                        if state.received - checkpoint.durable_bytes == CHECKPOINT_BYTES {
                            match state.checkpoint(request.checkpoints.as_ref()) {
                                Ok(point) => checkpoint = point,
                                Err(problem) => {
                                    failure = Some(problem);
                                    commit_available = false;
                                    break 'buffers;
                                }
                            }
                        }
                    }
                }
                // A write_all error may leave an unaccounted tail. Only slices
                // fully written and hashed enter coverage; resume truncates the
                // remaining tail after checking identity and the entire prefix.
                if commit_available {
                    match state.checkpoint(request.checkpoints.as_ref()) {
                        Ok(point) => checkpoint = point,
                        Err(problem) => failure = Some(problem),
                    }
                } else if let Err(error) = state.sync_all() {
                    failure = Some(disk_problem(error));
                }
                let received = state.received;
                let local_sha256 = digest_hex(state.hasher);
                drop(state.file);
                drop(receiver);
                let result = match failure {
                    Some(problem) => Err(problem),
                    None => Ok(Written {
                        received,
                        local_sha256,
                        checkpoint,
                        decryptor,
                    }),
                };
                let _ = done_sender.send(result);
            })
            .map_err(|_| worker_failed())?;
        if let Err(problem) = ready
            .await
            .map_err(|_| worker_failed())
            .and_then(|ready| ready)
        {
            drop(sender);
            let _ = done.await; // Initial failure still waits for handle closure.
            return Err(problem);
        }
        Ok(Self { sender, done })
    }

    async fn finish(self) -> Result<Written, Problem> {
        drop(self.sender);
        self.done.await.map_err(|_| worker_failed())?
    }
}

struct WriterState {
    file: File,
    identity: LocalFileIdentity,
    hasher: Sha256,
    received: u64,
    representation: Option<ObservedRepresentation>,
    #[cfg(test)]
    io_fault: Option<Arc<io_fault::IoFault>>,
}

impl WriterState {
    fn prepare(
        request: &TransferRequest,
        representation: Option<ObservedRepresentation>,
        mut decryptor: Option<&mut mega::Decryptor>,
        #[cfg(test)] io_fault: Option<Arc<io_fault::IoFault>>,
    ) -> Result<Self, Problem> {
        let mut file = if request.resume.is_some() {
            open_existing_for_resume(&request.temporary)?
        } else {
            let mut options = OpenOptions::new();
            options.read(true).write(true).create_new(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
                options.share_mode(FILE_SHARE_READ); // Exclude other writers/deleters.
            }
            options.open(&request.temporary).map_err(disk_problem)?
        };
        let identity = file_identity::identify(&file).map_err(disk_problem)?;
        let mut hasher = Sha256::new();
        let mut received = 0;
        if let Some(point) = &request.resume {
            if identity != point.file_identity {
                return Err(Problem::new(
                    "temporary_identity_changed",
                    "El temporal fue reemplazado por otro archivo",
                    "Conserva ambos archivos e inicia una descarga nueva",
                ));
            }
            if file.metadata().map_err(disk_problem)?.len() < point.durable_bytes {
                return Err(Problem::new(
                    "checkpoint_truncated",
                    "El temporal es más corto que el prefijo durable confirmado",
                    "No reutilices su cobertura; conserva el archivo e inicia otra descarga",
                ));
            }
            let mut buffer = [0_u8; BUFFER_BYTES];
            while received < point.durable_bytes {
                let count = (point.durable_bytes - received).min(BUFFER_BYTES as u64) as usize;
                file.read_exact(&mut buffer[..count])
                    .map_err(disk_problem)?;
                hasher.update(&buffer[..count]);
                if let Some(decoder) = &mut decryptor {
                    decoder.absorb_plaintext(&buffer[..count]);
                }
                received += count as u64;
            }
            if digest_hex(hasher.clone()) != point.prefix_sha256 {
                return Err(Problem::new(
                    "checkpoint_corrupt",
                    "El prefijo durable del temporal cambió",
                    "Conserva el archivo; no se reutilizarán bytes de este checkpoint",
                ));
            }
            // No truncate occurs until remote identity/range and the same local
            // file handle's identity, length and complete prefix have passed.
            file.set_len(received).map_err(disk_problem)?;
            file.seek(SeekFrom::Start(received)).map_err(disk_problem)?;
        } else {
            file.sync_all().map_err(disk_problem)?;
            sync_parent(&request.temporary)?;
        }
        Ok(Self {
            file,
            identity,
            hasher,
            received,
            representation,
            #[cfg(test)]
            io_fault,
        })
    }

    fn checkpoint(&mut self, sink: Option<&CheckpointSink>) -> Result<Checkpoint, Problem> {
        #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
        if let Some(sink) = sink {
            crate::store02_fixture::reach("before-sync", sink, self.received)?;
        }
        self.sync_all().map_err(disk_problem)?;
        #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
        if let Some(sink) = sink {
            crate::store02_fixture::reach("after-sync-before-commit", sink, self.received)?;
        }
        let point = Checkpoint {
            recovery_generation: None,
            segmented: false,
            ledger_generation: None,
            file_identity: self.identity.clone(),
            durable_bytes: self.received,
            prefix_sha256: digest_hex(self.hasher.clone()),
            representation: self.representation.clone(),
        };
        if let Some(sink) = sink {
            sink.commit(point.clone())?;
        }
        Ok(point)
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        #[cfg(test)]
        if let Some(fault) = &self.io_fault {
            return fault.write_all(&mut self.file, self.received, bytes);
        }
        self.file.write_all(bytes)
    }

    fn sync_all(&self) -> io::Result<()> {
        #[cfg(test)]
        if let Some(fault) = &self.io_fault {
            return fault.sync_all(&self.file, self.received);
        }
        self.file.sync_all()
    }
}

fn open_existing_for_resume(path: &Path) -> Result<File, Problem> {
    let invalid_file = || {
        Problem::new(
            "checkpoint_invalid_file",
            "El temporal no es un archivo regular directo",
            "No reanudes a través de enlaces ni puntos de reanálisis",
        )
    };
    let metadata = std::fs::symlink_metadata(path).map_err(disk_problem)?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(invalid_file());
    }
    let mut options = OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
        };
        options
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let file = options.open(path).map_err(disk_problem)?;
    let metadata = file.metadata().map_err(disk_problem)?;
    if !metadata.is_file() {
        return Err(invalid_file());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || !crate::publication_windows::single_link(&file).map_err(disk_problem)?
        {
            return Err(invalid_file());
        }
    }
    Ok(file)
}

fn sync_parent(path: &Path) -> Result<(), Problem> {
    #[cfg(unix)]
    File::open(path.parent().ok_or_else(invalid_checkpoint)?)
        .and_then(|directory| directory.sync_all())
        .map_err(disk_problem)?;
    #[cfg(not(unix))]
    let _ = path; // Windows power-loss durability remains a separate storage gate.
    Ok(())
}

fn digest_hex(hasher: Sha256) -> String {
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn validate_persisted_identity(observed: &ObservedRepresentation) -> Result<(), Problem> {
    validate_identity_sizes(observed)?;
    let mut headers = header::HeaderMap::new();
    headers.insert(
        header::ETAG,
        header::HeaderValue::from_str(&observed.metadata.strong_etag)
            .map_err(|_| invalid_checkpoint())?,
    );
    headers.insert(
        header::CONTENT_LENGTH,
        header::HeaderValue::from_str(&observed.metadata.total.to_string())
            .map_err(|_| invalid_checkpoint())?,
    );
    if Representation::from_full_response(StatusCode::OK, &headers)?.as_ref()
        != Some(&observed.metadata)
    {
        return Err(invalid_checkpoint());
    }
    Ok(())
}

fn validate_identity_sizes(observed: &ObservedRepresentation) -> Result<(), Problem> {
    if observed.resource_url.len() > liquid_protocol::storage::MAX_HTTP_URL_BYTES
        || observed.metadata.strong_etag.len() > liquid_protocol::storage::MAX_STRONG_ETAG_BYTES
    {
        return Err(liquid_protocol::storage::metadata_limit());
    }
    Ok(())
}

fn invalid_checkpoint() -> Problem {
    Problem::new(
        "invalid_checkpoint",
        "El checkpoint contiene un estado incoherente",
        "Conserva el temporal e inicia una descarga nueva",
    )
}
fn resume_unavailable() -> Problem {
    Problem::new(
        "resume_unavailable",
        "No hay identidad fuerte suficiente para reanudar",
        "Inicia una descarga nueva desde el principio",
    )
}
fn representation_changed() -> Problem {
    Problem::new(
        "representation_changed",
        "Cambió la identidad o la ubicación efectiva del recurso",
        "Conserva el temporal e inicia una descarga nueva sin mezclar versiones",
    )
}

fn redirect_target(current: &Url, headers: &header::HeaderMap) -> Result<Url, Problem> {
    let mut locations = headers.get_all(header::LOCATION).iter();
    let location = locations.next().ok_or_else(redirect_rejected)?;
    if locations.next().is_some() {
        return Err(redirect_rejected());
    }
    current
        .join(location.to_str().map_err(|_| redirect_rejected())?)
        .map_err(|_| redirect_rejected())
}

fn validate_url(url: &Url) -> Result<(), Problem> {
    if url.as_str().len() > liquid_protocol::storage::MAX_HTTP_URL_BYTES {
        return Err(liquid_protocol::storage::metadata_limit());
    }
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(invalid_url());
    }
    Ok(())
}

fn private_literal(url: &Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(domain)) => {
            domain.eq_ignore_ascii_case("localhost")
                || domain.to_ascii_lowercase().ends_with(".localhost")
        }
        Some(url::Host::Ipv4(address)) => {
            address.is_private()
                || address.is_loopback()
                || address.is_link_local()
                || address.is_unspecified()
        }
        Some(url::Host::Ipv6(address)) => {
            address.is_loopback()
                || address.is_unspecified()
                || address.is_unique_local()
                || address.is_unicast_link_local()
                || address.to_ipv4_mapped().is_some_and(|ipv4| {
                    ipv4.is_private()
                        || ipv4.is_loopback()
                        || ipv4.is_link_local()
                        || ipv4.is_unspecified()
                })
        }
        None => false,
    }
}

fn cancelled_before_start(point: Option<&Checkpoint>) -> TransferOutcome {
    TransferOutcome {
        received: point.map_or(0, |point| point.durable_bytes),
        total: point.and_then(|point| {
            point
                .representation
                .as_ref()
                .map(|identity| identity.metadata.total)
        }),
        local_sha256: point.map_or_else(
            || digest_hex(Sha256::new()),
            |point| point.prefix_sha256.clone(),
        ),
        cancelled: true,
        representation: point.and_then(|point| point.representation.clone()),
        checkpoint: point.cloned(),
    }
}

fn invalid_url() -> Problem {
    Problem::new(
        "invalid_url",
        "Se requiere un enlace HTTP o HTTPS sin credenciales incrustadas",
        "Pega un enlace de descarga válido",
    )
}

fn request_problem(error: reqwest::Error) -> Problem {
    if error.is_timeout() {
        header_timeout()
    } else if error.is_redirect() {
        redirect_rejected()
    } else {
        Problem::new(
            "connection_failed",
            "No se pudo establecer la descarga",
            "Comprueba la conexión, el proxy y la confianza del certificado",
        )
    }
}

fn redirect_rejected() -> Problem {
    Problem::new(
        "redirect_rejected",
        "La redirección no cumple la política de descarga",
        "Comprueba el enlace y usa un destino HTTP/HTTPS autorizado",
    )
}

fn retry_after(headers: &header::HeaderMap) -> Result<Duration, Problem> {
    let invalid = || {
        Problem::new(
            "retry_after_invalid",
            "El servidor indicó una espera no utilizable",
            "Conserva el temporal y vuelve a intentar más tarde",
        )
    };
    let mut values = headers.get_all(header::RETRY_AFTER).iter();
    let delay = if let Some(value) = values.next() {
        if values.next().is_some() {
            return Err(invalid());
        }
        let value = value.to_str().map_err(|_| invalid())?.trim();
        if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
            Duration::from_secs(value.parse::<u64>().map_err(|_| invalid())?)
        } else {
            httpdate::parse_http_date(value)
                .map_err(|_| invalid())?
                .duration_since(std::time::SystemTime::now())
                .unwrap_or(Duration::ZERO)
        }
    } else {
        Duration::from_secs(1)
    };
    if delay > Duration::from_secs(60) {
        return Err(Problem::new(
            "retry_after_too_long",
            "El servidor exige esperar más de un minuto",
            "Reanuda más tarde; no se eludirá el límite del servidor",
        ));
    }
    Ok(delay.max(Duration::from_millis(100)))
}

fn header_timeout() -> Problem {
    Problem::new(
        "header_timeout",
        "El servidor no respondió a tiempo",
        "Comprueba la conexión y vuelve a intentar",
    )
}

fn body_timeout() -> Problem {
    Problem::new(
        "body_timeout",
        "La transferencia dejó de recibir datos",
        "Comprueba la conexión y vuelve a iniciar la descarga",
    )
}

fn body_problem() -> Problem {
    Problem::new(
        "body_incomplete",
        "La respuesta está incompleta o tiene una longitud incoherente",
        "Conserva el temporal y vuelve a iniciar la descarga",
    )
}

fn body_read_problem(error: io::Error) -> Problem {
    if error
        .get_ref()
        .and_then(|source| source.downcast_ref::<reqwest::Error>())
        .is_some_and(reqwest::Error::is_timeout)
    {
        body_timeout()
    } else {
        body_problem()
    }
}

fn queue_missing() -> Problem {
    Problem::new(
        "queue_not_found",
        "La cola del trabajo no está en el catálogo actual",
        "Actualiza el catálogo y revisa la asignación del trabajo antes de reintentar",
    )
}
fn worker_failed() -> Problem {
    Problem::new(
        "disk_worker_failed",
        "No se pudo completar la escritura del archivo",
        "Comprueba el destino, el espacio libre y los permisos",
    )
}

fn status_problem(status: StatusCode) -> Problem {
    let (code, message, action) = match status {
        StatusCode::PARTIAL_CONTENT => (
            "unexpected_range",
            "El servidor devolvió un intervalo no solicitado",
            "Usa un enlace de archivo completo",
        ),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => (
            "access_denied",
            "El servidor requiere autorización o rechazó el acceso",
            "Obtén un enlace de descarga que no requiera iniciar sesión",
        ),
        StatusCode::NOT_FOUND | StatusCode::GONE => (
            "resource_unavailable",
            "El archivo no está disponible",
            "Comprueba el enlace original",
        ),
        StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => (
            "server_busy",
            "El servidor limita o aplaza la descarga",
            "Espera antes de volver a intentar",
        ),
        _ => (
            "http_status",
            "El servidor no entregó una respuesta completa válida",
            "Comprueba el enlace y vuelve a intentar",
        ),
    };
    Problem::new(code, message, action)
}

fn disk_problem(error: io::Error) -> Problem {
    match error.kind() {
        io::ErrorKind::AlreadyExists => Problem::new(
            "temporary_exists",
            "El archivo temporal ya existe",
            "Conserva el archivo existente y usa una nueva generación",
        ),
        io::ErrorKind::PermissionDenied => Problem::new(
            "destination_permission",
            "No hay permiso para escribir en el destino",
            "Elige una carpeta con permiso de escritura",
        ),
        io::ErrorKind::NotFound => Problem::new(
            "destination_unavailable",
            "La carpeta de destino no está disponible",
            "Comprueba que la carpeta o el volumen estén conectados",
        ),
        io::ErrorKind::StorageFull => Problem::new(
            "disk_full",
            "El destino no tiene espacio suficiente",
            "Libera espacio antes de volver a intentar",
        ),
        _ => worker_failed(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn live_host_limits_cannot_be_overwritten_by_an_older_admission_snapshot() {
        for update_first in [false, true] {
            let engine = test_engine();
            let req = request(
                "http://127.0.0.1:1/configuration-fixture".into(),
                PathBuf::from("configuration-fixture.part"),
            );
            // Compute budget keys before the update. Registering a body
            // cannot republish an earlier rate, in either lock ordering.
            let admission = engine.admission_for(&req, &req.url, 1, 1, 0).unwrap();
            let limits = GlobalLimits {
                host_bytes_per_second: Some(1),
                ..Default::default()
            };
            if update_first {
                engine.set_limits(&limits).unwrap();
            }
            let _lease = engine.register_body(&admission, &req).unwrap();
            if !update_first {
                engine.set_limits(&limits).unwrap();
            }
            // Check the actual limiter, not only the published configuration:
            // consume its finite burst, then one byte must wait at the new cap.
            let payload = crate::scheduler::PayloadRequest {
                host: admission.host,
                job: admission.job,
                bytes: BUFFER_BYTES as u32,
            };
            engine
                .limiter
                .wait_for_payload(payload, &CancellationToken::new())
                .await
                .unwrap();
            assert!(
                timeout(
                    Duration::from_millis(25),
                    engine.limiter.wait_for_payload(
                        crate::scheduler::PayloadRequest {
                            bytes: 1,
                            ..payload
                        },
                        &CancellationToken::new()
                    )
                )
                .await
                .is_err()
            );
            assert_eq!(engine.limiter.queued(), 0);
        }
    }

    #[tokio::test]
    async fn small_file_range_probe_is_charged_before_sequential_fallback() {
        let mut fixture = Fixture::start(Mode::Range { ignored: false }).await;
        let directory = tempfile::tempdir().unwrap();
        let mut req = request(fixture.url.clone(), directory.path().join("probe.part"));
        let engine = test_engine();
        req.policy.mode = TransferMode::Auto;
        engine.set_queue_caps(QueuePayloadCaps::new([(req.queue_id, Some(1))]).unwrap());
        let (progress, _) = watch::channel(Progress::default());
        let attempt = engine
            .transfer_segmented(&req, &CancellationToken::new(), &progress)
            .await
            .unwrap();
        assert!(matches!(attempt, segmented::Attempt::Fallback(None)));
        assert_eq!(
            engine
                .limiter
                .last_queue_credit_bytes(crate::scheduler::ScopeKey(req.queue_id)),
            Some(BUFFER_BYTES as u64 - 1)
        );
        assert!(
            fixture
                .requests
                .try_recv()
                .unwrap()
                .to_ascii_lowercase()
                .contains("range: bytes=0-0")
        );
        assert!(fixture.requests.try_recv().is_err());
    }

    #[tokio::test]
    async fn media_remux_uses_the_http_volume_without_taking_a_network_stream() {
        use futures_util::FutureExt;
        let engine = Engine::new().unwrap();
        engine
            .set_limits(&GlobalLimits {
                volume_writers: 1,
                ..Default::default()
            })
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let cancel = CancellationToken::new();
        let id = Uuid::new_v4();
        let stage = dir.path();
        let output = stage.join("result.mkv");
        let url = Url::parse("http://127.0.0.1/file").unwrap();
        let http = engine
            .budget
            .acquire(engine.media_admission(id, &url, stage, 1).unwrap(), &cancel)
            .await
            .unwrap();
        assert!(
            engine
                .media_disk_writers(id, stage, &output, &cancel)
                .now_or_never()
                .is_none()
        );
        drop(http);
        let mux = engine
            .media_disk_writers(id, stage, &output, &cancel)
            .await
            .unwrap();
        let usage = engine.budget.usage();
        assert_eq!((usage.writers, usage.streams), (1, 0));
        assert!(
            engine
                .budget
                .acquire(engine.media_admission(id, &url, stage, 1).unwrap(), &cancel)
                .now_or_never()
                .is_none()
        );
        drop(mux);
        assert_eq!(engine.budget.usage().writers, 0);
    }

    #[tokio::test]
    async fn aggregate_queue_rate_bounds_two_live_http_jobs_across_distinct_origins() {
        let size = BUFFER_BYTES * 3 + 17;
        let mut a = Fixture::start(Mode::File {
            size,
            chunked: false,
            delay: Duration::ZERO,
        })
        .await;
        let mut b = Fixture::start(Mode::File {
            size,
            chunked: true,
            delay: Duration::ZERO,
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let engine = test_engine();
        let queue = Uuid::new_v4();
        engine.set_queue_caps(QueuePayloadCaps::new([(queue, Some(1))]).unwrap());
        let start = std::time::Instant::now();
        let launch = |url: String, filename: &str| {
            let engine = engine.clone();
            let path = directory.path().join(filename);
            let mut req = request(url, path.clone());
            req.queue_id = queue;
            let (progress, latest) = watch::channel(Progress::default());
            let done = tokio::spawn(async move {
                engine
                    .transfer(req, CancellationToken::new(), progress)
                    .await
            });
            (done, latest, path)
        };
        let (one, progress_one, first) = launch(a.url.clone(), "one.part");
        let (two, progress_two, second) = launch(b.url.clone(), "two.part");
        timeout(Duration::from_secs(5), async {
            while engine.payload_waits().len() != 2 {
                assert!(
                    !one.is_finished() && !two.is_finished(),
                    "both bodies must join the queue's capped wait"
                );
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        // Both workers are waiting for payload credit, after publishing their
        // previous progress. A per-job burst here would expose twice as much.
        let first_observed = progress_one.borrow().received;
        let second_observed = progress_two.borrow().received;
        let charged = first_observed + second_observed;
        let elapsed = start.elapsed();
        let upper = BUFFER_BYTES as u64 + elapsed.as_secs() + 1; // ceil to one byte
        println!(
            "two queue waiters at {} us: charged {} + {} B, bound {} B before live increase",
            elapsed.as_micros(),
            first_observed,
            second_observed,
            upper
        );
        assert!(
            charged > 0 && charged <= upper,
            "charged {charged} > allowed {upper} or no progress"
        );
        engine.set_queue_caps(QueuePayloadCaps::new([(queue, Some(16 * 1024 * 1024))]).unwrap());
        for done in [one, two] {
            let outcome = timeout(Duration::from_secs(5), done)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            assert_eq!(outcome.received, size as u64);
        }
        assert!(engine.payload_waits().is_empty());
        let expected = payload(0, size);
        for path in [first, second] {
            assert_eq!(std::fs::read(path).unwrap(), expected);
        }
        for fixture in [&mut a, &mut b] {
            assert!(fixture.requests.try_recv().is_ok());
            assert!(fixture.requests.try_recv().is_err());
        }
    }

    #[test]
    fn aggregate_queue_rate_policy_prevalidates_complete_catalog_before_installation() {
        use liquid_protocol::queues::MAX_QUEUES;
        let all = (1..=MAX_QUEUES)
            .map(|i| (Uuid::from_u128(i as u128), None))
            .collect::<Vec<_>>();
        assert!(QueuePayloadCaps::new(all.clone()).is_ok());
        assert_eq!(
            QueuePayloadCaps::new(all.into_iter().chain([(Uuid::from_u128(128), Some(1))]))
                .err()
                .unwrap()
                .code,
            "queue_capacity"
        );
        let id = Uuid::from_u128(1);
        for invalid in [
            vec![(Uuid::nil(), None)],
            vec![(id, None), (id, Some(1))],
            vec![(id, Some(0))],
            vec![(id, Some((1 << 40) + 1))],
        ] {
            assert_eq!(
                QueuePayloadCaps::new(invalid).err().unwrap().code,
                "invalid_queue_cap"
            );
        }
        assert!(QueuePayloadCaps::new([(id, Some(1 << 40))]).is_ok());
    }

    #[tokio::test]
    async fn effective_host_debt_survives_two_real_http_bodies_and_live_reconfiguration() {
        let size = BUFFER_BYTES;
        let fixture = Fixture::start(Mode::File {
            size,
            chunked: false,
            delay: Duration::ZERO,
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let engine = test_engine();
        let mut limits = GlobalLimits {
            host_bytes_per_second: Some(1),
            ..Default::default()
        };
        engine.set_limits(&limits).unwrap();
        let first = directory.path().join("first.part");
        let second = directory.path().join("second.part");
        let req = request(fixture.url.clone(), first.clone());
        let (progress, _) = watch::channel(Progress::default());
        let received = engine
            .transfer(req, CancellationToken::new(), progress)
            .await
            .unwrap();
        assert_eq!(received.received, size as u64);
        let worker = engine.clone();
        let req = request(fixture.url.clone(), second.clone());
        let completed = tokio::spawn(async move {
            let (progress, _) = watch::channel(Progress::default());
            worker
                .transfer(req, CancellationToken::new(), progress)
                .await
        });
        timeout(Duration::from_secs(3), async {
            while engine.limiter.queued() == 0 {
                assert!(
                    !completed.is_finished(),
                    "the next body reused a spent host burst"
                );
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        limits.host_bytes_per_second = Some(16 * 1024 * 1024);
        engine.set_limits(&limits).unwrap();
        let result = timeout(Duration::from_secs(3), completed)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(result.received, size as u64);
        let expected = payload(0, size);
        assert_eq!(std::fs::read(first).unwrap(), expected);
        assert_eq!(std::fs::read(second).unwrap(), expected);
    }

    #[test]
    fn retry_after_dates_duplicates_and_excessive_waits_have_explicit_limits() {
        let mut headers = header::HeaderMap::new();
        assert_eq!(retry_after(&headers).unwrap(), Duration::from_secs(1));
        headers.insert(header::RETRY_AFTER, header::HeaderValue::from_static("0"));
        assert_eq!(retry_after(&headers).unwrap(), Duration::from_millis(100));
        headers.insert(
            header::RETRY_AFTER,
            header::HeaderValue::from_static("Sun, 06 Nov 1994 08:49:37 GMT"),
        );
        assert_eq!(retry_after(&headers).unwrap(), Duration::from_millis(100));
        let future =
            httpdate::fmt_http_date(std::time::SystemTime::now() + Duration::from_secs(3600));
        headers.insert(
            header::RETRY_AFTER,
            header::HeaderValue::from_str(&future).unwrap(),
        );
        assert_eq!(
            retry_after(&headers).unwrap_err().code,
            "retry_after_too_long"
        );
        for value in ["61", "18446744073709551615"] {
            headers.insert(
                header::RETRY_AFTER,
                header::HeaderValue::from_str(value).unwrap(),
            );
            assert_eq!(
                retry_after(&headers).unwrap_err().code,
                "retry_after_too_long"
            );
        }
        headers.insert(header::RETRY_AFTER, header::HeaderValue::from_static("1"));
        headers.append(header::RETRY_AFTER, header::HeaderValue::from_static("2"));
        assert_eq!(
            retry_after(&headers).unwrap_err().code,
            "retry_after_invalid"
        );
    }
    use crate::{service::Service, store::Store};
    use liquid_protocol::{Command, Job, JobState, Reply};
    use tokio::{
        io::AsyncWriteExt,
        net::{TcpListener, TcpStream},
        task::JoinHandle,
    };

    #[derive(Clone)]
    enum Mode {
        File {
            size: usize,
            chunked: bool,
            delay: Duration,
        },
        Truncated {
            chunked: bool,
        },
        Encoded,
        Partial,
        Redirect,
        RedirectTo {
            location: String,
            delay: Duration,
        },
        Loop,
        UnsafeRedirect,
        HeaderStall,
        BodyStall,
        Range {
            ignored: bool,
        },
        Resume {
            size: usize,
            behavior: ResumeBehavior,
        },
    }

    #[derive(Clone, Copy)]
    enum ResumeBehavior {
        Valid,
        Ignored,
        ChangedEtag,
        WrongRange,
        Unsatisfiable,
        Truncated,
    }

    struct Fixture {
        url: String,
        requests: mpsc::Receiver<String>,
        task: JoinHandle<()>,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            self.task.abort();
        }
    }

    impl Fixture {
        async fn start(mode: Mode) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let url = format!("http://{address}/file?signature=private&part=%2F&part=2");
            let (sender, requests) = mpsc::channel(16);
            let task = tokio::spawn(async move {
                // Bounded fixtures: at most twelve requests, headers <= 16 KiB.
                for _ in 0..12 {
                    let (mut connection, _) = listener.accept().await.unwrap();
                    let mut headers = Vec::new();
                    loop {
                        let byte = connection.read_u8().await.unwrap();
                        headers.push(byte);
                        assert!(headers.len() <= 16 * 1024);
                        if headers.ends_with(b"\r\n\r\n") {
                            break;
                        }
                    }
                    let headers = String::from_utf8(headers).unwrap();
                    let redirected = headers.starts_with("GET /redirected ");
                    let range = headers.lines().find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("range")
                            .then(|| value.trim().to_owned())
                    });
                    sender.try_send(headers).unwrap();
                    let _ = respond(
                        &mut connection,
                        &mode,
                        redirected,
                        address.port(),
                        range.as_deref(),
                    )
                    .await;
                }
            });
            Self {
                url,
                requests,
                task,
            }
        }
    }

    fn payload(offset: usize, size: usize) -> Vec<u8> {
        (offset..offset + size)
            .map(|position| ((position * 31) ^ (position >> 8)) as u8)
            .collect()
    }

    async fn respond(
        stream: &mut TcpStream,
        mode: &Mode,
        redirected: bool,
        port: u16,
        range: Option<&str>,
    ) -> io::Result<()> {
        match mode {
            Mode::File { size, chunked, delay } => send_file(stream, *size, *chunked, *delay).await,
            Mode::Truncated { chunked: false } => {
                stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4096\r\nConnection: close\r\n\r\n").await?;
                stream.write_all(&payload(0, 1024)).await
            }
            Mode::Truncated { chunked: true } => {
                stream.write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n400\r\n").await?;
                stream.write_all(&payload(0, 1024)).await?;
                stream.write_all(b"\r\n").await
            }
            Mode::Encoded => stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 4\r\nConnection: close\r\n\r\nFAKE").await,
            Mode::Partial => stream.write_all(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-3/16\r\nContent-Length: 4\r\nConnection: close\r\n\r\nFAKE").await,
            Mode::Redirect if redirected => send_file(stream, 1024, false, Duration::ZERO).await,
            Mode::Redirect => stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: /redirected\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await,
            Mode::RedirectTo { location, delay } => {
                tokio::time::sleep(*delay).await;
                stream.write_all(format!("HTTP/1.1 307 Temporary Redirect\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).await
            }
            Mode::Loop => stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await,
            Mode::UnsafeRedirect => stream.write_all(format!("HTTP/1.1 302 Found\r\nLocation: http://localhost:{port}/redirected\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).await,
            Mode::HeaderStall => {
                tokio::time::sleep(Duration::from_secs(5)).await;
                Ok(())
            }
            Mode::BodyStall => {
                stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2048\r\nConnection: close\r\n\r\n").await?;
                stream.write_all(&payload(0, 1024)).await?;
                tokio::time::sleep(Duration::from_secs(5)).await;
                Ok(())
            }
            Mode::Range { ignored: false } if range == Some("bytes=0-0") => {
                stream.write_all(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-0/256\r\nContent-Length: 1\r\nETag: \"fixture-v1\"\r\nConnection: close\r\n\r\n\x00").await
            }
            Mode::Range { ignored: false } if range == Some("bytes=17-48") => {
                stream.write_all(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 17-48/256\r\nContent-Length: 32\r\nConnection: close\r\n\r\n").await?;
                stream.write_all(&payload(17, 32)).await
            }
            Mode::Range { .. } => send_file(stream, 256, false, Duration::ZERO).await,
            Mode::Resume { size, behavior } => {
                if matches!(behavior, ResumeBehavior::Unsatisfiable) {
                    return stream.write_all(format!("HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{size}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).await;
                }
                if range.is_none() || matches!(behavior, ResumeBehavior::Ignored) {
                    return send_file(stream, *size, false, Duration::ZERO).await;
                }
                let start = range.unwrap().strip_prefix("bytes=").unwrap().strip_suffix('-').unwrap().parse::<usize>().unwrap();
                assert!(start < *size);
                let etag = if matches!(behavior, ResumeBehavior::ChangedEtag) { "fixture-v2" } else { "fixture-v1" };
                let header_start = if matches!(behavior, ResumeBehavior::WrongRange) { start + 1 } else { start };
                stream.write_all(format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {header_start}-{}/{size}\r\nContent-Length: {}\r\nETag: \"{etag}\"\r\nConnection: close\r\n\r\n", size - 1, size - start).as_bytes()).await?;
                let end = if matches!(behavior, ResumeBehavior::Truncated) { start + (size - start) / 2 } else { *size };
                for offset in (start..end).step_by(8192) {
                    stream.write_all(&payload(offset, (end - offset).min(8192))).await?;
                }
                Ok(())
            }
        }
    }

    async fn send_file(
        stream: &mut TcpStream,
        size: usize,
        chunked: bool,
        delay: Duration,
    ) -> io::Result<()> {
        let length = if chunked {
            "Transfer-Encoding: chunked".into()
        } else {
            format!("Content-Length: {size}")
        };
        stream
            .write_all(
                format!("HTTP/1.1 200 OK\r\n{length}\r\nETag: \"fixture-v1\"\r\nConnection: close\r\n\r\n").as_bytes(),
            )
            .await?;
        for offset in (0..size).step_by(8192) {
            let count = (size - offset).min(8192);
            if chunked {
                stream
                    .write_all(format!("{count:x}\r\n").as_bytes())
                    .await?;
            }
            stream.write_all(&payload(offset, count)).await?;
            if chunked {
                stream.write_all(b"\r\n").await?;
            }
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
        }
        if chunked {
            stream.write_all(b"0\r\n\r\n").await?;
        }
        Ok(())
    }

    #[tokio::test]
    async fn background_workers_are_profile_scoped_and_released_on_cancellation() {
        let engine = test_engine();
        let other = test_engine();
        let shared = engine.clone();
        let b = &shared.background;
        let task = b.files.spawn(std::future::pending::<()>());
        let media = b.media.token();
        let upload = b.uploads.token();
        let two = (b.sharing.token(), b.sharing.token());
        let seed = b.torrents.token();
        let mut view = liquid_protocol::Snapshot {
            background: engine.background.counts().unwrap(),
            ..Default::default()
        };
        assert!(view.has_running_jobs());
        assert_eq!(view.active_transfers(), 6);
        assert_eq!(view.background.sharing, 2);
        assert_eq!(view.background.running().count(), 5);
        assert_eq!(other.background.counts().unwrap(), Default::default());
        view.catalog.active = 1;
        assert_eq!(view.active_transfers(), 7);
        drop((media, upload, two, seed));
        assert_eq!(engine.background.counts().unwrap().files, 1);
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        view.catalog.active = 0;
        view.background = engine.background.counts().unwrap();
        assert!(!view.has_running_jobs());
        assert_eq!(view.active_transfers(), 0);
    }

    fn test_engine() -> Engine {
        Engine::build(Timeouts::default(), true).unwrap()
    }

    pub(super) fn request(url: String, temporary: PathBuf) -> TransferRequest {
        TransferRequest {
            queue_id: liquid_protocol::queues::GENERAL_QUEUE_ID,
            policy: TransferPolicy {
                mode: TransferMode::Sequential,
                ..Default::default()
            },
            store: None,
            metrics: None,
            id: Uuid::new_v4(),
            generation: 1,
            url,
            temporary,
            resume: None,
            checkpoints: None,
        }
    }

    async fn download(mode: Mode) -> (TransferOutcome, Vec<u8>, String) {
        let mut fixture = Fixture::start(mode).await;
        let directory = tempfile::tempdir().unwrap();
        let temporary = directory.path().join("part");
        let (progress, _) = watch::channel(Progress::default());
        let result = test_engine()
            .transfer(
                request(fixture.url.clone(), temporary.clone()),
                CancellationToken::new(),
                progress,
            )
            .await
            .unwrap();
        let bytes = std::fs::read(temporary).unwrap();
        let headers = fixture.requests.recv().await.unwrap();
        (result, bytes, headers)
    }

    #[tokio::test]
    async fn streams_exact_bytes_with_identity_encoding_and_local_fingerprint() {
        let size = 2 * 1024 * 1024 + 17;
        let (result, bytes, headers) = download(Mode::File {
            size,
            chunked: false,
            delay: Duration::ZERO,
        })
        .await;
        assert_eq!(bytes, payload(0, size));
        assert_eq!(result.received, size as u64);
        assert_eq!(result.total, Some(size as u64));
        let identity = result.representation.as_ref().unwrap();
        assert_eq!(identity.metadata.total, size as u64);
        assert_eq!(identity.metadata.strong_etag, "\"fixture-v1\"");
        assert!(
            identity
                .resource_url
                .ends_with("/file?signature=private&part=%2F&part=2")
        );
        assert!(!format!("{result:?}").contains("signature="));
        assert_eq!(
            result.local_sha256,
            Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        );
        assert!(!result.cancelled);
        assert!(headers.contains("accept-encoding: identity\r\n"));
        assert!(!headers.to_ascii_lowercase().contains("range:"));
        assert!(!headers.to_ascii_lowercase().contains("referer:"));
        assert!(headers.starts_with("GET /file?signature=private&part=%2F&part=2 HTTP/1.1\r\n"));
    }

    #[tokio::test]
    async fn accepts_a_real_empty_response_without_inventing_unknown_size() {
        let (result, bytes, _) = download(Mode::File {
            size: 0,
            chunked: false,
            delay: Duration::ZERO,
        })
        .await;
        assert!(bytes.is_empty());
        assert_eq!(result.total, Some(0));
        assert_eq!(
            result.local_sha256,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[tokio::test]
    async fn unknown_length_finishes_only_after_valid_chunked_eof() {
        let (result, bytes, _) = download(Mode::File {
            size: 100_003,
            chunked: true,
            delay: Duration::ZERO,
        })
        .await;
        assert_eq!(bytes, payload(0, 100_003));
        assert_eq!(result.total, None);
        assert!(result.representation.is_none());
        assert_eq!(result.received, 100_003);
    }

    #[tokio::test]
    async fn rejects_truncated_fixed_and_chunked_bodies_and_closes_the_writer() {
        for chunked in [false, true] {
            let fixture = Fixture::start(Mode::Truncated { chunked }).await;
            let directory = tempfile::tempdir().unwrap();
            let temporary = directory.path().join("part");
            let (progress, _) = watch::channel(Progress::default());
            let error = test_engine()
                .transfer(
                    request(fixture.url.clone(), temporary.clone()),
                    CancellationToken::new(),
                    progress,
                )
                .await
                .unwrap_err();
            assert_eq!(error.code, "body_incomplete");
            // Windows removal also checks the writer released its file handle.
            std::fs::remove_file(temporary).unwrap();
        }
    }

    #[tokio::test]
    async fn rejects_encoding_and_unsolicited_ranges_before_writing() {
        for (mode, expected) in [
            (Mode::Encoded, "unexpected_encoding"),
            (Mode::Partial, "unexpected_range"),
        ] {
            let fixture = Fixture::start(mode).await;
            let directory = tempfile::tempdir().unwrap();
            let temporary = directory.path().join("part");
            let (progress, _) = watch::channel(Progress::default());
            let error = test_engine()
                .transfer(
                    request(fixture.url.clone(), temporary.clone()),
                    CancellationToken::new(),
                    progress,
                )
                .await
                .unwrap_err();
            assert_eq!(error.code, expected);
            assert!(!temporary.exists());
        }
    }

    #[tokio::test]
    async fn cancellation_waits_for_queued_writes_sync_and_handle_release() {
        let fixture = Fixture::start(Mode::File {
            size: 4 * 1024 * 1024,
            chunked: false,
            delay: Duration::from_millis(3),
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let temporary = directory.path().join("part");
        let token = CancellationToken::new();
        let (progress, mut updates) = watch::channel(Progress::default());
        let transfer = tokio::spawn({
            let token = token.clone();
            let request = request(fixture.url.clone(), temporary.clone());
            async move { test_engine().transfer(request, token, progress).await }
        });
        timeout(Duration::from_secs(5), async {
            while updates.borrow().received < 32 * 1024 {
                updates.changed().await.unwrap();
            }
        })
        .await
        .unwrap();
        token.cancel();
        let result = transfer.await.unwrap().unwrap();
        let bytes = std::fs::read(&temporary).unwrap();
        assert!(result.cancelled);
        assert!(result.received >= 32 * 1024);
        assert!(result.received < 4 * 1024 * 1024);
        assert_eq!(result.received, bytes.len() as u64);
        assert_eq!(bytes, payload(0, bytes.len()));
        assert_eq!(
            result.local_sha256,
            Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        );
        std::fs::remove_file(temporary).unwrap();
    }

    #[tokio::test]
    async fn existing_temporary_is_never_truncated() {
        let directory = tempfile::tempdir().unwrap();
        let temporary = directory.path().join("part");
        std::fs::write(&temporary, b"preserve this generation").unwrap();
        let (progress, _) = watch::channel(Progress::default());
        let error = test_engine()
            .transfer(
                request("http://127.0.0.1:1/not-contacted".into(), temporary.clone()),
                CancellationToken::new(),
                progress,
            )
            .await
            .unwrap_err();
        assert_eq!(error.code, "temporary_exists");
        assert_eq!(
            std::fs::read(temporary).unwrap(),
            b"preserve this generation"
        );
    }

    #[tokio::test]
    async fn redirects_are_bounded_and_do_not_leak_referrers() {
        let mut fixture = Fixture::start(Mode::Redirect).await;
        let directory = tempfile::tempdir().unwrap();
        let temporary = directory.path().join("part");
        let (progress, _) = watch::channel(Progress::default());
        let result = test_engine()
            .transfer(
                request(fixture.url.clone(), temporary),
                CancellationToken::new(),
                progress,
            )
            .await
            .unwrap();
        assert_eq!(result.received, 1024);
        assert!(
            result
                .representation
                .unwrap()
                .resource_url
                .ends_with("/redirected")
        );
        let _ = fixture.requests.recv().await.unwrap();
        let second = fixture.requests.recv().await.unwrap();
        assert!(!second.to_ascii_lowercase().contains("referer:"));
        assert!(!second.contains("signature="));
        for mode in [Mode::Loop, Mode::UnsafeRedirect] {
            let fixture = Fixture::start(mode).await;
            let (progress, _) = watch::channel(Progress::default());
            let temporary = directory.path().join(Uuid::new_v4().to_string());
            let error = test_engine()
                .transfer(
                    request(fixture.url.clone(), temporary),
                    CancellationToken::new(),
                    progress,
                )
                .await
                .unwrap_err();
            assert_eq!(error.code, "redirect_rejected");
        }
    }

    #[tokio::test]
    async fn redirect_chain_shares_one_header_deadline_and_cancellation_scope() {
        let mut fixture = Fixture::start(Mode::RedirectTo {
            location: "/loop".into(),
            delay: Duration::from_millis(200),
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let temporary = directory.path().join("deadline-part");
        let engine = Engine::build(
            Timeouts {
                connect: Duration::from_secs(1),
                headers: Duration::from_millis(350),
                stall: Duration::from_secs(1),
            },
            true,
        )
        .unwrap();
        let (progress, _) = watch::channel(Progress::default());
        let error = timeout(
            Duration::from_secs(3),
            engine.transfer(
                request(fixture.url.clone(), temporary.clone()),
                CancellationToken::new(),
                progress,
            ),
        )
        .await
        .unwrap()
        .unwrap_err();
        assert_eq!(error.code, "header_timeout");
        // The first redirect completed; the remaining deadline expired during
        // another hop. Resetting it per request would instead hit the hop limit.
        assert!(fixture.requests.try_recv().is_ok());
        assert!(fixture.requests.try_recv().is_ok());
        assert!(!temporary.exists());

        let mut target = Fixture::start(Mode::HeaderStall).await;
        let mut entry = Fixture::start(Mode::RedirectTo {
            location: target.url.clone(),
            delay: Duration::ZERO,
        })
        .await;
        let temporary = directory.path().join("cancelled-part");
        let request = request(entry.url.clone(), temporary.clone());
        let cancel = CancellationToken::new();
        let token = cancel.clone();
        let (progress, _) = watch::channel(Progress::default());
        let task =
            tokio::spawn(async move { test_engine().transfer(request, token, progress).await });
        timeout(Duration::from_secs(2), entry.requests.recv())
            .await
            .unwrap()
            .unwrap();
        timeout(Duration::from_secs(2), target.requests.recv())
            .await
            .unwrap()
            .unwrap();
        cancel.cancel();
        let result = timeout(Duration::from_secs(2), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(result.cancelled);
        assert!(!temporary.exists());
    }

    #[tokio::test]
    async fn redirects_reject_ambiguous_locations_and_embedded_credentials() {
        for location in [
            "/one\r\nLocation: /two",
            "http://user:secret@127.0.0.1/file",
            "file:///private/file",
        ] {
            let mut fixture = Fixture::start(Mode::RedirectTo {
                location: location.into(),
                delay: Duration::ZERO,
            })
            .await;
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("part");
            let (progress, _) = watch::channel(Progress::default());
            let error = test_engine()
                .transfer(
                    request(fixture.url.clone(), path.clone()),
                    CancellationToken::new(),
                    progress,
                )
                .await
                .unwrap_err();
            assert_eq!(error.code, "redirect_rejected");
            assert!(!error.to_string().contains("secret"));
            assert!(!path.exists());
            assert!(fixture.requests.try_recv().is_ok());
            assert!(fixture.requests.try_recv().is_err());
        }
    }

    #[tokio::test]
    async fn header_and_stall_timeouts_are_finite_and_actionable() {
        for (mode, expected) in [
            (Mode::HeaderStall, "header_timeout"),
            (Mode::BodyStall, "body_timeout"),
        ] {
            let fixture = Fixture::start(mode).await;
            let directory = tempfile::tempdir().unwrap();
            let temporary = directory.path().join("part");
            let engine = Engine::build(
                Timeouts {
                    connect: Duration::from_millis(500),
                    headers: Duration::from_millis(200),
                    stall: Duration::from_millis(200),
                },
                true,
            )
            .unwrap();
            let (progress, _) = watch::channel(Progress::default());
            let error = timeout(
                Duration::from_secs(3),
                engine.transfer(
                    request(fixture.url.clone(), temporary),
                    CancellationToken::new(),
                    progress,
                ),
            )
            .await
            .unwrap()
            .unwrap_err();
            assert_eq!(error.code, expected);
            assert!(!error.action.is_empty());
            assert!(!error.to_string().contains("signature"));
        }
    }

    #[tokio::test]
    async fn invalid_inputs_are_redacted_and_do_not_create_files() {
        for url in [
            "http://user:private@localhost/file?secret=token",
            "file:///private",
            "not a URL",
        ] {
            let directory = tempfile::tempdir().unwrap();
            let temporary = directory.path().join("part");
            let (progress, _) = watch::channel(Progress::default());
            let error = test_engine()
                .transfer(
                    request(url.into(), temporary.clone()),
                    CancellationToken::new(),
                    progress,
                )
                .await
                .unwrap_err();
            assert_eq!(error.code, "invalid_url");
            assert!(!error.to_string().contains("private"));
            assert!(!temporary.exists());
        }
    }

    #[tokio::test]
    async fn fixture_distinguishes_correct_ranges_and_ignored_ranges() {
        // Independent protocol probe retains explicit closed-range coverage.
        for ignored in [false, true] {
            let mut fixture = Fixture::start(Mode::Range { ignored }).await;
            let response = test_engine()
                .client
                .get(&fixture.url)
                .header(header::RANGE, "bytes=17-48")
                .header(header::ACCEPT_ENCODING, "identity")
                .send()
                .await
                .unwrap();
            let observed = fixture.requests.recv().await.unwrap();
            assert!(
                observed
                    .to_ascii_lowercase()
                    .contains("range: bytes=17-48\r\n")
            );
            if ignored {
                assert_eq!(response.status(), StatusCode::OK);
                assert!(!response.headers().contains_key(header::CONTENT_RANGE));
                assert_eq!(response.bytes().await.unwrap().as_ref(), payload(0, 256));
            } else {
                assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
                assert_eq!(response.headers()[header::CONTENT_RANGE], "bytes 17-48/256");
                assert_eq!(response.bytes().await.unwrap().as_ref(), payload(17, 32));
            }
        }
    }

    fn write_prefix(path: &Path, url: &str, prefix: usize, total: usize) -> Checkpoint {
        let bytes = payload(0, prefix);
        std::fs::write(path, &bytes).unwrap();
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap();
        file.sync_all().unwrap();
        Checkpoint {
            recovery_generation: None,
            segmented: false,
            ledger_generation: None,
            file_identity: file_identity::identify(&file).unwrap(),
            durable_bytes: prefix as u64,
            prefix_sha256: Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
            representation: Some(ObservedRepresentation {
                resource_url: url.to_owned(),
                metadata: Representation {
                    strong_etag: "\"fixture-v1\"".into(),
                    total: total as u64,
                },
            }),
        }
    }

    async fn resume_request(
        url: String,
        path: PathBuf,
        point: Checkpoint,
    ) -> Result<TransferOutcome, Problem> {
        let mut request = request(url, path);
        request.generation = 2;
        request.resume = Some(point);
        let (progress, _) = watch::channel(Progress::default());
        test_engine()
            .transfer(request, CancellationToken::new(), progress)
            .await
    }

    #[tokio::test]
    async fn redirect_entry_receives_no_validator_and_exact_resource_resumes() {
        for prefix in [17, 8193] {
            let mut target = Fixture::start(Mode::Resume {
                size: 8193,
                behavior: ResumeBehavior::Valid,
            })
            .await;
            let mut entry = Fixture::start(Mode::RedirectTo {
                location: target.url.clone(),
                delay: Duration::ZERO,
            })
            .await;
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("part");
            let point = write_prefix(&path, &target.url, prefix, 8193);
            let result = resume_request(entry.url.clone(), path.clone(), point)
                .await
                .unwrap();
            assert_eq!(result.received, 8193);
            assert_eq!(std::fs::read(path).unwrap(), payload(0, 8193));
            assert_eq!(result.representation.unwrap().resource_url, target.url);
            let first = entry.requests.recv().await.unwrap().to_ascii_lowercase();
            assert!(!first.contains("range:"));
            assert!(!first.contains("if-match:"));
            assert!(!first.contains("fixture-v1"));
            assert!(!first.contains("referer:"));
            let last = target.requests.recv().await.unwrap().to_ascii_lowercase();
            assert!(last.starts_with("get /file?signature=private&part=%2f&part=2 http/1.1\r\n"));
            assert!(!last.contains("referer:"));
            if prefix == 8193 {
                assert!(last.contains("if-match: \"fixture-v1\"\r\n"));
                assert!(!last.contains("range:"));
            } else {
                assert!(last.contains("range: bytes=17-\r\n"));
                assert!(last.contains("if-range: \"fixture-v1\"\r\n"));
                assert!(!last.contains("if-match:"));
            }
        }
    }

    #[tokio::test]
    async fn observed_resource_redirect_is_rejected_before_contacting_new_target() {
        for complete in [false, true] {
            for cross_origin in [false, true] {
                let mut target = Fixture::start(Mode::Resume {
                    size: 8193,
                    behavior: ResumeBehavior::Valid,
                })
                .await;
                let mut observed = Fixture::start(Mode::RedirectTo {
                    location: if cross_origin {
                        target.url.clone()
                    } else {
                        "/moved?opaque=new".into()
                    },
                    delay: Duration::ZERO,
                })
                .await;
                let directory = tempfile::tempdir().unwrap();
                let path = directory.path().join("part");
                let point =
                    write_prefix(&path, &observed.url, if complete { 8193 } else { 17 }, 8193);
                let before = std::fs::read(&path).unwrap();
                let error = resume_request(observed.url.clone(), path.clone(), point)
                    .await
                    .unwrap_err();
                assert_eq!(error.code, "representation_changed");
                assert_eq!(std::fs::read(&path).unwrap(), before);
                let request = observed.requests.recv().await.unwrap().to_ascii_lowercase();
                let conditional = if complete { "if-match" } else { "if-range" };
                assert!(request.contains(&format!("{conditional}: \"fixture-v1\"\r\n")));
                // Both fixtures stay listening, so an unexpected follow is
                // visible rather than being hidden by a refused connection.
                let contacted = timeout(Duration::from_millis(50), async {
                    tokio::select! {
                        _ = target.requests.recv() => (),
                        _ = observed.requests.recv() => (),
                    }
                })
                .await;
                assert!(contacted.is_err());
            }
        }
    }

    #[tokio::test]
    async fn different_final_url_with_same_etag_never_receives_checkpoint_validator() {
        for prefix in [17, 8193] {
            let mut target = Fixture::start(Mode::Resume {
                size: 8193,
                behavior: ResumeBehavior::Valid,
            })
            .await;
            let mut entry = Fixture::start(Mode::RedirectTo {
                location: target.url.clone(),
                delay: Duration::ZERO,
            })
            .await;
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("part");
            let previous = format!("{}&version=old", target.url);
            let point = write_prefix(&path, &previous, prefix, 8193);
            let before = std::fs::read(&path).unwrap();
            let error = resume_request(entry.url.clone(), path.clone(), point)
                .await
                .unwrap_err();
            assert_eq!(error.code, "representation_changed");
            assert_eq!(std::fs::read(path).unwrap(), before);
            for request in [
                entry.requests.recv().await.unwrap(),
                target.requests.recv().await.unwrap(),
            ] {
                let request = request.to_ascii_lowercase();
                assert!(!request.contains("range:"));
                assert!(!request.contains("if-match:"));
                assert!(!request.contains("fixture-v1"));
            }
        }
    }

    #[tokio::test]
    async fn resumes_exact_prefix_and_discards_only_unconfirmed_tail() {
        let size = 512 * 1024 + 19;
        let prefix = 65_537;
        let mut fixture = Fixture::start(Mode::Resume {
            size,
            behavior: ResumeBehavior::Valid,
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("part");
        let point = write_prefix(&path, &fixture.url, prefix, size);
        OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(b"unconfirmed incompatible tail")
            .unwrap();
        let result = resume_request(fixture.url.clone(), path.clone(), point.clone())
            .await
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), payload(0, size));
        assert_eq!(result.received, size as u64);
        assert_eq!(
            result.checkpoint.as_ref().unwrap().file_identity,
            point.file_identity
        );
        assert_eq!(
            result.checkpoint.as_ref().unwrap().durable_bytes,
            size as u64
        );
        assert_eq!(
            result.checkpoint.as_ref().unwrap().prefix_sha256,
            result.local_sha256
        );
        let observed = fixture.requests.recv().await.unwrap().to_ascii_lowercase();
        assert!(observed.contains(&format!("range: bytes={prefix}-\r\n")));
        assert!(observed.contains("if-range: \"fixture-v1\"\r\n"));
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn refused_remote_responses_never_truncate_or_append_local_material() {
        for (behavior, code) in [
            (ResumeBehavior::Ignored, "range_not_honored"),
            (ResumeBehavior::ChangedEtag, "representation_changed"),
            (ResumeBehavior::WrongRange, "range_mismatch"),
            (ResumeBehavior::Unsatisfiable, "range_unsatisfiable"),
        ] {
            let fixture = Fixture::start(Mode::Resume {
                size: 262_145,
                behavior,
            })
            .await;
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("part");
            let point = write_prefix(&path, &fixture.url, 8193, 262_145);
            OpenOptions::new()
                .append(true)
                .open(&path)
                .unwrap()
                .write_all(b"keep this unconfirmed tail on failure")
                .unwrap();
            let before = std::fs::read(&path).unwrap();
            let error = resume_request(fixture.url.clone(), path.clone(), point)
                .await
                .unwrap_err();
            assert_eq!(error.code, code);
            assert_eq!(std::fs::read(&path).unwrap(), before);
            std::fs::remove_file(path).unwrap();
        }
        let fixture = Fixture::start(Mode::Redirect).await;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("part");
        let point = write_prefix(&path, &fixture.url, 512, 1024);
        let error = resume_request(fixture.url.clone(), path.clone(), point)
            .await
            .unwrap_err();
        assert_eq!(error.code, "representation_changed");
        assert_eq!(std::fs::read(path).unwrap(), payload(0, 512));
    }

    #[tokio::test]
    async fn identity_copy_truncation_and_bitflip_fail_before_tail_mutation() {
        for corruption in ["copy", "truncate", "bitflip"] {
            let fixture = Fixture::start(Mode::Resume {
                size: 262_145,
                behavior: ResumeBehavior::Valid,
            })
            .await;
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("part");
            let point = write_prefix(&path, &fixture.url, 8193, 262_145);
            let expected = match corruption {
                "copy" => {
                    let original = directory.path().join("original");
                    std::fs::rename(&path, &original).unwrap();
                    std::fs::copy(&original, &path).unwrap();
                    "temporary_identity_changed"
                }
                "truncate" => {
                    OpenOptions::new()
                        .write(true)
                        .open(&path)
                        .unwrap()
                        .set_len(8192)
                        .unwrap();
                    "checkpoint_truncated"
                }
                "bitflip" => {
                    let mut file = OpenOptions::new().write(true).open(&path).unwrap();
                    file.seek(SeekFrom::Start(4096)).unwrap();
                    file.write_all(&[payload(4096, 1)[0] ^ 0xff]).unwrap();
                    "checkpoint_corrupt"
                }
                _ => unreachable!(),
            };
            let before = std::fs::read(&path).unwrap();
            let error = resume_request(fixture.url.clone(), path.clone(), point)
                .await
                .unwrap_err();
            assert_eq!(error.code, expected);
            assert_eq!(std::fs::read(&path).unwrap(), before);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[tokio::test]
    async fn completed_prefix_revalidates_with_if_match_and_checks_local_hash() {
        for corrupt in [false, true] {
            let mut fixture = Fixture::start(Mode::Resume {
                size: 8193,
                behavior: ResumeBehavior::Valid,
            })
            .await;
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("part");
            let point = write_prefix(&path, &fixture.url, 8193, 8193);
            if corrupt {
                OpenOptions::new()
                    .write(true)
                    .open(&path)
                    .unwrap()
                    .write_all(b"changed")
                    .unwrap();
            }
            let result = resume_request(fixture.url.clone(), path.clone(), point).await;
            if corrupt {
                assert_eq!(result.unwrap_err().code, "checkpoint_corrupt");
            } else {
                assert_eq!(result.unwrap().received, 8193);
                assert_eq!(std::fs::read(path).unwrap(), payload(0, 8193));
            }
            let observed = fixture.requests.recv().await.unwrap().to_ascii_lowercase();
            assert!(observed.contains("if-match: \"fixture-v1\"\r\n"));
            assert!(!observed.contains("range:"));
        }
    }

    #[tokio::test]
    async fn checkpoints_cover_synced_prefixes_at_bounded_intervals_and_final_eof() {
        let size = 2 * CHECKPOINT_BYTES as usize + 17;
        let fixture = Fixture::start(Mode::File {
            size,
            chunked: false,
            delay: Duration::ZERO,
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("part");
        let mut request = request(fixture.url.clone(), path.clone());
        let (sender, mut updates) = mpsc::channel::<crate::checkpoint::CheckpointUpdate>(2);
        request.checkpoints = Some(CheckpointSink {
            reservation_sender: None,
            sender,
            id: request.id,
            generation: request.generation,
        });
        let observed_path = path.clone();
        let observer = tokio::spawn(async move {
            let mut offsets = Vec::new();
            while let Some(update) = updates.recv().await {
                let bytes = std::fs::read(&observed_path).unwrap();
                let length = update.point.durable_bytes as usize;
                assert_eq!(bytes.len(), length);
                assert_eq!(&bytes[..length], payload(0, length));
                assert_eq!(
                    update.point.prefix_sha256,
                    Sha256::digest(&bytes[..length])
                        .iter()
                        .map(|byte| format!("{byte:02x}"))
                        .collect::<String>()
                );
                offsets.push(update.point.durable_bytes);
                update.ack.send(Ok(())).unwrap();
            }
            offsets
        });
        let (progress, _) = watch::channel(Progress::default());
        let result = test_engine()
            .transfer(request, CancellationToken::new(), progress)
            .await
            .unwrap();
        let offsets = observer.await.unwrap();
        assert_eq!(
            offsets,
            [0, CHECKPOINT_BYTES, 2 * CHECKPOINT_BYTES, size as u64]
        );
        assert!(
            offsets
                .windows(2)
                .all(|pair| pair[1] - pair[0] <= CHECKPOINT_BYTES)
        );
        assert_eq!(result.checkpoint.unwrap().durable_bytes, size as u64);
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn network_failure_commits_the_valid_prefix_before_preserving_original_error() {
        let fixture = Fixture::start(Mode::Resume {
            size: 262_145,
            behavior: ResumeBehavior::Truncated,
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("part");
        let point = write_prefix(&path, &fixture.url, 8193, 262_145);
        let mut request = request(fixture.url.clone(), path.clone());
        request.resume = Some(point);
        let (sender, mut updates) = mpsc::channel::<crate::checkpoint::CheckpointUpdate>(2);
        request.checkpoints = Some(CheckpointSink {
            reservation_sender: None,
            sender,
            id: request.id,
            generation: request.generation,
        });
        let observer = tokio::spawn(async move {
            let mut last = None;
            while let Some(update) = updates.recv().await {
                last = Some(update.point);
                update.ack.send(Ok(())).unwrap();
            }
            last.unwrap()
        });
        let (progress, _) = watch::channel(Progress::default());
        let error = test_engine()
            .transfer(request, CancellationToken::new(), progress)
            .await
            .unwrap_err();
        assert_eq!(error.code, "body_incomplete");
        let confirmed = observer.await.unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(confirmed.durable_bytes > 8193 && confirmed.durable_bytes < 262_145);
        assert_eq!(confirmed.durable_bytes, bytes.len() as u64);
        assert_eq!(bytes, payload(0, bytes.len()));
        assert_eq!(
            confirmed.prefix_sha256,
            Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        );
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn checkpoint_ack_failure_prevents_success_and_releases_file_handle() {
        let fixture = Fixture::start(Mode::File {
            size: 8193,
            chunked: false,
            delay: Duration::ZERO,
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("part");
        let mut request = request(fixture.url.clone(), path.clone());
        let (sender, mut updates) = mpsc::channel::<crate::checkpoint::CheckpointUpdate>(2);
        request.checkpoints = Some(CheckpointSink {
            reservation_sender: None,
            sender,
            id: request.id,
            generation: request.generation,
        });
        let observer = tokio::spawn(async move {
            let update = updates.recv().await.unwrap();
            assert_eq!(update.point.durable_bytes, 0);
            update
                .ack
                .send(Err(Problem::new("storage_failure", "fixture", "fixture")))
                .unwrap();
        });
        let (progress, _) = watch::channel(Progress::default());
        let error = test_engine()
            .transfer(request, CancellationToken::new(), progress)
            .await
            .unwrap_err();
        observer.await.unwrap();
        assert_eq!(error.code, "storage_failure");
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 0);
        std::fs::remove_file(path).unwrap();
    }

    fn service_job(reply: Reply) -> Job {
        match reply {
            Reply::Job(job) => job,
            other => panic!("expected job, got {other:?}"),
        }
    }

    async fn await_state(service: &Service, id: Uuid, expected: JobState) -> Job {
        timeout(Duration::from_secs(20), async {
            loop {
                let job = service_job(service.call(Command::Inspect { id }).await);
                if job.state == expected {
                    return job;
                }
                assert_ne!(job.state, JobState::Completed, "premature publication");
                if expected != JobState::Failed {
                    assert_ne!(job.state, JobState::Failed, "{:?}", job.problem);
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap()
    }

    fn open_exclusive(path: &Path) -> io::Result<File> {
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
    async fn actual_partial_write_and_injected_sync_failure_preserve_only_accepted_coverage() {
        let size = 2 * CHECKPOINT_BYTES as usize + 8193;
        for (fault, physical_bytes, expected_code) in [
            (
                io_fault::IoFault::partial_write(CHECKPOINT_BYTES + 17),
                CHECKPOINT_BYTES + 17,
                "disk_full",
            ),
            (
                io_fault::IoFault::sync(2 * CHECKPOINT_BYTES),
                2 * CHECKPOINT_BYTES,
                "disk_worker_failed",
            ),
        ] {
            let mut fixture = Fixture::start(Mode::Resume {
                size,
                behavior: ResumeBehavior::Valid,
            })
            .await;
            let directory = tempfile::tempdir().unwrap();
            let destination = directory.path().join("result.bin");
            let db = directory.path().join("state.sqlite");
            let store = Store::open(&db).unwrap();
            let mut engine = test_engine();
            engine.io_fault = Some(fault.clone());
            let (service, task) = Service::start_with_engine(store.clone(), engine)
                .await
                .unwrap();
            let added = service_job(
                service
                    .call(Command::Add {
                        start_mode: liquid_protocol::StartMode::Immediate,
                        url: fixture.url.clone(),
                        destination: destination.clone(),
                        idempotency_key: Uuid::new_v4(),
                        expected_sha256: None,
                        policy: TransferPolicy {
                            mode: TransferMode::Sequential,
                            ..Default::default()
                        },
                    })
                    .await,
            );
            timeout(Duration::from_secs(10), fault.reached())
                .await
                .unwrap();
            let failed = await_state(&service, added.id, JobState::Failed).await;
            assert_eq!(failed.problem.as_ref().unwrap().code, expected_code);
            assert_eq!(failed.durable_bytes, CHECKPOINT_BYTES);
            assert!(failed.resumable);
            assert!(!destination.exists());
            let (records, _) = store.load().await.unwrap();
            let record = &records[0];
            let temporary = record.temporary.clone();
            let point = record.checkpoint.clone().unwrap();
            assert_eq!(point.durable_bytes, CHECKPOINT_BYTES);
            assert_eq!(std::fs::metadata(&temporary).unwrap().len(), physical_bytes);
            // Failed is observable only after the old disk worker closed. On
            // Windows this open would fail while its SHARE_READ handle exists.
            drop(open_exclusive(&temporary).unwrap());
            let (_, reset, events) = store.events(0).await.unwrap();
            assert!(!reset);
            assert!(events.iter().all(|event| {
                event.job().expect("job event").durable_bytes <= CHECKPOINT_BYTES
                    && event.job().expect("job event").state != JobState::Completed
            }));
            service.call(Command::Shutdown).await;
            timeout(Duration::from_secs(10), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            drop(service);
            store.close().await.unwrap();

            // Reopen the real DB and resume with a non-instrumented engine.
            // Physical but unconfirmed bytes must never be credited as coverage.
            let store = Store::open(&db).unwrap();
            let (records, _) = store.load().await.unwrap();
            assert_eq!(records[0].checkpoint.as_ref().unwrap(), &point);
            let (service, task) = Service::start_with_engine(store.clone(), test_engine())
                .await
                .unwrap();
            let current = service_job(service.call(Command::Inspect { id: added.id }).await);
            service_job(
                service
                    .call(Command::Resume {
                        id: added.id,
                        expected_revision: Some(current.revision),
                    })
                    .await,
            );
            let completed = await_state(&service, added.id, JobState::Completed).await;
            assert_eq!(completed.generation, failed.generation + 1);
            assert_eq!(std::fs::read(&destination).unwrap(), payload(0, size));
            fixture.requests.recv().await.unwrap();
            let resumed = fixture.requests.recv().await.unwrap().to_ascii_lowercase();
            assert!(resumed.contains(&format!("range: bytes={CHECKPOINT_BYTES}-\r\n")));
            assert!(resumed.contains("if-range: \"fixture-v1\"\r\n"));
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
    async fn initial_sync_failure_never_sends_a_checkpoint_or_publishes() {
        let fixture = Fixture::start(Mode::Resume {
            size: 8193,
            behavior: ResumeBehavior::Valid,
        })
        .await;
        let directory = tempfile::tempdir().unwrap();
        let destination = directory.path().join("result.bin");
        let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
        let mut engine = test_engine();
        engine.io_fault = Some(io_fault::IoFault::sync(0));
        let (service, task) = Service::start_with_engine(store.clone(), engine)
            .await
            .unwrap();
        let added = service_job(
            service
                .call(Command::Add {
                    start_mode: liquid_protocol::StartMode::Immediate,
                    url: fixture.url.clone(),
                    destination: destination.clone(),
                    idempotency_key: Uuid::new_v4(),
                    expected_sha256: None,
                    policy: TransferPolicy {
                        mode: TransferMode::Sequential,
                        ..Default::default()
                    },
                })
                .await,
        );
        let failed = await_state(&service, added.id, JobState::Failed).await;
        assert_eq!(failed.durable_bytes, 0);
        assert!(!failed.resumable);
        assert!(!destination.exists());
        let (records, _) = store.load().await.unwrap();
        assert!(records[0].checkpoint.is_none());
        assert_eq!(std::fs::metadata(&records[0].temporary).unwrap().len(), 0);
        drop(open_exclusive(&records[0].temporary).unwrap());
        service.call(Command::Shutdown).await;
        timeout(Duration::from_secs(10), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        store.close().await.unwrap();
    }

    #[tokio::test]
    async fn pause_and_cancel_wait_for_a_blocked_real_write_before_releasing_the_file() {
        for cancel in [false, true] {
            let size = 2 * CHECKPOINT_BYTES as usize + 8193;
            let fixture = Fixture::start(Mode::Resume {
                size,
                behavior: ResumeBehavior::Valid,
            })
            .await;
            let directory = tempfile::tempdir().unwrap();
            let destination = directory.path().join("result.bin");
            let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
            let (fault, release) = io_fault::IoFault::blocked_write(CHECKPOINT_BYTES + 17);
            let mut engine = test_engine();
            engine.io_fault = Some(fault.clone());
            let (service, task) = Service::start_with_engine(store.clone(), engine)
                .await
                .unwrap();
            let added = service_job(
                service
                    .call(Command::Add {
                        start_mode: liquid_protocol::StartMode::Immediate,
                        url: fixture.url.clone(),
                        destination: destination.clone(),
                        idempotency_key: Uuid::new_v4(),
                        expected_sha256: None,
                        policy: TransferPolicy {
                            mode: TransferMode::Sequential,
                            ..Default::default()
                        },
                    })
                    .await,
            );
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
            let pending = service_job(service.call(command).await);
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
            let blocked = service_job(service.call(Command::Inspect { id: added.id }).await);
            assert_eq!(blocked.state, pending_state);
            assert_eq!(blocked.durable_bytes, CHECKPOINT_BYTES);
            assert!(blocked.received <= CHECKPOINT_BYTES + 4 * BUFFER_BYTES as u64);
            assert!(!destination.exists());
            let refused = service
                .call(Command::Resume {
                    id: added.id,
                    expected_revision: None,
                })
                .await;
            assert!(matches!(refused, Reply::Error(_)));
            let (records, _) = store.load().await.unwrap();
            let temporary = records[0].temporary.clone();
            assert_eq!(
                std::fs::metadata(&temporary).unwrap().len(),
                CHECKPOINT_BYTES + 17
            );
            #[cfg(windows)]
            assert!(open_exclusive(&temporary).is_err());
            let (_, _, events) = store.events(0).await.unwrap();
            assert!(events.iter().all(|event| {
                event.job().expect("job event").state != final_state
                    && event.job().expect("job event").state != JobState::Completed
            }));
            release.send(()).unwrap();
            let finished = await_state(&service, added.id, final_state).await;
            assert_eq!(finished.generation, pending.generation);
            assert_eq!(finished.received, finished.durable_bytes);
            assert!(finished.durable_bytes > CHECKPOINT_BYTES);
            drop(open_exclusive(&temporary).unwrap());
            let bytes = std::fs::read(&temporary).unwrap();
            assert_eq!(bytes.len() as u64, finished.durable_bytes);
            assert_eq!(bytes, payload(0, bytes.len()));
            let (records, _) = store.load().await.unwrap();
            assert_eq!(
                records[0].checkpoint.as_ref().unwrap().prefix_sha256,
                digest_hex(Sha256::new_with_prefix(&bytes))
            );
            assert!(!destination.exists());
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
    async fn profile_pause_tracks_real_write_barriers_after_individual_intentions() {
        use liquid_protocol::ProfileControlPhase;
        for global_first in [false, true] {
            for cancel in [false, true] {
                let size = 2 * CHECKPOINT_BYTES as usize + 8193;
                let fixture = Fixture::start(Mode::Resume {
                    size,
                    behavior: ResumeBehavior::Valid,
                })
                .await;
                let directory = tempfile::tempdir().unwrap();
                let destination = directory.path().join("result.bin");
                let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
                let (fault, release) = io_fault::IoFault::blocked_write(CHECKPOINT_BYTES + 17);
                let mut engine = test_engine();
                engine.io_fault = Some(fault.clone());
                let (service, task) = Service::start_with_engine(store.clone(), engine)
                    .await
                    .unwrap();
                let added = service_job(
                    service
                        .call(Command::Add {
                            start_mode: liquid_protocol::StartMode::Immediate,
                            url: fixture.url.clone(),
                            destination: destination.clone(),
                            idempotency_key: Uuid::new_v4(),
                            expected_sha256: None,
                            policy: TransferPolicy {
                                mode: TransferMode::Sequential,
                                ..Default::default()
                            },
                        })
                        .await,
                );
                timeout(Duration::from_secs(10), fault.reached())
                    .await
                    .unwrap();
                let global = Command::PauseProfile {
                    request_id: Uuid::new_v4(),
                    expected_revision: 0,
                };
                if global_first {
                    let Reply::ProfileControl(value) = service.call(global.clone()).await else {
                        panic!("profile intent")
                    };
                    assert_eq!(value.pending, 1);
                }
                let individual = if cancel {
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
                service_job(service.call(individual).await);
                if !global_first {
                    assert!(matches!(
                        service.call(global).await,
                        Reply::ProfileControl(_)
                    ));
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
                let Reply::ProfileControl(blocked) = service.call(Command::GetProfileControl).await
                else {
                    panic!("profile barrier")
                };
                assert_eq!(blocked.phase, ProfileControlPhase::Pausing);
                assert_eq!(
                    (
                        blocked.cohort_total,
                        blocked.pending,
                        blocked.paused,
                        blocked.skipped
                    ),
                    (1, 1, 0, 0)
                );
                assert!(!blocked.barriers_complete());
                let temporary = store.load().await.unwrap().0[0].temporary.clone();
                #[cfg(windows)]
                assert!(open_exclusive(&temporary).is_err());
                assert!(!destination.exists());
                release.send(()).unwrap();
                let done = await_state(
                    &service,
                    added.id,
                    if cancel {
                        JobState::Cancelled
                    } else {
                        JobState::Paused
                    },
                )
                .await;
                let Reply::ProfileControl(settled) = service.call(Command::GetProfileControl).await
                else {
                    panic!("profile result")
                };
                assert_eq!(settled.phase, ProfileControlPhase::Paused);
                assert_eq!(
                    (settled.pending, settled.paused, settled.skipped),
                    (0, 0, 1)
                );
                let bytes = std::fs::read(&temporary).unwrap();
                assert_eq!(bytes.len() as u64, done.durable_bytes);
                assert_eq!(bytes, payload(0, bytes.len()));
                drop(open_exclusive(&temporary).unwrap());
                service.call(Command::Shutdown).await;
                timeout(Duration::from_secs(10), task)
                    .await
                    .unwrap()
                    .unwrap()
                    .unwrap();
                store.close().await.unwrap();
            }
        }
    }

    #[tokio::test]
    async fn profile_pause_post_acceptance_sql_failure_preserves_intent_and_recovers_before_resume()
    {
        let fixture = Fixture::start(Mode::Resume {
            size: 2 * CHECKPOINT_BYTES as usize + 8193,
            behavior: ResumeBehavior::Valid,
        })
        .await;
        let dir = tempfile::tempdir().unwrap();
        let database = dir.path().join("state.sqlite");
        let store = Store::open(&database).unwrap();
        let (fault, release) = io_fault::IoFault::blocked_write(CHECKPOINT_BYTES + 17);
        let mut engine = test_engine();
        engine.io_fault = Some(fault.clone());
        let (service, task) = Service::start_with_engine(store.clone(), engine)
            .await
            .unwrap();
        let added = service_job(
            service
                .call(Command::Add {
                    start_mode: liquid_protocol::StartMode::Immediate,
                    url: fixture.url.clone(),
                    destination: dir.path().join("result.bin"),
                    idempotency_key: Uuid::new_v4(),
                    expected_sha256: None,
                    policy: TransferPolicy {
                        mode: TransferMode::Sequential,
                        ..Default::default()
                    },
                })
                .await,
        );
        timeout(Duration::from_secs(10), fault.reached())
            .await
            .unwrap();
        // Deterministic test-only SQLite abort AFTER the separate global intent
        // can commit. This is not a physical disk/power-failure assertion.
        let injection = rusqlite::Connection::open(&database).unwrap();
        injection.execute_batch("CREATE TRIGGER profile_test_abort_job BEFORE UPDATE ON jobs BEGIN SELECT RAISE(ABORT,'test post-acceptance write');END;").unwrap();
        let request_id = Uuid::new_v4();
        let reply = service
            .call(Command::PauseProfile {
                request_id,
                expected_revision: 0,
            })
            .await;
        let Reply::Error(error) = reply else {
            panic!("post-commit result must remain indeterminate")
        };
        assert_eq!(error.code, "profile_control_indeterminate");
        let stored_intent = store.profile_control().await.unwrap();
        assert!(stored_intent.admission_paused);
        assert_eq!(stored_intent.request_id, Some(request_id));
        assert_eq!(stored_intent.pending, 1);
        release.send(()).unwrap();
        assert!(
            timeout(Duration::from_secs(10), task)
                .await
                .unwrap()
                .unwrap()
                .is_err()
        );
        let before_recovery = store.profile_control().await.unwrap();
        assert!(before_recovery.admission_paused && before_recovery.pending == 1);
        injection
            .execute_batch("DROP TRIGGER profile_test_abort_job")
            .unwrap();
        drop(injection);
        store.close().await.unwrap();
        let store = Store::open(&database).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let recovered = await_state(&service, added.id, JobState::Interrupted).await;
        assert_eq!(recovered.durable_bytes, CHECKPOINT_BYTES);
        let Reply::ProfileControl(control) = service.call(Command::GetProfileControl).await else {
            panic!("profile recovery")
        };
        assert!(control.admission_paused && control.barriers_complete());
        assert_eq!(
            (control.pending, control.paused, control.request_id),
            (0, 1, Some(request_id))
        );
        assert_eq!(recovered.generation, added.generation + 1);
        assert!(!dir.path().join("result.bin").exists());
        service.call(Command::Shutdown).await;
        timeout(Duration::from_secs(10), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        store.close().await.unwrap();
    }

    #[tokio::test]
    async fn cancelling_before_headers_never_creates_a_temporary() {
        let mut fixture = Fixture::start(Mode::HeaderStall).await;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("part");
        let token = CancellationToken::new();
        let copy = token.clone();
        let transfer_request = request(fixture.url.clone(), path.clone());
        let (progress, _) = watch::channel(Progress::default());
        let transfer = tokio::spawn(async move {
            test_engine()
                .transfer(transfer_request, copy, progress)
                .await
        });
        fixture.requests.recv().await.unwrap();
        token.cancel();
        let result = transfer.await.unwrap().unwrap();
        assert!(result.cancelled);
        assert_eq!(result.received, 0);
        assert!(result.checkpoint.is_none());
        assert!(!path.exists());
    }

    #[test]
    fn positioned_write_and_sync_past_four_gib_preserves_offsets() {
        // A sparse addressing spike, not a complete 4-GiB download or a power
        // failure test. Apparent file length never becomes durable coverage.
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("positioned-sparse.part");
        std::fs::File::create(&path).unwrap();
        #[cfg(windows)]
        {
            // Use the OS utility instead of introducing unsafe FFI for a test.
            // Failure is a real unsupported-fixture failure, not a silent skip.
            let utility = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
                .join("System32")
                .join("fsutil.exe");
            let result = std::process::Command::new(utility)
                .args(["sparse", "setflag"])
                .arg(&path)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "Windows sparse marking failed: {}",
                String::from_utf8_lossy(&result.stderr)
            );
        }
        let file = OpenOptions::new()
            .write(true)
            .read(true)
            .open(&path)
            .unwrap();
        let offset = (1_u64 << 32) + 17;
        let marker = b"Liquid offset >4GiB";
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            assert_eq!(file.seek_write(marker, offset).unwrap(), marker.len());
            assert_eq!(file.seek_write(b"begin", 0).unwrap(), 5);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.write_all_at(marker, offset).unwrap();
            file.write_all_at(b"begin", 0).unwrap();
        }
        file.sync_all().unwrap();
        drop(file);
        let file = std::fs::File::open(&path).unwrap();
        assert_eq!(file.metadata().unwrap().len(), offset + marker.len() as u64);
        let mut actual = [0_u8; 19];
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            assert_eq!(file.seek_read(&mut actual, offset).unwrap(), marker.len());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.read_exact_at(&mut actual, offset).unwrap();
        }
        assert_eq!(&actual, marker);
        let mut prefix = [0_u8; 5];
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            assert_eq!(file.seek_read(&mut prefix, 0).unwrap(), 5);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.read_exact_at(&mut prefix, 0).unwrap();
        }
        assert_eq!(&prefix, b"begin");
    }
}
