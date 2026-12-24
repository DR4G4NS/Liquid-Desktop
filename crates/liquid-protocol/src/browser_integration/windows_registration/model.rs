use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::browser_integration::{ArtifactState, InstallPhase};

pub(super) fn compatible_view<T: Eq>(
    value: Option<&T>,
    owner: Option<&T>,
    value32: Option<&T>,
    owner32: Option<&T>,
) -> bool {
    (value32.is_none() && owner32.is_none()) || (value32 == value && owner32 == owner)
}

pub(super) fn can_apply(phase: InstallPhase, same_intent: bool) -> bool {
    phase == InstallPhase::Absent || phase == InstallPhase::Partial && same_intent
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum Phase {
    Preparing,
    Installed,
    Removing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FileId {
    pub volume: u32,
    pub number: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Stage {
    pub nonce: Uuid,
    pub file: FileId,
}

/// An equal string in another installation's registry key never grants ownership.
/// The caller reads both values in one registry transaction.
pub(super) fn pair_state<T: Eq>(
    value: Option<&T>,
    marker: Option<&T>,
    expected: &T,
    owner: Option<&T>,
) -> ArtifactState {
    use ArtifactState::*;
    match (value, marker, owner) {
        (None, None, _) => Missing,
        (v, Some(tag), Some(ours)) if tag == ours => match v {
            None => Missing,
            Some(actual) if actual == expected => Owned,
            Some(_) => Modified,
        },
        _ => Foreign,
    }
}

pub(super) fn file_state(
    actual: Option<(FileId, bool)>,
    expected: Option<FileId>,
) -> ArtifactState {
    use ArtifactState::*;
    match actual {
        None => Missing,
        Some((id, matches)) if Some(id) == expected => {
            if matches {
                Owned
            } else {
                Modified
            }
        }
        Some(_) => Foreign,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ArtifactState::*;
    #[test]
    fn a_review_can_repair_only_its_own_incomplete_intent() {
        use InstallPhase::*;
        assert!(can_apply(Absent, false));
        assert!(can_apply(Partial, true));
        assert!(!can_apply(Partial, false));
        for phase in [Installed, Conflict, Removing, Unsupported] {
            assert!(!can_apply(phase, true));
        }
    }
    #[test]
    fn shared_registry_view_is_distinct_from_a_shadowing_installation() {
        assert!(compatible_view(Some(&1), Some(&2), Some(&1), Some(&2)));
        assert!(compatible_view(Some(&1), Some(&2), None, None));
        assert!(!compatible_view(Some(&1), Some(&2), Some(&1), None));
        assert!(!compatible_view(Some(&1), Some(&2), Some(&3), Some(&2)));
        assert!(!compatible_view(None, None, Some(&1), None));
    }
    #[test]
    fn journal_requires_both_ownership_and_content() {
        assert_eq!(pair_state(Some(&1), None, &1, Some(&2)), Foreign);
        assert_eq!(pair_state(Some(&1), Some(&2), &1, None), Foreign);
        assert_eq!(pair_state(None, Some(&2), &1, Some(&2)), Missing);
        assert_eq!(pair_state(Some(&3), Some(&2), &1, Some(&2)), Modified);
        assert_eq!(pair_state(Some(&1), Some(&2), &1, Some(&2)), Owned);
        assert_eq!(pair_state::<i32>(None, None, &1, None), Missing);
        let original = FileId {
            volume: 12,
            number: 3,
        };
        let replacement = FileId {
            volume: 12,
            number: 4,
        };
        assert_eq!(file_state(Some((original, true)), Some(original)), Owned);
        assert_eq!(
            file_state(Some((original, false)), Some(original)),
            Modified
        );
        assert_eq!(
            file_state(Some((replacement, true)), Some(original)),
            Foreign
        );
        assert_eq!(file_state(Some((original, true)), None), Foreign);
    }
}
