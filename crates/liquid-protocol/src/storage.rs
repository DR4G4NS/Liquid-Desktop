//! Exact logical accounting, not physical disk usage or an enforced byte quota.
//!
//! TEXT is charged by its original UTF-8 bytes, non-null INTEGER by eight
//! logical bytes and NULL by zero. SQLite pages, indexes, WAL, backups and this
//! accounting singleton are outside these four pools.
use crate::Problem;
use serde::{Deserialize, Serialize};

pub use crate::library::MAX_JOB_IDENTITIES;
/// Technical admission ceiling, subject independently to all byte quotas.
/// This is not a measured performance guarantee or a default reservation.
pub const MAX_RETAINED_JOBS: usize = 16_384;

pub const MAX_HTTP_URL_BYTES: usize = 8192;
pub const MAX_STRONG_ETAG_BYTES: usize = 8192;
pub const MAX_JOB_JSON_BYTES: usize = 512 * 1024;
pub const MAX_EXECUTION_BASE_JSON_BYTES: usize = 384 * 1024;
pub const MAX_METADATA_TRANSITION_BYTES: usize = 16 * 1024;
/// Schema19 preserves a fixed one-time stop margin, including an old record
/// exactly at schema18's8MiB ceiling. It never renews that margin on each save.
pub const MAX_LEGACY_RECORD_BYTES: usize = 8 * 1024 * 1024 + MAX_METADATA_TRANSITION_BYTES;
pub const MAX_PRIVATE_PAGE_BYTES: usize = MAX_LEGACY_RECORD_BYTES;
pub const MAX_PUBLIC_JOB_BYTES: usize = 16 * 1024;
pub const MAX_DIAGNOSTIC_TEXT_BYTES: usize = 512;
pub const MAX_DIAGNOSTIC_CODE_BYTES: usize = 64;
pub const MAX_METRIC_REASON_BYTES: usize = 256;

/// Technical quantity and size policy advertised by the daemon. These are not quotas on a
/// profile's four accounting pools and do not reserve disk or SQLite space.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MetadataLimits {
    /// IPC19 required quantity policy; older snapshots must not silently default.
    pub retained_jobs: u64,
    pub job_anchors: u64,
    pub accepted_requests: u64,
    pub http_url_bytes: u64,
    pub strong_etag_bytes: u64,
    pub job_json_bytes: u64,
    pub execution_base_json_bytes: u64,
    pub legacy_record_bytes: u64,
    pub transition_bytes: u64,
    pub private_page_bytes: u64,
    pub public_job_bytes: u64,
    pub diagnostic_text_bytes: u64,
    pub diagnostic_code_bytes: u64,
    pub metric_reason_bytes: u64,
}
impl Default for MetadataLimits {
    fn default() -> Self {
        Self {
            retained_jobs: MAX_RETAINED_JOBS as u64,
            job_anchors: MAX_JOB_IDENTITIES as u64,
            accepted_requests: MAX_JOB_IDENTITIES as u64,
            http_url_bytes: MAX_HTTP_URL_BYTES as u64,
            strong_etag_bytes: MAX_STRONG_ETAG_BYTES as u64,
            job_json_bytes: MAX_JOB_JSON_BYTES as u64,
            execution_base_json_bytes: MAX_EXECUTION_BASE_JSON_BYTES as u64,
            legacy_record_bytes: MAX_LEGACY_RECORD_BYTES as u64,
            transition_bytes: MAX_METADATA_TRANSITION_BYTES as u64,
            private_page_bytes: MAX_PRIVATE_PAGE_BYTES as u64,
            public_job_bytes: MAX_PUBLIC_JOB_BYTES as u64,
            diagnostic_text_bytes: MAX_DIAGNOSTIC_TEXT_BYTES as u64,
            diagnostic_code_bytes: MAX_DIAGNOSTIC_CODE_BYTES as u64,
            metric_reason_bytes: MAX_METRIC_REASON_BYTES as u64,
        }
    }
}
impl MetadataLimits {
    pub fn validate(&self) -> Result<(), Problem> {
        if self != &Self::default() {
            return Err(Problem::new(
                "incompatible_metadata_limits",
                "Los límites de metadatos no coinciden con esta versión del cliente",
                "Usa un cliente y daemon de la misma versión; conserva el perfil",
            ));
        }
        Ok(())
    }
}

pub fn metadata_limit() -> Problem {
    Problem::new(
        "metadata_limit",
        "Los metadatos superan el límite de esta operación",
        "Conserva el perfil y el temporal; reduce los metadatos o reemplaza el enlace antes de reintentar",
    )
}

/// Logical pool ceilings include both persisted usage and unspent protected
/// reservations. They do not describe physical SQLite, WAL or free disk space.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StorageQuotas {
    pub job_json_bytes: u64,
    pub metadata_bytes: u64,
    pub ledger_bytes: u64,
    pub event_bytes: u64,
}
impl Default for StorageQuotas {
    fn default() -> Self {
        Self {
            job_json_bytes: 512 * 1024 * 1024,
            metadata_bytes: 256 * 1024 * 1024,
            ledger_bytes: 4 * 1024 * 1024 * 1024,
            event_bytes: 16 * 1024 * 1024,
        }
    }
}
impl StorageQuotas {
    pub fn validate(&self) -> Result<(), Problem> {
        if self
            .amounts()
            .values()
            .into_iter()
            .any(|value| !(65536..=1_099_511_627_776).contains(&value))
        {
            return Err(Problem::new(
                "invalid_storage_quotas",
                "La cuota lógica solicitada no es válida",
                "Usa entre65536 bytes y1TiB por pool; reducir una cuota conserva el crédito ya reservado",
            ));
        }
        Ok(())
    }
    pub fn amounts(&self) -> StorageAmounts {
        StorageAmounts {
            job_json_bytes: self.job_json_bytes,
            metadata_bytes: self.metadata_bytes,
            ledger_bytes: self.ledger_bytes,
            event_bytes: self.event_bytes,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StorageAmounts {
    pub job_json_bytes: u64,
    pub metadata_bytes: u64,
    pub ledger_bytes: u64,
    pub event_bytes: u64,
}
impl StorageAmounts {
    pub fn values(&self) -> [u64; 4] {
        [
            self.job_json_bytes,
            self.metadata_bytes,
            self.ledger_bytes,
            self.event_bytes,
        ]
    }
    pub fn from_usage(usage: &StorageUsage) -> Self {
        Self {
            job_json_bytes: usage.job_json_bytes,
            metadata_bytes: usage.metadata_bytes,
            ledger_bytes: usage.ledger_bytes,
            event_bytes: usage.event_bytes,
        }
    }
    pub fn checked_add(&self, other: &Self) -> Option<Self> {
        Some(Self {
            job_json_bytes: self.job_json_bytes.checked_add(other.job_json_bytes)?,
            metadata_bytes: self.metadata_bytes.checked_add(other.metadata_bytes)?,
            ledger_bytes: self.ledger_bytes.checked_add(other.ledger_bytes)?,
            event_bytes: self.event_bytes.checked_add(other.event_bytes)?,
        })
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StorageBudget {
    pub quotas: StorageQuotas,
    /// Optimistic policy revision only; checkpoints do not confirm quota edits.
    pub revision: u64,
    pub reserved: StorageAmounts,
    pub active_reservations: u64,
    pub pending_acceptances: u64,
    pub legacy_transition_records: u64,
    pub legacy_intent_reservations: u64,
}
impl StorageBudget {
    pub fn commitment(&self, usage: &StorageUsage) -> Option<StorageAmounts> {
        StorageAmounts::from_usage(usage).checked_add(&self.reserved)
    }
    pub fn validate(&self, usage: &StorageUsage) -> Result<(), Problem> {
        usage.validate()?;
        self.quotas.validate()?;
        let valid = self.commitment(usage).is_some_and(|amounts| {
            amounts
                .values()
                .into_iter()
                .all(|value| value <= i64::MAX as u64)
        }) && self.revision <= i64::MAX as u64
            && self.reserved.event_bytes == 0
            && self.pending_acceptances <= 1
            && self.active_reservations <= usage.retained_jobs().unwrap_or(0)
            && self.legacy_transition_records <= usage.retained_jobs().unwrap_or(0)
            && self.legacy_intent_reservations <= usage.accepted_requests;
        if !valid {
            return Err(Problem::new(
                "invalid_storage_budget",
                "El presupuesto de almacenamiento no es coherente",
                "Vuelve a consultar el perfil; conserva las reservas y no reinicies una descarga a partir de esta lectura",
            ));
        }
        Ok(())
    }
    pub fn over_quota(&self, usage: &StorageUsage) -> Result<[bool; 4], Problem> {
        self.validate(usage)?;
        let commitment = self
            .commitment(usage)
            .expect("validated commitment")
            .values();
        let quotas = self.quotas.amounts().values();
        Ok(std::array::from_fn(|index| {
            commitment[index] > quotas[index]
        }))
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StorageUsage {
    /// Changes with charged SQL rows; independent of job/event/limits revisions.
    pub revision: u64,
    /// Original jobs.record bytes, including the '{}' of retired anchors.
    pub job_json_bytes: u64,
    /// Other charged metadata, including jobs.id but excluding the other pools.
    pub metadata_bytes: u64,
    /// All blocks and block_generations rows, including retained old generations.
    pub ledger_bytes: u64,
    /// Retained events: sequence integer and original serialized event.
    pub event_bytes: u64,
    pub job_anchors: u64,
    pub accepted_requests: u64,
    /// Retired receipts, not Cancelled/Completed jobs still retained as records.
    pub retired_jobs: u64,
    pub ledger_blocks: u64,
    pub ledger_generations: u64,
    pub events: u64,
}

impl StorageUsage {
    pub fn total_bytes(&self) -> Option<u64> {
        [
            self.job_json_bytes,
            self.metadata_bytes,
            self.ledger_bytes,
            self.event_bytes,
        ]
        .into_iter()
        .try_fold(0_u64, u64::checked_add)
    }

    pub fn retained_jobs(&self) -> Option<u64> {
        self.job_anchors.checked_sub(self.retired_jobs)
    }

    /// Structural validity is independent of quantity policy: an observation of
    /// an oversized legacy profile must not silently become a zero-sized one.
    pub fn validate(&self) -> Result<(), Problem> {
        let integers = [
            self.revision,
            self.job_json_bytes,
            self.metadata_bytes,
            self.ledger_bytes,
            self.event_bytes,
            self.job_anchors,
            self.accepted_requests,
            self.retired_jobs,
            self.ledger_blocks,
            self.ledger_generations,
            self.events,
        ];
        if integers.into_iter().any(|value| value > i64::MAX as u64)
            || self
                .total_bytes()
                .is_none_or(|total| total > i64::MAX as u64)
            || self.retained_jobs().is_none()
        {
            return Err(Problem::new(
                "invalid_storage_usage",
                "La contabilidad de almacenamiento no es coherente",
                "Vuelve a consultar el perfil; esta lectura no representa espacio libre en el disco",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotas_bound_each_pool_and_validate_over_quota_reservations_without_revoking_them() {
        for value in [65536, 1_099_511_627_776] {
            StorageQuotas {
                job_json_bytes: value,
                metadata_bytes: value,
                ledger_bytes: value,
                event_bytes: value,
            }
            .validate()
            .unwrap();
        }
        for value in [0, 65535, 1_099_511_627_777, u64::MAX] {
            assert!(
                StorageQuotas {
                    event_bytes: value,
                    ..Default::default()
                }
                .validate()
                .is_err()
            );
        }
        let usage = StorageUsage {
            job_json_bytes: 16384,
            job_anchors: 1,
            accepted_requests: 1,
            ..Default::default()
        };
        let budget = StorageBudget {
            quotas: StorageQuotas {
                job_json_bytes: 65536,
                ..Default::default()
            },
            reserved: StorageAmounts {
                job_json_bytes: 131072,
                ..Default::default()
            },
            active_reservations: 1,
            ..Default::default()
        };
        budget.validate(&usage).unwrap();
        assert_eq!(budget.commitment(&usage).unwrap().job_json_bytes, 147456);
        assert_eq!(
            budget.over_quota(&usage).unwrap(),
            [true, false, false, false]
        );
        assert_eq!(budget.reserved.job_json_bytes, 131072);
    }

    #[test]
    fn budget_rejects_overflow_or_impossible_credits_instead_of_fabricating_zero() {
        let usage = StorageUsage::default();
        let mut budget = StorageBudget::default();
        budget.reserved.job_json_bytes = u64::MAX;
        assert!(budget.validate(&usage).is_err());
        budget = StorageBudget::default();
        budget.pending_acceptances = 2;
        assert!(budget.validate(&usage).is_err());
        budget.pending_acceptances = 0;
        budget.reserved.event_bytes = 1;
        assert!(budget.validate(&usage).is_err());
        budget.reserved.event_bytes = 0;
        budget.legacy_intent_reservations = 1;
        assert!(budget.validate(&usage).is_err());
    }

    #[test]
    fn ipc_seventeen_requires_an_observed_budget_and_has_fixed_legacy_stop_read_headroom() {
        let mut value = serde_json::to_value(crate::Snapshot::default()).unwrap();
        value.as_object_mut().unwrap().remove("storage_budget");
        assert!(serde_json::from_value::<crate::Snapshot>(value).is_err());
        assert_eq!(MAX_LEGACY_RECORD_BYTES, 8 * 1024 * 1024 + 16384);
        assert_eq!(MAX_PRIVATE_PAGE_BYTES, MAX_LEGACY_RECORD_BYTES);
    }

    #[test]
    fn ipc_sixteen_requires_explicit_supported_metadata_limits() {
        let mut value = serde_json::to_value(crate::Snapshot::default()).unwrap();
        value.as_object_mut().unwrap().remove("metadata_limits");
        assert!(serde_json::from_value::<crate::Snapshot>(value).is_err());
        let mut limits = MetadataLimits::default();
        limits.validate().unwrap();
        limits.job_json_bytes += 1;
        assert_eq!(
            limits.validate().unwrap_err().code,
            "incompatible_metadata_limits"
        );
    }

    #[test]
    fn normal_problems_keep_the_old_json_and_abbreviated_diagnostics_are_explicit() {
        let mut problem = Problem::new("code", "message", "action");
        assert_eq!(
            serde_json::to_string(&problem).unwrap(),
            r#"{"code":"code","message":"message","action":"action"}"#
        );
        problem.abbreviated = true;
        assert!(problem.to_string().contains("registro privado se conserva"));
        assert!(
            serde_json::to_value(problem).unwrap()["abbreviated"]
                .as_bool()
                .unwrap()
        );
    }

    #[test]
    fn original_json_anchors_and_all_retained_ledger_generations_have_distinct_pools() {
        let usage = StorageUsage {
            job_json_bytes: 2002,
            metadata_bytes: 1719,
            ledger_bytes: 368,
            event_bytes: 713,
            job_anchors: 3,
            retired_jobs: 1,
            accepted_requests: 4,
            ledger_blocks: 2,
            ledger_generations: 2,
            events: 1,
            ..Default::default()
        };
        usage.validate().unwrap();
        assert_eq!(usage.total_bytes(), Some(4802));
        assert_eq!(usage.retained_jobs(), Some(2));
        let bytes = serde_json::to_vec(&usage).unwrap();
        assert_eq!(
            serde_json::from_slice::<StorageUsage>(&bytes).unwrap(),
            usage
        );
    }

    #[test]
    fn zero_revision_and_over_policy_observations_are_valid_without_claiming_a_quota() {
        StorageUsage::default().validate().unwrap();
        let usage = StorageUsage {
            job_anchors: 10001,
            retired_jobs: 1,
            accepted_requests: 11000,
            ledger_generations: 1,
            ..Default::default()
        };
        usage.validate().unwrap();
        assert_eq!(usage.retained_jobs(), Some(10000));
        // An empty generation aggregate may exist before its first block.
        assert_eq!(usage.ledger_blocks, 0);
    }

    #[test]
    fn invalid_arithmetic_or_receipts_are_rejected_instead_of_wrapping_or_saturating() {
        let mut usage = StorageUsage {
            retired_jobs: 1,
            ..Default::default()
        };
        assert_eq!(usage.retained_jobs(), None);
        assert_eq!(usage.validate().unwrap_err().code, "invalid_storage_usage");
        usage.retired_jobs = 0;
        usage.job_json_bytes = i64::MAX as u64;
        usage.validate().unwrap();
        usage.event_bytes = 1;
        assert!(usage.validate().is_err());
        usage.job_json_bytes = u64::MAX;
        assert_eq!(usage.total_bytes(), None);
        assert!(usage.validate().is_err());
        usage.job_json_bytes = 0;
        usage.event_bytes = 0;
        usage.revision = u64::MAX;
        assert!(usage.validate().is_err());
    }

    #[test]
    fn ipc_fifteen_requires_an_explicit_storage_observation_instead_of_an_invented_zero() {
        let mut encoded = serde_json::to_value(crate::Snapshot::default()).unwrap();
        assert!(serde_json::from_value::<crate::Snapshot>(encoded.clone()).is_ok());
        encoded.as_object_mut().unwrap().remove("storage");
        assert!(serde_json::from_value::<crate::Snapshot>(encoded).is_err());
    }
    #[test]
    fn ipc_nineteen_requires_all_quantity_fields_and_keeps_other_budgets() {
        let defaults = MetadataLimits::default();
        assert_eq!(
            (
                defaults.retained_jobs,
                defaults.job_anchors,
                defaults.accepted_requests
            ),
            (16384, 32768, 32768)
        );
        for field in ["retained_jobs", "job_anchors", "accepted_requests"] {
            let mut encoded = serde_json::to_value(crate::Snapshot::default()).unwrap();
            encoded["metadata_limits"]
                .as_object_mut()
                .unwrap()
                .remove(field);
            assert!(serde_json::from_value::<crate::Snapshot>(encoded).is_err());
        }
        assert_eq!(crate::catalog::MAX_JOB_PAGE, 32);
        assert_eq!(crate::catalog::MAX_HOT_JOBS, 128);
        assert_eq!(StorageQuotas::default().metadata_bytes, 256 * 1024 * 1024);
        assert_eq!(crate::options::MAX_PROFILE_HISTORY, 4096);
        assert_eq!(MAX_PRIVATE_PAGE_BYTES, 8 * 1024 * 1024 + 16384);
    }
}
