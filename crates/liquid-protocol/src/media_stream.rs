//! Profile-scoped media controls. Region replies refer to local committed files.
use crate::{
    Uuid,
    sidecars::{ComponentStatus, FormatChoice},
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "media_op", rename_all = "snake_case")]
pub enum MediaRequest {
    Components,
    ExtractFormats {
        url: String,
    },
    Inspect {
        #[serde(default)]
        account: Option<Uuid>,
        url: String,
    },
    Start {
        #[serde(default)]
        account: Option<Uuid>,
        request_id: Uuid,
        url: String,
        format_id: Option<String>,
        tracks: Vec<String>,
        output: PathBuf,
        max_seconds: u32,
        max_bytes: u64,
    },
    Status {
        id: Uuid,
    },
    List,
    Pause {
        id: Uuid,
    },
    Finish {
        id: Uuid,
    },
    Resume {
        id: Uuid,
    },
    Retire {
        id: Uuid,
    },
    Read {
        id: Uuid,
        offset: u64,
        length: u32,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum MediaReply {
    Components(Vec<ComponentStatus>),
    Formats(Vec<FormatChoice>),
    Manifest(MediaManifest),
    Job(MediaJob),
    Jobs(Vec<MediaJob>),
    Retired { id: Uuid, stage: PathBuf },
    Region(MediaRegion),
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaManifest {
    pub kind: String,
    /// Master playlists describe renditions; each child establishes its own mode.
    pub live: Option<bool>,
    pub tracks: Vec<MediaTrack>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaTrack {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub language: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaJob {
    #[serde(default)]
    pub live: bool,
    pub id: Uuid,
    pub state: String,
    pub bytes: u64,
    pub segments: u64,
    pub gaps: u64,
    #[serde(default)]
    pub discontinuities: u64,
    #[serde(default)]
    pub local_sha256: Option<String>,
    pub tracks: Vec<TrackProgress>,
    pub output: PathBuf,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackProgress {
    #[serde(default)]
    pub duration_ms: u64,
    pub id: String,
    pub state: String,
    pub bytes: u64,
    pub segments: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaRegion {
    pub offset: u64,
    pub path: PathBuf,
    pub file_offset: u64,
    pub length: u32,
    pub available: u64,
    pub finished: bool,
}

#[cfg(test)]
mod tests {
    #[test]
    fn media_commands_roundtrip_through_the_ipc_discriminator() {
        let c = crate::Command::Media(super::MediaRequest::Components);
        let bytes = serde_json::to_vec(&c).unwrap();
        assert!(matches!(
            serde_json::from_slice::<crate::Command>(&bytes).unwrap(),
            crate::Command::Media(super::MediaRequest::Components)
        ));
    }
}
