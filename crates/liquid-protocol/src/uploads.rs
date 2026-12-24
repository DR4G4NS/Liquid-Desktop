//! User-configured, independent remote upload stages. Credentials are references to
//! origin-bound accounts; no password or S3 secret key enters a stage record.
use crate::{Problem, Uuid, providers::SecretToken};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backend {
    S3,
    Webdav,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Destination {
    pub id: Uuid,
    pub label: String,
    pub backend: Backend,
    /// Path-style bucket URL for S3; existing collection URL for WebDAV.
    pub base: String,
    pub account: Uuid,
    /// Access key ID or WebDAV username.
    pub username: String,
    pub region: Option<String>,
    pub allow_links: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UploadState {
    Queued,
    Running,
    Paused,
    Interrupted,
    Failed,
    AbortPending,
    Cancelled,
    Complete,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UploadJob {
    pub id: Uuid,
    pub destination: Uuid,
    pub source: PathBuf,
    pub key: String,
    pub state: UploadState,
    /// User explicitly configured private S3 publication for this destination.
    #[serde(default)]
    pub can_publish_link: bool,
    pub bytes: u64,
    /// Bytes reusable via S3's durable part receipts. A WebDAV PUT restarts.
    pub checkpoint_bytes: u64,
    pub local_sha256: Option<String>,
    /// Set only after a full, bounded GET verified the published object.
    pub remote_sha256: Option<String>,
    pub error: Option<Problem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShareLink {
    pub id: Uuid,
    pub upload: Uuid,
    pub expires_unix: i64,
    pub state: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "upload_op", rename_all = "snake_case", deny_unknown_fields)]
pub enum UploadRequest {
    AddDestination {
        destination: Destination,
    },
    Destinations,
    RemoveDestination {
        id: Uuid,
    },
    Start {
        request_id: Uuid,
        destination: Uuid,
        source: PathBuf,
        key: String,
        expected_sha256: Option<String>,
    },
    Jobs,
    Status {
        id: Uuid,
    },
    Pause {
        id: Uuid,
    },
    Resume {
        id: Uuid,
    },
    Abort {
        id: Uuid,
    },
    Retire {
        id: Uuid,
    },
    ConfirmRemote {
        id: Uuid,
    },
    PublishLink {
        request_id: Uuid,
        upload: Uuid,
        expires_seconds: u32,
    },
    Links,
    RevealLink {
        id: Uuid,
    },
    RevokeLink {
        id: Uuid,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum UploadReply {
    Destinations(Vec<Destination>),
    Destination(Destination),
    Removed {
        id: Uuid,
    },
    Jobs(Vec<UploadJob>),
    Job(UploadJob),
    Links(Vec<ShareLink>),
    Link(ShareLink),
    /// Explicit reveal only. Debug formatting of the bearer URL is redacted.
    Revealed {
        link: ShareLink,
        url: SecretToken,
    },
}
