//! File protocol jobs use one control session per transfer and their own restart rules.
use crate::Uuid;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileSource {
    pub url: String,
    pub username: Option<String>,
    pub account: Option<Uuid>,
    pub ssh_host_sha256: Option<String>,
    pub ssh_key: Option<PathBuf>,
    pub ca_file: Option<PathBuf>,
    #[serde(default)]
    pub explicit_tls: bool,
}

impl std::fmt::Debug for FileSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // This can run before URL validation, including on a rejected request.
        f.debug_struct("FileSource")
            .field("has_account", &self.account.is_some())
            .field("has_host_pin", &self.ssh_host_sha256.is_some())
            .field("has_ssh_key", &self.ssh_key.is_some())
            .field("has_custom_ca", &self.ca_file.is_some())
            .field("explicit_tls", &self.explicit_tls)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "file_op", rename_all = "snake_case", deny_unknown_fields)]
pub enum FileTransferRequest {
    Capabilities,
    List,
    Start {
        request_id: Uuid,
        source: Box<FileSource>,
        output: PathBuf,
        expected_sha256: Option<String>,
        max_bytes: u64,
    },
    Status {
        id: Uuid,
    },
    Pause {
        id: Uuid,
    },
    Resume {
        id: Uuid,
    },
    Restart {
        id: Uuid,
    },
    Retire {
        id: Uuid,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileState {
    Queued,
    Running,
    Paused,
    Interrupted,
    Failed,
    Ready,
    Completed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileJob {
    pub id: Uuid,
    pub state: FileState,
    pub protocol: String,
    /// Sanitized origin only, without user, resource path or query.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default)]
    pub placement: crate::queues::QueuePlacement,
    pub durable_bytes: u64,
    pub max_bytes: u64,
    pub output: PathBuf,
    pub sha256: Option<String>,
    pub reference_verified: bool,
    pub resume_with_reference: bool,
    pub error: Option<crate::Problem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileCapabilities {
    pub version: String,
    pub protocols: Vec<String>,
    pub passive_ftp: bool,
    pub sftp_pinning: bool,
    pub verified_publication: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum FileTransferReply {
    Capabilities(FileCapabilities),
    Job(Box<FileJob>),
    Jobs(Vec<FileJob>),
    Retired { id: Uuid, partial: Option<PathBuf> },
}
