//! Product queues belong to one daemon profile; they do not create processes.
use crate::{Problem, TransferPolicy, Uuid};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const MAX_QUEUES: usize = 32;
pub const GENERAL_QUEUE_ID: Uuid = Uuid::from_u128(0x6c697175_6964_4000_8000_000000000001);

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}
impl Priority {
    pub fn weight(self) -> i64 {
        match self {
            Self::Low => 1,
            Self::Normal => 2,
            Self::High => 4,
        }
    }
    pub fn label(self, english: bool) -> &'static str {
        match (self, english) {
            (Self::Low, false) => "Baja",
            (Self::Low, true) => "Low",
            (Self::Normal, _) => "Normal",
            (Self::High, false) => "Alta",
            (Self::High, true) => "High",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QueueConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<Uuid>,
    #[serde(
        default,
        skip_serializing_if = "crate::options::TransferOverrides::is_empty"
    )]
    pub overrides: crate::options::TransferOverrides,
    pub name: String,
    pub priority: Priority,
    pub active_jobs: u16,
    pub directory: Option<PathBuf>,
    /// None inherits the global transfer baseline. Existing jobs keep their snapshot.
    pub policy: Option<TransferPolicy>,
    /// Live aggregate HTTP payload budget for this queue, not a per-job recipe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aggregate_bytes_per_second: Option<u64>,
}
impl QueueConfig {
    pub fn validate(&self) -> Result<(), Problem> {
        self.overrides.validate()?;
        if !crate::valid_rate(self.aggregate_bytes_per_second) {
            return Err(Problem::new(
                "invalid_queue_aggregate_rate",
                "El límite compartido de la cola no es válido",
                "Usa entre 1 y 1099511627776 B/s, o desactiva el límite de cola",
            ));
        }
        if (self.policy.is_some() && !self.overrides.policy.is_empty())
            || (self.directory.is_some() && !self.overrides.directory.is_inherit())
        {
            return Err(Problem::new(
                "ambiguous_transfer_overrides",
                "Hay opciones completas y por campo simultáneas",
                "Usa una sola representación de personalización por campo",
            ));
        }
        if self.name.trim().is_empty()
            || self.name.len() > 128
            || self.name.chars().any(char::is_control)
            || !(1..=64).contains(&self.active_jobs)
            || self
                .directory
                .as_ref()
                .is_some_and(|p| !p.is_absolute() || p.as_os_str().to_string_lossy().len() > 4096)
        {
            return Err(Problem::new(
                "invalid_queue",
                "Configuración de cola inválida",
                "Usa nombre de1–128 bytes, trabajos1–64 y una carpeta absoluta existente",
            ));
        }
        if let Some(policy) = &self.policy {
            policy.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Queue {
    pub id: Uuid,
    pub revision: u64,
    pub config: QueueConfig,
}
impl Queue {
    pub fn general() -> Self {
        Self {
            id: GENERAL_QUEUE_ID,
            revision: 1,
            config: QueueConfig {
                profile: None,
                overrides: Default::default(),
                name: "General".into(),
                priority: Priority::Normal,
                active_jobs: 64,
                directory: None,
                policy: None,
                aggregate_bytes_per_second: None,
            },
        }
    }
    pub fn effective_policy(&self) -> TransferPolicy {
        self.config.policy.clone().unwrap_or_default()
    }
    pub fn policy_origin(&self) -> OptionOrigin {
        if self.config.policy.is_some() {
            OptionOrigin::Queue {
                id: self.id,
                revision: self.revision,
            }
        } else {
            OptionOrigin::Global
        }
    }
    pub fn selection(&self) -> QueueSelection {
        QueueSelection {
            queue_id: self.id,
            expected_revision: self.revision,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OptionOrigin {
    #[default]
    Explicit,
    Global,
    GlobalRevision {
        revision: u64,
    },
    Profile {
        id: Uuid,
        revision: u64,
    },
    Batch {
        id: Uuid,
        revision: u64,
    },
    Mixed,
    Queue {
        id: Uuid,
        revision: u64,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QueuePlacement {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_origins: Option<crate::options::PolicyOrigins>,
    pub queue_id: Uuid,
    pub priority: Priority,
    pub order: u64,
    pub policy_origin: OptionOrigin,
    pub directory_origin: OptionOrigin,
}
impl Default for QueuePlacement {
    fn default() -> Self {
        Self {
            policy_origins: None,
            queue_id: GENERAL_QUEUE_ID,
            priority: Priority::Normal,
            order: 0,
            policy_origin: OptionOrigin::Explicit,
            directory_origin: OptionOrigin::Explicit,
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QueueSelection {
    pub queue_id: Uuid,
    pub expected_revision: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QueueDestination {
    Explicit { path: PathBuf },
    Inherited { name: String },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QueueAddOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<crate::options::PolicyOverrides>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration_stamp: Option<crate::options::ConfigurationStamp>,
    pub selection: QueueSelection,
    pub priority: Priority,
    pub destination: QueueDestination,
    pub policy_override: Option<TransferPolicy>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QueueSummary {
    #[serde(default)]
    pub resolved: Option<crate::options::ResolvedOptions>,
    pub queue: Queue,
    pub active: u16,
    pub waiting: u16,
    pub held: u16,
    /// Resolved by the daemon; clients never duplicate inheritance rules.
    pub effective_policy: TransferPolicy,
    pub policy_origin: OptionOrigin,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueOperation {
    Create { key: Uuid },
    Patch { id: Uuid, revision: u64 },
    Remove { id: Uuid, revision: u64 },
}

/// Validate the bounded configuration graph already resolved by the daemon.
/// This does not establish observation freshness, resolve inheritance or
/// validate other Snapshot domains. Callers keep their connection/time guards.
pub fn configuration_snapshot_valid(snapshot: &crate::Snapshot) -> bool {
    use crate::options::{MAX_TRANSFER_PROFILES, ProfileSelection, validate_directory};
    if snapshot.transfer_defaults.validate().is_err()
        || snapshot.transfer_defaults.revision == 0
        || snapshot.transfer_profiles.len() > MAX_TRANSFER_PROFILES
        || snapshot.queues.len() > MAX_QUEUES
        || !snapshot
            .queues
            .iter()
            .any(|summary| summary.queue.id == GENERAL_QUEUE_ID)
    {
        return false;
    }
    for (index, summary) in snapshot.transfer_profiles.iter().enumerate() {
        let profile = &summary.profile;
        if profile.id.is_nil()
            || profile.revision == 0
            || profile.config.validate().is_err()
            || summary.policy.validate().is_err()
            || summary
                .directory
                .as_ref()
                .is_some_and(|path| validate_directory(path).is_err())
            || snapshot.transfer_profiles[..index]
                .iter()
                .any(|old| old.profile.id == profile.id)
        {
            return false;
        }
    }
    for (index, summary) in snapshot.queues.iter().enumerate() {
        let queue = &summary.queue;
        if queue.id.is_nil()
            || queue.revision == 0
            || queue.config.validate().is_err()
            || summary.effective_policy.validate().is_err()
            || snapshot.queues[..index]
                .iter()
                .any(|old| old.queue.id == queue.id)
        {
            return false;
        }
        let selected_profile = if let Some(id) = queue.config.profile {
            let Some(profile) = snapshot
                .transfer_profiles
                .iter()
                .find(|summary| summary.profile.id == id)
            else {
                return false;
            };
            Some(ProfileSelection {
                id,
                revision: profile.profile.revision,
            })
        } else {
            None
        };
        if let Some(resolved) = &summary.resolved
            && (resolved.policy.validate().is_err()
                || resolved.policy != summary.effective_policy
                // Legacy QueueConfig directories permit 4096 bytes. This is
                // an observed resolved value, not a new 512-byte override.
                || resolved.directory.as_ref().is_some_and(|path| {
                    !path.is_absolute() || path.to_string_lossy().len() > 4096
                })
                || resolved.stamp.global_revision != snapshot.transfer_defaults.revision
                || resolved.stamp.queue != queue.selection()
                || resolved.stamp.profile != selected_profile)
        {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_aggregate_rate_is_optional_exact_and_never_changes_the_recipe() {
        let historical = r#"{"name":"General","priority":"normal","active_jobs":64,"directory":null,"policy":null}"#;
        let mut config: QueueConfig = serde_json::from_str(historical).unwrap();
        assert_eq!(config, Queue::general().config);
        assert_eq!(serde_json::to_string(&config).unwrap(), historical);
        let mut graph = configuration_snapshot();
        let original = graph.queues[0].effective_policy.clone();
        for cap in [
            None,
            Some(1),
            Some(1_u64 << 40),
            Some(0),
            Some((1_u64 << 40) + 1),
            Some(u64::MAX),
        ] {
            config.aggregate_bytes_per_second = cap;
            let valid = cap.is_none_or(|n| (1..=1_u64 << 40).contains(&n));
            assert_eq!(config.validate().is_ok(), valid);
            if !valid {
                assert_eq!(
                    config.validate().unwrap_err().code,
                    "invalid_queue_aggregate_rate"
                );
            }
            graph.queues[0].queue.config.aggregate_bytes_per_second = cap;
            assert_eq!(configuration_snapshot_valid(&graph), valid);
            assert_eq!(graph.queues[0].effective_policy, original);
            let json = serde_json::to_value(&config).unwrap();
            assert_eq!(
                json.get("aggregate_bytes_per_second")
                    .and_then(serde_json::Value::as_u64),
                cap
            );
        }
    }

    fn configuration_snapshot() -> crate::Snapshot {
        use crate::options::{
            ConfigurationStamp, PolicyOrigins, PolicyOverrides, ProfileSelection, ResolvedOptions,
            TransferProfile, TransferProfileConfig, TransferProfileSummary,
        };
        let profile_id = Uuid::from_u128(1);
        let policy = TransferPolicy {
            mode: crate::TransferMode::Manual,
            max_streams: 7,
            bytes_per_second: Some(100_000),
        };
        let profile = TransferProfileSummary {
            profile: TransferProfile {
                id: profile_id,
                revision: 3,
                config: TransferProfileConfig {
                    name: "Fixture recipe".into(),
                    overrides: crate::options::TransferOverrides {
                        policy: PolicyOverrides::from_policy(&policy),
                        directory: Default::default(),
                    },
                },
            },
            policy: policy.clone(),
            origins: PolicyOrigins::uniform(OptionOrigin::Profile {
                id: profile_id,
                revision: 3,
            }),
            directory: None,
            directory_origin: OptionOrigin::GlobalRevision { revision: 5 },
        };
        let general = Queue::general();
        let mut queue = general.clone();
        queue.id = Uuid::from_u128(2);
        queue.revision = 7;
        queue.config.name = "Fixture queue".into();
        queue.config.profile = Some(profile_id);
        let resolved = ResolvedOptions {
            policy: policy.clone(),
            origins: profile.origins.clone(),
            directory: None,
            directory_origin: OptionOrigin::GlobalRevision { revision: 5 },
            stamp: ConfigurationStamp {
                global_revision: 5,
                queue: queue.selection(),
                profile: Some(ProfileSelection {
                    id: profile_id,
                    revision: 3,
                }),
            },
        };
        let mut snapshot = crate::Snapshot {
            transfer_profiles: vec![profile],
            queues: vec![
                QueueSummary {
                    resolved: None,
                    queue: general,
                    active: 0,
                    waiting: 0,
                    held: 0,
                    effective_policy: TransferPolicy::default(),
                    policy_origin: OptionOrigin::GlobalRevision { revision: 5 },
                },
                QueueSummary {
                    resolved: Some(resolved),
                    queue,
                    active: 0,
                    waiting: 0,
                    held: 0,
                    effective_policy: policy,
                    policy_origin: OptionOrigin::Profile {
                        id: profile_id,
                        revision: 3,
                    },
                },
            ],
            ..Default::default()
        };
        snapshot.transfer_defaults.revision = 5;
        snapshot
    }

    fn absolute_directory(bytes: usize) -> PathBuf {
        let prefix = if cfg!(windows) { "C:\\" } else { "/" };
        format!("{prefix}{}", "x".repeat(bytes - prefix.len())).into()
    }

    #[test]
    fn configuration_graph_accepts_observed_legacy_directory_and_absent_resolution_without_inference()
     {
        let mut snapshot = configuration_snapshot();
        assert!(configuration_snapshot_valid(&snapshot));
        let original = serde_json::to_vec(&snapshot).unwrap();
        assert!(configuration_snapshot_valid(&snapshot));
        assert_eq!(serde_json::to_vec(&snapshot).unwrap(), original);
        for bytes in [513, 4096] {
            let directory = absolute_directory(bytes);
            assert_eq!(directory.to_string_lossy().len(), bytes);
            assert!(crate::options::validate_directory(&directory).is_err());
            snapshot.queues[1].queue.config.directory = Some(directory.clone());
            snapshot.queues[1].resolved.as_mut().unwrap().directory = Some(directory);
            let selection = snapshot.queues[1].queue.selection();
            snapshot.queues[1]
                .resolved
                .as_mut()
                .unwrap()
                .directory_origin = OptionOrigin::Queue {
                id: selection.queue_id,
                revision: selection.expected_revision,
            };
            assert!(snapshot.queues[1].queue.config.validate().is_ok());
            assert!(configuration_snapshot_valid(&snapshot));
        }
        snapshot.queues[1].resolved = None;
        assert!(configuration_snapshot_valid(&snapshot));
        assert!(snapshot.queues[1].resolved.is_none());
        // An unrelated batch domain does not establish configuration validity.
        snapshot.batches = vec![
            crate::batch::BatchSummary {
                id: Uuid::nil(),
                revision: 0,
                name: String::new(),
                entries: u16::MAX,
                selected: u16::MAX,
                accepted: u16::MAX,
            };
            crate::batch::MAX_BATCHES + 1
        ];
        assert!(configuration_snapshot_valid(&snapshot));
        assert!(snapshot.queues[1].resolved.is_none());
    }

    #[test]
    fn configuration_graph_rejects_stale_receipts_missing_bindings_and_unbounded_identities() {
        type Corrupt = fn(&mut crate::Snapshot);
        let cases: &[(&str, Corrupt)] = &[
            ("missing General", |snapshot| {
                snapshot.queues.remove(0);
            }),
            ("duplicate queue identity", |snapshot| {
                snapshot.queues.push(snapshot.queues[0].clone());
            }),
            ("duplicate profile identity", |snapshot| {
                snapshot
                    .transfer_profiles
                    .push(snapshot.transfer_profiles[0].clone());
            }),
            ("nil queue identity", |snapshot| {
                snapshot.queues[1].queue.id = Uuid::nil();
            }),
            ("nil profile identity", |snapshot| {
                snapshot.transfer_profiles[0].profile.id = Uuid::nil();
            }),
            ("unversioned defaults", |snapshot| {
                snapshot.transfer_defaults.revision = 0;
            }),
            ("invalid profile policy", |snapshot| {
                snapshot.transfer_profiles[0].policy.max_streams = 0;
            }),
            ("invalid queue config", |snapshot| {
                snapshot.queues[1].queue.config.active_jobs = 0;
            }),
            ("profile removed while resolution absent", |snapshot| {
                snapshot.queues[1].resolved = None;
                snapshot.transfer_profiles.clear();
            }),
            ("stale global stamp", |snapshot| {
                snapshot.transfer_defaults.revision += 1;
            }),
            ("stale queue stamp", |snapshot| {
                snapshot.queues[1].queue.revision += 1;
            }),
            ("stale profile stamp", |snapshot| {
                snapshot.transfer_profiles[0].profile.revision += 1;
            }),
            ("different valid resolved policy", |snapshot| {
                snapshot.queues[1]
                    .resolved
                    .as_mut()
                    .unwrap()
                    .policy
                    .max_streams += 1;
            }),
            ("relative resolved directory", |snapshot| {
                snapshot.queues[1].resolved.as_mut().unwrap().directory = Some("relative".into());
            }),
            ("resolved directory exceeds legacy bound", |snapshot| {
                snapshot.queues[1].resolved.as_mut().unwrap().directory =
                    Some(absolute_directory(4097));
            }),
            (
                "profile collection exceeds bound with unique IDs",
                |snapshot| {
                    let template = snapshot.transfer_profiles[0].clone();
                    for index in 1..=crate::options::MAX_TRANSFER_PROFILES {
                        let mut profile = template.clone();
                        profile.profile.id = Uuid::from_u128(100 + index as u128);
                        snapshot.transfer_profiles.push(profile);
                    }
                },
            ),
            (
                "queue collection exceeds bound with unique IDs",
                |snapshot| {
                    let template = snapshot.queues[0].clone();
                    for index in snapshot.queues.len()..=MAX_QUEUES {
                        let mut queue = template.clone();
                        queue.queue.id = Uuid::from_u128(100 + index as u128);
                        snapshot.queues.push(queue);
                    }
                },
            ),
        ];
        for (label, corrupt) in cases {
            let mut snapshot = configuration_snapshot();
            assert!(configuration_snapshot_valid(&snapshot));
            corrupt(&mut snapshot);
            let original = serde_json::to_vec(&snapshot).unwrap();
            assert!(!configuration_snapshot_valid(&snapshot), "{label}");
            assert_eq!(serde_json::to_vec(&snapshot).unwrap(), original, "{label}");
        }
    }

    #[test]
    fn queue_bounds_and_legacy_placement_do_not_reinterpret_applied_options() {
        let mut queue = Queue::general();
        assert!(queue.config.validate().is_ok());
        assert_eq!(queue.effective_policy(), TransferPolicy::default());
        assert_eq!(queue.policy_origin(), OptionOrigin::Global);
        for count in [0, 65] {
            queue.config.active_jobs = count;
            assert!(queue.config.validate().is_err());
        }
        queue.config.active_jobs = 64;
        for name in ["", " ", "control\n", &"é".repeat(65)] {
            queue.config.name = name.into();
            assert!(queue.config.validate().is_err());
        }
        queue.config.name = "Archivos".into();
        queue.config.directory = Some("relative".into());
        assert!(queue.config.validate().is_err());
        let placement = QueuePlacement::default();
        assert_eq!(placement.queue_id, GENERAL_QUEUE_ID);
        assert_eq!(placement.policy_origin, OptionOrigin::Explicit);
        assert_eq!(placement.directory_origin, OptionOrigin::Explicit);
        let encoded = serde_json::to_value(&placement).unwrap();
        assert_eq!(
            serde_json::from_value::<QueuePlacement>(encoded).unwrap(),
            placement
        );
    }
}
