//! Bounded, public descriptions of the media helpers and their results.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComponentStatus {
    pub id: String,
    pub version: Option<String>,
    pub sha256: Option<String>,
    pub license: Option<String>,
    pub origin: Option<String>,
    pub error: Option<String>,
    /// Operations exposed by Liquid after probing the installed executable.
    #[serde(default)]
    pub operations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FormatChoice {
    pub id: String,
    pub kind: String,
    pub extension: String,
    pub protocol: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub language: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackInfo {
    pub index: u32,
    pub kind: String,
    pub codec: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemuxResult {
    pub bytes: u64,
    pub sha256: String,
    pub tracks: Vec<TrackInfo>,
}
