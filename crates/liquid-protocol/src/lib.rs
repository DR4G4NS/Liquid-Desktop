//! Versioned control plane. File payloads never enter this protocol.
pub mod automation;
pub mod batch;
pub mod batch_input;
pub mod browser_capture;
pub mod browser_integration;
pub mod catalog;
pub mod catalog_client;
pub mod client;
#[cfg(feature = "clipboard-watch")]
pub mod clipboard;
pub mod controls;
pub mod discovery;
pub mod file_actions;
pub mod file_identity;
pub mod file_transfers;
pub mod inspection;
pub mod library;
pub mod media_stream;
pub mod options;
pub mod packages;
pub mod profile_control;
pub mod providers;
pub mod queues;
pub mod receipt_watch;
pub mod schedule;
pub mod schedule_client;
pub mod selection;
pub mod sharing;
pub mod sidecars;
pub mod storage;
pub mod tool_forms;
pub mod tool_worker;
pub mod torrents;
pub mod transfer_history;
pub mod transport;
pub mod uploads;
pub mod workflows;

pub use profile_control::{ProfileControl, ProfileControlAction, ProfileControlPhase};
pub use schedule::{
    FoldPolicy, GapPolicy, MAX_SCHEDULE_PREVIEW, MAX_SCHEDULE_TIMESTAMP_MS,
    MIN_SCHEDULE_TIMESTAMP_MS, MisfirePolicy, ScheduleAction, ScheduleChange, ScheduleEdgeKind,
    SchedulePause, SchedulePosition, SchedulePreview, ScheduleRequest, ScheduleResult,
    ScheduleState, ScheduleTransition, WeeklySchedule, format_schedule_hhmm,
    format_schedule_timestamp_ms, parse_schedule_hhmm,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
pub use uuid::Uuid;

// IPC30 adds profile-wide list density and close confirmation.
pub const PROTOCOL_VERSION: u32 = 30;
/// Control frames carry hot jobs or one bounded catalog page, never file bytes.
pub const MAX_FRAME: usize = 4 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransferMode {
    #[default]
    Auto,
    Sequential,
    Manual,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransferPolicy {
    pub mode: TransferMode,
    pub max_streams: u16,
    pub bytes_per_second: Option<u64>,
}
impl Default for TransferPolicy {
    fn default() -> Self {
        Self {
            mode: TransferMode::Auto,
            max_streams: 8,
            bytes_per_second: None,
        }
    }
}
impl TransferPolicy {
    pub fn validate(&self) -> Result<(), Problem> {
        if !(1..=64).contains(&self.max_streams) || !valid_rate(self.bytes_per_second) {
            return Err(invalid_limits());
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransferMetrics {
    pub useful_bytes_per_second: u64,
    pub eta_seconds: Option<u64>,
    pub active_streams: u16,
    pub reason: String,
}
impl TransferMetrics {
    pub fn reason_label(&self, english: bool) -> &'static str {
        if self.reason.ends_with(" [abbreviated]") {
            return if english {
                "Public metric detail abbreviated; private record retained"
            } else {
                "Detalle de métrica abreviado; el registro privado se conserva"
            };
        }
        let reason = self.reason.split([' ', '{']).next().unwrap_or("");
        let labels = match reason {
            "sequential" | "StartingSequential" => (
                "Un flujo; inicio o transferencia secuencial",
                "One stream; startup or sequential transfer",
            ),
            "SampleTooShort" | "MeasuringBaseline" => (
                "Midiendo antes de aumentar los flujos",
                "Measuring before increasing streams",
            ),
            "Exploring" => (
                "Probando más flujos; se conservarán sólo si aportan ganancia",
                "Testing more streams; retained only with measured gain",
            ),
            "GainConfirmed" => (
                "Más flujos aportaron ganancia en dos ventanas",
                "More streams improved two measurement windows",
            ),
            "NoMeasuredGain" => (
                "Reducido: más flujos no aportaron ganancia",
                "Reduced: more streams brought no measured gain",
            ),
            "Errors" => (
                "Reducido por errores de transferencia",
                "Reduced due to transfer errors",
            ),
            "DiskBackpressure" => (
                "Esperando al escritor y sus checkpoints",
                "Waiting for the writer and its checkpoints",
            ),
            "WriterPressureObserved" => (
                "Espera del escritor observada; comprobando si persiste",
                "Writer wait observed; checking whether it persists",
            ),
            "queue_payload_wait" => (
                "Un flujo espera el límite de velocidad de la cola",
                "A stream is waiting for the queue rate limit",
            ),
            "payload_budget_wait" => (
                "Un flujo espera un presupuesto local de velocidad",
                "A stream is waiting for a local rate budget",
            ),
            "RateLimited" | "rate_limited" => (
                "Esperando cuota o restricción del servidor",
                "Waiting for a rate budget or server restriction",
            ),
            "ResourceLimit" => (
                "Limitado por los presupuestos compartidos",
                "Limited by shared resource budgets",
            ),
            "InsufficientRemaining" => (
                "Quedan pocos bytes para justificar más flujos",
                "Too little remaining data to justify more streams",
            ),
            "ManualCeiling" | "manual_ceiling" => (
                "Techo configurado; sujeto a los límites compartidos",
                "Configured ceiling; subject to shared limits",
            ),
            "CoolingDown" => (
                "Esperando antes de volver a explorar",
                "Waiting before exploring again",
            ),
            _ => ("Sin medición suficiente", "Insufficient measurements"),
        };
        if english { labels.1 } else { labels.0 }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GlobalLimits {
    #[serde(default = "default_active_jobs")]
    pub active_jobs: u16,
    pub global_streams: u16,
    pub host_streams: u16,
    pub volume_writers: u16,
    pub global_bytes_per_second: Option<u64>,
    pub host_bytes_per_second: Option<u64>,
}
impl Default for GlobalLimits {
    fn default() -> Self {
        Self {
            active_jobs: default_active_jobs(),
            global_streams: 64,
            host_streams: 8,
            volume_writers: 4,
            global_bytes_per_second: None,
            host_bytes_per_second: None,
        }
    }
}
impl GlobalLimits {
    pub fn validate(&self) -> Result<(), Problem> {
        if !(1..=64).contains(&self.active_jobs)
            || !(1..=64).contains(&self.global_streams)
            || !(1..=64).contains(&self.host_streams)
            || !(1..=64).contains(&self.volume_writers)
            || !valid_rate(self.global_bytes_per_second)
            || !valid_rate(self.host_bytes_per_second)
        {
            return Err(invalid_limits());
        }
        Ok(())
    }
}
fn default_active_jobs() -> u16 {
    4
}
/// A public payload cap is absent or positive, up to one TiB/s.
pub fn valid_rate(rate: Option<u64>) -> bool {
    rate.is_none_or(|value| (1..=1_099_511_627_776).contains(&value))
}
fn invalid_limits() -> Problem {
    Problem::new(
        "invalid_limits",
        "El límite solicitado no es válido",
        "Usa entre 1 y 64 trabajos, flujos o escritores por volumen y una velocidad positiva o sin límite",
    )
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    /// Accepted and durable; admission requires an explicit Start command.
    Held,
    Queued,
    Transferring,
    Pausing,
    Paused,
    Cancelling,
    Finalizing,
    Completed,
    Cancelled,
    Failed,
    Interrupted,
}

impl JobState {
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Cancelled | Self::Failed | Self::Interrupted
        )
    }
    pub fn label(&self, english: bool) -> &'static str {
        match (self, english) {
            (Self::Held, false) => "Guardado en cola",
            (Self::Held, true) => "Saved in queue",
            (Self::Queued, false) => "En cola",
            (Self::Queued, true) => "Queued",
            (Self::Transferring, false) => "Descargando",
            (Self::Transferring, true) => "Downloading",
            (Self::Pausing, false) => "Pausando",
            (Self::Pausing, true) => "Pausing",
            (Self::Paused, false) => "Pausado",
            (Self::Paused, true) => "Paused",
            (Self::Cancelling, false) => "Cancelando",
            (Self::Cancelling, true) => "Cancelling",
            (Self::Finalizing, false) => "Finalizando",
            (Self::Finalizing, true) => "Finalizing",
            (Self::Completed, false) => "Completado",
            (Self::Completed, true) => "Completed",
            (Self::Cancelled, false) => "Cancelado",
            (Self::Cancelled, true) => "Cancelled",
            (Self::Failed, false) => "Error",
            (Self::Failed, true) => "Failed",
            (Self::Interrupted, false) => "Interrumpido",
            (Self::Interrupted, true) => "Interrupted",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StartMode {
    #[default]
    Immediate,
    Held,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Problem {
    pub code: String,
    pub message: String,
    pub action: String,
    /// Only public diagnostic text may be abbreviated; private state is kept.
    /// Omitting false preserves the serialized identity of historical records.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub abbreviated: bool,
}
impl Problem {
    pub fn new(code: &str, message: &str, action: &str) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            action: action.into(),
            abbreviated: false,
        }
    }
}
impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.abbreviated {
            write!(
                f,
                "[Diagnóstico público abreviado; el registro privado se conserva] "
            )?;
        }
        write!(f, "{}: {}. {}", self.code, self.message, self.action)
    }
}
impl std::error::Error for Problem {}

/// Equality with the user-supplied reference is not publisher authentication.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verification {
    #[default]
    NotRequested,
    Pending,
    Matched,
    Mismatch,
}
impl Verification {
    pub fn label(&self, english: bool) -> &'static str {
        match (self, english) {
            (Self::NotRequested, false) => "Sin referencia externa de verificación",
            (Self::NotRequested, true) => "No external verification reference",
            (Self::Pending, false) => "Comparación SHA-256 pendiente",
            (Self::Pending, true) => "SHA-256 comparison pending",
            (Self::Matched, false) => "Coincide con la referencia SHA-256 proporcionada",
            (Self::Matched, true) => "Matches the supplied SHA-256 reference",
            (Self::Mismatch, false) => "No coincide con la referencia SHA-256 proporcionada",
            (Self::Mismatch, true) => "Does not match the supplied SHA-256 reference",
        }
    }
}

/// Shared input rule; the daemon always validates again before accepting a job.
pub fn normalize_sha256(input: &str) -> Result<String, Problem> {
    let value = input.trim();
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Problem::new(
            "invalid_sha256",
            "La referencia SHA-256 no es válida",
            "Introduce exactamente 64 caracteres hexadecimales, sin nombre de archivo",
        ));
    }
    Ok(value.to_ascii_lowercase())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    #[serde(default)]
    pub placement: queues::QueuePlacement,
    #[serde(default)]
    pub mirror_origins: Vec<String>,
    #[serde(default)]
    pub policy: TransferPolicy,
    #[serde(default)]
    pub metrics: TransferMetrics,
    #[serde(default)]
    pub expected_sha256: Option<String>,
    #[serde(default)]
    pub verification: Verification,
    #[serde(default)]
    pub durable_bytes: u64,
    /// A candidate checkpoint exists; resume still revalidates file and server.
    #[serde(default)]
    pub resumable: bool,
    pub id: Uuid,
    /// State/configuration revision for optimistic commands. Durable progress
    /// advances Snapshot.cursor without invalidating an unchanged intention.
    pub revision: u64,
    pub generation: u64,
    pub name: String,
    /// Origin only, never userinfo, signed query strings or URL paths.
    pub source: String,
    pub destination: PathBuf,
    pub state: JobState,
    pub received: u64,
    pub total: Option<u64>,
    /// A local fingerprint is NOT verification against an external reference.
    pub local_sha256: Option<String>,
    pub problem: Option<Problem>,
}

/// Preferences shared by interactive clients. Closing a client never stops the service.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    pub revision: u64,
    pub compact: bool,
    pub confirm_exit: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            revision: 0,
            compact: false,
            confirm_exit: true,
        }
    }
}

/// Live work outside the HTTP catalog. Counts never include idle listeners,
/// completed history, credentials, paths or work from a different profile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackgroundTransfers {
    pub media: u16,
    pub torrents: u16,
    pub files: u16,
    pub uploads: u16,
    pub sharing: u16,
}

impl BackgroundTransfers {
    pub fn running(self) -> impl Iterator<Item = (tool_forms::Group, u16)> {
        use tool_forms::Group;
        [
            (Group::Media, self.media),
            (Group::Torrents, self.torrents),
            (Group::Files, self.files),
            (Group::Uploads, self.uploads),
            (Group::Sharing, self.sharing),
        ]
        .into_iter()
        .filter(|(_, count)| *count != 0)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub appearance: Appearance,
    pub background: BackgroundTransfers,
    /// IPC21: one durable profile schedule; missing observations never default.
    pub schedule: ScheduleState,
    /// IPC20: policy intent and bounded cohort progress, never a public job list.
    pub profile_control: ProfileControl,
    /// IPC17: logical quotas and generation-fenced unspent reservations.
    pub storage_budget: storage::StorageBudget,
    /// IPC16: enforced per-record/control limits, separate from pool quotas.
    pub metadata_limits: storage::MetadataLimits,
    /// IPC15: exact logical accounting; not physical disk use or a byte quota.
    pub storage: storage::StorageUsage,
    /// IPC14: jobs is the hot control view, not the complete retained catalog.
    #[serde(default)]
    pub catalog: catalog::CatalogStatus,
    #[serde(default)]
    pub transfer_defaults: options::TransferDefaults,
    #[serde(default)]
    pub transfer_profiles: Vec<options::TransferProfileSummary>,
    #[serde(default)]
    pub queues: Vec<queues::QueueSummary>,
    #[serde(default)]
    pub batches: Vec<batch::BatchSummary>,
    #[serde(default)]
    pub limits: GlobalLimits,
    #[serde(default)]
    pub limits_revision: u64,
    pub cursor: u64,
    pub jobs: Vec<Job>,
}

impl Snapshot {
    /// Active workers in this profile, independent of the current catalog page.
    pub fn active_transfers(&self) -> u16 {
        self.background
            .running()
            .fold(self.catalog.active, |sum, (_, count)| {
                sum.saturating_add(count)
            })
    }

    /// The currently displayed page can be filtered or empty during a transfer.
    pub fn has_running_jobs(&self) -> bool {
        self.active_transfers() > 0
            || self.jobs.iter().any(|job| {
                matches!(
                    job.state,
                    JobState::Queued
                        | JobState::Transferring
                        | JobState::Pausing
                        | JobState::Cancelling
                        | JobState::Finalizing
                )
            })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DurableEvent {
    pub sequence: u64,
    #[serde(flatten)]
    pub change: EventChange,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventChange {
    Job { job: Box<Job> },
    Retired { receipt: library::RetiredRecord },
}
impl DurableEvent {
    pub fn job(&self) -> Option<&Job> {
        match &self.change {
            EventChange::Job { job } => Some(job),
            EventChange::Retired { .. } => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Command {
    Workflow(workflows::WorkflowRequest),
    Automation(automation::AutomationRequest),
    Torrent(torrents::TorrentRequest),
    FileTransfer(file_transfers::FileTransferRequest),
    Upload(uploads::UploadRequest),
    Sharing(sharing::SharingRequest),

    Provider(providers::ProviderRequest),
    Media(media_stream::MediaRequest),
    Discover(discovery::DiscoveryRequest),
    BrowserCapture {
        identity: browser_capture::CaptureIdentity,
        action: browser_capture::CaptureAction,
    },
    ControlSelection {
        request_id: Uuid,
        action: selection::SelectionAction,
        #[serde(deserialize_with = "selection::bounded_vec")]
        targets: Vec<selection::SelectionTarget>,
    },
    ListJobs {
        request_id: Uuid,
        query: catalog::JobQuery,
    },
    ListLibrary {
        request_id: Uuid,
        query: library::LibraryQuery,
    },
    RetireRecord {
        id: Uuid,
        expected_revision: u64,
    },
    ArtifactTarget {
        id: Uuid,
        expected_revision: u64,
    },
    CreateTransferProfile {
        config: options::TransferProfileConfig,
        idempotency_key: Uuid,
    },
    PatchTransferProfile {
        id: Uuid,
        expected_revision: u64,
        config: options::TransferProfileConfig,
    },
    RemoveTransferProfile {
        id: Uuid,
        expected_revision: u64,
    },
    SetTransferDefaults {
        defaults: options::TransferDefaults,
        expected_revision: u64,
    },
    PreviewOptions {
        request_id: Uuid,
        selection: queues::QueueSelection,
        fields: options::PolicyOverrides,
    },
    PreviewJobOptions {
        request_id: Uuid,
        id: Uuid,
        expected_revision: u64,
        patch: options::JobOptionsPatch,
    },
    PreviewBatchOptions {
        request_id: Uuid,
        id: Uuid,
        expected_revision: u64,
        selection: queues::QueueSelection,
        patch: options::PolicyPatch,
        inherit_directory: bool,
    },
    ApplyJobOptions {
        id: Uuid,
        expected_revision: u64,
        patch: options::JobOptionsPatch,
        stamp: options::ConfigurationStamp,
    },
    CreateBatchToQueue {
        text: String,
        directory: batch::BatchDirectory,
        name: String,
        idempotency_key: Uuid,
        options: batch::BatchQueueOptions,
    },
    ConfigureBatchQueue {
        id: Uuid,
        expected_revision: u64,
        options: batch::BatchQueueOptions,
        /// Explicitly replaces directories of ALL unaccepted rows, including
        /// edited paths; preserves their file names and every accepted job.
        inherit_directory: bool,
    },
    CreateQueue {
        config: queues::QueueConfig,
        idempotency_key: Uuid,
    },
    PatchQueue {
        id: Uuid,
        expected_revision: u64,
        config: queues::QueueConfig,
    },
    RemoveQueue {
        id: Uuid,
        expected_revision: u64,
    },
    AddToQueue {
        start_mode: StartMode,
        url: String,
        idempotency_key: Uuid,
        expected_sha256: Option<String>,
        options: queues::QueueAddOptions,
    },
    SetJobQueue {
        id: Uuid,
        expected_revision: Option<u64>,
        selection: queues::QueueSelection,
        priority: queues::Priority,
        inherit_policy: bool,
    },
    CreateBatch {
        text: String,
        directory: PathBuf,
        name: String,
        idempotency_key: Uuid,
    },
    InspectBatch {
        id: Uuid,
    },
    InspectPackages {
        request_id: Uuid,
        id: Uuid,
        expected_revision: u64,
    },
    EditPackages {
        request_id: Uuid,
        id: Uuid,
        expected_revision: u64,
        edit: packages::PackageEdit,
    },
    InspectBatchOrigin {
        request_id: Uuid,
        id: Uuid,
    },
    PatchBatch {
        id: Uuid,
        expected_revision: u64,
        entries: Vec<batch::BatchEntryPatch>,
    },
    SubmitBatch {
        id: Uuid,
        expected_revision: u64,
        start_mode: StartMode,
    },
    RemoveBatch {
        id: Uuid,
        expected_revision: u64,
    },
    Add {
        #[serde(default)]
        start_mode: StartMode,
        #[serde(default)]
        policy: TransferPolicy,
        url: String,
        destination: PathBuf,
        idempotency_key: Uuid,
        #[serde(default)]
        expected_sha256: Option<String>,
    },
    List,
    GetProfileControl,
    GetSchedule,
    PreviewSchedule {
        request_id: Uuid,
        spec: WeeklySchedule,
        limit: u8,
    },
    UpdateSchedule {
        request_id: Uuid,
        expected_revision: u64,
        change: ScheduleChange,
    },
    PauseProfile {
        request_id: Uuid,
        expected_revision: u64,
    },
    ContinueProfile {
        request_id: Uuid,
        expected_revision: u64,
    },
    SetPolicy {
        id: Uuid,
        policy: TransferPolicy,
        expected_revision: Option<u64>,
    },
    SetMirrors {
        id: Uuid,
        urls: Vec<String>,
        expected_revision: Option<u64>,
    },
    SetAppearance {
        request_id: Uuid,
        expected_revision: u64,
        compact: bool,
        confirm_exit: bool,
    },
    SetLimits {
        limits: GlobalLimits,
        expected_revision: u64,
    },
    SetStorageQuotas {
        quotas: storage::StorageQuotas,
        expected_revision: u64,
    },
    Inspect {
        id: Uuid,
    },
    Start {
        id: Uuid,
        expected_revision: Option<u64>,
    },
    Cancel {
        id: Uuid,
        expected_revision: Option<u64>,
    },
    Pause {
        id: Uuid,
        expected_revision: Option<u64>,
    },
    Resume {
        id: Uuid,
        expected_revision: Option<u64>,
    },
    Retry {
        id: Uuid,
        expected_revision: Option<u64>,
    },
    ReplaceSource {
        id: Uuid,
        new_url: String,
        expected_revision: Option<u64>,
    },
    RenewSource {
        id: Uuid,
        new_url: String,
        expected_revision: Option<u64>,
    },
    Observe {
        after: u64,
    },
    Shutdown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
// Keep the bounded job inline: control queues are capped and replies
// contain no file payload. Boxing every inspection would add an allocation to
// the 4-Hz client path merely to reduce this small stack value.
#[allow(clippy::large_enum_variant)]
pub enum Reply {
    Workflow(workflows::WorkflowReply),
    Automation(automation::AutomationReply),
    Torrent(torrents::TorrentReply),
    FileTransfer(file_transfers::FileTransferReply),
    Upload(uploads::UploadReply),
    Sharing(sharing::SharingReply),

    Provider(providers::ProviderReply),
    Media(media_stream::MediaReply),
    Discovery(discovery::DiscoveryReply),
    BrowserCapture(browser_capture::CaptureStatus),
    Selection(selection::SelectionReport),
    Schedule(ScheduleState),
    SchedulePreview(SchedulePreview),
    ProfileControl(ProfileControl),
    StorageQuotas {
        quotas: storage::StorageQuotas,
        revision: u64,
    },
    Jobs(catalog::JobPage),
    Library(library::LibraryPage),
    RetiredRecord(library::RetiredRecord),
    ArtifactTarget(library::ArtifactTarget),
    FileAction(library::FileActionResult),
    TransferProfile(options::TransferProfile),
    TransferProfileRemoved {
        id: Uuid,
    },
    TransferDefaults(options::TransferDefaults),
    Options(options::OptionsPreview),
    Queue(queues::Queue),
    QueueRemoved {
        id: Uuid,
    },
    Batch(batch::Batch),
    Packages(packages::PackageDetail),
    BatchOrigin(packages::JobOriginDetail),
    BatchRemoved {
        id: Uuid,
    },
    Limits {
        limits: GlobalLimits,
        revision: u64,
    },
    Appearance {
        request_id: Uuid,
        appearance: Appearance,
    },
    Snapshot(Snapshot),
    Job(Job),
    Events {
        cursor: u64,
        reset_required: bool,
        events: Vec<DurableEvent>,
    },
    Accepted,
    Error(Problem),
}

#[derive(Serialize, Deserialize)]
pub struct Hello {
    pub version: u32,
    pub profile: String,
    pub challenge: [u8; 32],
}

#[derive(Serialize, Deserialize)]
pub struct Welcome {
    pub version: u32,
    pub profile: String,
    pub capabilities: Vec<String>,
    pub proof: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct Request {
    pub request_id: Uuid,
    pub command: Command,
}

#[derive(Serialize, Deserialize)]
pub struct Response {
    pub request_id: Uuid,
    pub reply: Reply,
}

#[cfg(test)]
mod integrity_tests {
    use super::*;

    #[tokio::test]
    async fn worst_escaped_public_diagnostics_fit_jobs_and_the_hot_control_frame() {
        let mut response = maximum_control_snapshot(1024);
        let Reply::Snapshot(snapshot) = &mut response.reply else {
            unreachable!()
        };
        for job in &mut snapshot.jobs {
            job.problem = Some(Problem::new(
                &"\0".repeat(storage::MAX_DIAGNOSTIC_CODE_BYTES),
                &"\0".repeat(storage::MAX_DIAGNOSTIC_TEXT_BYTES),
                &"\0".repeat(storage::MAX_DIAGNOSTIC_TEXT_BYTES),
            ));
            job.problem.as_mut().unwrap().abbreviated = true;
            job.metrics.reason = "\0".repeat(storage::MAX_METRIC_REASON_BYTES);
            assert!(serde_json::to_vec(job).unwrap().len() <= storage::MAX_PUBLIC_JOB_BYTES);
        }
        let encoded = serde_json::to_vec(&response).unwrap();
        assert!(encoded.len() <= MAX_FRAME);
        eprintln!(
            "IPC16 hot128 worst diagnostics: {} / {MAX_FRAME}",
            encoded.len()
        );
        let (mut writer, mut reader) = tokio::io::duplex(8192);
        let send = tokio::spawn(async move {
            transport::write_frame(&mut writer, &response)
                .await
                .unwrap()
        });
        let _: Response = transport::read_frame(&mut reader).await.unwrap();
        send.await.unwrap();
    }

    #[test]
    fn bounded_batch_review_and_all_submission_results_fit_the_control_frame() {
        use batch::*;
        let entry = BatchEntry {
            metalink: None,
            current_job: None,
            retired_record: Some(library::RetiredRecord {
                id: Uuid::nil(),
                previous_revision: u64::MAX - 1,
                revision: u64::MAX,
                sequence: u64::MAX,
            }),
            placement: queues::QueuePlacement {
                policy_origins: None,
                queue_id: Uuid::from_u128(u128::MAX),
                priority: queues::Priority::Normal,
                order: u64::MAX,
                policy_origin: queues::OptionOrigin::Queue {
                    id: Uuid::from_u128(u128::MAX),
                    revision: u64::MAX,
                },
                directory_origin: queues::OptionOrigin::Queue {
                    id: Uuid::from_u128(u128::MAX),
                    revision: u64::MAX,
                },
            },
            directory_origin: queues::OptionOrigin::Queue {
                id: Uuid::from_u128(u128::MAX),
                revision: u64::MAX,
            },
            id: u16::MAX,
            name: "n".repeat(255),
            source: "s".repeat(256),
            destination: "\\".repeat(1024).into(),
            selected: true,
            job_id: Some(Uuid::nil()),
            problem: Some(Problem::new(
                &"x".repeat(64),
                &"\\".repeat(128),
                &"\"".repeat(208),
            )),
            duplicates: vec![
                DuplicateEvidence {
                    kind: DuplicateKind::SameDestination,
                    target: DuplicateTarget::Job {
                        job_id: Uuid::nil()
                    }
                };
                4
            ],
            total: Some(u64::MAX),
        };
        let submission = BatchSubmission {
            expected_revision: u64::MAX,
            start_mode: StartMode::Immediate,
            results: vec![
                BatchEntryResult {
                    entry_id: u16::MAX,
                    status: BatchEntryStatus::Rejected,
                    job_id: Some(Uuid::nil()),
                    problem: entry.problem.clone(),
                };
                MAX_BATCH_ENTRIES
            ],
        };
        let mut review = Batch {
            placement: Some(batch::BatchPlacement {
                policy_origins: None,
                configuration_stamp: None,
                queue_id: Uuid::from_u128(u128::MAX),
                queue_revision: u64::MAX,
                priority: queues::Priority::High,
                policy: TransferPolicy::default(),
                policy_origin: queues::OptionOrigin::Queue {
                    id: Uuid::from_u128(u128::MAX),
                    revision: u64::MAX,
                },
            }),
            directory_origin: queues::OptionOrigin::Queue {
                id: Uuid::from_u128(u128::MAX),
                revision: u64::MAX,
            },
            id: Uuid::nil(),
            revision: u64::MAX,
            name: "\\".repeat(MAX_BATCH_NAME_BYTES),
            directory: "\\".repeat(1024).into(),
            entries: vec![entry; MAX_BATCH_ENTRIES],
            last_submission: Some(submission),
        };
        let bytes = serde_json::to_vec(&Reply::Batch(review.clone())).unwrap();
        assert!(
            bytes.len() < MAX_FRAME / 4,
            "one batch must stay below1MiB, observed{}",
            bytes.len()
        );
        let Reply::Batch(decoded) = serde_json::from_slice::<Reply>(&bytes).unwrap() else {
            panic!("batch")
        };
        assert_eq!(decoded.entries.len(), MAX_BATCH_ENTRIES);
        assert_eq!(
            decoded.last_submission.unwrap().results.len(),
            MAX_BATCH_ENTRIES
        );
        let Reply::Snapshot(maximum) = maximum_control_snapshot(1024).reply else {
            panic!("snapshot")
        };
        let mut projection = BatchJob::from(&maximum.jobs[0]);
        let origins = options::PolicyOrigins::uniform(queues::OptionOrigin::Profile {
            id: Uuid::from_u128(u128::MAX),
            revision: u64::MAX,
        });
        projection.placement.policy_origins = Some(origins.clone());
        for row in &mut review.entries {
            row.retired_record = None;
            row.job_id = Some(projection.id);
            row.current_job = Some(projection.clone());
            row.placement.policy_origins = Some(origins.clone());
        }
        assert!(review.projections_valid());
        let projected = serde_json::to_vec(&Reply::Batch(review)).unwrap();
        assert!(
            projected.len() < MAX_FRAME / 4,
            "Batch128 current projections exceeded1MiB: {}",
            projected.len()
        );
        eprintln!(
            "IPC13 Batch128 max capture/current projections: {} / {} bytes",
            projected.len(),
            MAX_FRAME / 4
        );
        let Reply::Batch(decoded) = serde_json::from_slice::<Reply>(&projected).unwrap() else {
            panic!("batch")
        };
        assert!(decoded.projections_valid());
    }

    #[test]
    fn omitted_start_mode_is_immediate_and_held_roundtrips_with_explicit_state() {
        let value = serde_json::json!({
            "op": "add", "url": "https://example.test/file", "destination": "file.bin",
            "idempotency_key": Uuid::new_v4()
        });
        let legacy: Command = serde_json::from_value(value.clone()).unwrap();
        assert!(matches!(
            legacy,
            Command::Add {
                start_mode: StartMode::Immediate,
                ..
            }
        ));
        let mut held = value;
        held["start_mode"] = "held".into();
        let decoded: Command = serde_json::from_value(held).unwrap();
        assert!(matches!(
            decoded,
            Command::Add {
                start_mode: StartMode::Held,
                ..
            }
        ));
        assert_eq!(
            serde_json::to_value(&decoded).unwrap()["start_mode"],
            "held"
        );
        assert!(!JobState::Held.is_terminal());
        assert_ne!(JobState::Held.label(false), JobState::Queued.label(false));
        assert_eq!(serde_json::to_value(JobState::Held).unwrap(), "held");
        let start = Command::Start {
            id: Uuid::new_v4(),
            expected_revision: Some(3),
        };
        let roundtrip: Command =
            serde_json::from_slice(&serde_json::to_vec(&start).unwrap()).unwrap();
        assert!(matches!(
            roundtrip,
            Command::Start {
                expected_revision: Some(3),
                ..
            }
        ));
    }

    #[test]
    fn job_admission_and_writer_limits_are_bounded_and_legacy_defaults_stay_conservative() {
        let mut legacy = serde_json::to_value(GlobalLimits::default()).unwrap();
        legacy.as_object_mut().unwrap().remove("active_jobs");
        let decoded: GlobalLimits = serde_json::from_value(legacy).unwrap();
        assert_eq!(decoded.active_jobs, 4);
        for ceiling in [1, 4, 50, 64] {
            assert!(
                GlobalLimits {
                    active_jobs: ceiling,
                    volume_writers: ceiling,
                    ..Default::default()
                }
                .validate()
                .is_ok()
            );
        }
        for invalid in [0, 65, u16::MAX] {
            assert!(
                GlobalLimits {
                    active_jobs: invalid,
                    ..Default::default()
                }
                .validate()
                .is_err()
            );
            assert!(
                GlobalLimits {
                    volume_writers: invalid,
                    ..Default::default()
                }
                .validate()
                .is_err()
            );
        }
    }

    fn maximum_control_snapshot(destination_bytes: usize) -> Response {
        let name = "n".repeat(255);
        let destination = format!(
            "\\\\?\\C:\\{}{}",
            "x\\".repeat((destination_bytes - 7 - name.len()) / 2),
            name
        );
        assert_eq!(destination.len(), destination_bytes);
        let origin = |last: char| {
            format!(
                "https://{}.{}.{}.{}",
                "a".repeat(63),
                "b".repeat(63),
                "c".repeat(63),
                last.to_string().repeat(56)
            )
        };
        assert_eq!(origin('d').len(), 256);
        let job = Job {
            placement: queues::QueuePlacement {
                policy_origins: None,
                queue_id: Uuid::from_u128(u128::MAX),
                priority: queues::Priority::Normal,
                order: u64::MAX,
                policy_origin: queues::OptionOrigin::Queue {
                    id: Uuid::from_u128(u128::MAX),
                    revision: u64::MAX,
                },
                directory_origin: queues::OptionOrigin::Queue {
                    id: Uuid::from_u128(u128::MAX),
                    revision: u64::MAX,
                },
            },
            mirror_origins: ['e', 'f', 'g', 'h'].map(origin).into(),
            policy: TransferPolicy {
                mode: TransferMode::Sequential,
                max_streams: 64,
                bytes_per_second: Some(u64::MAX),
            },
            metrics: TransferMetrics {
                useful_bytes_per_second: u64::MAX,
                eta_seconds: Some(u64::MAX),
                active_streams: 64,
                // Conservative envelope above every current static/Debug reason,
                // including worst JSON escaping rather than only display bytes.
                reason: "\\".repeat(256),
            },
            expected_sha256: Some("f".repeat(64)),
            verification: Verification::NotRequested,
            durable_bytes: u64::MAX,
            resumable: false,
            id: Uuid::from_u128(u128::MAX),
            revision: u64::MAX,
            generation: u64::MAX,
            name,
            source: origin('d'),
            destination: destination.into(),
            state: JobState::Transferring,
            received: u64::MAX,
            total: Some(u64::MAX),
            local_sha256: Some("f".repeat(64)),
            // Current static problems are <=400 combined UTF-8 bytes (the
            // longest current literal has 212). Reserve 400 and worst escaping.
            problem: Some(Problem::new(
                &"e".repeat(64),
                &"\"".repeat(128),
                &"\\".repeat(208),
            )),
        };
        Response {
            request_id: Uuid::from_u128(u128::MAX),
            reply: Reply::Snapshot(Snapshot {
                background: BackgroundTransfers {
                    media: u16::MAX,
                    torrents: u16::MAX,
                    files: u16::MAX,
                    uploads: u16::MAX,
                    sharing: u16::MAX,
                },
                appearance: Appearance {
                    revision: u64::MAX,
                    compact: false,
                    confirm_exit: false,
                },
                schedule: Default::default(),
                profile_control: Default::default(),
                storage_budget: Default::default(),
                metadata_limits: Default::default(),
                storage: storage::StorageUsage {
                    revision: i64::MAX as u64,
                    job_json_bytes: i64::MAX as u64,
                    job_anchors: i64::MAX as u64,
                    accepted_requests: i64::MAX as u64,
                    retired_jobs: i64::MAX as u64,
                    ledger_blocks: i64::MAX as u64,
                    ledger_generations: i64::MAX as u64,
                    events: i64::MAX as u64,
                    ..Default::default()
                },
                catalog: catalog::CatalogStatus {
                    total: 512,
                    resident: 128,
                    active: 64,
                    ..Default::default()
                },
                transfer_defaults: Default::default(),
                transfer_profiles: Vec::new(),
                queues: (0..queues::MAX_QUEUES)
                    .map(|_| {
                        let mut queue = queues::Queue::general();
                        queue.id = Uuid::new_v4();
                        queue.config.name = "\\".repeat(128);
                        queue.config.directory = Some("\\".repeat(4096).into());
                        queues::QueueSummary {
                            resolved: None,
                            effective_policy: queue.effective_policy(),
                            policy_origin: queue.policy_origin(),
                            queue,
                            active: 64,
                            waiting: 512,
                            held: 512,
                        }
                    })
                    .collect(),
                batches: (0..batch::MAX_BATCHES)
                    .map(|_| batch::BatchSummary {
                        id: Uuid::from_u128(u128::MAX),
                        revision: u64::MAX,
                        name: "\\".repeat(batch::MAX_BATCH_NAME_BYTES),
                        entries: u16::MAX,
                        selected: u16::MAX,
                        accepted: u16::MAX,
                    })
                    .collect(),
                limits: GlobalLimits {
                    active_jobs: 64,
                    global_streams: 64,
                    host_streams: 64,
                    volume_writers: 4,
                    global_bytes_per_second: Some(u64::MAX),
                    host_bytes_per_second: Some(u64::MAX),
                },
                limits_revision: u64::MAX,
                cursor: u64::MAX,
                jobs: vec![job; catalog::MAX_HOT_JOBS],
            }),
        }
    }

    #[tokio::test]
    async fn maximum_control_snapshot_fits_the_frame_and_roundtrips_all_128_hot_jobs() {
        for destination_bytes in [512, 1024] {
            let response = maximum_control_snapshot(destination_bytes);
            let encoded = serde_json::to_vec(&response).unwrap();
            assert!(
                encoded.len() > 256 * 1024,
                "the maximum hot/configuration envelope must be exercised"
            );
            assert!(
                encoded.len() < MAX_FRAME,
                "{} bytes exceeds the F3 frame",
                encoded.len()
            );
            // One MiB remains for future compatible fields; growth beyond it
            // requires revisiting this budget, not silently hiding jobs.
            assert!(encoded.len() <= 3 * 1024 * 1024);
            println!(
                "IPC14 hot128 destination{destination_bytes}: {} bytes / {MAX_FRAME}",
                encoded.len()
            );
            let (mut writer, mut reader) = tokio::io::duplex(8192);
            let send = tokio::spawn(async move {
                transport::write_frame(&mut writer, &response)
                    .await
                    .unwrap()
            });
            let decoded: Response = transport::read_frame(&mut reader).await.unwrap();
            send.await.unwrap();
            let Reply::Snapshot(snapshot) = decoded.reply else {
                panic!("snapshot reply required")
            };
            assert_eq!(snapshot.jobs.len(), catalog::MAX_HOT_JOBS);
            assert!(snapshot.jobs.iter().all(|job| job.mirror_origins.len() == 4
                && job.destination.to_string_lossy().len() == destination_bytes));
        }
    }

    #[test]
    fn library_edges_validate_positions_both_directions_and_required_wire_position() {
        use catalog::PageDirection;
        use library::*;
        let Reply::Snapshot(snapshot) = maximum_control_snapshot(1024).reply else {
            unreachable!()
        };
        let request_id = Uuid::new_v4();
        let mut query = LibraryQuery {
            filter: LibraryFilter::History,
            limit: 2,
            ..Default::default()
        };
        query.cursor = Some(LibraryCursor {
            revision: 7,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: 4,
            direction: PageDirection::Older,
        });
        let cursor_for = |edge_ordinal, direction| LibraryCursor {
            revision: 7,
            query_fingerprint: query.fingerprint(),
            edge_ordinal,
            direction,
        };
        let entries = snapshot
            .jobs
            .into_iter()
            .take(2)
            .enumerate()
            .map(|(index, mut job)| {
                job.id = Uuid::from_u128(index as u128 + 1);
                job.state = JobState::Cancelled;
                LibraryEntry {
                    job,
                    ordinal: 3 - index as u64,
                    recorded_at: None,
                    can_open: false,
                    can_retire: true,
                }
            })
            .collect();
        let page = LibraryPage {
            request_id,
            query: query.clone(),
            revision: 7,
            total: 4,
            offset: 1,
            entries,
            older: Some(cursor_for(2, PageDirection::Older)),
            newer: Some(cursor_for(3, PageDirection::Newer)),
            retired_record: None,
        };
        assert!(page.matches(request_id, &query));
        let mut newer_query = query.clone();
        newer_query.cursor.as_mut().unwrap().direction = PageDirection::Newer;
        newer_query.cursor.as_mut().unwrap().edge_ordinal = 1;
        let mut toward_newer = page.clone();
        toward_newer.query = newer_query.clone();
        assert!(toward_newer.matches(request_id, &newer_query));
        let mut malformed = page.clone();
        malformed.offset = u64::MAX;
        assert!(!malformed.matches(request_id, &query));
        let mut malformed = page.clone();
        malformed.offset = 0;
        assert!(!malformed.matches(request_id, &query));
        let mut malformed = page.clone();
        malformed.older = None;
        assert!(!malformed.matches(request_id, &query));
        let mut malformed = page.clone();
        malformed.newer = None;
        assert!(!malformed.matches(request_id, &query));
        let mut malformed = page.clone();
        malformed.newer.as_mut().unwrap().direction = PageDirection::Older;
        assert!(!malformed.matches(request_id, &query));
        let mut malformed = page.clone();
        malformed.older.as_mut().unwrap().edge_ordinal += 1;
        assert!(!malformed.matches(request_id, &query));
        let mut malformed = page.clone();
        malformed.entries.reverse();
        assert!(!malformed.matches(request_id, &query));
        let mut malformed = page.clone();
        malformed.entries[1].job.id = malformed.entries[0].job.id;
        assert!(!malformed.matches(request_id, &query));
        let mut malformed = page.clone();
        malformed.query.cursor.as_mut().unwrap().direction = PageDirection::Newer;
        assert!(!malformed.matches(request_id, &malformed.query));
        let mut wire = serde_json::to_value(&page).unwrap();
        wire.as_object_mut().unwrap().remove("offset");
        assert!(serde_json::from_value::<LibraryPage>(wire).is_err());
    }

    #[tokio::test]
    async fn maximum_library_page_with_escaped_query_and_jobs_fits_and_roundtrips() {
        use library::*;
        let Reply::Snapshot(snapshot) = maximum_control_snapshot(1024).reply else {
            unreachable!()
        };
        let query = LibraryQuery {
            filter: LibraryFilter::History,
            search: "\\".repeat(MAX_LIBRARY_SEARCH_BYTES),
            ..Default::default()
        };
        let entries = snapshot
            .jobs
            .into_iter()
            .take(usize::from(MAX_LIBRARY_PAGE))
            .enumerate()
            .map(|(index, mut job)| {
                job.id = Uuid::from_u128(index as u128 + 1);
                job.state = JobState::Completed;
                LibraryEntry {
                    job,
                    ordinal: 512 - index as u64,
                    recorded_at: Some(i64::MAX as u64),
                    can_open: true,
                    can_retire: true,
                }
            })
            .collect();
        let request_id = Uuid::new_v4();
        let page = LibraryPage {
            request_id,
            query: query.clone(),
            revision: i64::MAX as u64,
            total: 512,
            entries,
            offset: 0,
            newer: None,
            older: Some(LibraryCursor {
                revision: i64::MAX as u64,
                query_fingerprint: query.fingerprint(),
                edge_ordinal: 481,
                direction: catalog::PageDirection::Older,
            }),
            retired_record: None,
        };
        assert!(page.matches(request_id, &query));
        let response = Response {
            request_id,
            reply: Reply::Library(page),
        };
        let encoded = serde_json::to_vec(&response).unwrap();
        assert!(encoded.len() < MAX_FRAME);
        eprintln!(
            "F4 Library32 query256 maximum jobs escaped: {} / {MAX_FRAME}",
            encoded.len()
        );
        let (mut writer, mut reader) = tokio::io::duplex(65536);
        let send = tokio::spawn(async move {
            transport::write_frame(&mut writer, &response)
                .await
                .unwrap();
        });
        let decoded: Response = transport::read_frame(&mut reader).await.unwrap();
        send.await.unwrap();
        let Reply::Library(decoded) = decoded.reply else {
            panic!("library")
        };
        assert!(decoded.matches(request_id, &query));
        assert_eq!(decoded.entries.len(), 32);
    }

    #[test]
    fn reference_normalizes_only_a_complete_hex_digest() {
        assert_eq!(
            normalize_sha256(&format!(" \n{}\t", "AB".repeat(32))).unwrap(),
            "ab".repeat(32)
        );
        for value in [
            String::new(),
            "a".repeat(63),
            "a".repeat(65),
            "g".repeat(64),
            "é".repeat(32),
            format!("{} file.bin", "a".repeat(64)),
        ] {
            assert_eq!(normalize_sha256(&value).unwrap_err().code, "invalid_sha256");
        }
    }

    #[tokio::test]
    async fn maximum_profile_catalog_and_applied_sources_fit_the_bounded_frame() {
        use options::*;
        use queues::OptionOrigin;
        let mut response = maximum_control_snapshot(1024);
        let Reply::Snapshot(snapshot) = &mut response.reply else {
            unreachable!()
        };
        let source = OptionOrigin::Profile {
            id: Uuid::from_u128(u128::MAX),
            revision: u64::MAX,
        };
        let origins = PolicyOrigins::uniform(source);
        let directory = Some(std::path::PathBuf::from("\\".repeat(512)));
        snapshot.transfer_defaults.directory = directory.clone();
        snapshot.transfer_defaults.revision = u64::MAX;
        snapshot.transfer_profiles = (0..MAX_TRANSFER_PROFILES)
            .map(|_| TransferProfileSummary {
                profile: TransferProfile {
                    id: Uuid::from_u128(u128::MAX),
                    revision: u64::MAX,
                    config: TransferProfileConfig {
                        name: "\\".repeat(128),
                        overrides: TransferOverrides {
                            policy: PolicyOverrides::from_policy(&TransferPolicy {
                                max_streams: 64,
                                bytes_per_second: Some(u64::MAX),
                                ..Default::default()
                            }),
                            directory: Override::Set(directory.clone()),
                        },
                    },
                },
                policy: TransferPolicy::default(),
                origins: origins.clone(),
                directory: directory.clone(),
                directory_origin: source,
            })
            .collect();
        for job in &mut snapshot.jobs {
            job.placement.policy_origins = Some(origins.clone());
            job.placement.policy_origin = OptionOrigin::Mixed;
        }
        for summary in &mut snapshot.queues {
            summary.queue.config.profile = Some(Uuid::from_u128(u128::MAX));
            summary.queue.config.overrides = snapshot.transfer_profiles[0]
                .profile
                .config
                .overrides
                .clone();
            summary.resolved = Some(ResolvedOptions {
                policy: summary.effective_policy.clone(),
                origins: origins.clone(),
                directory: directory.clone(),
                directory_origin: source,
                stamp: ConfigurationStamp {
                    global_revision: u64::MAX,
                    queue: summary.queue.selection(),
                    profile: Some(ProfileSelection {
                        id: Uuid::from_u128(u128::MAX),
                        revision: u64::MAX,
                    }),
                },
            });
        }
        let encoded = serde_json::to_vec(&response).unwrap();
        assert!(encoded.len() < MAX_FRAME, "{} / {MAX_FRAME}", encoded.len());
        println!(
            "IPC14 profiles32 queues32 hot128 appliedSources: {} / {MAX_FRAME}",
            encoded.len()
        );
        let (mut writer, mut reader) = tokio::io::duplex(8192);
        let send = tokio::spawn(async move {
            transport::write_frame(&mut writer, &response)
                .await
                .unwrap()
        });
        let decoded: Response = transport::read_frame(&mut reader).await.unwrap();
        send.await.unwrap();
        let Reply::Snapshot(snapshot) = decoded.reply else {
            panic!("snapshot")
        };
        assert_eq!(snapshot.jobs.len(), catalog::MAX_HOT_JOBS);
        assert_eq!(snapshot.transfer_profiles.len(), MAX_TRANSFER_PROFILES);
        assert!(
            snapshot
                .jobs
                .iter()
                .all(|job| job.placement.policy_origins.is_some())
        );
    }
}
