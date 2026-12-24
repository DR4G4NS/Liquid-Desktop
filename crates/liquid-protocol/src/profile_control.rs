//! Bounded profile-wide intent. Acceptance and completed write barriers differ.
use crate::{Command, Problem, Uuid};
use serde::{Deserialize, Serialize};

pub const MAX_PROFILE_COHORT: u16 = 64;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProfileControlPhase {
    #[default]
    Running,
    Pausing,
    Paused,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProfileControlAction {
    Pause,
    Continue,
}

/// Policy revision changes only for a new explicit request. Cohort progress
/// keeps that revision/epoch/request, so a Pausing ACK is not a Paused barrier.
/// Counters partition at most 64 targets; no public UUID list or full catalog.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileControl {
    pub revision: u64,
    pub epoch: u64,
    pub admission_paused: bool,
    pub phase: ProfileControlPhase,
    pub cohort_total: u16,
    /// Unsettled pause barriers, including publications already in progress.
    pub pending: u16,
    pub paused: u16,
    pub skipped: u16,
    pub continued: u16,
    pub request_id: Option<Uuid>,
    pub action: Option<ProfileControlAction>,
}

impl ProfileControl {
    pub fn validate(&self) -> Result<(), Problem> {
        let counters = [self.pending, self.paused, self.skipped, self.continued];
        let partition: u32 = counters.into_iter().map(u32::from).sum();
        let valid = self.revision <= i64::MAX as u64
            && self.epoch <= self.revision
            && self.cohort_total <= MAX_PROFILE_COHORT
            && counters.into_iter().all(|n| n <= MAX_PROFILE_COHORT)
            && partition == u32::from(self.cohort_total)
            && match self.phase {
                ProfileControlPhase::Running => {
                    !self.admission_paused && self.pending == 0 && self.paused == 0
                }
                ProfileControlPhase::Pausing => self.admission_paused && self.pending > 0,
                ProfileControlPhase::Paused => self.admission_paused && self.pending == 0,
            }
            && match (self.request_id, self.action) {
                (None, None) => self == &Self::default(),
                (Some(id), Some(ProfileControlAction::Pause)) => {
                    !id.is_nil()
                        && self.revision > 0
                        && self.epoch > 0
                        && self.continued == 0
                        && matches!(
                            self.phase,
                            ProfileControlPhase::Pausing | ProfileControlPhase::Paused
                        )
                }
                (Some(id), Some(ProfileControlAction::Continue)) => {
                    !id.is_nil() && self.revision > 0 && self.phase == ProfileControlPhase::Running
                }
                _ => false,
            };
        if valid {
            Ok(())
        } else {
            Err(Problem::new(
                "invalid_profile_control",
                "El control del perfil no es coherente",
                "Conserva la última observación válida y consulta el control del mismo perfil antes de reintentar",
            ))
        }
    }

    /// An authenticated explicit receipt must echo this exact nonce/action.
    /// Fresh acceptance advances policy once; replay may retain its revision.
    /// This does not assert that Pausing has completed its write barriers.
    pub fn matches_operation(
        &self,
        request_id: Uuid,
        action: ProfileControlAction,
        expected_revision: u64,
    ) -> bool {
        self.validate().is_ok()
            && !request_id.is_nil()
            && self.request_id == Some(request_id)
            && self.action == Some(action)
            && (expected_revision.checked_add(1) == Some(self.revision)
                || self.revision == expected_revision)
    }

    pub fn acknowledges(&self, command: &Command) -> bool {
        match command {
            Command::PauseProfile {
                request_id,
                expected_revision,
            } => {
                self.matches_operation(*request_id, ProfileControlAction::Pause, *expected_revision)
            }
            Command::ContinueProfile {
                request_id,
                expected_revision,
            } => self.matches_operation(
                *request_id,
                ProfileControlAction::Continue,
                *expected_revision,
            ),
            _ => false,
        }
    }

    pub fn barriers_complete(&self) -> bool {
        self.validate().is_ok() && self.phase != ProfileControlPhase::Pausing && self.pending == 0
    }

    /// One request captures a fixed cohort. Observations may settle barriers
    /// or relinquish resume provenance, but cannot recreate a pending barrier,
    /// remove a skipped member, or rewrite an atomic Continue receipt.
    pub fn validate_progress_from(&self, previous: &Self) -> Result<(), Problem> {
        self.validate()?;
        previous.validate()?;
        if !self.same_request(previous)
            || self.cohort_total != previous.cohort_total
            || self.pending > previous.pending
            || self.skipped < previous.skipped
            || (self.action == Some(ProfileControlAction::Continue) && self != previous)
        {
            return Err(Problem::new(
                "profile_control_progress_invalid",
                "El progreso del perfil contradice su última observación válida",
                "Conserva la misma solicitud y consulta el perfil; no se confirma la barrera con datos contradictorios",
            ));
        }
        Ok(())
    }

    /// Progress may change counts and phase within one policy revision.
    pub fn same_request(&self, other: &Self) -> bool {
        self.revision == other.revision
            && self.epoch == other.epoch
            && self.request_id == other.request_id
            && self.action == other.action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pausing() -> ProfileControl {
        ProfileControl {
            revision: 1,
            epoch: 1,
            admission_paused: true,
            phase: ProfileControlPhase::Pausing,
            cohort_total: 64,
            pending: 64,
            request_id: Some(Uuid::new_v4()),
            action: Some(ProfileControlAction::Pause),
            ..Default::default()
        }
    }

    #[test]
    fn fixed_cohort_progress_allows_individual_opt_out_but_rejects_contradictions() {
        let previous = ProfileControl {
            cohort_total: 3,
            pending: 1,
            paused: 1,
            skipped: 1,
            ..pausing()
        };
        previous.validate().unwrap();
        let mut smaller = previous.clone();
        smaller.cohort_total = 0;
        smaller.pending = 0;
        smaller.paused = 0;
        smaller.skipped = 0;
        smaller.phase = ProfileControlPhase::Paused;
        let mut more_pending = previous.clone();
        more_pending.pending = 2;
        more_pending.paused = 0;
        let mut fewer_skipped = previous.clone();
        fewer_skipped.skipped = 0;
        fewer_skipped.paused = 2;
        for value in [smaller, more_pending, fewer_skipped] {
            value.validate().unwrap();
            assert!(value.validate_progress_from(&previous).is_err());
        }
        let mut opted_out = previous.clone();
        opted_out.paused = 0;
        opted_out.skipped = 2;
        opted_out.validate_progress_from(&previous).unwrap();
        let mut settled = opted_out.clone();
        settled.pending = 0;
        settled.paused = 1;
        settled.phase = ProfileControlPhase::Paused;
        settled.validate_progress_from(&opted_out).unwrap();
        assert!(opted_out.validate_progress_from(&settled).is_err());
        let continued = ProfileControl {
            revision: 2,
            admission_paused: false,
            phase: ProfileControlPhase::Running,
            paused: 0,
            continued: 1,
            action: Some(ProfileControlAction::Continue),
            request_id: Some(Uuid::new_v4()),
            ..settled
        };
        continued.validate_progress_from(&continued).unwrap();
        let mut rewritten = continued.clone();
        rewritten.continued = 0;
        rewritten.skipped = 3;
        rewritten.validate().unwrap();
        assert!(rewritten.validate_progress_from(&continued).is_err());
    }

    #[test]
    fn required_snapshot_policy_and_bounded_partition_never_default_missing_state() {
        let mut encoded = serde_json::to_value(crate::Snapshot::default()).unwrap();
        encoded.as_object_mut().unwrap().remove("profile_control");
        assert!(serde_json::from_value::<crate::Snapshot>(encoded).is_err());
        ProfileControl::default().validate().unwrap();
        pausing().validate().unwrap();
        for mutation in 0..8 {
            let mut value = pausing();
            match mutation {
                0 => value.cohort_total = 65,
                1 => value.paused = 1,
                2 => value.admission_paused = false,
                3 => value.phase = ProfileControlPhase::Paused,
                4 => value.request_id = None,
                5 => value.action = None,
                6 => value.request_id = Some(Uuid::nil()),
                _ => value.epoch = 2,
            }
            assert!(value.validate().is_err(), "mutation {mutation}");
        }
    }

    #[test]
    fn exact_receipt_and_same_revision_progress_keep_ack_separate_from_barrier() {
        let value = pausing();
        let id = value.request_id.unwrap();
        assert!(value.matches_operation(id, ProfileControlAction::Pause, 0));
        assert!(value.matches_operation(id, ProfileControlAction::Pause, 1));
        assert!(!value.matches_operation(Uuid::new_v4(), ProfileControlAction::Pause, 0));
        assert!(!value.matches_operation(id, ProfileControlAction::Continue, 0));
        assert!(!value.matches_operation(id, ProfileControlAction::Pause, 2));
        assert!(!value.matches_operation(id, ProfileControlAction::Pause, u64::MAX));
        assert!(!value.barriers_complete());
        let mut done = value.clone();
        done.pending = 0;
        done.paused = 63;
        done.skipped = 1;
        done.phase = ProfileControlPhase::Paused;
        done.validate().unwrap();
        assert!(done.same_request(&value));
        assert!(done.barriers_complete());
        let continued = ProfileControl {
            revision: 2,
            admission_paused: false,
            phase: ProfileControlPhase::Running,
            paused: 0,
            continued: 63,
            action: Some(ProfileControlAction::Continue),
            request_id: Some(Uuid::new_v4()),
            ..done
        };
        continued.validate().unwrap();
        assert!(continued.barriers_complete());
    }
}
