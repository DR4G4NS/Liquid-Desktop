//! Bounded, redacted review of link batches. Raw URLs remain daemon-private.
use crate::{Problem, StartMode, Uuid};
use crate::{
    TransferPolicy,
    queues::{OptionOrigin, Priority, QueuePlacement, QueueSelection},
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BatchQueueOptions {
    /// Partial reapplication of an existing draft. Mutually exclusive with
    /// fields/policy_override; absent patch fields retain applied values/sources.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<crate::options::PolicyPatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<crate::options::PolicyOverrides>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration_stamp: Option<crate::options::ConfigurationStamp>,
    pub selection: QueueSelection,
    pub priority: Priority,
    pub policy_override: Option<TransferPolicy>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BatchDirectory {
    Explicit { path: PathBuf },
    Inherited,
}

/// Frozen at draft creation/configuration. Subsequent queue edits do not
/// reinterpret unaccepted rows; explicit reconfiguration takes a new snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BatchPlacement {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_origins: Option<crate::options::PolicyOrigins>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration_stamp: Option<crate::options::ConfigurationStamp>,
    pub queue_id: Uuid,
    pub queue_revision: u64,
    pub priority: Priority,
    pub policy: TransferPolicy,
    pub policy_origin: OptionOrigin,
}

pub const MAX_BATCHES: usize = 32;
pub const MAX_BATCH_ENTRIES: usize = 128;
pub const MAX_BATCH_TEXT_BYTES: usize = 64 * 1024;
pub const MAX_BATCH_NAME_BYTES: usize = 128;
pub const MAX_METALINK_URLS: usize = 5;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BatchSummary {
    pub id: Uuid,
    pub revision: u64,
    pub name: String,
    pub entries: u16,
    pub selected: u16,
    pub accepted: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Batch {
    #[serde(default)]
    pub placement: Option<BatchPlacement>,
    #[serde(default)]
    pub directory_origin: OptionOrigin,
    pub id: Uuid,
    pub revision: u64,
    pub name: String,
    pub directory: PathBuf,
    pub entries: Vec<BatchEntry>,
    pub last_submission: Option<BatchSubmission>,
}
impl Batch {
    pub fn projections_valid(&self) -> bool {
        self.entries.len() <= MAX_BATCH_ENTRIES
            && self.entries.iter().all(|entry| {
                entry
                    .metalink
                    .as_ref()
                    .is_none_or(MetalinkReference::is_valid)
            })
            && self
                .entries
                .iter()
                .all(|entry| match (&entry.current_job, &entry.retired_record) {
                    (Some(job), None) => entry.job_id == Some(job.id) && job.revision > 0,
                    (None, Some(receipt)) => {
                        entry.job_id == Some(receipt.id)
                            && receipt.matches(receipt.id, receipt.previous_revision)
                    }
                    (None, None) => true,
                    (Some(_), Some(_)) => false,
                })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MetalinkReference {
    pub sha256: String,
    /// Only the origin of each fallback is disclosed in the review.
    pub mirror_origins: Vec<String>,
}

impl MetalinkReference {
    fn is_valid(&self) -> bool {
        self.sha256.len() == 64
            && self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && self.mirror_origins.len() < MAX_METALINK_URLS
            && self.mirror_origins.iter().all(|origin| {
                origin.len() <= 256
                    && url::Url::parse(origin).is_ok_and(|url| {
                        matches!(url.scheme(), "http" | "https")
                            && url.origin().ascii_serialization() == *origin
                    })
            })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metalink: Option<MetalinkReference>,
    /// Current accepted Job projection at this read; original capture below is retained.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_job: Option<BatchJob>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retired_record: Option<crate::library::RetiredRecord>,
    #[serde(default)]
    /// Draft configuration, not evidence of an accepted Job's past options.
    /// Accepted rows use current_job; absence means unavailable, not inheritance.
    pub placement: QueuePlacement,
    #[serde(default)]
    pub directory_origin: OptionOrigin,
    pub id: u16,
    pub name: String,
    /// Origin only. Signed query strings, paths and userinfo are never returned.
    pub source: String,
    pub destination: PathBuf,
    pub selected: bool,
    pub job_id: Option<Uuid>,
    pub problem: Option<Problem>,
    pub duplicates: Vec<DuplicateEvidence>,
    /// Remains unknown until a real job has observed remote metadata.
    pub total: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchJob {
    pub id: Uuid,
    pub revision: u64,
    pub state: crate::JobState,
    pub policy: TransferPolicy,
    pub placement: QueuePlacement,
    pub destination: PathBuf,
    pub total: Option<u64>,
}
impl From<&crate::Job> for BatchJob {
    fn from(job: &crate::Job) -> Self {
        Self {
            id: job.id,
            revision: job.revision,
            state: job.state.clone(),
            policy: job.policy.clone(),
            placement: job.placement.clone(),
            destination: job.destination.clone(),
            total: job.total,
        }
    }
}

/// Borrow a current projection without copying all accepted Jobs into a client.
pub enum BatchJobRef<'a> {
    Resident(&'a crate::Job),
    Projected(&'a BatchJob),
}
impl<'a> BatchJobRef<'a> {
    pub fn id(&self) -> Uuid {
        match self {
            Self::Resident(job) => job.id,
            Self::Projected(job) => job.id,
        }
    }
    pub fn revision(&self) -> u64 {
        match self {
            Self::Resident(job) => job.revision,
            Self::Projected(job) => job.revision,
        }
    }
    pub fn state(&self) -> &'a crate::JobState {
        match self {
            Self::Resident(job) => &job.state,
            Self::Projected(job) => &job.state,
        }
    }
    pub fn policy(&self) -> &'a TransferPolicy {
        match self {
            Self::Resident(job) => &job.policy,
            Self::Projected(job) => &job.policy,
        }
    }
    pub fn placement(&self) -> &'a QueuePlacement {
        match self {
            Self::Resident(job) => &job.placement,
            Self::Projected(job) => &job.placement,
        }
    }
    pub fn destination(&self) -> &'a std::path::Path {
        match self {
            Self::Resident(job) => &job.destination,
            Self::Projected(job) => &job.destination,
        }
    }
    pub fn total(&self) -> Option<u64> {
        match self {
            Self::Resident(job) => job.total,
            Self::Projected(job) => job.total,
        }
    }
}
pub fn current_job<'a>(
    entry: &'a BatchEntry,
    snapshot: &'a crate::Snapshot,
) -> Option<BatchJobRef<'a>> {
    if entry.retired_record.is_some() {
        return None;
    }
    let id = entry.job_id?;
    let projection = projected_job(entry);
    let resident = snapshot.jobs.iter().find(|job| job.id == id);
    match resident {
        Some(job) if projection.is_none_or(|old| job.revision >= old.revision) => {
            Some(BatchJobRef::Resident(job))
        }
        _ => projection.map(BatchJobRef::Projected),
    }
}
pub fn projected_job(entry: &BatchEntry) -> Option<&BatchJob> {
    if entry.retired_record.is_some() {
        return None;
    }
    entry
        .current_job
        .as_ref()
        .filter(|job| entry.job_id == Some(job.id) && job.revision > 0)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DuplicateKind {
    SameInputUrl,
    SameDestination,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DuplicateTarget {
    Entry { entry_id: u16 },
    Job { job_id: Uuid },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DuplicateEvidence {
    pub kind: DuplicateKind,
    pub target: DuplicateTarget,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchEntryPatch {
    pub entry_id: u16,
    pub selected: Option<bool>,
    pub destination: Option<PathBuf>,
    /// Explicit replacement input, never a URL exposed by inspection.
    pub url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchSubmission {
    /// Together with batch ID, identifies the durable submission intention.
    pub expected_revision: u64,
    pub start_mode: StartMode,
    pub results: Vec<BatchEntryResult>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchEntryResult {
    pub entry_id: u16,
    pub status: BatchEntryStatus,
    pub job_id: Option<Uuid>,
    pub problem: Option<Problem>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BatchEntryStatus {
    Accepted,
    Started,
    AlreadyAccepted,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchOperation {
    Create { key: Uuid },
    Inspect { id: Uuid },
    Patch { id: Uuid, revision: u64 },
    Submit { id: Uuid, revision: u64 },
    Remove { id: Uuid, revision: u64 },
    ConfigureQueue { id: Uuid, revision: u64 },
}
