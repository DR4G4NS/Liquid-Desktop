//! Controls for one bounded BitTorrent swarm per running job.
use crate::Uuid;
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "torrent_op", rename_all = "snake_case", deny_unknown_fields)]
pub enum TorrentRequest {
    Capabilities,
    List,
    Prepare { request_id: Uuid, source: String },
    Inspect { id: Uuid },
    Start { id: Uuid, selection: Selection },
    Pause { id: Uuid },
    Resume { id: Uuid },
    Recheck { id: Uuid },
    Retire { id: Uuid },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    /// Hash of the reviewed .torrent metadata snapshot.
    pub snapshot: String,
    pub files: Vec<u32>,
    /// New directory to publish atomically. It must not already exist.
    pub output: PathBuf,
    #[serde(default)]
    pub peers: Vec<SocketAddr>,
    pub max_peers: u16,
    pub download_bps: u32,
    pub upload_bps: u32,
    pub seed_seconds: u32,
    /// Stop seeding on reaching this fraction of the selected size (100 = 1:1).
    pub seed_ratio_percent: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum TorrentReply {
    Capabilities {
        backend: String,
        version: String,
        license: String,
        binding: String,
        binding_sha256: String,
    },
    Jobs(Vec<TorrentSummary>),
    Job(Box<TorrentJob>),
    Retired {
        id: Uuid,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TorrentState {
    Resolving,
    Ready,
    Downloading,
    Paused,
    Checking,
    Seeding,
    Completed,
    Failed,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TorrentSummary {
    pub id: Uuid,
    /// Local display name for list results. Never a source URL or a magnet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub state: TorrentState,
    pub available: bool,
    pub received: u64,
    pub wanted: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TorrentJob {
    #[serde(flatten)]
    pub summary: TorrentSummary,
    pub metadata: Option<Metadata>,
    pub selection: Option<Selection>,
    pub status: Progress,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metadata {
    pub snapshot: String,
    pub v1: Option<String>,
    pub v2: Option<String>,
    pub private: bool,
    pub trackers: u32,
    pub files: Vec<TorrentFile>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TorrentFile {
    pub index: u32,
    pub path: String,
    pub bytes: u64,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Progress {
    pub received: u64,
    pub wanted: u64,
    pub uploaded: u64,
    /// Verified file bytes by original metainfo index.
    #[serde(default)]
    pub files: Vec<(u32, u64)>,
    #[serde(default)]
    pub download_limit_bps: u64,
    #[serde(default)]
    pub upload_limit_bps: u64,
    pub peers: u32,
    pub pieces: u32,
    pub stage: String,
}

impl TorrentJob {
    /// Keep the persisted summary independent of
    /// the selection and never leak an untrusted source, tracker or local path.
    pub fn display_name(&self) -> Option<String> {
        let label = self
            .selection
            .as_ref()
            .and_then(|chosen| chosen.output.file_name()?.to_str())
            .or_else(|| {
                let files = &self.metadata.as_ref()?.files;
                let first = files.first()?.path.as_str();
                let root = first.split('/').next()?;
                files
                    .iter()
                    .all(|f| f.path.split('/').next() == Some(root))
                    .then_some(root)
            })?;
        let label: String = label
            .chars()
            .filter(|c| {
                !c.is_control() && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
            .take(192)
            .collect();
        (!label.trim().is_empty() && !matches!(label.as_str(), "." | "..")).then_some(label)
    }
}
