//! Local control plane. File bytes and the profile's Noise private key never enter IPC.
use crate::Uuid;
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "sharing_op", rename_all = "snake_case", deny_unknown_fields)]
pub enum SharingRequest {
    OriginalLink {
        artifact: Uuid,
    },
    Status,
    Listen {
        address: SocketAddr,
        discovery: bool,
    },
    Stop,
    Discover {
        address: SocketAddr,
    },
    Nearby {
        interface: std::net::Ipv4Addr,
    },
    Pair {
        fingerprint: String,
        label: String,
        address: Option<SocketAddr>,
    },
    Unpair {
        fingerprint: String,
    },
    Peers,
    Grant {
        id: Uuid,
        fingerprint: String,
        file: PathBuf,
        ttl_seconds: u32,
    },
    PreviewFolder {
        fingerprint: String,
        directory: PathBuf,
        ttl_seconds: u32,
    },
    GrantFolder {
        review: Uuid,
    },
    RevokeFolder {
        review: Uuid,
    },
    Grants,
    Revoke {
        id: Uuid,
    },
    Offers {
        fingerprint: String,
    },
    Receive {
        id: Uuid,
        fingerprint: String,
        grant: Uuid,
        output: PathBuf,
    },
    Transfers,
    Pause {
        id: Uuid,
    },
    Resume {
        id: Uuid,
    },
    SaveAs {
        id: Uuid,
        output: PathBuf,
    },
    Retire {
        id: Uuid,
    },
}
impl SharingRequest {
    pub fn is_transfer_start(&self) -> bool {
        matches!(
            self,
            Self::Receive { .. } | Self::Resume { .. } | Self::SaveAs { .. }
        )
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum SharingReply {
    OriginalLink {
        url: String,
    },
    Status(ShareStatus),
    Candidate(Candidate),
    Nearby(Vec<Candidate>),
    Peer(Peer),
    Peers(Vec<Peer>),
    Folder(FolderReview),
    Grant(Grant),
    Grants(Vec<Grant>),
    Offers {
        fingerprint: String,
        files: Vec<Offer>,
    },
    Transfer(ShareTransfer),
    Transfers(Vec<ShareTransfer>),
    Revoked {
        id: Uuid,
    },
    Unpaired {
        fingerprint: String,
    },
    Retired {
        id: Uuid,
        partial: Option<PathBuf>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShareStatus {
    pub fingerprint: String,
    pub listening: Option<SocketAddr>,
    pub discovery: bool,
    pub paused: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Candidate {
    pub address: SocketAddr,
    pub fingerprint: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Peer {
    pub fingerprint: String,
    pub label: String,
    pub address: Option<SocketAddr>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Offer {
    pub id: Uuid,
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
    pub expires_at: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Grant {
    #[serde(default)]
    pub folder: Option<Uuid>,
    pub fingerprint: String,
    pub offer: Offer,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShareTransfer {
    pub id: Uuid,
    pub fingerprint: String,
    pub grant: Uuid,
    pub output: PathBuf,
    pub state: TransferState,
    pub durable: u64,
    pub total: Option<u64>,
    pub sha256: Option<String>,
    pub error: Option<String>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransferState {
    Pending,
    Receiving,
    Paused,
    Interrupted,
    Failed,
    Completed,
}

// Receipts can contain the explicitly requested source URL and local paths.
// Human-readable logging describes the variant without printing its contents.
impl std::fmt::Debug for SharingReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = match self {
            Self::Status(_) => "Status",
            Self::Candidate(_) => "Candidate",
            Self::Nearby(_) => "Nearby",
            Self::Peer(_) => "Peer",
            Self::Peers(_) => "Peers",
            Self::Folder(_) => "Folder",
            Self::Grant(_) => "Grant",
            Self::Grants(_) => "Grants",
            Self::Offers { .. } => "Offers",
            Self::Transfer(_) => "Transfer",
            Self::Transfers(_) => "Transfers",
            Self::Revoked { .. } => "Revoked",
            Self::Unpaired { .. } => "Unpaired",
            Self::Retired { .. } => "Retired",
            Self::OriginalLink { .. } => "OriginalLink",
        };
        f.debug_struct(kind).finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FolderReview {
    pub id: Uuid,
    pub fingerprint: String,
    pub directory: PathBuf,
    pub ttl_seconds: u32,
    pub expires_at: u64,
    pub approved: bool,
    pub skipped: u32,
    pub files: Vec<Offer>,
}
