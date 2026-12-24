//! Bounded transfer recipes and explicit, field-level inheritance.
use crate::{
    Problem, TransferMode, TransferPolicy, Uuid,
    queues::{OptionOrigin, QueueDestination, QueueSelection},
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const MAX_TRANSFER_PROFILES: usize = 32;
pub const MAX_PROFILE_HISTORY: usize = 4096;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Override<T> {
    #[default]
    Inherit,
    Set(T),
}
impl<T> Override<T> {
    pub fn is_inherit(&self) -> bool {
        matches!(self, Self::Inherit)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyOverrides {
    #[serde(default)]
    pub mode: Override<TransferMode>,
    #[serde(default)]
    pub max_streams: Override<u16>,
    #[serde(default)]
    pub bytes_per_second: Override<Option<u64>>,
}
impl PolicyOverrides {
    pub fn is_empty(&self) -> bool {
        self.mode.is_inherit()
            && self.max_streams.is_inherit()
            && self.bytes_per_second.is_inherit()
    }
    pub fn from_policy(policy: &TransferPolicy) -> Self {
        Self {
            mode: Override::Set(policy.mode),
            max_streams: Override::Set(policy.max_streams),
            bytes_per_second: Override::Set(policy.bytes_per_second),
        }
    }
    pub fn validate(&self) -> Result<(), Problem> {
        let mut policy = TransferPolicy::default();
        if let Override::Set(value) = self.mode {
            policy.mode = value;
        }
        if let Override::Set(value) = self.max_streams {
            policy.max_streams = value;
        }
        if let Override::Set(value) = self.bytes_per_second {
            policy.bytes_per_second = value;
        }
        policy.validate()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransferOverrides {
    #[serde(default)]
    pub policy: PolicyOverrides,
    #[serde(default)]
    pub directory: Override<Option<PathBuf>>,
}
impl TransferOverrides {
    pub fn is_empty(&self) -> bool {
        self.policy.is_empty() && self.directory.is_inherit()
    }
    pub fn validate(&self) -> Result<(), Problem> {
        self.policy.validate()?;
        if let Override::Set(Some(path)) = &self.directory {
            validate_directory(path)?;
        }
        Ok(())
    }
}
pub fn validate_directory(path: &std::path::Path) -> Result<(), Problem> {
    if !path.is_absolute()
        || path.to_string_lossy().len() > 512
        || path.to_string_lossy().chars().any(char::is_control)
    {
        return Err(Problem::new(
            "invalid_transfer_directory",
            "Carpeta de transferencia inválida",
            "Usa una ruta absoluta existente de hasta512 bytes",
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransferDefaults {
    pub revision: u64,
    pub policy: TransferPolicy,
    pub directory: Option<PathBuf>,
}
impl Default for TransferDefaults {
    fn default() -> Self {
        Self {
            revision: 1,
            policy: TransferPolicy::default(),
            directory: None,
        }
    }
}
impl TransferDefaults {
    pub fn validate(&self) -> Result<(), Problem> {
        self.policy.validate()?;
        if let Some(path) = &self.directory {
            validate_directory(path)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransferProfileConfig {
    pub name: String,
    pub overrides: TransferOverrides,
}
impl TransferProfileConfig {
    pub fn validate(&self) -> Result<(), Problem> {
        if self.name.trim().is_empty()
            || self.name.len() > 128
            || self.name.chars().any(char::is_control)
        {
            return Err(Problem::new(
                "invalid_transfer_profile",
                "Perfil de transferencia inválido",
                "Usa un nombre de1–128 bytes sin controles",
            ));
        }
        self.overrides.validate()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransferProfile {
    pub id: Uuid,
    pub revision: u64,
    pub config: TransferProfileConfig,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileSelection {
    pub id: Uuid,
    pub revision: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfigurationStamp {
    pub global_revision: u64,
    pub queue: QueueSelection,
    pub profile: Option<ProfileSelection>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyOrigins {
    pub mode: OptionOrigin,
    pub max_streams: OptionOrigin,
    pub bytes_per_second: OptionOrigin,
}
impl PolicyOrigins {
    pub fn uniform(origin: OptionOrigin) -> Self {
        Self {
            mode: origin,
            max_streams: origin,
            bytes_per_second: origin,
        }
    }
    pub fn summary(&self) -> OptionOrigin {
        if self.mode == self.max_streams && self.mode == self.bytes_per_second {
            self.mode
        } else {
            OptionOrigin::Mixed
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolvedOptions {
    pub policy: TransferPolicy,
    pub origins: PolicyOrigins,
    pub directory: Option<PathBuf>,
    pub directory_origin: OptionOrigin,
    pub stamp: ConfigurationStamp,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TransferProfileSummary {
    pub profile: TransferProfile,
    pub policy: TransferPolicy,
    pub origins: PolicyOrigins,
    pub directory: Option<PathBuf>,
    pub directory_origin: OptionOrigin,
}

/// Absent fields retain BOTH their applied value and historical source.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyPatch {
    pub mode: Option<Override<TransferMode>>,
    pub max_streams: Option<Override<u16>>,
    pub bytes_per_second: Option<Override<Option<u64>>>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobOptionsPatch {
    pub policy: PolicyPatch,
    pub directory: Option<QueueDestination>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OptionsPreview {
    pub request_id: Uuid,
    pub job_id: Option<Uuid>,
    pub job_revision: Option<u64>,
    pub batch_id: Option<Uuid>,
    pub batch_revision: Option<u64>,
    pub resolved: ResolvedOptions,
    pub destination: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigurationOperation {
    CreateProfile { key: Uuid },
    PatchProfile { id: Uuid, revision: u64 },
    RemoveProfile { id: Uuid, revision: u64 },
    SetDefaults { revision: u64 },
}
#[derive(Clone, Debug)]
pub enum ConfigurationValue {
    Profile(TransferProfile),
    Removed { id: Uuid },
    Defaults(TransferDefaults),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inherit_default_needs_no_default_payload_and_set_none_roundtrips() {
        struct NoDefault;
        assert!(matches!(
            Override::<NoDefault>::default(),
            Override::Inherit
        ));
        let inherited = Override::<Option<u64>>::Inherit;
        let unlimited = Override::Set(None::<u64>);
        assert_ne!(
            serde_json::to_value(&inherited).unwrap(),
            serde_json::to_value(&unlimited).unwrap()
        );
        let decoded: Override<Option<u64>> =
            serde_json::from_value(serde_json::to_value(&unlimited).unwrap()).unwrap();
        assert_eq!(decoded, unlimited);
    }
}
