//! Local schedules, subscriptions, delivery and aggregate diagnostics.
use crate::Uuid;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeedSpec {
    pub id: Uuid,
    pub name: String,
    pub url: String,
    pub contains: String,
    pub directory: PathBuf,
    pub interval_seconds: u32,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HookSpec {
    pub id: Uuid,
    pub name: String,
    pub endpoint: String,
    pub account: Uuid,
    pub include_bytes: bool,
    pub on_publication: bool,
    pub enabled: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConditionPolicy {
    pub battery_bytes_per_second: Option<u64>,
    pub metered_bytes_per_second: Option<u64>,
    pub required_volume: Option<PathBuf>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conditions {
    pub policy: ConditionPolicy,
    pub on_battery: Option<bool>,
    pub metered: Option<bool>,
    pub effective_cap: Option<u64>,
    pub volume_available: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "automation_op", rename_all = "snake_case", deny_unknown_fields)]
pub enum AutomationRequest {
    FeedPreview { url: String, contains: String },
    FeedSave { spec: FeedSpec },
    FeedPoll { id: Uuid },
    FeedRemove { id: Uuid },
    Feeds,
    FeedItems { id: Uuid },
    HookSave { spec: HookSpec },
    HookRemove { id: Uuid },
    Hooks,
    Deliveries,
    Conditions,
    SetConditions { policy: ConditionPolicy },
    Stats,
    Retention { days: u16 },
    Export { path: PathBuf },
    ClearStats,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeedItem {
    pub title: String,
    pub origin: String,
    pub status: String,
    pub batch_id: Option<Uuid>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Subscription {
    pub id: Uuid,
    pub name: String,
    pub origin: String,
    pub enabled: bool,
    pub interval_seconds: u32,
    pub due: i64,
    pub last_error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hook {
    pub id: Uuid,
    pub name: String,
    pub origin: String,
    pub on_publication: bool,
    pub enabled: bool,
    pub include_bytes: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Delivery {
    pub event_id: Uuid,
    pub hook_id: Uuid,
    pub status: String,
    pub attempts: u8,
    pub next_attempt: i64,
    pub last_error: Option<String>,
}
/// All throughput fields cover charged payload between observations of the
/// same daemon session on this UTC day. The first sample has no interval.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DayObservation {
    pub observed_payload_bytes: u64,
    pub observed_duration_ms: u64,
    pub mean_payload_bps: Option<u64>,
    pub last_payload_bps: Option<u64>,
    pub peak_payload_bps: Option<u64>,
    /// Effective profile limits at the latest observation, including environment policy.
    pub last_limits: Option<crate::GlobalLimits>,
    pub limit_changes: u32,
    pub automation_errors: u64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DayStats {
    pub unix_day: i64,
    pub files: u64,
    pub useful_bytes: u64,
    pub durable_bytes: u64,
    pub accounted_payload_bytes: u64,
    pub repeated_range_bytes: u64,
    pub daemon_cpu_ms: Option<u64>,
    pub helper_cpu_ms: Option<u64>,
    pub peak_daemon_rss: Option<u64>,
    pub peak_helper_rss: Option<u64>,
    #[serde(default)]
    pub observation: Option<DayObservation>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalStats {
    pub history: Vec<DayStats>,
    pub incomplete_http_durable_bytes: u64,
    pub retention_days: u16,
    pub published_files: u64,
    pub useful_bytes: u64,
    pub durable_bytes: u64,
    pub session_network_payload_bytes: u64,
    pub session_retransmitted_range_bytes: u64,
    pub daemon_rss_bytes: Option<u64>,
    pub daemon_cpu_ms: Option<u64>,
    pub helper_rss_bytes: Option<u64>,
    pub helper_cpu_ms: Option<u64>,
    pub helper_count: Option<u32>,
    pub queued_hooks: u32,
    pub pending_items: u32,
    pub last_background_error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum AutomationReply {
    Feeds(Vec<Subscription>),
    Items(Vec<FeedItem>),
    Hooks(Vec<Hook>),
    Deliveries(Vec<Delivery>),
    Conditions(Conditions),
    Stats(LocalStats),
    Exported { path: PathBuf },
    Removed { id: Uuid },
}
