//! One bounded SQLite worker, never blocking a Tokio or UI thread.
use crate::batch::{
    BatchCommit, BatchPlannedEntry, BatchSubmissionPlan, MAX_BATCH_HISTORY, StoredBatch,
};
pub use crate::block_ledger::BlockRecord;
use crate::block_ledger::{MAX_BLOCKS, MAX_DELTA_BLOCKS, PAGE_BLOCKS};
use crate::metadata;
use liquid_protocol::{
    DurableEvent, EventChange, GlobalLimits, Job, JobState, Problem, StartMode, Uuid,
    batch::{
        BatchEntryResult, BatchEntryStatus, BatchSubmission, MAX_BATCH_ENTRIES,
        MAX_BATCH_NAME_BYTES, MAX_BATCH_TEXT_BYTES, MAX_BATCHES,
    },
    library::{LibraryPage, LibraryQuery, RetiredRecord},
    options::{MAX_PROFILE_HISTORY, MAX_TRANSFER_PROFILES, TransferDefaults, TransferProfile},
    queues::{GENERAL_QUEUE_ID, MAX_QUEUES, OptionOrigin, Priority, Queue},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::sync::{mpsc, oneshot};

pub(crate) mod browser_capture;
mod budget;
mod capacity_policy;
mod catalog;
mod job_pages;
mod library;
mod lookup;
#[cfg(test)]
mod package_tests;
mod profile_control;
#[cfg(test)]
mod queue_cap_tests;
mod schedule;
mod usage;

pub use profile_control::ProfileOwner;

// Version24 fences package-aware drafts and immutable job provenance.
// Version23 fences live aggregate queue budgets; no historical cells rewritten.
// Version22 adds the durable weekly schedule and its billed state.
// Version21 fences durable profile admission/stop provenance; fixed billed rows.
// Version20 fences the expanded quantity policy without reseeding schema19.
// Version19 charges durable quota/reservation rows and fences funded writes.
// Version18 fences bounded private metadata and public diagnostic projections.
// Version17 accounts original logical column bytes with transactional triggers.
// Version16 adds an atomic control catalog; it does not change residency limits.
// Version15 fences history indexes and minimal, non-executable retirement receipts.
// Version14 fences immutable evidence for legacy Add request reconciliation.
// Version13 fences reusable recipes, global defaults and field provenance.
// Version12 fences durable queue snapshots on batches and pending references.
// Version11 fences durable product queues and applied queue placements.
// Version10 adds durable link-batch intentions and their submission journal.
// Version9 fenced Held; version8 fenced admission/writer policy.
// Version25 fences the durable browser handoff journal and its accounting.
const SCHEMA_VERSION: u32 = 29;
const MAX_QUEUE_HISTORY: usize = 4096;

/// A probe never uses a mutable Job as evidence of the original request.
pub enum LegacyAddProbe {
    Missing,
    Replay { record: Box<StoredJob>, cursor: u64 },
    NeedsCanonical { job_id: Uuid },
    Retired { receipt: RetiredRecord, cursor: u64 },
}

#[derive(Clone)]
pub enum RetainedJob {
    Job(Box<StoredJob>),
    Retired(RetiredRecord),
}
impl RetainedJob {
    pub fn as_job(&self) -> Option<&StoredJob> {
        match self {
            Self::Job(record) => Some(record),
            Self::Retired(_) => None,
        }
    }
    pub fn into_job(self) -> Option<StoredJob> {
        match self {
            Self::Job(record) => Some(*record),
            Self::Retired(_) => None,
        }
    }
    pub fn id(&self) -> Uuid {
        match self {
            Self::Job(record) => record.job.id,
            Self::Retired(receipt) => receipt.id,
        }
    }
}
pub struct RetireCommit {
    pub receipt: RetiredRecord,
    pub cursor: u64,
}

pub use liquid_protocol::catalog::CatalogEpochs;
#[derive(Clone, Debug, PartialEq, Eq)]
/// Logical private JSON bytes, distinct from payload bytes and SQLite disk usage.
pub struct CatalogCounts {
    pub records: u64,
    pub metadata_bytes: u64,
    pub identities: u64,
    pub requests: u64,
    pub epochs: CatalogEpochs,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueCatalogCounts {
    pub queue_id: Uuid,
    pub total: u64,
    pub held: u64,
    pub queued: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogCandidate {
    pub id: Uuid,
    pub ordinal: u64,
    pub revision: u64,
    pub generation: u64,
    pub queue_id: Uuid,
    pub priority: Priority,
    pub enqueue_order: u64,
}

#[derive(Clone, Debug)]
pub struct CatalogStartup {
    pub cursor: u64,
    pub max_enqueue_order: u64,
    pub counts: CatalogCounts,
    pub recovery_pending: u64,
}
#[derive(Clone)]
pub struct RecoveryEntry {
    pub ordinal: u64,
    pub record: StoredJob,
}
impl std::fmt::Debug for RecoveryEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecoveryEntry")
            .field("ordinal", &self.ordinal)
            .field("id", &self.record.job.id)
            .field("revision", &self.record.job.revision)
            .finish()
    }
}
#[derive(Clone, Debug)]
pub struct RecoveryPage {
    pub entries: Vec<RecoveryEntry>,
    pub next: Option<u64>,
}
#[derive(Clone)]
pub struct LiteralProbe {
    pub entry_id: u16,
    pub url: String,
    pub destination: PathBuf,
    pub exclude_job_id: Option<Uuid>,
}
impl std::fmt::Debug for LiteralProbe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiteralProbe")
            .field("entry_id", &self.entry_id)
            .field("url", &"<redacted>")
            .field("destination", &"<redacted>")
            .field("exclude_job_id", &self.exclude_job_id)
            .finish()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiteralMatches {
    pub entry_id: u16,
    pub same_url: Option<Uuid>,
    pub same_destination: Option<Uuid>,
    pub destination_blocker: Option<Uuid>,
}

pub struct LegacyAddCommit {
    pub outcome: RetainedJob,
    pub cursor: u64,
    pub created: bool,
}
#[derive(Clone, Debug)]
pub struct BatchAcceptanceBudget {
    pub funded: Vec<u16>,
    pub rejected: Vec<(u16, Problem)>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct StoredJob {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renewal_binding: Option<crate::providers::RenewalBinding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch_origin: Option<liquid_protocol::packages::BatchOrigin>,
    #[serde(default)]
    pub mirrors: Vec<String>,
    #[serde(default)]
    pub mirror_index: usize,
    #[serde(default)]
    pub publication: Option<PublicationArtifact>,
    #[serde(default)]
    pub checkpoint: Option<crate::checkpoint::Checkpoint>,
    #[serde(default)]
    pub resume_pending: bool,
    /// Bounded diagnostic history; current generation remains monotonic.
    #[serde(default)]
    pub attempts: Vec<Attempt>,
    #[serde(default)]
    pub representation: Option<crate::representation::ObservedRepresentation>,
    pub job: Job,
    pub url: String,
    pub temporary: PathBuf,
}

/// A verified, synced copy on the destination volume, persisted before linking.
#[derive(Clone, Serialize, Deserialize)]
pub struct PublicationArtifact {
    pub path: PathBuf,
    pub identity: crate::file_identity::LocalFileIdentity,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Attempt {
    pub generation: u64,
    pub start_offset: u64,
    pub reason: AttemptReason,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttemptReason {
    Initial,
    Resume,
    Restart,
    SourceReplaced,
    SourceRenewed,
    MirrorRestart,
}

#[derive(Clone)]
pub struct Store {
    pub(crate) profile_dir: Arc<PathBuf>,
    pub(crate) database_path: Arc<PathBuf>,
    sender: mpsc::Sender<Message>,
    _worker: Arc<()>,
}
enum Operation {
    PublicationDelivery(Uuid, crate::automation::publications::Delivery),
    Capture(Box<browser_capture::Change>),
    Close,
    Load,
    ProfileControl,
    Schedule,
    PreviewSchedule {
        request_id: Uuid,
        spec: liquid_protocol::WeeklySchedule,
        now_ms: i64,
        limit: u8,
    },
    UpdateSchedule {
        request_id: Uuid,
        expected_revision: u64,
        change: liquid_protocol::schedule::ScheduleChange,
        owners: Vec<ProfileOwner>,
        now_ms: i64,
    },
    ReconcileSchedule {
        owners: Vec<ProfileOwner>,
        now_ms: i64,
    },
    PauseProfile {
        request_id: Uuid,
        expected_revision: u64,
        owners: Vec<ProfileOwner>,
        now_ms: i64,
    },
    ContinueProfile {
        request_id: Uuid,
        expected_revision: u64,
        now_ms: i64,
    },
    ForgetProfileMember(Uuid),
    StorageUsage,
    StorageBudget,
    SetStorageQuotas {
        quotas: liquid_protocol::storage::StorageQuotas,
        expected_revision: Option<u64>,
    },
    BeginAcceptance(Uuid),
    BeginBatchAcceptance {
        id: Uuid,
        expected_revision: u64,
        mode: StartMode,
    },
    ReleaseAcceptance(Option<Uuid>),
    AdmitReserved(StoredJob),
    ReserveLedger {
        id: Uuid,
        generation: u64,
        total: u64,
    },
    ReleaseExecution {
        id: Uuid,
        generation: u64,
    },
    ReconcileReservations,
    CatalogCounts,
    CatalogQueueCounts,
    CatalogCandidates,
    CatalogCandidatesExcluding(Vec<Uuid>),
    StartupCatalog,
    RecoveryPage(Option<u64>),
    JobPage {
        request_id: Uuid,
        query: liquid_protocol::catalog::JobQuery,
    },
    LiteralMatches(Vec<LiteralProbe>),
    RetiredJobs,
    RetainedJob(Uuid),
    BatchReferences(Vec<Uuid>),
    MaxEnqueueOrder,
    LibraryPage {
        request_id: Uuid,
        query: LibraryQuery,
    },
    RetireJob {
        id: Uuid,
        expected_revision: u64,
    },
    TransferDefaults,
    SetTransferDefaults {
        defaults: TransferDefaults,
        expected_revision: u64,
    },
    LoadTransferProfiles,
    ProfileByCreateKey {
        key: Uuid,
        fingerprint: String,
    },
    CreateTransferProfile {
        profile: TransferProfile,
        key: Uuid,
        fingerprint: String,
    },
    SaveTransferProfile {
        profile: TransferProfile,
        expected_revision: u64,
    },
    RemoveTransferProfile {
        id: Uuid,
        expected_revision: u64,
    },
    JobByKey {
        key: Uuid,
        fingerprint: String,
    },
    ProbeLegacyAdd {
        key: Uuid,
        intent: crate::legacy_add::Intent,
    },
    CommitLegacyAdd {
        key: Uuid,
        intent: crate::legacy_add::Intent,
        canonical: PathBuf,
        prepared: Option<StoredJob>,
    },
    LoadQueues,
    QueueByCreateKey {
        key: Uuid,
        fingerprint: String,
    },
    CreateQueue {
        queue: Queue,
        key: Uuid,
        fingerprint: String,
    },
    SaveQueue {
        queue: Queue,
        expected_revision: u64,
    },
    RemoveQueue {
        id: Uuid,
        expected_revision: u64,
    },
    LoadBatches,
    BatchByCreateKey(Uuid),
    CreateBatch(StoredBatch),
    SaveBatch {
        batch: StoredBatch,
        expected_revision: u64,
    },
    EditBatchPackages {
        id: Uuid,
        expected_revision: u64,
        edit: liquid_protocol::packages::PackageEdit,
    },
    RemoveBatch {
        id: Uuid,
        expected_revision: u64,
    },
    SubmitBatch(BatchSubmissionPlan),
    Insert {
        record: StoredJob,
        key: Uuid,
        fingerprint: String,
    },
    Update(StoredJob),
    UpdateQuiescent(StoredJob),
    NoteAdmissionWait {
        id: Uuid,
        expected_revision: u64,
        problem: Problem,
    },
    UpdateBlocks {
        record: StoredJob,
        blocks: Vec<BlockRecord>,
        reset: bool,
    },
    BlocksPage {
        id: Uuid,
        generation: u64,
        after: Option<u32>,
    },
    Limits,
    SetLimits {
        limits: GlobalLimits,
        expected_revision: u64,
    },
    Events(u64),
}
enum Output {
    PublicationUpdated,
    Capture(Box<browser_capture::Ticket>),
    Closed,
    ProfileControl(liquid_protocol::profile_control::ProfileControl),
    Schedule(liquid_protocol::schedule::ScheduleState),
    SchedulePreview(liquid_protocol::SchedulePreview),
    Loaded(Vec<StoredJob>, u64),
    StorageUsage(liquid_protocol::storage::StorageUsage),
    StorageBudget(liquid_protocol::storage::StorageBudget),
    StorageQuotas(liquid_protocol::storage::StorageQuotas, u64),
    BudgetDone,
    FinancedEntries(BatchAcceptanceBudget),
    CatalogCounts(CatalogCounts),
    CatalogQueueCounts(Vec<QueueCatalogCounts>),
    CatalogCandidates(Vec<CatalogCandidate>),
    StartupCatalog(CatalogStartup),
    RecoveryPage(RecoveryPage),
    JobPage(Box<liquid_protocol::catalog::JobPage>),
    LiteralMatches(Vec<LiteralMatches>),
    TransferDefaults(TransferDefaults),
    TransferProfiles(Vec<TransferProfile>),
    MaybeTransferProfile(Option<Box<TransferProfile>>),
    TransferProfile(Box<TransferProfile>),
    TransferProfileRemoved,
    MaybeJob(Option<RetainedJob>),
    RetainedJobs(Vec<RetainedJob>),
    RetiredJobs(Vec<RetiredRecord>),
    MaxEnqueueOrder(u64),
    LibraryPage(Box<LibraryPage>),
    RetiredJob(RetireCommit),
    LegacyAddProbed(LegacyAddProbe),
    LegacyAddCommitted(Box<LegacyAddCommit>),
    Queues(Vec<Queue>),
    MaybeQueue(Option<Box<Queue>>),
    Queue(Box<Queue>),
    QueueRemoved,
    Batches(Vec<StoredBatch>),
    MaybeBatch(Option<Box<StoredBatch>>),
    Batch(Box<StoredBatch>),
    BatchRemoved,
    BatchCommitted(Box<BatchCommit>),
    Saved(Box<StoredJob>, u64),
    Blocks(Vec<BlockRecord>),
    Limits(GlobalLimits, u64),
    Events {
        cursor: u64,
        reset: bool,
        events: Vec<DurableEvent>,
    },
}
struct Message {
    operation: Operation,
    reply: oneshot::Sender<Result<Output, Problem>>,
}

fn store_error() -> Problem {
    Problem::new(
        "storage_failure",
        "No se pudo confirmar el estado local",
        "Comprueba espacio y permisos del perfil; conserva la base de datos",
    )
}

fn publication_schema_invalid() -> Problem {
    Problem::new(
        "publication_schema_invalid",
        "El esquema de publicaciones no coincide con la versión del perfil",
        "Conserva este perfil. Abre una copia verificada con la versión de Liquid que la creó",
    )
}

impl Store {
    pub(crate) async fn record_publication_delivery(
        &self,
        id: Uuid,
        delivery: crate::automation::publications::Delivery,
    ) -> Result<(), Problem> {
        match self
            .call(Operation::PublicationDelivery(id, delivery))
            .await?
        {
            Output::PublicationUpdated => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn schedule(&self) -> Result<liquid_protocol::schedule::ScheduleState, Problem> {
        match self.call(Operation::Schedule).await? {
            Output::Schedule(value) => Ok(value),
            _ => unreachable!(),
        }
    }
    pub async fn preview_schedule(
        &self,
        request_id: Uuid,
        spec: liquid_protocol::WeeklySchedule,
        now_ms: i64,
        limit: u8,
    ) -> Result<liquid_protocol::SchedulePreview, Problem> {
        match self
            .call(Operation::PreviewSchedule {
                request_id,
                spec,
                now_ms,
                limit,
            })
            .await?
        {
            Output::SchedulePreview(value) => Ok(value),
            _ => unreachable!(),
        }
    }
    pub async fn update_schedule(
        &self,
        request_id: Uuid,
        expected_revision: u64,
        change: liquid_protocol::schedule::ScheduleChange,
        owners: Vec<ProfileOwner>,
        now_ms: i64,
    ) -> Result<liquid_protocol::schedule::ScheduleState, Problem> {
        if owners.len() > 64 {
            return Err(store_error());
        }
        match self
            .call(Operation::UpdateSchedule {
                request_id,
                expected_revision,
                change,
                owners,
                now_ms,
            })
            .await?
        {
            Output::Schedule(value) => Ok(value),
            _ => unreachable!(),
        }
    }
    pub async fn reconcile_schedule(
        &self,
        owners: Vec<ProfileOwner>,
        now_ms: i64,
    ) -> Result<liquid_protocol::schedule::ScheduleState, Problem> {
        if owners.len() > 64 {
            return Err(store_error());
        }
        match self
            .call(Operation::ReconcileSchedule { owners, now_ms })
            .await?
        {
            Output::Schedule(value) => Ok(value),
            _ => unreachable!(),
        }
    }
    pub async fn profile_control(
        &self,
    ) -> Result<liquid_protocol::profile_control::ProfileControl, Problem> {
        match self.call(Operation::ProfileControl).await? {
            Output::ProfileControl(value) => Ok(value),
            _ => unreachable!(),
        }
    }
    pub async fn pause_profile(
        &self,
        request_id: Uuid,
        expected_revision: u64,
        owners: Vec<ProfileOwner>,
    ) -> Result<liquid_protocol::profile_control::ProfileControl, Problem> {
        self.pause_profile_at(
            request_id,
            expected_revision,
            owners,
            crate::clock::utc_now_ms()?,
        )
        .await
    }
    pub async fn pause_profile_at(
        &self,
        request_id: Uuid,
        expected_revision: u64,
        owners: Vec<ProfileOwner>,
        now_ms: i64,
    ) -> Result<liquid_protocol::profile_control::ProfileControl, Problem> {
        if owners.len() > 64 {
            return Err(store_error());
        }
        match self
            .call(Operation::PauseProfile {
                request_id,
                expected_revision,
                owners,
                now_ms,
            })
            .await?
        {
            Output::ProfileControl(value) => Ok(value),
            _ => unreachable!(),
        }
    }
    pub async fn continue_profile(
        &self,
        request_id: Uuid,
        expected_revision: u64,
    ) -> Result<liquid_protocol::profile_control::ProfileControl, Problem> {
        self.continue_profile_at(request_id, expected_revision, crate::clock::utc_now_ms()?)
            .await
    }
    pub async fn continue_profile_at(
        &self,
        request_id: Uuid,
        expected_revision: u64,
        now_ms: i64,
    ) -> Result<liquid_protocol::profile_control::ProfileControl, Problem> {
        match self
            .call(Operation::ContinueProfile {
                request_id,
                expected_revision,
                now_ms,
            })
            .await?
        {
            Output::ProfileControl(value) => Ok(value),
            _ => unreachable!(),
        }
    }
    pub async fn forget_profile_member(&self, id: Uuid) -> Result<(), Problem> {
        match self.call(Operation::ForgetProfileMember(id)).await? {
            Output::BudgetDone => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn note_admission_wait(
        &self,
        id: Uuid,
        expected_revision: u64,
        problem: Problem,
    ) -> Result<(StoredJob, u64), Problem> {
        match self
            .call(Operation::NoteAdmissionWait {
                id,
                expected_revision,
                problem,
            })
            .await?
        {
            Output::Saved(r, c) => Ok((*r, c)),
            _ => unreachable!(),
        }
    }
    pub async fn begin_batch_acceptance(
        &self,
        id: Uuid,
        expected_revision: u64,
        mode: StartMode,
    ) -> Result<BatchAcceptanceBudget, Problem> {
        match self
            .call(Operation::BeginBatchAcceptance {
                id,
                expected_revision,
                mode,
            })
            .await?
        {
            Output::FinancedEntries(ids) => Ok(ids),
            _ => unreachable!(),
        }
    }
    pub async fn storage_budget(&self) -> Result<liquid_protocol::storage::StorageBudget, Problem> {
        match self.call(Operation::StorageBudget).await? {
            Output::StorageBudget(b) => Ok(b),
            _ => unreachable!(),
        }
    }
    pub async fn set_storage_quotas(
        &self,
        quotas: liquid_protocol::storage::StorageQuotas,
        expected_revision: Option<u64>,
    ) -> Result<(liquid_protocol::storage::StorageQuotas, u64), Problem> {
        match self
            .call(Operation::SetStorageQuotas {
                quotas,
                expected_revision,
            })
            .await?
        {
            Output::StorageQuotas(q, r) => Ok((q, r)),
            _ => unreachable!(),
        }
    }
    pub async fn begin_acceptance(&self, key: Uuid) -> Result<(), Problem> {
        match self.call(Operation::BeginAcceptance(key)).await? {
            Output::BudgetDone => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn release_acceptance(&self, key: Uuid) -> Result<(), Problem> {
        match self.call(Operation::ReleaseAcceptance(Some(key))).await? {
            Output::BudgetDone => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn clear_pending_acceptance(&self) -> Result<(), Problem> {
        match self.call(Operation::ReleaseAcceptance(None)).await? {
            Output::BudgetDone => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn admit_reserved(&self, record: StoredJob) -> Result<(StoredJob, u64), Problem> {
        match self.call(Operation::AdmitReserved(record)).await? {
            Output::Saved(r, c) => Ok((*r, c)),
            _ => unreachable!(),
        }
    }
    pub async fn reserve_ledger(
        &self,
        id: Uuid,
        generation: u64,
        total: u64,
    ) -> Result<(), Problem> {
        match self
            .call(Operation::ReserveLedger {
                id,
                generation,
                total,
            })
            .await?
        {
            Output::BudgetDone => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn release_execution(&self, id: Uuid, generation: u64) -> Result<(), Problem> {
        match self
            .call(Operation::ReleaseExecution { id, generation })
            .await?
        {
            Output::BudgetDone => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn reconcile_reservations(&self) -> Result<(), Problem> {
        match self.call(Operation::ReconcileReservations).await? {
            Output::BudgetDone => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn update_quiescent(&self, record: StoredJob) -> Result<(StoredJob, u64), Problem> {
        match self.call(Operation::UpdateQuiescent(record)).await? {
            Output::Saved(r, c) => Ok((*r, c)),
            _ => unreachable!(),
        }
    }
    pub async fn storage_usage(&self) -> Result<liquid_protocol::storage::StorageUsage, Problem> {
        match self.call(Operation::StorageUsage).await? {
            Output::StorageUsage(usage) => Ok(usage),
            _ => unreachable!(),
        }
    }
    pub async fn startup_catalog(&self) -> Result<CatalogStartup, Problem> {
        match self.call(Operation::StartupCatalog).await? {
            Output::StartupCatalog(state) => Ok(state),
            _ => unreachable!(),
        }
    }
    pub async fn recovery_page(&self, after_ordinal: Option<u64>) -> Result<RecoveryPage, Problem> {
        job_pages::validate_recovery_edge(after_ordinal)?;
        match self.call(Operation::RecoveryPage(after_ordinal)).await? {
            Output::RecoveryPage(page) => Ok(page),
            _ => unreachable!(),
        }
    }
    pub async fn job_page(
        &self,
        request_id: Uuid,
        query: liquid_protocol::catalog::JobQuery,
    ) -> Result<liquid_protocol::catalog::JobPage, Problem> {
        query.validate()?;
        match self.call(Operation::JobPage { request_id, query }).await? {
            Output::JobPage(page) => Ok(*page),
            _ => unreachable!(),
        }
    }
    pub async fn catalog_candidates_excluding(
        &self,
        active: Vec<Uuid>,
    ) -> Result<Vec<CatalogCandidate>, Problem> {
        catalog::validate_exclusions(&active)?;
        match self
            .call(Operation::CatalogCandidatesExcluding(active))
            .await?
        {
            Output::CatalogCandidates(candidates) => Ok(candidates),
            _ => unreachable!(),
        }
    }
    pub async fn literal_matches(
        &self,
        probes: Vec<LiteralProbe>,
    ) -> Result<Vec<LiteralMatches>, Problem> {
        job_pages::validate_probes(&probes)?;
        match self.call(Operation::LiteralMatches(probes)).await? {
            Output::LiteralMatches(matches) => Ok(matches),
            _ => unreachable!(),
        }
    }
    pub async fn catalog_counts(&self) -> Result<CatalogCounts, Problem> {
        match self.call(Operation::CatalogCounts).await? {
            Output::CatalogCounts(counts) => Ok(counts),
            _ => unreachable!(),
        }
    }
    pub async fn catalog_queue_counts(&self) -> Result<Vec<QueueCatalogCounts>, Problem> {
        match self.call(Operation::CatalogQueueCounts).await? {
            Output::CatalogQueueCounts(counts) => Ok(counts),
            _ => unreachable!(),
        }
    }
    pub async fn catalog_candidates(&self) -> Result<Vec<CatalogCandidate>, Problem> {
        match self.call(Operation::CatalogCandidates).await? {
            Output::CatalogCandidates(candidates) => Ok(candidates),
            _ => unreachable!(),
        }
    }
    pub fn open(path: &Path) -> Result<Self, Problem> {
        let (sender, mut receiver) = mpsc::channel::<Message>(64);
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
        let profile_dir = Arc::new(path.parent().unwrap_or(Path::new(".")).to_owned());
        let database_path = Arc::new(path.to_owned());
        let path = path.to_owned();
        std::thread::Builder::new()
            .name("liquid-sqlite".into())
            .spawn(move || {
                let connection = open_database(&path);
                let mut connection = match connection {
                    Ok(connection) => {
                        let _ = ready_tx.send(Ok(()));
                        connection
                    }
                    Err(error) => {
                        let _ = ready_tx.send(Err(error));
                        return;
                    }
                };
                while let Some(message) = receiver.blocking_recv() {
                    if matches!(message.operation, Operation::Close) {
                        let result = connection
                            .close()
                            .map(|_| Output::Closed)
                            .map_err(|_| store_error());
                        let _ = message.reply.send(result);
                        break;
                    }
                    let result = execute(&mut connection, message.operation);
                    let _ = message.reply.send(result);
                }
            })
            .map_err(|_| store_error())?;
        ready_rx.recv().map_err(|_| store_error())??;
        Ok(Self {
            sender,
            profile_dir,
            database_path,
            _worker: Arc::new(()),
        })
    }
    async fn call(&self, operation: Operation) -> Result<Output, Problem> {
        let (reply, receiver) = oneshot::channel();
        self.sender
            .send(Message { operation, reply })
            .await
            .map_err(|_| store_error())?;
        receiver.await.map_err(|_| store_error())?
    }
    pub async fn load(&self) -> Result<(Vec<StoredJob>, u64), Problem> {
        match self.call(Operation::Load).await? {
            Output::Loaded(jobs, cursor) => Ok((jobs, cursor)),
            _ => unreachable!(),
        }
    }
    pub async fn transfer_defaults(&self) -> Result<TransferDefaults, Problem> {
        match self.call(Operation::TransferDefaults).await? {
            Output::TransferDefaults(defaults) => Ok(defaults),
            _ => unreachable!(),
        }
    }
    pub async fn set_transfer_defaults(
        &self,
        defaults: TransferDefaults,
        expected_revision: u64,
    ) -> Result<TransferDefaults, Problem> {
        match self
            .call(Operation::SetTransferDefaults {
                defaults,
                expected_revision,
            })
            .await?
        {
            Output::TransferDefaults(defaults) => Ok(defaults),
            _ => unreachable!(),
        }
    }
    pub async fn load_transfer_profiles(&self) -> Result<Vec<TransferProfile>, Problem> {
        match self.call(Operation::LoadTransferProfiles).await? {
            Output::TransferProfiles(profiles) => Ok(profiles),
            _ => unreachable!(),
        }
    }
    pub async fn profile_by_create_key(
        &self,
        key: Uuid,
        fingerprint: String,
    ) -> Result<Option<TransferProfile>, Problem> {
        match self
            .call(Operation::ProfileByCreateKey { key, fingerprint })
            .await?
        {
            Output::MaybeTransferProfile(profile) => Ok(profile.map(|profile| *profile)),
            _ => unreachable!(),
        }
    }
    pub async fn create_transfer_profile(
        &self,
        profile: TransferProfile,
        key: Uuid,
        fingerprint: String,
    ) -> Result<TransferProfile, Problem> {
        match self
            .call(Operation::CreateTransferProfile {
                profile,
                key,
                fingerprint,
            })
            .await?
        {
            Output::TransferProfile(profile) => Ok(*profile),
            _ => unreachable!(),
        }
    }
    pub async fn save_transfer_profile(
        &self,
        profile: TransferProfile,
        expected_revision: u64,
    ) -> Result<TransferProfile, Problem> {
        match self
            .call(Operation::SaveTransferProfile {
                profile,
                expected_revision,
            })
            .await?
        {
            Output::TransferProfile(profile) => Ok(*profile),
            _ => unreachable!(),
        }
    }
    pub async fn remove_transfer_profile(
        &self,
        id: Uuid,
        expected_revision: u64,
    ) -> Result<(), Problem> {
        match self
            .call(Operation::RemoveTransferProfile {
                id,
                expected_revision,
            })
            .await?
        {
            Output::TransferProfileRemoved => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn job_by_key(
        &self,
        key: Uuid,
        fingerprint: String,
    ) -> Result<Option<RetainedJob>, Problem> {
        match self.call(Operation::JobByKey { key, fingerprint }).await? {
            Output::MaybeJob(record) => Ok(record),
            _ => unreachable!(),
        }
    }
    pub async fn retired_jobs(&self) -> Result<Vec<RetiredRecord>, Problem> {
        match self.call(Operation::RetiredJobs).await? {
            Output::RetiredJobs(records) => Ok(records),
            _ => unreachable!(),
        }
    }
    /// One durable record, independent of the actor's resident working set.
    /// Only a genuinely absent UUID returns None; retired anchors remain typed.
    pub async fn retained_job(&self, id: Uuid) -> Result<Option<RetainedJob>, Problem> {
        match self.call(Operation::RetainedJob(id)).await? {
            Output::MaybeJob(record) => Ok(record),
            _ => unreachable!(),
        }
    }
    /// A consistent, bounded projection input for accepted batch references.
    /// Repeated UUIDs produce one result in first-occurrence order; a missing
    /// reference is an error rather than a new acceptance or a capture fallback.
    pub async fn batch_references(&self, ids: Vec<Uuid>) -> Result<Vec<RetainedJob>, Problem> {
        lookup::validate_references(&ids)?;
        match self.call(Operation::BatchReferences(ids)).await? {
            Output::RetainedJobs(records) => Ok(records),
            _ => unreachable!(),
        }
    }
    pub async fn max_enqueue_order(&self) -> Result<u64, Problem> {
        match self.call(Operation::MaxEnqueueOrder).await? {
            Output::MaxEnqueueOrder(order) => Ok(order),
            _ => unreachable!(),
        }
    }
    pub async fn library_page(
        &self,
        request_id: Uuid,
        query: LibraryQuery,
    ) -> Result<LibraryPage, Problem> {
        query.validate()?;
        match self
            .call(Operation::LibraryPage { request_id, query })
            .await?
        {
            Output::LibraryPage(page) => Ok(*page),
            _ => unreachable!(),
        }
    }
    pub async fn retire_job(
        &self,
        id: Uuid,
        expected_revision: u64,
    ) -> Result<RetireCommit, Problem> {
        match self
            .call(Operation::RetireJob {
                id,
                expected_revision,
            })
            .await?
        {
            Output::RetiredJob(commit) => Ok(commit),
            _ => unreachable!(),
        }
    }
    pub async fn probe_legacy_add(
        &self,
        key: Uuid,
        intent: crate::legacy_add::Intent,
    ) -> Result<LegacyAddProbe, Problem> {
        match self.call(Operation::ProbeLegacyAdd { key, intent }).await? {
            Output::LegacyAddProbed(probe) => Ok(probe),
            _ => unreachable!(),
        }
    }
    pub async fn commit_legacy_add(
        &self,
        key: Uuid,
        intent: crate::legacy_add::Intent,
        canonical: PathBuf,
        prepared: Option<StoredJob>,
    ) -> Result<LegacyAddCommit, Problem> {
        match self
            .call(Operation::CommitLegacyAdd {
                key,
                intent,
                canonical,
                prepared,
            })
            .await?
        {
            Output::LegacyAddCommitted(commit) => Ok(*commit),
            _ => unreachable!(),
        }
    }
    pub async fn load_queues(&self) -> Result<Vec<Queue>, Problem> {
        match self.call(Operation::LoadQueues).await? {
            Output::Queues(queues) => Ok(queues),
            _ => unreachable!(),
        }
    }
    pub async fn queue_by_create_key(
        &self,
        key: Uuid,
        fingerprint: String,
    ) -> Result<Option<Queue>, Problem> {
        match self
            .call(Operation::QueueByCreateKey { key, fingerprint })
            .await?
        {
            Output::MaybeQueue(queue) => Ok(queue.map(|queue| *queue)),
            _ => unreachable!(),
        }
    }
    pub async fn create_queue(
        &self,
        queue: Queue,
        key: Uuid,
        fingerprint: String,
    ) -> Result<Queue, Problem> {
        match self
            .call(Operation::CreateQueue {
                queue,
                key,
                fingerprint,
            })
            .await?
        {
            Output::Queue(queue) => Ok(*queue),
            _ => unreachable!(),
        }
    }
    pub async fn save_queue(&self, queue: Queue, expected_revision: u64) -> Result<Queue, Problem> {
        match self
            .call(Operation::SaveQueue {
                queue,
                expected_revision,
            })
            .await?
        {
            Output::Queue(queue) => Ok(*queue),
            _ => unreachable!(),
        }
    }
    pub async fn remove_queue(&self, id: Uuid, expected_revision: u64) -> Result<(), Problem> {
        match self
            .call(Operation::RemoveQueue {
                id,
                expected_revision,
            })
            .await?
        {
            Output::QueueRemoved => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn load_batches(&self) -> Result<Vec<StoredBatch>, Problem> {
        match self.call(Operation::LoadBatches).await? {
            Output::Batches(batches) => Ok(batches),
            _ => unreachable!(),
        }
    }
    pub async fn batch_by_create_key(&self, key: Uuid) -> Result<Option<StoredBatch>, Problem> {
        match self.call(Operation::BatchByCreateKey(key)).await? {
            Output::MaybeBatch(batch) => Ok(batch.map(|batch| *batch)),
            _ => unreachable!(),
        }
    }
    pub async fn create_batch(&self, batch: StoredBatch) -> Result<StoredBatch, Problem> {
        match self.call(Operation::CreateBatch(batch)).await? {
            Output::Batch(batch) => Ok(*batch),
            _ => unreachable!(),
        }
    }
    pub async fn save_batch(
        &self,
        batch: StoredBatch,
        expected_revision: u64,
    ) -> Result<StoredBatch, Problem> {
        match self
            .call(Operation::SaveBatch {
                batch,
                expected_revision,
            })
            .await?
        {
            Output::Batch(batch) => Ok(*batch),
            _ => unreachable!(),
        }
    }
    pub async fn edit_batch_packages(
        &self,
        id: Uuid,
        expected_revision: u64,
        edit: liquid_protocol::packages::PackageEdit,
    ) -> Result<StoredBatch, Problem> {
        match self
            .call(Operation::EditBatchPackages {
                id,
                expected_revision,
                edit,
            })
            .await?
        {
            Output::Batch(batch) => Ok(*batch),
            _ => unreachable!(),
        }
    }
    pub async fn remove_batch(&self, id: Uuid, expected_revision: u64) -> Result<(), Problem> {
        match self
            .call(Operation::RemoveBatch {
                id,
                expected_revision,
            })
            .await?
        {
            Output::BatchRemoved => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn submit_batch(&self, plan: BatchSubmissionPlan) -> Result<BatchCommit, Problem> {
        match self.call(Operation::SubmitBatch(plan)).await? {
            Output::BatchCommitted(commit) => Ok(*commit),
            _ => unreachable!(),
        }
    }
    /// Composition calls this after all actor/disk workers have drained and
    /// before releasing the profile lock. The acknowledgement follows DB close.
    pub async fn close(&self) -> Result<(), Problem> {
        match self.call(Operation::Close).await? {
            Output::Closed => Ok(()),
            _ => unreachable!(),
        }
    }
    pub async fn insert(
        &self,
        record: StoredJob,
        key: Uuid,
        fingerprint: String,
    ) -> Result<(StoredJob, u64), Problem> {
        match self
            .call(Operation::Insert {
                record,
                key,
                fingerprint,
            })
            .await?
        {
            Output::Saved(job, cursor) => Ok((*job, cursor)),
            _ => unreachable!(),
        }
    }
    pub async fn update(&self, record: StoredJob) -> Result<(StoredJob, u64), Problem> {
        match self.call(Operation::Update(record)).await? {
            Output::Saved(job, cursor) => Ok((*job, cursor)),
            _ => unreachable!(),
        }
    }
    pub async fn events(&self, after: u64) -> Result<(u64, bool, Vec<DurableEvent>), Problem> {
        match self.call(Operation::Events(after)).await? {
            Output::Events {
                cursor,
                reset,
                events,
            } => Ok((cursor, reset, events)),
            _ => unreachable!(),
        }
    }
    pub async fn update_blocks(
        &self,
        record: StoredJob,
        blocks: Vec<BlockRecord>,
        reset: bool,
    ) -> Result<(StoredJob, u64), Problem> {
        if blocks.len() > MAX_DELTA_BLOCKS {
            return Err(store_error());
        }
        match self
            .call(Operation::UpdateBlocks {
                record,
                blocks,
                reset,
            })
            .await?
        {
            Output::Saved(record, cursor) => Ok((*record, cursor)),
            _ => unreachable!(),
        }
    }
    pub async fn blocks_page(
        &self,
        id: Uuid,
        generation: u64,
        after: Option<u32>,
    ) -> Result<Vec<BlockRecord>, Problem> {
        match self
            .call(Operation::BlocksPage {
                id,
                generation,
                after,
            })
            .await?
        {
            Output::Blocks(blocks) => Ok(blocks),
            _ => unreachable!(),
        }
    }
    pub async fn limits(&self) -> Result<(GlobalLimits, u64), Problem> {
        match self.call(Operation::Limits).await? {
            Output::Limits(limits, revision) => Ok((limits, revision)),
            _ => unreachable!(),
        }
    }
    pub async fn set_limits(
        &self,
        limits: GlobalLimits,
        expected_revision: u64,
    ) -> Result<u64, Problem> {
        limits.validate()?;
        match self
            .call(Operation::SetLimits {
                limits,
                expected_revision,
            })
            .await?
        {
            Output::Limits(_, revision) => Ok(revision),
            _ => unreachable!(),
        }
    }
}

fn open_database(path: &Path) -> Result<Connection, Problem> {
    let mut connection = Connection::open(path).map_err(|_| store_error())?;
    connection
        .busy_timeout(std::time::Duration::from_secs(3))
        .map_err(|_| store_error())?;
    // CAST(TEXT AS BLOB) uses the database encoding. Reject a foreign UTF-16
    // profile before WAL/bootstrap/migration rather than mislabel its bytes or
    // silently rewriting it to fit the UTF-8 logical accounting contract.
    let encoding: String = connection
        .pragma_query_value(None, "encoding", |row| row.get(0))
        .map_err(|_| store_error())?;
    if !encoding.eq_ignore_ascii_case("UTF-8") {
        return Err(Problem::new(
            "storage_encoding_unsupported",
            "El perfil SQLite no usa codificación UTF-8",
            "Conserva la base original; Liquid no convierte ni migra perfiles UTF-16 automáticamente",
        ));
    }
    let version: u32 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| store_error())?;
    // 26 and 27 belong to the divergent experimental sprint/f3 schema.
    if matches!(version, 26 | 27) || version > SCHEMA_VERSION {
        return Err(Problem::new(
            "schema_too_new",
            "El perfil requiere una versión más reciente de Liquid",
            "Usa la versión que creó este perfil; no borres la base de datos",
        ));
    }
    // A pre-outbox schema cannot certify existing events or a publication
    // trigger. Refuse the mixed profile before changing its journaling or backup.
    if version < SCHEMA_VERSION {
        let mixed: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name IN
                    ('published_outbox','published_capacity','on_job_published'))",
                [],
                |row| row.get(0),
            )
            .map_err(|_| store_error())?;
        if mixed {
            return Err(publication_schema_invalid());
        }
    }
    if version != 0 {
        // Size is inspected before materializing a String, changing journal
        // mode, creating a backup or advancing an old profile's version.
        let largest: i64 = connection
            .query_row(
                "SELECT COALESCE(MAX(length(CAST(record AS BLOB))),0)FROM jobs",
                [],
                |row| row.get(0),
            )
            .map_err(|_| store_error())?;
        let limit = if version < 18 {
            8 * 1024 * 1024 - 16 * 1024
        } else if version == 18 {
            8 * 1024 * 1024
        } else {
            liquid_protocol::storage::MAX_LEGACY_RECORD_BYTES
        };
        if u64::try_from(largest).map_err(|_| store_error())?
            > u64::try_from(limit).map_err(|_| store_error())?
        {
            return Err(metadata::limit_error());
        }
    }
    if version == 17 || version == 18 {
        // The schema17 accounting is authoritative: this fence must not reseed
        // it, backfill JSON, or manufacture an event/accounting revision.
        usage::validate_legacy(&mut connection)?;
    }
    // Configuration was not individually bounded before schema19. Refuse an
    // ineligible cell before WAL/backup/version changes, preserving its bytes.
    if version != 0 {
        for (table, column) in [
            ("queues", "record"),
            ("transfer_profiles", "record"),
            ("transfer_defaults", "record"),
            ("batches", "record"),
            ("settings", "limits"),
        ] {
            let exists: bool = connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?1)",
                    [table],
                    |r| r.get(0),
                )
                .map_err(|_| store_error())?;
            if exists {
                let largest: i64 = connection
                    .query_row(
                        &format!(
                            "SELECT COALESCE(MAX(length(CAST({column} AS BLOB))),0) FROM {table}"
                        ),
                        [],
                        |r| r.get(0),
                    )
                    .map_err(|_| store_error())?;
                metadata::checked_legacy_len(u64::try_from(largest).map_err(|_| store_error())?)?;
            }
        }
    }
    if version != 0 {
        capacity_policy::validate_quantities(&connection)?;
    }
    // Schema19 is already fully funded/accounted. Validate without changing
    // quota, stop margins, pending tickets or any product cell before backup.
    let policy_before_control = if version == 19 || version == 20 {
        Some(capacity_policy::validate_existing(&mut connection)?)
    } else {
        None
    };
    let policy_before_schedule = if version == 21 {
        Some(capacity_policy::validate_existing21(&mut connection)?)
    } else {
        None
    };
    // The queue-cap and package fences add no SQLite tables. The schema22
    // fingerprint covers every product cell in both 22 and 23.
    let before_metadata_fence = if (22..=24).contains(&version) {
        Some(capacity_policy::validate_existing22_through24(
            &mut connection,
            version,
        )?)
    } else {
        None
    };
    connection
        .execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON;")
        .map_err(|_| store_error())?;
    if version == 0 {
        let tx = connection.transaction().map_err(|_| store_error())?;
        tx.execute_batch("CREATE TABLE jobs(id TEXT PRIMARY KEY, record TEXT NOT NULL);
            CREATE TABLE requests(key TEXT PRIMARY KEY, fingerprint TEXT NOT NULL, job_id TEXT NOT NULL REFERENCES jobs(id));
            CREATE TABLE events(sequence INTEGER PRIMARY KEY AUTOINCREMENT, job TEXT NOT NULL);").map_err(|_| store_error())?;
        create_block_tables(&tx)?;
        catalog::create_tables(&tx)?;
        budget::create(&tx)?;
        profile_control::create(&tx)?;
        schedule::create(&tx)?;
        browser_capture::create(&tx)?;
        create_publication_outbox(&tx)?;
        usage::initialize(&tx)?;
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|_| store_error())?;
        tx.commit().map_err(|_| store_error())?;
    }
    // Only profiles predating durable budget19 need its tables/triggers.
    if (1..19).contains(&version) {
        capacity_policy::migration_backup(&connection, path, version, None)?;
        let tx = connection.transaction().map_err(|_| store_error())?;
        if version < 16 {
            create_block_tables(&tx)?;
            catalog::create_tables(&tx)?;
        }
        budget::create(&tx)?;
        profile_control::create(&tx)?;
        if version < 17 {
            schedule::create(&tx)?;
            browser_capture::create(&tx)?;
            create_publication_outbox(&tx)?;
            usage::initialize(&tx)?;
        } else {
            usage::upgrade_budget(&tx)?;
            usage::upgrade_profile_control(&tx)?;
            schedule::create(&tx)?;
            usage::upgrade_schedule(&tx)?;
            browser_capture::upgrade(&tx)?;
            upgrade_publication_outbox(&tx)?;
        }
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|_| store_error())?;
        tx.commit().map_err(|_| store_error())?;
    }
    if let Some(expected) = policy_before_control {
        capacity_policy::migration_backup(&connection, path, version, Some(expected))?;
        let tx = connection.transaction().map_err(|_| store_error())?;
        // The profile lock excludes another daemon; also reject an external
        // writer that changed cells after qualification or during backup.
        if capacity_policy::fingerprint(&tx)? != expected {
            return Err(capacity_policy::backup_invalid());
        }
        profile_control::create(&tx)?;
        usage::upgrade_profile_control(&tx)?;
        schedule::create(&tx)?;
        usage::upgrade_schedule(&tx)?;
        browser_capture::upgrade(&tx)?;
        upgrade_publication_outbox(&tx)?;
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|_| store_error())?;
        tx.commit().map_err(|_| store_error())?;
    }
    if let Some(expected) = policy_before_schedule {
        capacity_policy::migration_backup(&connection, path, version, Some(expected))?;
        let tx = connection.transaction().map_err(|_| store_error())?;
        if capacity_policy::fingerprint21(&tx)? != expected {
            return Err(capacity_policy::backup_invalid());
        }
        schedule::create(&tx)?;
        usage::upgrade_schedule(&tx)?;
        browser_capture::upgrade(&tx)?;
        upgrade_publication_outbox(&tx)?;
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|_| store_error())?;
        tx.commit().map_err(|_| store_error())?;
    }
    if let Some(expected) = before_metadata_fence {
        // Older writers could erase a queue budget or package provenance
        // when reserializing a record. No old product cell needs rewriting.
        capacity_policy::migration_backup(&connection, path, version, Some(expected))?;
        let tx = connection.transaction().map_err(|_| store_error())?;
        if capacity_policy::fingerprint22(&tx)? != expected {
            return Err(capacity_policy::backup_invalid());
        }
        browser_capture::upgrade(&tx)?;
        upgrade_publication_outbox(&tx)?;
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|_| store_error())?;
        tx.commit().map_err(|_| store_error())?;
    }
    if matches!(version, 25 | 28) {
        usage::validate_before_publications(&mut connection)?;
    } else {
        usage::validate(&mut connection)?;
    }
    budget::validate(&mut connection)?;
    profile_control::validate(&connection)?;
    schedule::validate(&connection)?;
    if matches!(version, 25 | 28) {
        let expected = capacity_policy::fingerprint25(&connection)?;
        capacity_policy::migration_backup(&connection, path, version, Some(expected))?;
        let tx = connection.transaction().map_err(|_| store_error())?;
        if capacity_policy::fingerprint25(&tx)? != expected {
            return Err(capacity_policy::backup_invalid());
        }
        upgrade_publication_outbox(&tx)?;
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|_| store_error())?;
        tx.commit().map_err(|_| store_error())?;
    }
    if version == SCHEMA_VERSION
        && !crate::automation::publications::validate_http(&connection)
            .map_err(|_| store_error())?
    {
        return Err(publication_schema_invalid());
    }
    Ok(connection)
}

fn upgrade_publication_outbox(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    create_publication_outbox(tx)?;
    usage::install_publication_triggers(tx)
}
fn create_publication_outbox(connection: &Connection) -> Result<(), Problem> {
    crate::automation::publications::install_http(connection).map_err(|_| store_error())
}
fn create_block_tables(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    // No backfill: current Job fields cannot prove a historical Add intention.
    // One immutable row per retained request bounds this table with requests.
    tx.execute_batch("CREATE TABLE IF NOT EXISTS request_intents(
        request_key TEXT PRIMARY KEY NOT NULL REFERENCES requests(key),
        kind INTEGER NOT NULL CHECK(kind=1),
        raw_digest TEXT NOT NULL CHECK(length(raw_digest)=64 AND raw_digest NOT GLOB '*[^0-9a-f]*'),
        canonical_destination TEXT NOT NULL CHECK(length(CAST(canonical_destination AS BLOB)) BETWEEN 1 AND 1024),
        evidence INTEGER NOT NULL CHECK(evidence IN(1,2)));")
        .map_err(|_| store_error())?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS blocks(
        job_id TEXT NOT NULL REFERENCES jobs(id), generation INTEGER NOT NULL,
        block_index INTEGER NOT NULL CHECK(block_index>=0 AND block_index<65536),
        length INTEGER NOT NULL CHECK(length>0 AND length<=4194304), sha256 TEXT NOT NULL,
        PRIMARY KEY(job_id,generation,block_index));
        CREATE TABLE IF NOT EXISTS block_generations(
            job_id TEXT NOT NULL REFERENCES jobs(id), generation INTEGER NOT NULL CHECK(generation>0),
            coverage INTEGER NOT NULL CHECK(coverage>=0 AND coverage<=274877906944),
            block_count INTEGER NOT NULL CHECK(block_count>=0 AND block_count<=65536),
            PRIMARY KEY(job_id,generation));
        INSERT OR IGNORE INTO block_generations(job_id,generation,coverage,block_count)
            SELECT job_id,generation,SUM(length),COUNT(*) FROM blocks GROUP BY job_id,generation;
        CREATE TABLE IF NOT EXISTS settings(id INTEGER PRIMARY KEY CHECK(id=1), revision INTEGER NOT NULL, limits TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS batches(id TEXT PRIMARY KEY, create_key TEXT UNIQUE NOT NULL, record TEXT NOT NULL);")
        .map_err(|_| store_error())?;
    tx.execute(
        "INSERT OR IGNORE INTO settings(id,revision,limits) VALUES(1,0,?1)",
        [serde_json::to_string(&GlobalLimits::default()).map_err(|_| store_error())?],
    )
    .map_err(|_| store_error())?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS queues(
            id TEXT PRIMARY KEY,
            create_key TEXT UNIQUE,
            fingerprint TEXT NOT NULL,
            record TEXT,
            CHECK(record IS NOT NULL OR create_key IS NOT NULL));",
    )
    .map_err(|_| store_error())?;
    tx.execute(
        "INSERT OR IGNORE INTO queues(id,create_key,fingerprint,record) VALUES(?1,NULL,'general',?2)",
        params![
            GENERAL_QUEUE_ID.to_string(),
            serde_json::to_string(&Queue::general()).map_err(|_| store_error())?
        ],
    )
    .map_err(|_| store_error())?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS transfer_defaults(
            id INTEGER PRIMARY KEY CHECK(id=1), record TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS transfer_profiles(
            id TEXT PRIMARY KEY,
            create_key TEXT UNIQUE NOT NULL,
            fingerprint TEXT NOT NULL,
            record TEXT);",
    )
    .map_err(|_| store_error())?;
    tx.execute(
        "INSERT OR IGNORE INTO transfer_defaults(id,record) VALUES(1,?1)",
        [serde_json::to_string(&TransferDefaults::default()).map_err(|_| store_error())?],
    )
    .map_err(|_| store_error())?;
    library::create_tables(tx)?;
    Ok(())
}
fn cursor(connection: &Connection) -> Result<u64, Problem> {
    let value: i64 = connection
        .query_row(
            "SELECT COALESCE((SELECT seq FROM sqlite_sequence WHERE name='events'),0)",
            [],
            |row| row.get(0),
        )
        .map_err(|_| store_error())?;
    u64::try_from(value).map_err(|_| store_error())
}

struct LegacyRequestEvidence {
    raw_digest: String,
    canonical: Option<PathBuf>,
}

struct LegacyRequest {
    fingerprint: String,
    outcome: RetainedJob,
    evidence: Option<LegacyRequestEvidence>,
}

fn legacy_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn legacy_canonical_text(path: &Path) -> Result<&str, Problem> {
    let text = path.to_str().ok_or_else(store_error)?;
    if !path.is_absolute() || text.is_empty() || text.len() > 1024 || text.as_bytes().contains(&0) {
        return Err(store_error());
    }
    Ok(text)
}

fn read_legacy_request(
    connection: &Connection,
    key: Uuid,
) -> Result<Option<LegacyRequest>, Problem> {
    struct Row {
        fingerprint: String,
        job_id: String,
        record_present: bool,
        kind: Option<i64>,
        raw_digest: Option<String>,
        canonical: Option<String>,
        evidence: Option<i64>,
    }
    let row = connection.query_row(
        "SELECT r.fingerprint,r.job_id,(j.id IS NOT NULL),i.kind,i.raw_digest,i.canonical_destination,i.evidence
         FROM requests r LEFT JOIN jobs j ON j.id=r.job_id
         LEFT JOIN request_intents i ON i.request_key=r.key WHERE r.key=?1",
        [key.to_string()],
        |row| Ok(Row {
            fingerprint: row.get(0)?, job_id: row.get(1)?, record_present: row.get(2)?,
            kind: row.get(3)?, raw_digest: row.get(4)?, canonical: row.get(5)?, evidence: row.get(6)?,
        }),
    ).optional().map_err(|_| store_error())?;
    let Some(row) = row else {
        return Ok(None);
    };
    let id = Uuid::parse_str(&row.job_id).map_err(|_| store_error())?;
    if !row.record_present {
        return Err(store_error());
    }
    let outcome = library::retained(connection, id)?.ok_or_else(store_error)?;
    let evidence = match (row.kind, row.raw_digest, row.canonical, row.evidence) {
        (None, None, None, None) => None,
        (Some(1), Some(raw_digest), Some(canonical), Some(1 | 2)) => {
            if !legacy_digest(&raw_digest) || !legacy_digest(&row.fingerprint) {
                return Err(store_error());
            }
            let canonical = PathBuf::from(canonical);
            legacy_canonical_text(&canonical)?;
            Some(LegacyRequestEvidence {
                raw_digest,
                canonical: Some(canonical),
            })
        }
        _ => return Err(store_error()),
    };
    let evidence = if matches!(outcome, RetainedJob::Retired(_)) {
        if evidence.is_some() {
            return Err(store_error());
        }
        let retired: Option<(String, u8)> = connection
            .query_row(
                "SELECT raw_digest,evidence FROM retired_legacy WHERE request_key=?1",
                [key.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|_| store_error())?;
        retired
            .map(|(raw_digest, proof)| {
                if !legacy_digest(&raw_digest) || !matches!(proof, 1 | 2) {
                    return Err(store_error());
                }
                Ok(LegacyRequestEvidence {
                    raw_digest,
                    canonical: None,
                })
            })
            .transpose()?
    } else {
        evidence
    };
    Ok(Some(LegacyRequest {
        fingerprint: row.fingerprint,
        outcome,
        evidence,
    }))
}

enum LegacyRequestMatch {
    /// Only a request without evidence may enroll a proven canonical spelling.
    Replay {
        enroll: Option<PathBuf>,
    },
    NeedsCanonical,
}

fn match_legacy_request(
    previous: &LegacyRequest,
    intent: &crate::legacy_add::Intent,
    canonical: Option<&Path>,
) -> Result<LegacyRequestMatch, Problem> {
    if !legacy_digest(&previous.fingerprint) {
        return Err(queue_problem("idempotency_conflict"));
    }
    if let Some(evidence) = &previous.evidence {
        if evidence.raw_digest == intent.raw_digest() {
            if let Some(canonical) = &evidence.canonical
                && intent.fingerprint(canonical).map_err(|_| store_error())? != previous.fingerprint
            {
                return Err(store_error());
            }
            return Ok(LegacyRequestMatch::Replay { enroll: None });
        }
        // The immutable canonical target can disprove changed non-path fields.
        // Equality here never proves that another destination spelling aliases it.
        if let Some(canonical) = &evidence.canonical
            && intent.fingerprint(canonical)? != previous.fingerprint
        {
            return Err(queue_problem("idempotency_conflict"));
        }
    }
    // Exact V1 equality proves this spelling without touching the filesystem.
    // Never derive candidates from the current (mutable) Job fields.
    let proven = if intent.fingerprint(intent.destination())? == previous.fingerprint {
        Some(intent.destination())
    } else if let Some(canonical) = canonical {
        if intent.fingerprint(canonical)? != previous.fingerprint {
            return Err(queue_problem("idempotency_conflict"));
        }
        Some(canonical)
    } else {
        None
    };
    match proven {
        Some(canonical) => {
            legacy_canonical_text(canonical)?;
            Ok(LegacyRequestMatch::Replay {
                enroll: previous.evidence.is_none().then(|| canonical.to_path_buf()),
            })
        }
        None => Ok(LegacyRequestMatch::NeedsCanonical),
    }
}

fn insert_legacy_evidence(
    tx: &rusqlite::Transaction<'_>,
    key: Uuid,
    intent: &crate::legacy_add::Intent,
    canonical: &Path,
    evidence: u8,
) -> Result<(), Problem> {
    let retired:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM requests r JOIN retired_jobs j ON j.id=r.job_id WHERE r.key=?1)",[key.to_string()],|r|r.get(0)).map_err(|_|store_error())?;
    if retired {
        // A proven replay can enroll its minimal digest after retirement too.
        // It creates no executable intention, path, job, event or FIFO entry.
        tx.execute(
            "INSERT INTO retired_legacy(request_key,raw_digest,evidence)VALUES(?1,?2,?3)",
            params![key.to_string(), intent.raw_digest(), evidence],
        )
        .map_err(|_| store_error())?;
        return Ok(());
    }
    tx.execute(
        "INSERT INTO request_intents(request_key,kind,raw_digest,canonical_destination,evidence) VALUES(?1,1,?2,?3,?4)",
        params![key.to_string(), intent.raw_digest(), legacy_canonical_text(canonical)?, evidence],
    ).map_err(|_| store_error())?;
    Ok(())
}

fn profile_problem(code: &str) -> Problem {
    let (message, action) = match code {
        "transfer_profile_not_found" => (
            "No se encontró el perfil de transferencia",
            "Actualiza Perfiles de transferencia y selecciona una receta existente",
        ),
        "transfer_profile_removed" => (
            "El perfil de transferencia de esta intención ya se retiró",
            "Crea otra intención; sus snapshots y archivos se conservan",
        ),
        "transfer_profile_in_use" => (
            "Una cola sigue seleccionando este perfil de transferencia",
            "Desvincula la receta de las colas antes de retirarla; los snapshots históricos se conservan",
        ),
        "transfer_profile_capacity" => (
            "El perfil de daemon alcanzó 32 recetas activas",
            "Retira una receta sin colas que la seleccionen; no se borrarán snapshots o archivos",
        ),
        "transfer_profile_history_capacity" => (
            "El perfil de daemon alcanzó 4096 intenciones de receta",
            "Usa otro perfil de daemon; las claves anteriores no se descartan silenciosamente",
        ),
        "revision_conflict" => (
            "La configuración de transferencia cambió desde la selección",
            "Actualiza su revisión y vuelve a revisar los valores antes de confirmar",
        ),
        "idempotency_conflict" => (
            "La intención ya pertenece a otros parámetros",
            "Consulta el resultado anterior o crea una intención diferente",
        ),
        _ => return store_error(),
    };
    Problem::new(code, message, action)
}

fn config_json<T: Serialize + ?Sized>(value: &T) -> Result<String, Problem> {
    String::from_utf8(metadata::encode_json_bounded(
        value,
        liquid_protocol::storage::MAX_PRIVATE_PAGE_BYTES,
    )?)
    .map_err(|_| store_error())
}
fn bounded_column(
    row: &rusqlite::Row<'_>,
    length: usize,
    text: usize,
    bytes: &mut usize,
) -> Result<Option<String>, Problem> {
    bounded_column_with_budget(
        row,
        length,
        text,
        bytes,
        liquid_protocol::storage::MAX_PRIVATE_PAGE_BYTES,
    )
}
fn bounded_column_with_budget(
    row: &rusqlite::Row<'_>,
    length: usize,
    text: usize,
    bytes: &mut usize,
    aggregate: usize,
) -> Result<Option<String>, Problem> {
    let length: Option<i64> = row.get(length).map_err(|_| store_error())?;
    let Some(length) = length else {
        return Ok(None);
    };
    let length = metadata::checked_legacy_len(u64::try_from(length).map_err(|_| store_error())?)?;
    let next = bytes
        .checked_add(length)
        .filter(|n| *n <= aggregate)
        .ok_or_else(metadata::limit_error)?;
    *bytes = next;
    row.get(text).map_err(|_| store_error())
}
fn record_column<P: rusqlite::Params>(
    connection: &Connection,
    sql: &str,
    params: P,
) -> Result<Option<Option<String>>, Problem> {
    let mut query = connection.prepare(sql).map_err(|_| store_error())?;
    let mut rows = query.query(params).map_err(|_| store_error())?;
    rows.next()
        .map_err(|_| store_error())?
        .map(|row| bounded_column(row, 0, 1, &mut 0))
        .transpose()
}
fn config_rows(
    connection: &Connection,
    sql: &str,
    limit: usize,
) -> Result<Vec<(String, String)>, Problem> {
    let mut query = connection.prepare(sql).map_err(|_| store_error())?;
    let mut rows = query
        .query(
            [i64::try_from(limit.checked_add(1).ok_or_else(store_error)?)
                .map_err(|_| store_error())?],
        )
        .map_err(|_| store_error())?;
    let mut result = Vec::new();
    let mut bytes = 0;
    while let Some(row) = rows.next().map_err(|_| store_error())? {
        if result.len() == limit {
            return Err(store_error());
        }
        let id = small_column(row, 0, 36)?;
        let json =
            bounded_column_with_budget(row, 1, 2, &mut bytes, metadata::MAX_CONFIG_CATALOG_BYTES)?
                .ok_or_else(store_error)?;
        result.push((id, json));
    }
    Ok(result)
}
fn small_column(row: &rusqlite::Row<'_>, index: usize, limit: usize) -> Result<String, Problem> {
    let value = row.get_ref(index).map_err(|_| store_error())?;
    let rusqlite::types::ValueRef::Text(bytes) = value else {
        return Err(store_error());
    };
    if bytes.len() > limit {
        return Err(metadata::limit_error());
    }
    Ok(std::str::from_utf8(bytes)
        .map_err(|_| store_error())?
        .to_owned())
}
fn read_transfer_defaults(connection: &Connection) -> Result<TransferDefaults, Problem> {
    let json = record_column(
        connection,
        "SELECT length(CAST(record AS BLOB)),record FROM transfer_defaults WHERE id=1",
        [],
    )?
    .flatten()
    .ok_or_else(store_error)?;
    let defaults: TransferDefaults = serde_json::from_str(&json).map_err(|_| store_error())?;
    defaults.validate()?;
    if defaults.revision == 0 {
        return Err(store_error());
    }
    Ok(defaults)
}

fn validate_transfer_profile(profile: &TransferProfile) -> Result<(), Problem> {
    profile.config.validate()?;
    if profile.revision == 0 {
        return Err(store_error());
    }
    Ok(())
}

fn decode_transfer_profile(id: &str, json: &str) -> Result<TransferProfile, Problem> {
    let profile: TransferProfile = serde_json::from_str(json).map_err(|_| store_error())?;
    validate_transfer_profile(&profile)?;
    if profile.id.to_string() != id {
        return Err(store_error());
    }
    Ok(profile)
}

fn read_transfer_profile(
    connection: &Connection,
    id: Uuid,
) -> Result<Option<TransferProfile>, Problem> {
    match record_column(
        connection,
        "SELECT length(CAST(record AS BLOB)),record FROM transfer_profiles WHERE id=?1",
        [id.to_string()],
    )? {
        None => Err(profile_problem("transfer_profile_not_found")),
        Some(None) => Ok(None),
        Some(Some(json)) => decode_transfer_profile(&id.to_string(), &json).map(Some),
    }
}

fn read_profile_by_key(
    connection: &Connection,
    key: Uuid,
    fingerprint: &str,
) -> Result<Option<TransferProfile>, Problem> {
    let mut query=connection.prepare("SELECT id,fingerprint,length(CAST(record AS BLOB)),record FROM transfer_profiles WHERE create_key=?1").map_err(|_|store_error())?;
    let mut rows = query.query([key.to_string()]).map_err(|_| store_error())?;
    let Some(row) = rows.next().map_err(|_| store_error())? else {
        return Ok(None);
    };
    let id = small_column(row, 0, 36)?;
    let previous = small_column(row, 1, 128)?;
    if previous != fingerprint {
        return Err(profile_problem("idempotency_conflict"));
    }
    let json = bounded_column(row, 2, 3, &mut 0)?
        .ok_or_else(|| profile_problem("transfer_profile_removed"))?;
    decode_transfer_profile(&id, &json).map(Some)
}

fn validate_queue_profile(connection: &Connection, queue: &Queue) -> Result<(), Problem> {
    if let Some(id) = queue.config.profile {
        read_transfer_profile(connection, id)?
            .ok_or_else(|| profile_problem("transfer_profile_removed"))?;
    }
    Ok(())
}

fn queue_problem(code: &str) -> Problem {
    let (message, action) = match code {
        "queue_not_found" => (
            "No se encontró la cola",
            "Actualiza Colas y selecciona una cola existente",
        ),
        "queue_removed" => (
            "La cola de esta intención ya se retiró",
            "Crea otra intención; no se han borrado trabajos ni archivos",
        ),
        "queue_protected" => (
            "General no puede eliminarse",
            "Puedes editar General o crear otra cola",
        ),
        "queue_in_use" => (
            "Hay trabajos o entradas pendientes que pertenecen a esta cola",
            "Mueve los trabajos y cambia la cola de los lotes pendientes o retira sus metadatos; los archivos se conservan",
        ),
        "queue_capacity" => (
            "El perfil alcanzó 32 colas activas",
            "Retira una cola sin trabajos; General se conserva",
        ),
        "queue_history_capacity" => (
            "El perfil alcanzó 4096 intenciones de cola",
            "Usa otro perfil; no se descartan claves antiguas silenciosamente",
        ),
        "revision_conflict" => (
            "La cola cambió desde la selección",
            "Actualiza su revisión antes de confirmar; conserva el borrador",
        ),
        "idempotency_conflict" => (
            "La intención ya pertenece a otros parámetros",
            "Consulta el resultado anterior o crea una intención diferente",
        ),
        _ => return store_error(),
    };
    Problem::new(code, message, action)
}

fn validate_queue(queue: &Queue) -> Result<(), Problem> {
    queue.config.validate()?;
    if queue.revision == 0 {
        return Err(store_error());
    }
    Ok(())
}

fn decode_queue(id: &str, json: &str) -> Result<Queue, Problem> {
    let queue: Queue = serde_json::from_str(json).map_err(|_| store_error())?;
    validate_queue(&queue)?;
    if queue.id.to_string() != id {
        return Err(store_error());
    }
    Ok(queue)
}

fn read_queue(connection: &Connection, id: Uuid) -> Result<Option<Queue>, Problem> {
    match record_column(
        connection,
        "SELECT length(CAST(record AS BLOB)),record FROM queues WHERE id=?1",
        [id.to_string()],
    )? {
        None => Err(queue_problem("queue_not_found")),
        Some(None) => Ok(None),
        Some(Some(json)) => decode_queue(&id.to_string(), &json).map(Some),
    }
}

fn load_queues(connection: &Connection) -> Result<Vec<Queue>, Problem> {
    let rows = config_rows(
        connection,
        "SELECT id,length(CAST(record AS BLOB)),record FROM queues WHERE record IS NOT NULL ORDER BY rowid LIMIT ?1",
        MAX_QUEUES,
    )?;
    let queues = rows
        .into_iter()
        .map(|(id, json)| decode_queue(&id, &json))
        .collect::<Result<Vec<_>, _>>()?;
    if !queues.iter().any(|q| q.id == GENERAL_QUEUE_ID) {
        return Err(store_error());
    }
    Ok(queues)
}

fn read_queue_by_key(
    connection: &Connection,
    key: Uuid,
    fingerprint: &str,
) -> Result<Option<Queue>, Problem> {
    let mut query=connection.prepare("SELECT id,fingerprint,length(CAST(record AS BLOB)),record FROM queues WHERE create_key=?1").map_err(|_|store_error())?;
    let mut rows = query.query([key.to_string()]).map_err(|_| store_error())?;
    let Some(row) = rows.next().map_err(|_| store_error())? else {
        return Ok(None);
    };
    let id = small_column(row, 0, 36)?;
    let previous = small_column(row, 1, 128)?;
    if previous != fingerprint {
        return Err(queue_problem("idempotency_conflict"));
    }
    let json = bounded_column(row, 2, 3, &mut 0)?.ok_or_else(|| queue_problem("queue_removed"))?;
    decode_queue(&id, &json).map(Some)
}

fn write_queue(connection: &Connection, queue: &Queue) -> Result<(), Problem> {
    let changed = connection
        .execute(
            "UPDATE queues SET record=?2 WHERE id=?1 AND record IS NOT NULL",
            params![queue.id.to_string(), config_json(queue)?],
        )
        .map_err(|_| store_error())?;
    if changed != 1 {
        return Err(store_error());
    }
    Ok(())
}

fn batch_problem(code: &str) -> Problem {
    match code {
        "batch_not_found" => Problem::new(
            code,
            "No se encontró el lote",
            "Actualiza Enlaces y selecciona un lote existente",
        ),
        "batch_removed" => Problem::new(
            code,
            "El lote ya fue eliminado",
            "Crea otra intención; los trabajos y archivos anteriores se conservan",
        ),
        "revision_conflict" => Problem::new(
            code,
            "El lote o trabajo cambió desde la selección",
            "Actualiza la revisión antes de confirmar",
        ),
        "idempotency_conflict" => Problem::new(
            code,
            "La intención ya pertenece a otros parámetros",
            "Revisa el resultado anterior y crea otra intención para un cambio",
        ),
        "batch_capacity" => Problem::new(
            code,
            "El perfil alcanzó 32 lotes activos",
            "Elimina un lote de Enlaces; sus trabajos y archivos se conservarán",
        ),
        "batch_history_capacity" => Problem::new(
            code,
            "El perfil alcanzó el historial de 4096 intenciones de lote",
            "Usa otro perfil; las claves antiguas no se descartan silenciosamente",
        ),
        "profile_capacity" => Problem::new(
            code,
            "El perfil alcanzó el presupuesto inicial de 512 registros",
            "Conserva el lote y revisa la capacidad del perfil antes de reintentar",
        ),
        "invalid_state" => Problem::new(
            code,
            "El trabajo no está guardado para iniciar",
            "Actualiza el estado; no se reinicia ni reanuda de forma implícita",
        ),
        _ => Problem::new(
            "invalid_batch_edit",
            "La edición del lote no es válida",
            "Actualiza el lote y conserva las identidades de las filas aceptadas",
        ),
    }
}

fn validate_stored_batch(batch: &StoredBatch) -> Result<(), Problem> {
    crate::batch::validate_packages(batch)?;
    if batch.removed {
        return if batch.entries.is_empty()
            && batch.packages.is_empty()
            && batch.name.is_empty()
            && batch.directory.as_os_str().is_empty()
            && batch.last_submission.is_none()
            && batch.placement.is_none()
            && batch.directory_origin == OptionOrigin::Explicit
        {
            Ok(())
        } else {
            Err(store_error())
        };
    }
    if let Some(placement) = &batch.placement {
        placement.policy.validate()?;
        if placement.queue_revision == 0 {
            return Err(batch_problem("invalid_batch_edit"));
        }
        if let Some(origins) = &placement.policy_origins
            && (origins.mode == OptionOrigin::Mixed
                || origins.max_streams == OptionOrigin::Mixed
                || origins.bytes_per_second == OptionOrigin::Mixed
                || origins.summary() != placement.policy_origin)
        {
            return Err(batch_problem("invalid_batch_edit"));
        }
        if let Some(stamp) = &placement.configuration_stamp
            && (stamp.queue.queue_id != placement.queue_id
                || stamp.queue.expected_revision != placement.queue_revision)
        {
            return Err(batch_problem("invalid_batch_edit"));
        }
    }
    if batch.entries.is_empty()
        || batch.entries.len() > MAX_BATCH_ENTRIES
        || batch.name.len() > MAX_BATCH_NAME_BYTES
        || batch.directory.to_string_lossy().len() > 1024
        || batch
            .entries
            .iter()
            .map(crate::batch::StoredBatchEntry::source_bytes)
            .sum::<usize>()
            > MAX_BATCH_TEXT_BYTES
        || batch
            .entries
            .iter()
            .any(|entry| entry.destination.to_string_lossy().len() > 1024)
    {
        return Err(batch_problem("invalid_batch_edit"));
    }
    for entry in &batch.entries {
        if let Some(reference) = &entry.metalink {
            reference.review()?;
        }
    }
    let mut ids = std::collections::HashSet::new();
    let mut keys = std::collections::HashSet::new();
    if batch
        .entries
        .iter()
        .any(|entry| !ids.insert(entry.id) || !keys.insert(entry.add_key))
    {
        return Err(batch_problem("invalid_batch_edit"));
    }
    Ok(())
}

/// A snapshot can outlive a queue once every row has a durable job. Pending
/// rows still require that queue; its *current revision* may legitimately be
/// newer than the applied snapshot retained by the batch.
fn validate_pending_batch_queue(
    connection: &Connection,
    batch: &StoredBatch,
) -> Result<(), Problem> {
    if let Some(placement) = &batch.placement
        && batch.entries.iter().any(|entry| entry.job_id.is_none())
    {
        read_queue(connection, placement.queue_id)?
            .ok_or_else(|| queue_problem("queue_removed"))?;
    }
    Ok(())
}

fn read_batch(connection: &Connection, id: Uuid) -> Result<StoredBatch, Problem> {
    let json = record_column(
        connection,
        "SELECT length(CAST(record AS BLOB)),record FROM batches WHERE id=?1",
        [id.to_string()],
    )?
    .flatten()
    .ok_or_else(|| batch_problem("batch_not_found"))?;
    let batch: StoredBatch = serde_json::from_str(&json).map_err(|_| store_error())?;
    validate_stored_batch(&batch)?;
    if batch.id != id {
        return Err(store_error());
    }
    Ok(batch)
}

fn read_batch_by_key(connection: &Connection, key: Uuid) -> Result<Option<StoredBatch>, Problem> {
    let json = record_column(
        connection,
        "SELECT length(CAST(record AS BLOB)),record FROM batches WHERE create_key=?1",
        [key.to_string()],
    )?
    .flatten();
    json.map(|json| {
        let batch = serde_json::from_str(&json).map_err(|_| store_error())?;
        validate_stored_batch(&batch)?;
        if batch.create_key != key {
            return Err(store_error());
        }
        Ok(batch)
    })
    .transpose()
}

fn write_batch(tx: &rusqlite::Transaction<'_>, batch: &StoredBatch) -> Result<(), Problem> {
    let changed = tx
        .execute(
            "UPDATE batches SET record=?2 WHERE id=?1",
            params![batch.id.to_string(), config_json(batch)?],
        )
        .map_err(|_| store_error())?;
    if changed != 1 {
        return Err(store_error());
    }
    Ok(())
}

fn read_batch_job(connection: &Connection, id: Uuid) -> Result<Option<StoredJob>, Problem> {
    Ok(match library::retained(connection, id)? {
        Some(RetainedJob::Job(record)) => Some(*record),
        Some(RetainedJob::Retired(_)) | None => None,
    })
}

fn replay_batch(connection: &Connection, batch: StoredBatch) -> Result<BatchCommit, Problem> {
    let mut jobs = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut private_bytes = 0;
    if let Some(submission) = &batch.last_submission {
        for id in submission.results.iter().filter_map(|result| result.job_id) {
            if seen.insert(id) {
                if let Some(bytes) = library::raw_job_bytes(connection, id)?
                    && !metadata::take_private_bytes(&mut private_bytes, bytes)?
                {
                    return Err(metadata::limit_error());
                }
                match library::retained(connection, id)?.ok_or_else(store_error)? {
                    RetainedJob::Job(record) => jobs.push(*record),
                    RetainedJob::Retired(_) => {}
                }
            }
        }
    }
    Ok(BatchCommit {
        batch,
        jobs,
        cursor: cursor(connection)?,
    })
}

fn submit_batch(
    connection: &mut Connection,
    mut plan: BatchSubmissionPlan,
) -> Result<BatchCommit, Problem> {
    let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
    let mut batch = read_batch(&tx, plan.id)?;
    if batch.removed {
        return Err(batch_problem("batch_removed"));
    }
    if let Some(previous) = &batch.last_submission
        && previous.expected_revision == plan.expected_revision
    {
        if previous.start_mode != plan.start_mode {
            return Err(batch_problem("idempotency_conflict"));
        }
        return replay_batch(&tx, batch);
    }
    if batch.revision != plan.expected_revision {
        return Err(batch_problem("revision_conflict"));
    }
    validate_pending_batch_queue(&tx, &batch)?;
    if plan.entries.len() > MAX_BATCH_ENTRIES {
        return Err(batch_problem("invalid_batch_edit"));
    }
    // Derive provenance from the authoritative draft after replay/CAS.
    // Include its exact encoded size in the private-result budget below.
    for planned in &mut plan.entries {
        if let BatchPlannedEntry::New {
            entry_id, record, ..
        } = planned
        {
            let origin = crate::batch::pending_origin(&batch, *entry_id)?;
            if record
                .batch_origin
                .as_ref()
                .is_some_and(|given| given != &origin)
            {
                return Err(batch_problem("invalid_batch_edit"));
            }
            record.batch_origin = Some(origin);
        }
    }
    // This non-paged result returns private StoredJobs to the actor. Establish
    // its complete budget before writes or decoding any cold Existing record.
    let mut result_ids = std::collections::HashSet::new();
    let mut result_bytes = 0;
    for planned in &plan.entries {
        let (id, bytes) = match planned {
            BatchPlannedEntry::New { record, .. } => (
                record.job.id,
                Some(
                    u64::try_from(metadata::encode_new_record(record)?.len())
                        .map_err(|_| store_error())?,
                ),
            ),
            BatchPlannedEntry::Start { record, .. } => {
                (record.job.id, library::raw_job_bytes(&tx, record.job.id)?)
            }
            BatchPlannedEntry::Existing { job_id, .. } => {
                (*job_id, library::raw_job_bytes(&tx, *job_id)?)
            }
            BatchPlannedEntry::Reject { .. } => continue,
        };
        if result_ids.insert(id)
            && let Some(bytes) = bytes
            && !metadata::take_private_bytes(&mut result_bytes, bytes)?
        {
            return Err(metadata::limit_error());
        }
    }
    let selected: std::collections::HashSet<_> = batch
        .entries
        .iter()
        .filter(|entry| entry.selected)
        .map(|entry| entry.id)
        .collect();
    let mut supplied = std::collections::HashSet::new();
    let ids_valid = plan.entries.iter().all(|entry| {
        supplied.insert(match entry {
            BatchPlannedEntry::New { entry_id, .. }
            | BatchPlannedEntry::Start { entry_id, .. }
            | BatchPlannedEntry::Existing { entry_id, .. }
            | BatchPlannedEntry::Reject { entry_id, .. } => *entry_id,
        })
    });
    if selected.is_empty() || !ids_valid || supplied != selected {
        return Err(batch_problem("invalid_batch_edit"));
    }
    let mut jobs = Vec::new();
    let mut results = Vec::new();
    let (queue_id, priority, policy, policy_origin) = match &batch.placement {
        Some(placement) => (
            placement.queue_id,
            placement.priority,
            placement.policy.clone(),
            placement.policy_origin,
        ),
        None => (
            GENERAL_QUEUE_ID,
            Priority::Normal,
            liquid_protocol::TransferPolicy::default(),
            OptionOrigin::Explicit,
        ),
    };
    let policy_origins = batch
        .placement
        .as_ref()
        .and_then(|placement| placement.policy_origins.clone());
    budget::ensure_journal(&tx, &batch, plan.expected_revision, plan.start_mode)?;
    for planned in plan.entries {
        let entry_id = match &planned {
            BatchPlannedEntry::New { entry_id, .. }
            | BatchPlannedEntry::Start { entry_id, .. }
            | BatchPlannedEntry::Existing { entry_id, .. }
            | BatchPlannedEntry::Reject { entry_id, .. } => *entry_id,
        };
        let entry = batch
            .entries
            .iter_mut()
            .find(|entry| entry.id == entry_id)
            .ok_or_else(store_error)?;
        if let BatchPlannedEntry::Existing { job_id, .. } = &planned
            && library::read_retired(&tx, *job_id)?.is_some()
        {
            if entry.job_id != Some(*job_id) {
                return Err(batch_problem("invalid_batch_edit"));
            }
            results.push(BatchEntryResult {
                entry_id,
                status: BatchEntryStatus::AlreadyAccepted,
                job_id: Some(*job_id),
                problem: None,
            });
            continue;
        }
        tx.execute_batch("SAVEPOINT liquid_batch_entry")
            .map_err(|_| store_error())?;
        let outcome: Result<(BatchEntryStatus, StoredJob), Problem> = match planned {
            BatchPlannedEntry::New {
                record,
                key,
                fingerprint,
                ..
            } => {
                if entry.job_id.is_some()
                    || key != entry.add_key
                    || record.job.expected_sha256.as_ref()
                        != entry.metalink.as_ref().map(|m| &m.sha256)
                    || record.mirrors.as_slice()
                        != entry
                            .metalink
                            .as_ref()
                            .map_or(&[][..], |m| m.mirrors.as_slice())
                    || record.url != entry.url
                    || record.job.destination != entry.destination
                    || record.job.placement.queue_id != queue_id
                    || record.job.placement.priority != priority
                    || record.job.policy != policy
                    || record.job.placement.policy_origin != policy_origin
                    || record.job.placement.policy_origins != policy_origins
                    || record.job.placement.directory_origin != entry.directory_origin
                    || record.job.generation != 0
                    || record.job.revision != 1
                    || record.job.state
                        != if plan.start_mode == StartMode::Held {
                            JobState::Held
                        } else {
                            JobState::Queued
                        }
                {
                    return Err(batch_problem("invalid_batch_edit"));
                }
                let prior: Option<(String, String)> = tx
                    .query_row(
                        "SELECT fingerprint,job_id FROM requests WHERE key=?1",
                        [key.to_string()],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()
                    .map_err(|_| store_error())?;
                if let Some((previous, id)) = prior {
                    if previous != fingerprint {
                        Err(batch_problem("idempotency_conflict"))
                    } else {
                        let id = Uuid::parse_str(&id).map_err(|_| store_error())?;
                        match library::retained(&tx, id)?.ok_or_else(store_error)? {
                            RetainedJob::Job(existing) => {
                                if existing.batch_origin != record.batch_origin {
                                    Err(batch_problem("idempotency_conflict"))
                                } else {
                                    Ok((BatchEntryStatus::AlreadyAccepted, *existing))
                                }
                            }
                            RetainedJob::Retired(_) => Err(library::problem("record_retired")),
                        }
                    }
                } else {
                    (|| {
                        library::capacity(&tx)?;
                        // The only writer allowed to introduce provenance.
                        write_job_policy(&tx, &record, true, false)?;
                        tx.execute(
                            "INSERT INTO requests(key,fingerprint,job_id) VALUES(?1,?2,?3)",
                            params![key.to_string(), fingerprint, record.job.id.to_string()],
                        )
                        .map_err(|_| store_error())?;
                        budget::consume_batch_entry(&tx, plan.id)?;
                        append_event(&tx, &record.job)?;
                        tx.check()?;
                        Ok((BatchEntryStatus::Accepted, *record))
                    })()
                }
            }
            BatchPlannedEntry::Start { record, .. } => {
                library::ensure_live(&tx, record.job.id)?;
                if entry.job_id != Some(record.job.id) {
                    return Err(batch_problem("invalid_batch_edit"));
                }
                let current = read_batch_job(&tx, record.job.id)?.ok_or_else(store_error)?;
                if current.job.revision != record.job.revision
                    || current.job.generation != record.job.generation
                {
                    Err(batch_problem("revision_conflict"))
                } else if current.job.state != JobState::Held
                    || record.job.state != JobState::Held
                    || plan.start_mode != StartMode::Immediate
                {
                    Err(batch_problem("invalid_state"))
                } else {
                    let mut current = current;
                    current.job.state = JobState::Queued;
                    // The actor allocates FIFO order when Start is accepted.
                    // Keep every other durable snapshot field from current.
                    current.job.placement.order = record.job.placement.order;
                    current.job.revision = current
                        .job
                        .revision
                        .checked_add(1)
                        .ok_or_else(store_error)?;
                    current.job.metrics = Default::default();
                    (|| {
                        write_job(&tx, &current, false)?;
                        append_event(&tx, &current.job)?;
                        tx.check()?;
                        Ok((BatchEntryStatus::Started, current))
                    })()
                }
            }
            BatchPlannedEntry::Existing { job_id, .. } => {
                if entry.job_id != Some(job_id) {
                    return Err(batch_problem("invalid_batch_edit"));
                }
                Ok((
                    BatchEntryStatus::AlreadyAccepted,
                    read_batch_job(&tx, job_id)?.ok_or_else(store_error)?,
                ))
            }
            BatchPlannedEntry::Reject { problem, .. } => Err(problem),
        };
        match outcome {
            Ok((status, record)) => {
                tx.execute_batch("RELEASE liquid_batch_entry")
                    .map_err(|_| store_error())?;
                if entry.job_id.is_none() {
                    let origin = record
                        .batch_origin
                        .as_ref()
                        .filter(|o| o.batch_id == batch.id && o.entry_id == entry_id)
                        .ok_or_else(store_error)?;
                    batch
                        .accepted_packages
                        .insert(entry_id, origin.package.clone());
                    batch.assignments.remove(&entry_id);
                }
                entry.job_id = Some(record.job.id);
                entry.problem = None;
                results.push(BatchEntryResult {
                    entry_id,
                    status,
                    job_id: entry.job_id,
                    problem: None,
                });
                if !jobs
                    .iter()
                    .any(|existing: &StoredJob| existing.job.id == record.job.id)
                {
                    jobs.push(record);
                }
            }
            Err(mut problem) => {
                tx.execute_batch("ROLLBACK TO liquid_batch_entry; RELEASE liquid_batch_entry")
                    .map_err(|_| store_error())?;
                if matches!(
                    problem.code.as_str(),
                    "storage_failure" | "storage_budget_invalid"
                ) {
                    return Err(problem);
                }
                metadata::project_problem(&mut problem);
                entry.problem = Some(problem.clone());
                results.push(BatchEntryResult {
                    entry_id,
                    status: BatchEntryStatus::Rejected,
                    job_id: entry.job_id,
                    problem: Some(problem),
                });
            }
        }
    }
    batch.revision = batch.revision.checked_add(1).ok_or_else(store_error)?;
    batch.last_submission = Some(BatchSubmission {
        expected_revision: plan.expected_revision,
        start_mode: plan.start_mode,
        results,
    });
    budget::consume_acceptance(&tx, batch.id)?;
    write_batch(&tx, &batch)?;
    let cursor = cursor(&tx)?;
    tx.commit()?;
    Ok(BatchCommit {
        batch,
        jobs,
        cursor,
    })
}

fn execute(connection: &mut Connection, op: Operation) -> Result<Output, Problem> {
    match op {
        Operation::PublicationDelivery(id, delivery) => {
            delivery.apply(connection, id).map_err(|_| store_error())?;
            Ok(Output::PublicationUpdated)
        }
        Operation::Capture(change) => Ok(Output::Capture(Box::new(browser_capture::apply(
            connection, *change,
        )?))),
        Operation::Close => unreachable!("handled by owner worker"),
        Operation::ProfileControl => profile_control::read(connection).map(Output::ProfileControl),
        Operation::Schedule => schedule::read(connection).map(Output::Schedule),
        Operation::PreviewSchedule {
            request_id,
            spec,
            now_ms,
            limit,
        } => crate::calendar::preview(request_id, spec, now_ms, limit).map(Output::SchedulePreview),
        Operation::UpdateSchedule {
            request_id,
            expected_revision,
            change,
            owners,
            now_ms,
        } => schedule::mutate(
            connection,
            request_id,
            expected_revision,
            change,
            owners,
            now_ms,
        )
        .map(Output::Schedule),
        Operation::ReconcileSchedule { owners, now_ms } => {
            schedule::reconcile(connection, owners, now_ms).map(Output::Schedule)
        }
        Operation::PauseProfile {
            request_id,
            expected_revision,
            owners,
            now_ms,
        } => profile_control::pause_at(connection, request_id, expected_revision, owners, now_ms)
            .map(Output::ProfileControl),
        Operation::ContinueProfile {
            request_id,
            expected_revision,
            now_ms,
        } => profile_control::continue_at(connection, request_id, expected_revision, now_ms)
            .map(Output::ProfileControl),
        Operation::ForgetProfileMember(id) => {
            profile_control::forget(connection, id)?;
            Ok(Output::BudgetDone)
        }
        Operation::StorageUsage => usage::read(connection).map(Output::StorageUsage),
        Operation::BeginBatchAcceptance {
            id,
            expected_revision,
            mode,
        } => budget::begin_batch(connection, id, expected_revision, mode)
            .map(Output::FinancedEntries),
        Operation::StorageBudget => budget::read(connection).map(Output::StorageBudget),
        Operation::SetStorageQuotas {
            quotas,
            expected_revision,
        } => {
            let (q, r) = budget::set_quotas(connection, quotas, expected_revision)?;
            Ok(Output::StorageQuotas(q, r))
        }
        Operation::BeginAcceptance(key) => {
            budget::begin_acceptance(connection, key)?;
            Ok(Output::BudgetDone)
        }
        Operation::ReleaseAcceptance(key) => {
            budget::release_acceptance(connection, key)?;
            Ok(Output::BudgetDone)
        }
        Operation::AdmitReserved(record) => {
            let (r, c) = budget::admit(connection, record)?;
            Ok(Output::Saved(Box::new(r), c))
        }
        Operation::ReserveLedger {
            id,
            generation,
            total,
        } => {
            budget::reserve_ledger(connection, id, generation, total)?;
            Ok(Output::BudgetDone)
        }
        Operation::ReleaseExecution { id, generation } => {
            budget::release_execution(connection, id, generation)?;
            Ok(Output::BudgetDone)
        }
        Operation::ReconcileReservations => {
            budget::reconcile(connection)?;
            Ok(Output::BudgetDone)
        }
        Operation::CatalogCounts => catalog::counts(connection).map(Output::CatalogCounts),
        Operation::CatalogQueueCounts => {
            catalog::queue_counts(connection).map(Output::CatalogQueueCounts)
        }
        Operation::CatalogCandidates => {
            catalog::candidates(connection).map(Output::CatalogCandidates)
        }
        Operation::CatalogCandidatesExcluding(active) => {
            catalog::candidates_excluding(connection, &active).map(Output::CatalogCandidates)
        }
        Operation::StartupCatalog => job_pages::startup(connection).map(Output::StartupCatalog),
        Operation::RecoveryPage(after) => {
            job_pages::recovery(connection, after).map(Output::RecoveryPage)
        }
        Operation::JobPage { request_id, query } => job_pages::page(connection, request_id, query)
            .map(|page| Output::JobPage(Box::new(page))),
        Operation::LiteralMatches(probes) => {
            job_pages::literal_matches(connection, probes).map(Output::LiteralMatches)
        }
        Operation::RetiredJobs => library::retired_jobs(connection).map(Output::RetiredJobs),
        Operation::RetainedJob(id) => lookup::retained_job(connection, id).map(Output::MaybeJob),
        Operation::BatchReferences(ids) => {
            lookup::batch_references(connection, ids).map(Output::RetainedJobs)
        }
        Operation::MaxEnqueueOrder => {
            library::max_enqueue_order(connection).map(Output::MaxEnqueueOrder)
        }
        Operation::LibraryPage { request_id, query } => {
            library::page(connection, request_id, query)
                .map(|page| Output::LibraryPage(Box::new(page)))
        }
        Operation::RetireJob {
            id,
            expected_revision,
        } => library::retire(connection, id, expected_revision).map(Output::RetiredJob),
        Operation::TransferDefaults => {
            read_transfer_defaults(connection).map(Output::TransferDefaults)
        }
        Operation::SetTransferDefaults {
            mut defaults,
            expected_revision,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let previous = read_transfer_defaults(&tx)?;
            if previous.revision != expected_revision {
                return Err(profile_problem("revision_conflict"));
            }
            defaults.revision = expected_revision.checked_add(1).ok_or_else(store_error)?;
            defaults.validate()?;
            let changed = tx
                .execute(
                    "UPDATE transfer_defaults SET record=?1 WHERE id=1",
                    [config_json(&defaults)?],
                )
                .map_err(|_| store_error())?;
            if changed != 1 {
                return Err(store_error());
            }
            tx.commit()?;
            Ok(Output::TransferDefaults(defaults))
        }
        Operation::LoadTransferProfiles => {
            let rows = config_rows(
                connection,
                "SELECT id,length(CAST(record AS BLOB)),record FROM transfer_profiles WHERE record IS NOT NULL ORDER BY rowid LIMIT ?1",
                MAX_TRANSFER_PROFILES,
            )?;
            Ok(Output::TransferProfiles(
                rows.into_iter()
                    .map(|(id, json)| decode_transfer_profile(&id, &json))
                    .collect::<Result<Vec<_>, _>>()?,
            ))
        }
        Operation::ProfileByCreateKey { key, fingerprint } => {
            read_profile_by_key(connection, key, &fingerprint)
                .map(|profile| Output::MaybeTransferProfile(profile.map(Box::new)))
        }
        Operation::CreateTransferProfile {
            mut profile,
            key,
            fingerprint,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            if let Some(previous) = read_profile_by_key(&tx, key, &fingerprint)? {
                return Ok(Output::TransferProfile(Box::new(previous)));
            }
            profile.revision = 1;
            validate_transfer_profile(&profile)?;
            if fingerprint.is_empty() || fingerprint.len() > 128 {
                return Err(store_error());
            }
            let history: i64 = tx
                .query_row("SELECT COUNT(*) FROM transfer_profiles", [], |row| {
                    row.get(0)
                })
                .map_err(|_| store_error())?;
            if history >= i64::try_from(MAX_PROFILE_HISTORY).map_err(|_| store_error())? {
                return Err(profile_problem("transfer_profile_history_capacity"));
            }
            let active: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM transfer_profiles WHERE record IS NOT NULL",
                    [],
                    |row| row.get(0),
                )
                .map_err(|_| store_error())?;
            if active >= i64::try_from(MAX_TRANSFER_PROFILES).map_err(|_| store_error())? {
                return Err(profile_problem("transfer_profile_capacity"));
            }
            tx.execute("INSERT INTO transfer_profiles(id,create_key,fingerprint,record) VALUES(?1,?2,?3,?4)", params![profile.id.to_string(),key.to_string(),fingerprint,config_json(&profile)?])
                .map_err(|_| store_error())?;
            tx.commit()?;
            Ok(Output::TransferProfile(Box::new(profile)))
        }
        Operation::SaveTransferProfile {
            mut profile,
            expected_revision,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let previous = read_transfer_profile(&tx, profile.id)?
                .ok_or_else(|| profile_problem("transfer_profile_removed"))?;
            if previous.revision != expected_revision {
                return Err(profile_problem("revision_conflict"));
            }
            profile.revision = expected_revision.checked_add(1).ok_or_else(store_error)?;
            validate_transfer_profile(&profile)?;
            let changed = tx
                .execute(
                    "UPDATE transfer_profiles SET record=?2 WHERE id=?1 AND record IS NOT NULL",
                    params![profile.id.to_string(), config_json(&profile)?],
                )
                .map_err(|_| store_error())?;
            if changed != 1 {
                return Err(store_error());
            }
            tx.commit()?;
            Ok(Output::TransferProfile(Box::new(profile)))
        }
        Operation::RemoveTransferProfile {
            id,
            expected_revision,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let Some(previous) = read_transfer_profile(&tx, id)? else {
                return Ok(Output::TransferProfileRemoved);
            };
            if previous.revision != expected_revision {
                return Err(profile_problem("revision_conflict"));
            }
            let referenced: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM queues WHERE record IS NOT NULL AND json_extract(record,'$.config.profile')=?1)", [id.to_string()], |row| row.get(0))
                .map_err(|_| store_error())?;
            if referenced {
                return Err(profile_problem("transfer_profile_in_use"));
            }
            let changed = tx
                .execute(
                    "UPDATE transfer_profiles SET record=NULL WHERE id=?1 AND record IS NOT NULL",
                    [id.to_string()],
                )
                .map_err(|_| store_error())?;
            if changed != 1 {
                return Err(store_error());
            }
            tx.commit()?;
            Ok(Output::TransferProfileRemoved)
        }
        Operation::ProbeLegacyAdd { key, intent } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let result = match read_legacy_request(&tx, key)? {
                None => LegacyAddProbe::Missing,
                Some(previous) => match match_legacy_request(&previous, &intent, None)? {
                    LegacyRequestMatch::NeedsCanonical => LegacyAddProbe::NeedsCanonical {
                        job_id: previous.outcome.id(),
                    },
                    LegacyRequestMatch::Replay { enroll } => {
                        if let Some(canonical) = enroll {
                            insert_legacy_evidence(&tx, key, &intent, &canonical, 2)?;
                        }
                        match previous.outcome {
                            RetainedJob::Job(record) => LegacyAddProbe::Replay {
                                record,
                                cursor: cursor(&tx)?,
                            },
                            RetainedJob::Retired(receipt) => LegacyAddProbe::Retired {
                                receipt,
                                cursor: cursor(&tx)?,
                            },
                        }
                    }
                },
            };
            tx.commit()?;
            Ok(Output::LegacyAddProbed(result))
        }
        Operation::CommitLegacyAdd {
            key,
            intent,
            canonical,
            prepared,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            if let Some(previous) = read_legacy_request(&tx, key)? {
                match match_legacy_request(&previous, &intent, Some(&canonical))? {
                    LegacyRequestMatch::Replay { enroll } => {
                        if let Some(canonical) = enroll {
                            insert_legacy_evidence(&tx, key, &intent, &canonical, 2)?;
                        }
                        let cursor = cursor(&tx)?;
                        tx.commit()?;
                        return Ok(Output::LegacyAddCommitted(Box::new(LegacyAddCommit {
                            outcome: previous.outcome,
                            cursor,
                            created: false,
                        })));
                    }
                    LegacyRequestMatch::NeedsCanonical => return Err(store_error()),
                }
            }
            let record = prepared.ok_or_else(|| {
                Problem::new(
                    "legacy_add_missing",
                    "La clave todavía no tiene una descarga aceptada",
                    "Reintenta la solicitud original para preparar su destino",
                )
            })?;
            legacy_canonical_text(&canonical)?;
            if !intent.matches_prepared(&record, &canonical)? {
                return Err(store_error());
            }
            let fingerprint = intent.fingerprint(&canonical)?;
            if !legacy_digest(&fingerprint) {
                return Err(store_error());
            }
            library::capacity(&tx)?;
            write_job(&tx, &record, true)?;
            tx.execute(
                "INSERT INTO requests(key,fingerprint,job_id) VALUES(?1,?2,?3)",
                params![key.to_string(), fingerprint, record.job.id.to_string()],
            )
            .map_err(|_| store_error())?;
            insert_legacy_evidence(&tx, key, &intent, &canonical, 1)?;
            budget::consume_acceptance(&tx, key)?;
            let cursor = append_event(&tx, &record.job)?;
            tx.commit()?;
            Ok(Output::LegacyAddCommitted(Box::new(LegacyAddCommit {
                outcome: RetainedJob::Job(Box::new(record)),
                cursor,
                created: true,
            })))
        }
        Operation::JobByKey { key, fingerprint } => {
            let previous: Option<(String, String)> = connection
                .query_row(
                    "SELECT fingerprint,job_id FROM requests WHERE key=?1",
                    [key.to_string()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(|_| store_error())?;
            let record = previous
                .map(|(previous_fingerprint, id)| {
                    if previous_fingerprint != fingerprint {
                        return Err(queue_problem("idempotency_conflict"));
                    }
                    let id = Uuid::parse_str(&id).map_err(|_| store_error())?;
                    library::retained(connection, id)?.ok_or_else(store_error)
                })
                .transpose()?;
            Ok(Output::MaybeJob(record))
        }
        Operation::LoadQueues => Ok(Output::Queues(load_queues(connection)?)),
        Operation::QueueByCreateKey { key, fingerprint } => {
            read_queue_by_key(connection, key, &fingerprint)
                .map(|queue| Output::MaybeQueue(queue.map(Box::new)))
        }
        Operation::CreateQueue {
            mut queue,
            key,
            fingerprint,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            if let Some(previous) = read_queue_by_key(&tx, key, &fingerprint)? {
                return Ok(Output::Queue(Box::new(previous)));
            }
            if queue.id == GENERAL_QUEUE_ID {
                return Err(queue_problem("queue_protected"));
            }
            queue.revision = 1;
            validate_queue(&queue)?;
            validate_queue_profile(&tx, &queue)?;
            if fingerprint.is_empty() || fingerprint.len() > 128 {
                return Err(store_error());
            }
            let history: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM queues WHERE create_key IS NOT NULL",
                    [],
                    |row| row.get(0),
                )
                .map_err(|_| store_error())?;
            if history >= i64::try_from(MAX_QUEUE_HISTORY).map_err(|_| store_error())? {
                return Err(queue_problem("queue_history_capacity"));
            }
            let active: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM queues WHERE record IS NOT NULL",
                    [],
                    |row| row.get(0),
                )
                .map_err(|_| store_error())?;
            if active >= i64::try_from(MAX_QUEUES).map_err(|_| store_error())? {
                return Err(queue_problem("queue_capacity"));
            }
            tx.execute(
                "INSERT INTO queues(id,create_key,fingerprint,record) VALUES(?1,?2,?3,?4)",
                params![
                    queue.id.to_string(),
                    key.to_string(),
                    fingerprint,
                    config_json(&queue)?
                ],
            )
            .map_err(|_| store_error())?;
            tx.commit()?;
            Ok(Output::Queue(Box::new(queue)))
        }
        Operation::SaveQueue {
            mut queue,
            expected_revision,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let previous =
                read_queue(&tx, queue.id)?.ok_or_else(|| queue_problem("queue_removed"))?;
            if previous.revision != expected_revision {
                return Err(queue_problem("revision_conflict"));
            }
            queue.revision = expected_revision.checked_add(1).ok_or_else(store_error)?;
            validate_queue(&queue)?;
            validate_queue_profile(&tx, &queue)?;
            write_queue(&tx, &queue)?;
            tx.commit()?;
            Ok(Output::Queue(Box::new(queue)))
        }
        Operation::RemoveQueue {
            id,
            expected_revision,
        } => {
            if id == GENERAL_QUEUE_ID {
                return Err(queue_problem("queue_protected"));
            }
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let Some(previous) = read_queue(&tx, id)? else {
                return Ok(Output::QueueRemoved);
            };
            if previous.revision != expected_revision {
                return Err(queue_problem("revision_conflict"));
            }
            let referenced: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM jobs WHERE COALESCE(json_extract(record,'$.job.placement.queue_id'),?1)=?2)",
                    params![GENERAL_QUEUE_ID.to_string(), id.to_string()],
                    |row| row.get(0),
                )
                .map_err(|_| store_error())?;
            if referenced {
                return Err(queue_problem("queue_in_use"));
            }
            let pending_batch: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM batches, json_each(batches.record,'$.entries') AS entry
                        WHERE json_extract(batches.record,'$.removed')=0
                        AND json_extract(batches.record,'$.placement.queue_id')=?1
                        AND json_extract(entry.value,'$.job_id') IS NULL)",
                    [id.to_string()],
                    |row| row.get(0),
                )
                .map_err(|_| store_error())?;
            if pending_batch {
                return Err(queue_problem("queue_in_use"));
            }
            let changed = tx
                .execute(
                    "UPDATE queues SET record=NULL WHERE id=?1 AND record IS NOT NULL",
                    [id.to_string()],
                )
                .map_err(|_| store_error())?;
            if changed != 1 {
                return Err(store_error());
            }
            tx.commit()?;
            Ok(Output::QueueRemoved)
        }
        Operation::LoadBatches => {
            let rows = config_rows(
                connection,
                "SELECT id,length(CAST(record AS BLOB)),record FROM batches WHERE json_extract(record,'$.removed')=0 ORDER BY rowid LIMIT ?1",
                MAX_BATCHES,
            )?;
            let mut batches = Vec::new();
            for (id, json) in rows {
                let batch: StoredBatch = serde_json::from_str(&json).map_err(|_| store_error())?;
                validate_stored_batch(&batch)?;
                if batch.id.to_string() != id {
                    return Err(store_error());
                }
                batches.push(batch);
            }
            Ok(Output::Batches(batches))
        }
        Operation::BatchByCreateKey(key) => {
            read_batch_by_key(connection, key).map(|batch| Output::MaybeBatch(batch.map(Box::new)))
        }
        Operation::CreateBatch(mut batch) => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            if let Some(previous) = read_batch_by_key(&tx, batch.create_key)? {
                if previous.create_fingerprint != batch.create_fingerprint {
                    return Err(batch_problem("idempotency_conflict"));
                }
                if previous.removed {
                    return Err(batch_problem("batch_removed"));
                }
                return Ok(Output::Batch(Box::new(previous)));
            }
            validate_stored_batch(&batch)?;
            if batch.removed
                || !batch.packages.is_empty()
                || batch.entries.iter().any(|entry| entry.job_id.is_some())
            {
                return Err(batch_problem("invalid_batch_edit"));
            }
            validate_pending_batch_queue(&tx, &batch)?;
            let history: i64 = tx
                .query_row("SELECT COUNT(*) FROM batches", [], |row| row.get(0))
                .map_err(|_| store_error())?;
            if history >= i64::try_from(MAX_BATCH_HISTORY).map_err(|_| store_error())? {
                return Err(batch_problem("batch_history_capacity"));
            }
            let active: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM batches WHERE json_extract(record,'$.removed')=0",
                    [],
                    |row| row.get(0),
                )
                .map_err(|_| store_error())?;
            if active >= i64::try_from(MAX_BATCHES).map_err(|_| store_error())? {
                return Err(batch_problem("batch_capacity"));
            }
            batch.revision = 1;
            batch.last_submission = None;
            tx.execute(
                "INSERT INTO batches(id,create_key,record) VALUES(?1,?2,?3)",
                params![
                    batch.id.to_string(),
                    batch.create_key.to_string(),
                    config_json(&batch)?
                ],
            )
            .map_err(|_| store_error())?;
            tx.commit()?;
            Ok(Output::Batch(Box::new(batch)))
        }
        Operation::SaveBatch {
            mut batch,
            expected_revision,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let previous = read_batch(&tx, batch.id)?;
            if previous.removed {
                return Err(batch_problem("batch_removed"));
            }
            if previous.revision != expected_revision {
                return Err(batch_problem("revision_conflict"));
            }
            validate_stored_batch(&batch)?;
            if batch.removed
                || batch.packages != previous.packages
                || batch.assignments != previous.assignments
                || batch.accepted_packages != previous.accepted_packages
                || batch.create_key != previous.create_key
                || batch.create_fingerprint != previous.create_fingerprint
                || batch.entries.len() != previous.entries.len()
                || batch
                    .entries
                    .iter()
                    .zip(&previous.entries)
                    .any(|(new, old)| {
                        new.id != old.id
                            || new.add_key != old.add_key
                            || new.job_id != old.job_id
                            || (old.job_id.is_some()
                                && (new.url != old.url
                                    || new.destination != old.destination
                                    || new.directory_origin != old.directory_origin))
                    })
            {
                return Err(batch_problem("invalid_batch_edit"));
            }
            validate_pending_batch_queue(&tx, &batch)?;
            batch.revision = expected_revision.checked_add(1).ok_or_else(store_error)?;
            batch.last_submission = previous.last_submission;
            write_batch(&tx, &batch)?;
            tx.commit()?;
            Ok(Output::Batch(Box::new(batch)))
        }
        Operation::EditBatchPackages {
            id,
            expected_revision,
            edit,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let current = read_batch(&tx, id)?;
            let changed = crate::batch::edit_packages(&current, expected_revision, edit)?;
            if changed.revision != current.revision {
                validate_stored_batch(&changed)?;
                write_batch(&tx, &changed)?;
                tx.commit()?;
            }
            Ok(Output::Batch(Box::new(changed)))
        }
        Operation::RemoveBatch {
            id,
            expected_revision,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let mut batch = read_batch(&tx, id)?;
            if batch.removed {
                return Ok(Output::BatchRemoved);
            }
            if batch.revision != expected_revision {
                return Err(batch_problem("revision_conflict"));
            }
            batch.revision = batch.revision.checked_add(1).ok_or_else(store_error)?;
            batch.removed = true;
            batch.entries.clear();
            batch.packages.clear();
            batch.assignments.clear();
            batch.accepted_packages.clear();
            batch.name.clear();
            batch.directory.clear();
            batch.last_submission = None;
            batch.placement = None;
            batch.directory_origin = OptionOrigin::Explicit;
            write_batch(&tx, &batch)?;
            tx.commit()?;
            Ok(Output::BatchRemoved)
        }
        Operation::SubmitBatch(plan) => {
            submit_batch(connection, plan).map(|commit| Output::BatchCommitted(Box::new(commit)))
        }
        Operation::Limits => {
            let tx = connection.transaction().map_err(|_| store_error())?;
            let json = record_column(
                &tx,
                "SELECT length(CAST(limits AS BLOB)),limits FROM settings WHERE id=1",
                [],
            )?
            .flatten()
            .ok_or_else(store_error)?;
            let revision: i64 = tx
                .query_row("SELECT revision FROM settings WHERE id=1", [], |r| r.get(0))
                .map_err(|_| store_error())?;
            let limits = serde_json::from_str(&json).map_err(|_| store_error())?;
            tx.commit().map_err(|_| store_error())?;
            Ok(Output::Limits(
                limits,
                u64::try_from(revision).map_err(|_| store_error())?,
            ))
        }
        Operation::SetLimits {
            limits,
            expected_revision,
        } => {
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            let revision = i64::try_from(expected_revision).map_err(|_| store_error())?;
            let next = revision.checked_add(1).ok_or_else(store_error)?;
            let changed = tx
                .execute(
                    "UPDATE settings SET limits=?1,revision=?2 WHERE id=1 AND revision=?3",
                    params![config_json(&limits)?, next, revision],
                )
                .map_err(|_| store_error())?;
            if changed != 1 {
                return Err(Problem::new(
                    "revision_conflict",
                    "La configuración cambió",
                    "Actualiza los límites antes de modificarlos",
                ));
            }
            tx.commit()?;
            Ok(Output::Limits(
                limits,
                u64::try_from(next).map_err(|_| store_error())?,
            ))
        }
        Operation::BlocksPage {
            id,
            generation,
            after,
        } => {
            let generation = i64::try_from(generation).map_err(|_| store_error())?;
            let after = after.map_or(-1, i64::from);
            let mut query = connection.prepare("SELECT block_index,length,sha256 FROM blocks WHERE job_id=?1 AND generation=?2 AND block_index>?3 ORDER BY block_index LIMIT ?4").map_err(|_| store_error())?;
            let rows = query
                .query_map(
                    params![id.to_string(), generation, after, PAGE_BLOCKS as u32],
                    |row| {
                        Ok(BlockRecord {
                            index: row.get(0)?,
                            length: row.get(1)?,
                            sha256: row.get(2)?,
                        })
                    },
                )
                .map_err(|_| store_error())?;
            Ok(Output::Blocks(
                rows.collect::<Result<Vec<_>, _>>()
                    .map_err(|_| store_error())?,
            ))
        }
        Operation::UpdateBlocks {
            record,
            blocks,
            reset,
        } => {
            library::ensure_live(connection, record.job.id)?;
            let point = record.checkpoint.as_ref().ok_or_else(store_error)?;
            let total = point
                .representation
                .as_ref()
                .ok_or_else(store_error)?
                .metadata
                .total;
            if !point.segmented
                || record.job.generation == 0
                || point.ledger_generation != Some(record.job.generation)
                || record.job.durable_bytes != point.durable_bytes
                || point.durable_bytes > total
                || point
                    .recovery_generation
                    .is_some_and(|source| source == 0 || source >= record.job.generation)
                || blocks.len() > MAX_DELTA_BLOCKS
                || blocks.iter().any(|block| !block.valid_for(total))
                || (reset && (point.durable_bytes != 0 || !blocks.is_empty()))
            {
                return Err(store_error());
            }
            let generation = i64::try_from(record.job.generation).map_err(|_| store_error())?;
            let id = record.job.id.to_string();
            let scope = budget::update_scope(connection, &record, false)?;
            let tx = budget::BudgetTx::new(connection, scope)?;
            budget::require_ledger(&tx, record.job.id, record.job.generation, total)?;
            let old = library::raw_job_json(&tx, record.job.id)?.ok_or_else(store_error)?;
            let old: StoredJob = serde_json::from_str(&old).map_err(|_| store_error())?;
            if old.job.generation != record.job.generation {
                return Err(store_error());
            }
            if reset {
                if old
                    .checkpoint
                    .as_ref()
                    .is_some_and(|point| point.ledger_generation == Some(record.job.generation))
                {
                    return Err(store_error());
                }
                let previous = old
                    .checkpoint
                    .as_ref()
                    .and_then(|point| point.recovery_generation.or(point.ledger_generation))
                    .and_then(|g| i64::try_from(g).ok())
                    .unwrap_or(-1);
                if point.recovery_generation != u64::try_from(previous).ok() {
                    return Err(store_error());
                }
                tx.execute(
                    "DELETE FROM blocks WHERE job_id=?1 AND (generation=?2 OR generation!=?3)",
                    params![id, generation, previous],
                )
                .map_err(|_| store_error())?;
                tx.execute("DELETE FROM block_generations WHERE job_id=?1 AND (generation=?2 OR generation!=?3)",params![id,generation,previous]).map_err(|_|store_error())?;
                tx.execute("INSERT INTO block_generations(job_id,generation,coverage,block_count) VALUES(?1,?2,0,0)",params![id,generation]).map_err(|_|store_error())?;
            }
            // The independent aggregate is updated atomically with each new
            // block. No checkpoint scans the complete ledger (bounded delta<=2).
            let (coverage,count):(i64,i64)=tx.query_row("SELECT coverage,block_count FROM block_generations WHERE job_id=?1 AND generation=?2",params![id,generation],|row|Ok((row.get(0)?,row.get(1)?))).map_err(|_|store_error())?;
            let mut coverage = u64::try_from(coverage).map_err(|_| store_error())?;
            let mut count = u32::try_from(count).map_err(|_| store_error())?;
            if !reset
                && !old.checkpoint.as_ref().is_some_and(|old| {
                    old.segmented
                        && old.ledger_generation == Some(record.job.generation)
                        && old.durable_bytes == coverage
                        && (point.recovery_generation == old.recovery_generation
                            || point.recovery_generation.is_none())
                })
            {
                return Err(store_error());
            }
            for block in blocks {
                let prior: Option<(u32,String)> = tx.query_row("SELECT length,sha256 FROM blocks WHERE job_id=?1 AND generation=?2 AND block_index=?3", params![id,generation,block.index], |row| Ok((row.get(0)?,row.get(1)?))).optional().map_err(|_| store_error())?;
                let existing = prior.is_some();
                if prior
                    .is_some_and(|(length, hash)| length != block.length || hash != block.sha256)
                {
                    return Err(store_error());
                }
                tx.execute("INSERT OR IGNORE INTO blocks(job_id,generation,block_index,length,sha256) VALUES(?1,?2,?3,?4,?5)", params![id,generation,block.index,block.length,block.sha256]).map_err(|_| store_error())?;
                if !existing {
                    coverage = coverage
                        .checked_add(u64::from(block.length))
                        .ok_or_else(store_error)?;
                    count = count.checked_add(1).ok_or_else(store_error)?;
                }
            }
            if coverage != point.durable_bytes || count > MAX_BLOCKS {
                return Err(store_error());
            }
            tx.execute("UPDATE block_generations SET coverage=?3,block_count=?4 WHERE job_id=?1 AND generation=?2",params![id,generation,i64::try_from(coverage).map_err(|_|store_error())?,count]).map_err(|_|store_error())?;
            write_job(&tx, &record, false)?;
            let cursor = append_event(&tx, &record.job)?;
            tx.commit()?;
            Ok(Output::Saved(Box::new(record), cursor))
        }
        Operation::Load => {
            let tx = connection.transaction().map_err(|_| store_error())?;
            library::retired_jobs(&tx)?;
            let mut statement = tx
                .prepare("SELECT id,length(CAST(record AS BLOB)) FROM jobs WHERE id NOT IN(SELECT id FROM retired_jobs) ORDER BY rowid")
                .map_err(|_| store_error())?;
            let rows = statement
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                })
                .map_err(|_| store_error())?;
            let mut jobs = Vec::new();
            let mut private_bytes = 0;
            for row in rows {
                let (id, bytes) = row.map_err(|_| store_error())?;
                if !metadata::take_private_bytes(
                    &mut private_bytes,
                    u64::try_from(bytes).map_err(|_| store_error())?,
                )? {
                    return Err(metadata::limit_error());
                }
                let id = Uuid::parse_str(&id).map_err(|_| store_error())?;
                let Some(RetainedJob::Job(record)) = library::retained(&tx, id)? else {
                    return Err(store_error());
                };
                jobs.push(*record);
            }
            drop(statement);
            let cursor = cursor(&tx)?;
            tx.commit().map_err(|_| store_error())?;
            Ok(Output::Loaded(jobs, cursor))
        }
        Operation::Insert {
            record,
            key,
            fingerprint,
        } => {
            let prior: Option<(String, String)> = connection
                .query_row(
                    "SELECT fingerprint,job_id FROM requests WHERE key=?1",
                    [key.to_string()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(|_| store_error())?;
            if let Some((previous, id)) = prior {
                if previous != fingerprint {
                    return Err(Problem::new(
                        "idempotency_conflict",
                        "La clave ya pertenece a otra solicitud",
                        "Genera una clave nueva para una descarga diferente",
                    ));
                }
                let id = Uuid::parse_str(&id).map_err(|_| store_error())?;
                return match library::retained(connection, id)?.ok_or_else(store_error)? {
                    RetainedJob::Job(record) => Ok(Output::Saved(record, cursor(connection)?)),
                    RetainedJob::Retired(_) => Err(library::problem("record_retired")),
                };
            }
            // A retry of an accepted request still succeeds at capacity.
            let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
            library::capacity(&tx)?;
            write_job(&tx, &record, true)?;
            tx.execute(
                "INSERT INTO requests(key,fingerprint,job_id) VALUES(?1,?2,?3)",
                params![key.to_string(), fingerprint, record.job.id.to_string()],
            )
            .map_err(|_| store_error())?;
            budget::consume_acceptance(&tx, key)?;
            let sequence = append_event(&tx, &record.job)?;
            tx.commit()?;
            Ok(Output::Saved(Box::new(record), sequence))
        }
        Operation::Update(record) => update_record(connection, record, false),
        Operation::UpdateQuiescent(record) => update_record(connection, record, true),
        Operation::NoteAdmissionWait {
            id,
            expected_revision,
            problem,
        } => note_admission_wait(connection, id, expected_revision, problem),
        Operation::Events(after) => {
            let tx = connection.transaction().map_err(|_| store_error())?;
            let cursor = cursor(&tx)?;
            let oldest: i64 = tx
                .query_row("SELECT COALESCE(MIN(sequence),0) FROM events", [], |row| {
                    row.get(0)
                })
                .map_err(|_| store_error())?;
            let oldest = u64::try_from(oldest).map_err(|_| store_error())?;
            let reset = after > cursor
                || after.saturating_add(1) < oldest
                || (oldest == 0 && after < cursor);
            let mut events = Vec::new();
            if !reset {
                let mut stmt = tx.prepare("SELECT sequence,length(CAST(job AS BLOB)),job FROM events WHERE sequence>?1 ORDER BY sequence LIMIT 128").map_err(|_| store_error())?;
                let after = i64::try_from(after).map_err(|_| store_error())?;
                let mut rows = stmt.query([after]).map_err(|_| store_error())?;
                let mut private_bytes = 0;
                while let Some(row) = rows.next().map_err(|_| store_error())? {
                    let sequence: i64 = row.get(0).map_err(|_| store_error())?;
                    let bytes: i64 = row.get(1).map_err(|_| store_error())?;
                    if !metadata::take_private_bytes(
                        &mut private_bytes,
                        u64::try_from(bytes).map_err(|_| store_error())?,
                    )? {
                        break;
                    }
                    let json: String = row.get(2).map_err(|_| store_error())?;
                    let sequence = u64::try_from(sequence).map_err(|_| store_error())?;
                    let value: serde_json::Value =
                        serde_json::from_str(&json).map_err(|_| store_error())?;
                    let mut change = if value.get("kind").is_some() {
                        serde_json::from_value(value).map_err(|_| store_error())?
                    } else {
                        EventChange::Job {
                            job: serde_json::from_value(value).map_err(|_| store_error())?,
                        }
                    };
                    if let EventChange::Retired { receipt } = &change
                        && (receipt.sequence != sequence
                            || library::read_retired(&tx, receipt.id)?.as_ref() != Some(receipt))
                    {
                        return Err(store_error());
                    }
                    if let EventChange::Job { job } = &mut change {
                        **job = metadata::project_job(job)?;
                    }
                    events.push(DurableEvent { sequence, change });
                }
            }
            let cursor = if reset {
                cursor
            } else {
                events.last().map(|event| event.sequence).unwrap_or(after)
            };
            tx.commit().map_err(|_| store_error())?;
            Ok(Output::Events {
                cursor,
                reset,
                events,
            })
        }
    }
}
fn write_job(
    tx: &rusqlite::Transaction<'_>,
    record: &StoredJob,
    insert: bool,
) -> Result<(), Problem> {
    if insert && record.batch_origin.is_some() {
        return Err(batch_problem("invalid_batch_edit"));
    }
    write_job_policy(tx, record, insert, false)
}
fn write_job_policy(
    tx: &rusqlite::Transaction<'_>,
    record: &StoredJob,
    insert: bool,
    quiescent: bool,
) -> Result<(), Problem> {
    let json = if insert {
        metadata::encode_new_record(record)?
    } else {
        let origin = record
            .batch_origin
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|_| store_error())?;
        let (old, same_origin): (i64,bool) = tx
            .query_row(
                "SELECT length(CAST(record AS BLOB)),json_extract(record,'$.batch_origin') IS ?2 FROM jobs WHERE id=?1",
                params![record.job.id.to_string(),origin],
                |row| Ok((row.get(0)?,row.get(1)?)),
            )
            .map_err(|_| store_error())?;
        if !same_origin {
            return Err(batch_problem("invalid_batch_edit"));
        }
        let (normal, stop) = budget::limits(tx, record.job.id)?;
        if quiescent {
            metadata::encode_quiescent_record(record, stop)?
        } else {
            metadata::encode_updated_record(
                record,
                normal,
                u64::try_from(old).map_err(|_| store_error())?,
            )?
        }
    };
    metadata::project_job(&record.job)?;
    let text = std::str::from_utf8(&json).map_err(|_| store_error())?;
    let query = if insert {
        "INSERT INTO jobs(id,record)VALUES(?1,?2)"
    } else {
        "UPDATE jobs SET record=?2 WHERE id=?1"
    };
    if tx
        .execute(query, params![record.job.id.to_string(), text])
        .map_err(|_| store_error())?
        != 1
    {
        return Err(store_error());
    }
    if insert {
        budget::insert_job(tx, record.job.id, record.job.generation)?;
    }
    catalog::sync_record(tx, record, json.len())?;
    profile_control::observe(tx, record)
}
fn update_record(
    connection: &mut Connection,
    record: StoredJob,
    quiescent: bool,
) -> Result<Output, Problem> {
    // A legitimate retired anchor has no execution reservation. Classify the
    // durable receipt (or its corruption) before looking up a live job's credit.
    // The worker serializes operations; repeat inside the transaction below.
    library::ensure_live(connection, record.job.id)?;
    let scope = budget::update_scope(connection, &record, quiescent)?;
    let tx = budget::BudgetTx::new(connection, scope)?;
    library::ensure_live(&tx, record.job.id)?;
    write_job_policy(&tx, &record, false, quiescent)?;
    let sequence = append_event(&tx, &record.job)?;
    tx.commit()?;
    Ok(Output::Saved(Box::new(record), sequence))
}
fn note_admission_wait(
    connection: &mut Connection,
    id: Uuid,
    expected_revision: u64,
    problem: Problem,
) -> Result<Output, Problem> {
    if problem.code != "storage_quota_exceeded" {
        return Err(store_error());
    }
    let Some(RetainedJob::Job(mut record)) = library::retained(connection, id)? else {
        return Err(store_error());
    };
    if record.job.state != JobState::Queued || record.job.revision != expected_revision {
        return Err(queue_problem("revision_conflict"));
    }
    if record.job.problem.as_ref() == Some(&problem) {
        return Ok(Output::Saved(record, cursor(connection)?));
    }
    let scope = budget::Scope::Job {
        id,
        generation: record.job.generation,
        quiescent: true,
    };
    let tx = budget::BudgetTx::new(connection, scope)?;
    record.job.problem = Some(problem);
    record.job.revision = record.job.revision.checked_add(1).ok_or_else(store_error)?;
    write_job_policy(&tx, &record, false, true)?;
    let cursor = append_event(&tx, &record.job)?;
    tx.commit()?;
    Ok(Output::Saved(record, cursor))
}
fn append_event(tx: &rusqlite::Transaction<'_>, job: &Job) -> Result<u64, Problem> {
    let projected = metadata::project_job(job)?;
    let encoded =
        metadata::encode_json_bounded(&projected, liquid_protocol::storage::MAX_PUBLIC_JOB_BYTES)?;
    library::sync_index(tx, job)?;
    budget::prune_events(
        tx,
        u64::try_from(encoded.len())
            .map_err(|_| store_error())?
            .checked_add(8)
            .ok_or_else(store_error)?,
        true,
    )?;
    tx.execute(
        "INSERT INTO events(job) VALUES(?1)",
        [std::str::from_utf8(&encoded).map_err(|_| store_error())?],
    )
    .map_err(|_| store_error())?;
    let sequence = tx.last_insert_rowid();
    let sequence = u64::try_from(sequence).map_err(|_| store_error())?;
    Ok(sequence)
}

#[cfg(test)]
#[path = "../tests/support/capacity_policy_store.rs"]
mod capacity_policy_tests;

#[cfg(test)]
#[path = "../tests/support/profile_control_store.rs"]
mod profile_control_tests;

#[cfg(test)]
#[path = "../tests/support/schedule_migration.rs"]
mod schedule_migration_tests;

#[cfg(test)]
#[path = "../tests/support/storage_budget.rs"]
mod storage_budget_tests;

#[cfg(test)]
#[path = "../tests/support/metadata_store_limits.rs"]
mod metadata_limit_tests;

#[cfg(test)]
#[path = "../tests/support/storage_usage.rs"]
mod storage_usage_tests;

#[cfg(test)]
#[path = "../tests/support/batch_store.rs"]
mod batch_tests;

#[cfg(test)]
#[path = "../tests/support/catalog_store.rs"]
mod catalog_tests;

#[cfg(test)]
#[path = "../tests/support/residency_store.rs"]
mod residency_store_tests;

#[cfg(test)]
#[path = "../tests/support/queue_store.rs"]
mod queue_tests;

#[cfg(test)]
#[path = "../tests/support/batch_queue_store.rs"]
mod batch_queue_tests;

#[cfg(test)]
#[path = "../tests/support/transfer_profiles_store.rs"]
mod transfer_profile_tests;

#[cfg(test)]
#[path = "../tests/support/legacy_add_store.rs"]
mod legacy_add_tests;

#[cfg(test)]
#[path = "../tests/support/library_store.rs"]
mod library_tests;

#[cfg(test)]
#[path = "../tests/support/lookup_store.rs"]
mod lookup_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::JobState;
    pub(super) fn sample() -> StoredJob {
        StoredJob {
            renewal_binding: None,
            batch_origin: None,
            mirrors: Vec::new(),
            mirror_index: 0,
            publication: None,
            checkpoint: None,
            resume_pending: false,
            attempts: Vec::new(),
            representation: None,
            job: Job {
                placement: Default::default(),
                mirror_origins: Vec::new(),
                policy: liquid_protocol::TransferPolicy::default(),
                metrics: liquid_protocol::TransferMetrics::default(),
                expected_sha256: None,
                verification: liquid_protocol::Verification::NotRequested,
                durable_bytes: 0,
                resumable: false,
                id: Uuid::new_v4(),
                revision: 1,
                generation: 0,
                name: "fixture.bin".into(),
                source: "http://localhost".into(),
                destination: "fixture.bin".into(),
                state: JobState::Queued,
                received: 0,
                total: None,
                local_sha256: None,
                problem: None,
            },
            url: "http://localhost/secret?token=hidden".into(),
            temporary: "fixture.part".into(),
        }
    }
    #[tokio::test]
    async fn durable_idempotency_and_redacted_events() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
        let mut record = sample();
        record.representation = Some(crate::representation::ObservedRepresentation {
            resource_url: "https://example.com/hidden?token=hidden".into(),
            metadata: crate::representation::Representation {
                strong_etag: "\"hidden\"".into(),
                total: 1024,
            },
        });
        let key = Uuid::new_v4();
        store
            .insert(record.clone(), key, "fingerprint".into())
            .await
            .unwrap();
        let (same, _) = store
            .insert(sample(), key, "fingerprint".into())
            .await
            .unwrap();
        assert_eq!(same.job.id, record.job.id);
        assert!(store.insert(sample(), key, "changed".into()).await.is_err());
        let (_, _, events) = store.events(0).await.unwrap();
        assert!(!serde_json::to_string(&events).unwrap().contains("hidden"));
        assert_eq!(store.load().await.unwrap().0.len(), 1);
        store.close().await.unwrap();
        let reopened = Store::open(&dir.path().join("state.sqlite")).unwrap();
        assert_eq!(
            reopened.load().await.unwrap().0[0].representation,
            record.representation
        );
        reopened.close().await.unwrap();
    }
    #[test]
    fn legacy_record_without_identity_remains_sequential_only() {
        let mut legacy = serde_json::to_value(sample()).unwrap();
        legacy.as_object_mut().unwrap().remove("representation");
        let loaded: StoredJob = serde_json::from_value(legacy).unwrap();
        assert!(loaded.representation.is_none());
    }
    #[tokio::test]
    async fn retained_events_page_without_gaps_and_reset_expired_or_future_cursors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let mut record = sample();
        store
            .insert(record.clone(), Uuid::new_v4(), "event-fixture".into())
            .await
            .unwrap();
        // Exercise production transactions and retention, including the exact
        // boundary between a resumable cursor and one requiring a snapshot.
        let newest = 1153;
        for revision in 2..=newest {
            record.job.revision = revision;
            let (_, cursor) = store.update(record.clone()).await.unwrap();
            assert_eq!(cursor, revision);
        }
        store.close().await.unwrap();
        let store = Store::open(&path).unwrap();
        assert_eq!(store.load().await.unwrap().1, newest);

        let oldest = newest - 1023;
        for expired in [0, oldest - 2] {
            let (cursor, reset, events) = store.events(expired).await.unwrap();
            assert!(reset);
            assert_eq!(cursor, newest);
            assert!(events.is_empty());
        }
        for future in [newest + 1, u64::MAX] {
            let (cursor, reset, events) = store.events(future).await.unwrap();
            assert!(reset);
            assert_eq!(cursor, newest);
            assert!(events.is_empty());
        }

        let mut cursor = oldest - 1;
        let mut sequences = Vec::new();
        while cursor < newest {
            let (next, reset, events) = store.events(cursor).await.unwrap();
            assert!(!reset);
            assert_eq!(events.len(), 128);
            assert_eq!(next, events.last().unwrap().sequence);
            assert_eq!(next, cursor + 128);
            for event in events {
                assert_eq!(event.job().unwrap().id, record.job.id);
                assert_eq!(event.job().unwrap().revision, event.sequence);
                sequences.push(event.sequence);
            }
            cursor = next;
        }
        assert_eq!(sequences, (oldest..=newest).collect::<Vec<_>>());
        let (cursor, reset, events) = store.events(newest).await.unwrap();
        assert_eq!(cursor, newest);
        assert!(!reset);
        assert!(events.is_empty());
        store.close().await.unwrap();
        let connection = open_database(&path).unwrap();
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1024);
    }
    #[tokio::test]
    async fn full_profile_replays_accepted_requests_after_restart_without_new_events() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let accepted_key = Uuid::new_v4();
        let mut accepted = sample();
        store
            .insert(accepted.clone(), accepted_key, "accepted".into())
            .await
            .unwrap();
        store.close().await.unwrap();
        super::capacity_policy_tests::seed_jobs(&path, crate::service::MAX_JOBS - 1, true);
        let store = Store::open(&path).unwrap();
        accepted.job.revision += 1;
        accepted.job.state = JobState::Cancelled;
        let (_, last_cursor) = store.update(accepted.clone()).await.unwrap();
        store.close().await.unwrap();
        let store = Store::open(&path).unwrap();

        let (replayed, cursor) = store
            .insert(sample(), accepted_key, "accepted".into())
            .await
            .unwrap();
        assert_eq!(replayed.job.id, accepted.job.id);
        assert_eq!(replayed.job.state, JobState::Cancelled);
        assert_eq!(replayed.job.revision, accepted.job.revision);
        assert_eq!(cursor, last_cursor);
        let conflict = store
            .insert(sample(), accepted_key, "changed-request".into())
            .await
            .err()
            .unwrap();
        assert_eq!(conflict.code, "idempotency_conflict");
        let full = store
            .insert(sample(), Uuid::new_v4(), "new-request".into())
            .await
            .err()
            .unwrap();
        assert_eq!(full.code, "profile_capacity");
        let state = store.startup_catalog().await.unwrap();
        assert_eq!(state.counts.records, crate::service::MAX_JOBS as u64);
        assert_eq!(state.cursor, last_cursor);
        assert!(store.events(last_cursor).await.unwrap().2.is_empty());
        store.close().await.unwrap();
    }
    #[test]
    fn sqlite_policy_and_newer_schema_refusal() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let conn = open_database(&path).unwrap();
        assert_eq!(
            conn.pragma_query_value(None, "synchronous", |r| r.get::<_, u32>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            conn.pragma_query_value(None, "journal_mode", |r| r.get::<_, String>(0))
                .unwrap(),
            "wal"
        );
        conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(conn);
        assert_eq!(open_database(&path).err().unwrap().code, "schema_too_new");
    }
    #[test]
    fn incomplete_migration_backup_never_advances_schema_or_overwrites_material() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let connection = open_database(&path).unwrap();
        usage::remove_for_legacy_fixture(&connection);
        connection.pragma_update(None, "user_version", 1).unwrap();
        drop(connection);
        let backup = path.with_extension("v1-backup.sqlite");
        std::fs::write(&backup, []).unwrap();
        assert_eq!(
            open_database(&path).err().unwrap().code,
            "migration_backup_invalid"
        );
        assert_eq!(std::fs::metadata(&backup).unwrap().len(), 0);
        let connection = Connection::open(&path).unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            1
        );
    }
    #[tokio::test]
    async fn schema_one_migration_keeps_a_consistent_backup_and_legacy_job() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let record = sample();
        let mut legacy = serde_json::to_value(&record).unwrap();
        let object = legacy.as_object_mut().unwrap();
        for key in ["checkpoint", "attempts", "resume_pending", "representation"] {
            object.remove(key);
        }
        let job = object.get_mut("job").unwrap().as_object_mut().unwrap();
        job.remove("durable_bytes");
        job.remove("resumable");
        job.remove("expected_sha256");
        job.remove("verification");
        let conn = open_database(&path).unwrap();
        conn.execute(
            "INSERT INTO jobs(id, record) VALUES(?1,?2)",
            params![record.job.id.to_string(), legacy.to_string()],
        )
        .unwrap();
        usage::remove_for_legacy_fixture(&conn);
        conn.pragma_update(None, "user_version", 1).unwrap();
        drop(conn);
        let store = Store::open(&path).unwrap();
        let loaded = store.load().await.unwrap().0;
        assert_eq!(loaded[0].job.id, record.job.id);
        assert!(!loaded[0].job.resumable);
        assert!(loaded[0].checkpoint.is_none());
        let backup = Connection::open_with_flags(
            path.with_extension("v1-backup.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        assert_eq!(
            backup
                .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            backup
                .query_row("SELECT record FROM jobs", [], |r| r.get::<_, String>(0))
                .unwrap(),
            legacy.to_string()
        );
        assert_eq!(
            backup
                .pragma_query_value(None, "integrity_check", |r| r.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
        store.close().await.unwrap();
        let migrated = open_database(&path).unwrap();
        assert_eq!(
            migrated
                .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
    }

    #[tokio::test]
    async fn schema_two_migration_never_invents_external_verification() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let mut record = sample();
        record.job.state = JobState::Completed;
        record.job.local_sha256 = Some("a".repeat(64));
        let mut legacy = serde_json::to_value(&record).unwrap();
        let job = legacy.get_mut("job").unwrap().as_object_mut().unwrap();
        job.remove("expected_sha256");
        job.remove("verification");
        let conn = open_database(&path).unwrap();
        conn.execute(
            "INSERT INTO jobs(id,record) VALUES(?1,?2)",
            params![record.job.id.to_string(), legacy.to_string()],
        )
        .unwrap();
        usage::remove_for_legacy_fixture(&conn);
        conn.pragma_update(None, "user_version", 2).unwrap();
        drop(conn);
        let store = Store::open(&path).unwrap();
        let loaded = store.load().await.unwrap().0.remove(0);
        assert_eq!(loaded.job.expected_sha256, None);
        assert_eq!(
            loaded.job.verification,
            liquid_protocol::Verification::NotRequested
        );
        assert_eq!(loaded.job.state, JobState::Completed);
        assert_eq!(loaded.job.local_sha256, Some("a".repeat(64)));
        let backup = Connection::open_with_flags(
            path.with_extension("v2-backup.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        assert_eq!(
            backup
                .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            backup
                .query_row("SELECT record FROM jobs", [], |r| r.get::<_, String>(0))
                .unwrap(),
            legacy.to_string()
        );
        store.close().await.unwrap();
        assert_eq!(
            open_database(&path)
                .unwrap()
                .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
    }

    pub(super) fn metadata_block(index: u32) -> BlockRecord {
        // Synthetic hashes exercise only the metadata transaction. Engine
        // integration tests separately read and verify actual downloaded bytes.
        BlockRecord {
            index,
            length: crate::block_ledger::BLOCK_BYTES as u32,
            sha256: format!("{index:064x}"),
        }
    }

    pub(super) async fn begin_metadata_ledger(store: &Store, total: u64) -> StoredJob {
        let mut record = sample();
        record.job.total = Some(total);
        store
            .insert(record.clone(), Uuid::new_v4(), "ledger-fixture".into())
            .await
            .unwrap();
        record = admit_metadata_record(store, record).await;
        store
            .reserve_ledger(record.job.id, record.job.generation, total)
            .await
            .unwrap();
        record.checkpoint = Some(crate::checkpoint::Checkpoint {
            segmented: true,
            ledger_generation: Some(1),
            recovery_generation: None,
            file_identity: crate::file_identity::LocalFileIdentity::Unix {
                device: 1,
                inode: 2,
            },
            durable_bytes: 0,
            prefix_sha256: "0".repeat(64),
            representation: Some(crate::representation::ObservedRepresentation {
                resource_url: record.url.clone(),
                metadata: crate::representation::Representation {
                    strong_etag: "\"fixture-v1\"".into(),
                    total,
                },
            }),
        });
        record.job.revision += 1;
        store
            .update_blocks(record.clone(), Vec::new(), true)
            .await
            .unwrap();
        record
    }

    pub(super) async fn admit_metadata_record(store: &Store, mut record: StoredJob) -> StoredJob {
        // This fixture has no HTTP worker. It uses the real admission commit
        // and durable reservation before synthesizing any ledger metadata.
        assert_eq!(record.job.state, JobState::Queued);
        record.job.generation += 1;
        record.job.revision += 1;
        record.job.state = JobState::Transferring;
        store.admit_reserved(record).await.unwrap().0
    }
    pub(super) async fn queue_metadata_after_barrier(
        store: &Store,
        mut record: StoredJob,
    ) -> StoredJob {
        // No worker exists in this metadata-only fixture. The explicit
        // quiescent commit/release models its completed Finished boundary.
        let generation = record.job.generation;
        record.job.state = JobState::Paused;
        record.job.revision += 1;
        store.update_quiescent(record.clone()).await.unwrap();
        store
            .release_execution(record.job.id, generation)
            .await
            .unwrap();
        record.job.state = JobState::Queued;
        record.job.revision += 1;
        store.update(record.clone()).await.unwrap();
        record
    }

    pub(super) fn metadata_coverage(record: &mut StoredJob, coverage: u64) {
        record.job.durable_bytes = coverage;
        record.job.revision += 1;
        record.checkpoint.as_mut().unwrap().durable_bytes = coverage;
    }

    #[tokio::test]
    async fn block_delta_event_abort_rolls_back_ledger_aggregate_and_job() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let block_bytes = crate::block_ledger::BLOCK_BYTES;
        let mut record = begin_metadata_ledger(&store, 4 * block_bytes).await;
        metadata_coverage(&mut record, block_bytes);
        store
            .update_blocks(record.clone(), vec![metadata_block(0)], false)
            .await
            .unwrap();
        let (before, cursor) = store.load().await.unwrap();
        let connection = Connection::open(&path).unwrap();
        connection.execute_batch("CREATE TRIGGER reject_fixture_block_event BEFORE INSERT ON events WHEN json_extract(NEW.job,'$.durable_bytes')>4194304 BEGIN SELECT RAISE(ABORT,'fixture block rollback'); END;").unwrap();
        metadata_coverage(&mut record, 2 * block_bytes);
        assert_eq!(
            store
                .update_blocks(record.clone(), vec![metadata_block(1)], false)
                .await
                .err()
                .unwrap()
                .code,
            "storage_failure"
        );
        let (after, after_cursor) = store.load().await.unwrap();
        assert_eq!(after_cursor, cursor);
        assert_eq!(
            serde_json::to_value(&after[0]).unwrap(),
            serde_json::to_value(&before[0]).unwrap()
        );
        assert_eq!(
            store.blocks_page(record.job.id, 1, None).await.unwrap(),
            [metadata_block(0)]
        );
        let aggregate: (i64, i64) = connection
            .query_row(
                "SELECT coverage,block_count FROM block_generations",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(aggregate, (block_bytes as i64, 1));
        connection
            .execute_batch("DROP TRIGGER reject_fixture_block_event")
            .unwrap();
        store
            .update_blocks(record.clone(), vec![metadata_block(1)], false)
            .await
            .unwrap();
        // Repeating a confirmed delta cannot double-credit its bytes.
        record.job.revision += 1;
        store
            .update_blocks(record.clone(), vec![metadata_block(1)], false)
            .await
            .unwrap();
        assert_eq!(
            store
                .blocks_page(record.job.id, 1, None)
                .await
                .unwrap()
                .len(),
            2
        );
        let (_, cursor) = store.load().await.unwrap();
        let mut replaced = metadata_block(1);
        replaced.sha256 = "f".repeat(64);
        assert!(
            store
                .update_blocks(record.clone(), vec![replaced], false)
                .await
                .is_err()
        );
        let mut inflated = record.clone();
        metadata_coverage(&mut inflated, 3 * block_bytes);
        assert!(
            store
                .update_blocks(inflated, vec![metadata_block(1)], false)
                .await
                .is_err()
        );
        let mut invalid = record.clone();
        invalid.job.generation = 0;
        invalid.checkpoint.as_mut().unwrap().ledger_generation = Some(0);
        assert!(
            store
                .update_blocks(invalid, Vec::new(), false)
                .await
                .is_err()
        );
        let mut reset = record.clone();
        metadata_coverage(&mut reset, 0);
        assert!(store.update_blocks(reset, Vec::new(), true).await.is_err());
        assert_eq!(store.load().await.unwrap().1, cursor);
        // Corrupting one independently persisted aggregate is detected instead
        // of blindly trusting either the proposed or existing public progress.
        connection
            .execute("UPDATE block_generations SET coverage=coverage+1", [])
            .unwrap();
        assert!(
            store
                .update_blocks(record.clone(), Vec::new(), false)
                .await
                .is_err()
        );
        assert_eq!(store.load().await.unwrap().1, cursor);
        connection.close().unwrap();
        store.close().await.unwrap();
    }

    #[tokio::test]
    async fn block_pages_are_bounded_and_new_generation_keeps_previous_recovery_evidence() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let total = 300 * crate::block_ledger::BLOCK_BYTES;
        let mut record = begin_metadata_ledger(&store, total).await;
        for first in (0..300).step_by(2) {
            metadata_coverage(
                &mut record,
                u64::from(first + 2) * crate::block_ledger::BLOCK_BYTES,
            );
            store
                .update_blocks(
                    record.clone(),
                    vec![metadata_block(first), metadata_block(first + 1)],
                    false,
                )
                .await
                .unwrap();
        }
        let first = store.blocks_page(record.job.id, 1, None).await.unwrap();
        let second = store
            .blocks_page(record.job.id, 1, Some(first.last().unwrap().index))
            .await
            .unwrap();
        let third = store
            .blocks_page(record.job.id, 1, Some(second.last().unwrap().index))
            .await
            .unwrap();
        assert_eq!((first.len(), second.len(), third.len()), (128, 128, 44));
        assert_eq!(
            first
                .into_iter()
                .chain(second)
                .chain(third)
                .map(|block| block.index)
                .collect::<Vec<_>>(),
            (0..300).collect::<Vec<_>>()
        );
        assert!(
            store
                .blocks_page(record.job.id, 1, Some(299))
                .await
                .unwrap()
                .is_empty()
        );
        // The actor first starts generation 2 while retaining the source CP.
        record = queue_metadata_after_barrier(&store, record).await;
        record = admit_metadata_record(&store, record).await;
        assert_eq!(record.job.generation, 2);
        store
            .reserve_ledger(record.job.id, record.job.generation, total)
            .await
            .unwrap();
        record.checkpoint.as_mut().unwrap().ledger_generation = Some(2);
        record.checkpoint.as_mut().unwrap().recovery_generation = Some(1);
        metadata_coverage(&mut record, 0);
        store
            .update_blocks(record.clone(), Vec::new(), true)
            .await
            .unwrap();
        assert_eq!(
            store
                .blocks_page(record.job.id, 1, None)
                .await
                .unwrap()
                .len(),
            128
        );
        assert!(
            store
                .blocks_page(record.job.id, 2, None)
                .await
                .unwrap()
                .is_empty()
        );
        metadata_coverage(&mut record, 2 * crate::block_ledger::BLOCK_BYTES);
        store
            .update_blocks(
                record.clone(),
                vec![metadata_block(5), metadata_block(9)],
                false,
            )
            .await
            .unwrap();
        let id = record.job.id;
        store.close().await.unwrap();
        let reopened = Store::open(&path).unwrap();
        assert_eq!(
            reopened.blocks_page(id, 2, None).await.unwrap(),
            [metadata_block(5), metadata_block(9)]
        );
        assert_eq!(
            reopened.load().await.unwrap().0[0].job.durable_bytes,
            2 * crate::block_ledger::BLOCK_BYTES
        );
        reopened.close().await.unwrap();
    }

    #[tokio::test]
    async fn limits_are_revision_checked_and_survive_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        assert_eq!(store.limits().await.unwrap(), (GlobalLimits::default(), 0));
        let limits = GlobalLimits {
            active_jobs: 50,
            global_streams: 3,
            host_streams: 2,
            volume_writers: 1,
            global_bytes_per_second: Some(123456),
            host_bytes_per_second: Some(65432),
        };
        assert_eq!(store.set_limits(limits.clone(), 0).await.unwrap(), 1);
        assert_eq!(
            store
                .set_limits(GlobalLimits::default(), 0)
                .await
                .unwrap_err()
                .code,
            "revision_conflict"
        );
        let invalid = GlobalLimits {
            global_streams: 0,
            ..Default::default()
        };
        assert_eq!(
            store.set_limits(invalid, 1).await.unwrap_err().code,
            "invalid_limits"
        );
        assert_eq!(store.limits().await.unwrap(), (limits.clone(), 1));
        store.close().await.unwrap();
        let reopened = Store::open(&path).unwrap();
        assert_eq!(reopened.limits().await.unwrap(), (limits, 1));
        reopened.close().await.unwrap();
    }

    #[tokio::test]
    async fn schema_seven_limits_migrate_with_default_admission_and_preserved_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let record = sample();
        let key = Uuid::new_v4();
        let (_, original_cursor) = store
            .insert(record.clone(), key, "legacy".into())
            .await
            .unwrap();
        store.close().await.unwrap();
        let mut legacy_limits = serde_json::to_value(GlobalLimits::default()).unwrap();
        legacy_limits.as_object_mut().unwrap().remove("active_jobs");
        let legacy_json = legacy_limits.to_string();
        let connection = Connection::open(&path).unwrap();
        connection
            .execute("UPDATE settings SET limits=?1, revision=9", [&legacy_json])
            .unwrap();
        usage::remove_for_legacy_fixture(&connection);
        connection.pragma_update(None, "user_version", 7).unwrap();
        connection.close().unwrap();

        let store = Store::open(&path).unwrap();
        assert_eq!(store.limits().await.unwrap(), (GlobalLimits::default(), 9));
        let (loaded, migrated_cursor) = store.load().await.unwrap();
        assert_eq!(loaded[0].job.id, record.job.id);
        assert_eq!(migrated_cursor, original_cursor);
        let new_limits = GlobalLimits {
            active_jobs: 50,
            volume_writers: 50,
            ..Default::default()
        };
        store.set_limits(new_limits.clone(), 9).await.unwrap();
        store.close().await.unwrap();
        let backup_path = path.with_extension("v7-backup.sqlite");
        let backup_bytes = std::fs::read(&backup_path).unwrap();
        let backup =
            Connection::open_with_flags(&backup_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap();
        assert_eq!(
            backup
                .query_row("SELECT limits FROM settings", [], |row| row
                    .get::<_, String>(0))
                .unwrap(),
            legacy_json
        );
        assert_eq!(
            backup
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            7
        );
        assert_eq!(
            backup
                .query_row(
                    "SELECT COUNT(*) FROM requests WHERE key=?1",
                    [key.to_string()],
                    |row| row.get::<_, u32>(0)
                )
                .unwrap(),
            1
        );
        drop(backup);
        let store = Store::open(&path).unwrap();
        assert_eq!(store.limits().await.unwrap(), (new_limits, 10));
        store.close().await.unwrap();
        let connection = open_database(&path).unwrap();
        let version = connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap();
        assert!(
            version > 7,
            "legacy readers must refuse the new limits contract"
        );
        assert_eq!(std::fs::read(backup_path).unwrap(), backup_bytes);
    }

    #[tokio::test]
    async fn schema_eight_migration_fences_old_readers_and_preserves_requests_events_and_limits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let record = sample();
        let key = Uuid::new_v4();
        let (original, cursor) = store
            .insert(record, key, "immediate-legacy".into())
            .await
            .unwrap();
        let limits = GlobalLimits {
            active_jobs: 50,
            volume_writers: 50,
            ..Default::default()
        };
        store.set_limits(limits.clone(), 0).await.unwrap();
        let (_, _, original_events) = store.events(0).await.unwrap();
        let original_events = serde_json::to_string(&original_events).unwrap();
        store.close().await.unwrap();
        let connection = Connection::open(&path).unwrap();
        usage::remove_for_legacy_fixture(&connection);
        connection.pragma_update(None, "user_version", 8).unwrap();
        connection.close().unwrap();

        let store = Store::open(&path).unwrap();
        let (loaded, migrated_cursor) = store.load().await.unwrap();
        assert_eq!(migrated_cursor, cursor);
        assert_eq!(
            serde_json::to_string(&loaded[0]).unwrap(),
            serde_json::to_string(&original).unwrap()
        );
        assert_eq!(store.limits().await.unwrap(), (limits, 1));
        let (_, _, events) = store.events(0).await.unwrap();
        assert_eq!(serde_json::to_string(&events).unwrap(), original_events);
        let (replayed, replay_cursor) = store
            .insert(sample(), key, "immediate-legacy".into())
            .await
            .unwrap();
        assert_eq!(replayed.job.id, original.job.id);
        assert_eq!(replay_cursor, cursor);
        store.close().await.unwrap();

        let backup_path = path.with_extension("v8-backup.sqlite");
        let backup_bytes = std::fs::read(&backup_path).unwrap();
        for (database, version) in [(&path, SCHEMA_VERSION), (&backup_path, 8)] {
            let conn =
                Connection::open_with_flags(database, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .unwrap();
            assert_eq!(
                conn.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                    .unwrap(),
                version
            );
            let saved: String = conn
                .query_row(
                    "SELECT record FROM jobs WHERE id=?1",
                    [original.job.id.to_string()],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(saved, serde_json::to_string(&original).unwrap());
            let fingerprint: String = conn
                .query_row(
                    "SELECT fingerprint FROM requests WHERE key=?1",
                    [key.to_string()],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(fingerprint, "immediate-legacy");
        }
        // The schema guard is before WAL/configuration writes; v8 binaries
        // reject v9 instead of parsing and rewriting an unknown Held state.
        Store::open(&path).unwrap().close().await.unwrap();
        assert_eq!(std::fs::read(backup_path).unwrap(), backup_bytes);
    }

    #[tokio::test]
    async fn schema_four_backup_preserves_jobs_and_initializes_empty_block_ledger() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let record = sample();
        let original = serde_json::to_string(&record).unwrap();
        let connection = Connection::open(&path).unwrap();
        connection.execute_batch("CREATE TABLE jobs(id TEXT PRIMARY KEY,record TEXT NOT NULL); CREATE TABLE requests(key TEXT PRIMARY KEY,fingerprint TEXT NOT NULL,job_id TEXT NOT NULL REFERENCES jobs(id)); CREATE TABLE events(sequence INTEGER PRIMARY KEY AUTOINCREMENT,job TEXT NOT NULL); PRAGMA user_version=4;").unwrap();
        connection
            .execute(
                "INSERT INTO jobs(id,record) VALUES(?1,?2)",
                params![record.job.id.to_string(), original],
            )
            .unwrap();
        connection.close().unwrap();
        let store = Store::open(&path).unwrap();
        assert_eq!(store.load().await.unwrap().0[0].job.id, record.job.id);
        assert!(
            store
                .blocks_page(record.job.id, 1, None)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(store.limits().await.unwrap(), (GlobalLimits::default(), 0));
        store.close().await.unwrap();
        let backup = Connection::open_with_flags(
            path.with_extension("v4-backup.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        assert_eq!(
            backup
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            4
        );
        assert_eq!(
            backup
                .query_row("SELECT record FROM jobs", [], |row| row.get::<_, String>(0))
                .unwrap(),
            original
        );
        assert_eq!(
            backup
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE name='blocks'",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
            0
        );
    }

    #[tokio::test]
    async fn schema_five_backfills_aggregate_once_and_retains_unmodified_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let mut record = begin_metadata_ledger(&store, 4 * crate::block_ledger::BLOCK_BYTES).await;
        metadata_coverage(&mut record, 2 * crate::block_ledger::BLOCK_BYTES);
        store
            .update_blocks(
                record.clone(),
                vec![metadata_block(0), metadata_block(2)],
                false,
            )
            .await
            .unwrap();
        store.close().await.unwrap();
        let connection = Connection::open(&path).unwrap();
        usage::remove_for_legacy_fixture(&connection);
        connection
            .execute_batch("DROP TABLE block_generations; PRAGMA user_version=5;")
            .unwrap();
        connection.close().unwrap();
        let store = Store::open(&path).unwrap();
        assert_eq!(
            store.blocks_page(record.job.id, 1, None).await.unwrap(),
            [metadata_block(0), metadata_block(2)]
        );
        // Migration cannot keep an old worker alive or recreate its ownership.
        // An unfunded old-generation delta is rejected without changing either
        // its backfilled aggregate or the durable record/event cursor.
        let before = store.storage_usage().await.unwrap();
        let before_cursor = store.load().await.unwrap().1;
        metadata_coverage(&mut record, 3 * crate::block_ledger::BLOCK_BYTES);
        assert_eq!(
            store
                .update_blocks(record.clone(), vec![metadata_block(1)], false)
                .await
                .err()
                .unwrap()
                .code,
            "storage_quota_exceeded"
        );
        assert_eq!(store.storage_usage().await.unwrap(), before);
        assert_eq!(store.load().await.unwrap().1, before_cursor);
        record = store
            .retained_job(record.job.id)
            .await
            .unwrap()
            .unwrap()
            .into_job()
            .unwrap();
        record.job.state = JobState::Interrupted;
        record.job.revision += 1;
        store.update_quiescent(record.clone()).await.unwrap();
        store.reconcile_reservations().await.unwrap();
        record.job.state = JobState::Queued;
        record.job.revision += 1;
        store.update(record.clone()).await.unwrap();
        record = admit_metadata_record(&store, record).await;
        let total = 4 * crate::block_ledger::BLOCK_BYTES;
        store
            .reserve_ledger(record.job.id, record.job.generation, total)
            .await
            .unwrap();
        let point = record.checkpoint.as_mut().unwrap();
        point.ledger_generation = Some(2);
        point.recovery_generation = Some(1);
        metadata_coverage(&mut record, 0);
        store
            .update_blocks(record.clone(), vec![], true)
            .await
            .unwrap();
        metadata_coverage(&mut record, 2 * crate::block_ledger::BLOCK_BYTES);
        store
            .update_blocks(
                record.clone(),
                vec![metadata_block(0), metadata_block(2)],
                false,
            )
            .await
            .unwrap();
        record.checkpoint.as_mut().unwrap().recovery_generation = None;
        record.job.revision += 1;
        store
            .update_blocks(record.clone(), vec![], false)
            .await
            .unwrap();
        // A newly funded generation adopts the reconstructed baseline before
        // accepting a new durable delta; source generation1 remains untouched.
        metadata_coverage(&mut record, 3 * crate::block_ledger::BLOCK_BYTES);
        store
            .update_blocks(record.clone(), vec![metadata_block(1)], false)
            .await
            .unwrap();
        assert_eq!(
            store.blocks_page(record.job.id, 1, None).await.unwrap(),
            [metadata_block(0), metadata_block(2)]
        );
        assert_eq!(
            store.blocks_page(record.job.id, 2, None).await.unwrap(),
            [metadata_block(0), metadata_block(1), metadata_block(2)]
        );
        store.close().await.unwrap();
        let backup = Connection::open_with_flags(
            path.with_extension("v5-backup.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        assert_eq!(
            backup
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            5
        );
        assert_eq!(
            backup
                .query_row("SELECT COUNT(*) FROM blocks", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            backup
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE name='block_generations'",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
            0
        );
        assert_eq!(
            backup
                .pragma_query_value(None, "integrity_check", |row| row.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
    }

    #[tokio::test]
    async fn schema_six_migration_fences_legacy_readers_and_preserves_recovery_ledgers_and_json() {
        for has_recovery_pointer in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("state.sqlite");
            let store = Store::open(&path).unwrap();
            let mut record =
                begin_metadata_ledger(&store, 4 * crate::block_ledger::BLOCK_BYTES).await;
            metadata_coverage(&mut record, 2 * crate::block_ledger::BLOCK_BYTES);
            store
                .update_blocks(
                    record.clone(),
                    vec![metadata_block(0), metadata_block(2)],
                    false,
                )
                .await
                .unwrap();
            record = queue_metadata_after_barrier(&store, record).await;
            record = admit_metadata_record(&store, record).await;
            assert_eq!(record.job.generation, 2);
            store
                .reserve_ledger(
                    record.job.id,
                    record.job.generation,
                    4 * crate::block_ledger::BLOCK_BYTES,
                )
                .await
                .unwrap();
            record.checkpoint.as_mut().unwrap().ledger_generation = Some(2);
            record.checkpoint.as_mut().unwrap().recovery_generation = Some(1);
            metadata_coverage(&mut record, 0);
            store
                .update_blocks(record.clone(), Vec::new(), true)
                .await
                .unwrap();
            metadata_coverage(&mut record, crate::block_ledger::BLOCK_BYTES);
            store
                .update_blocks(record.clone(), vec![metadata_block(0)], false)
                .await
                .unwrap();
            store.close().await.unwrap();

            // Exercise both earlier schema6 JSON (missing the field) and the
            // short-lived schema6 writer with an interrupted paged adoption.
            let mut original = serde_json::to_value(&record).unwrap();
            if !has_recovery_pointer {
                original["checkpoint"]
                    .as_object_mut()
                    .unwrap()
                    .remove("recovery_generation");
            }
            let original = original.to_string();
            let connection = Connection::open(&path).unwrap();
            connection
                .execute("UPDATE jobs SET record=?1", [&original])
                .unwrap();
            usage::remove_for_legacy_fixture(&connection);
            connection.pragma_update(None, "user_version", 6).unwrap();
            let journal_before = cursor(&connection).unwrap();
            connection.close().unwrap();

            let store = Store::open(&path).unwrap();
            let (loaded, journal_after) = store.load().await.unwrap();
            assert_eq!(
                journal_after, journal_before,
                "migration must not invent a job event"
            );
            assert_eq!(
                loaded[0].checkpoint.as_ref().unwrap().recovery_generation,
                has_recovery_pointer.then_some(1)
            );
            assert_eq!(
                store.blocks_page(record.job.id, 1, None).await.unwrap(),
                [metadata_block(0), metadata_block(2)]
            );
            assert_eq!(
                store.blocks_page(record.job.id, 2, None).await.unwrap(),
                [metadata_block(0)]
            );
            store.close().await.unwrap();

            let backup_path = path.with_extension("v6-backup.sqlite");
            let backup_bytes = std::fs::read(&backup_path).unwrap();
            for (file, expected_version) in [(&path, SCHEMA_VERSION), (&backup_path, 6)] {
                let connection =
                    Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                        .unwrap();
                assert_eq!(
                    connection
                        .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                        .unwrap(),
                    expected_version
                );
                assert_eq!(
                    connection
                        .query_row("SELECT record FROM jobs", [], |row| row.get::<_, String>(0))
                        .unwrap(),
                    original
                );
                assert_eq!(
                    connection
                        .query_row("SELECT COUNT(*) FROM blocks", [], |row| row
                            .get::<_, i64>(0))
                        .unwrap(),
                    3
                );
                assert_eq!(
                    connection
                        .query_row(
                            "SELECT coverage FROM block_generations WHERE generation=1",
                            [],
                            |row| row.get::<_, i64>(0)
                        )
                        .unwrap(),
                    (2 * crate::block_ledger::BLOCK_BYTES) as i64
                );
                assert_eq!(
                    connection
                        .query_row(
                            "SELECT coverage FROM block_generations WHERE generation=2",
                            [],
                            |row| row.get::<_, i64>(0)
                        )
                        .unwrap(),
                    crate::block_ledger::BLOCK_BYTES as i64
                );
                assert_eq!(
                    connection
                        .query_row("SELECT COUNT(*) FROM requests", [], |row| row
                            .get::<_, i64>(0))
                        .unwrap(),
                    1
                );
                assert_eq!(
                    connection
                        .pragma_query_value(None, "integrity_check", |row| row.get::<_, String>(0))
                        .unwrap(),
                    "ok"
                );
            }
            let reopened = open_database(&path).unwrap();
            let version: u32 = reopened
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .unwrap();
            assert!(
                version > 6,
                "the previous reader's version>6 guard must refuse this profile"
            );
            drop(reopened);
            assert_eq!(
                std::fs::read(&backup_path).unwrap(),
                backup_bytes,
                "reopening must not replace the migration backup"
            );
        }
    }
}
