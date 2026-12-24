//! Bounded weekly calendar values. The core provider validates named zones,
//! calendar conversions, tzdb provenance and the preview stamp's authenticity.
use crate::{Problem, Uuid};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// UTC milliseconds from 0001-01-01T00:00:00 through 9999-12-31T23:59:59.999.
pub const MIN_SCHEDULE_TIMESTAMP_MS: i64 = -62_135_596_800_000;
pub const MAX_SCHEDULE_TIMESTAMP_MS: i64 = 253_402_300_799_999;
pub const MAX_SCHEDULE_PREVIEW: usize = 4;
pub const MAX_SCHEDULE_WINDOWS: u16 = 65;
pub const MAX_SCHEDULE_ZONE_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GapPolicy {
    /// Omit the entire window if either local endpoint does not exist.
    SkipWindow,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FoldPolicy {
    Earlier,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MisfirePolicy {
    ReconcileLatest,
}

/// Days use Monday as bit0. End before start denotes the following civil day;
/// equal minutes are rejected, rather than implying a 24-hour window.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WeeklySchedule {
    pub days: u8,
    pub start_minute: u16,
    pub end_minute: u16,
    pub zone: String,
    pub gap: GapPolicy,
    pub fold: FoldPolicy,
    pub misfire: MisfirePolicy,
}

impl WeeklySchedule {
    /// Checks bounded IANA-name syntax only. Existence and canonicalization
    /// belong to the core's pinned timezone provider, never a filesystem path.
    pub fn validate_structural(&self) -> Result<(), Problem> {
        let valid_zone = !self.zone.is_empty()
            && self.zone.len() <= MAX_SCHEDULE_ZONE_BYTES
            && self.zone.is_ascii()
            && self.zone.split('/').all(|component| {
                component
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphabetic)
                    && component.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'+')
                    })
            });
        if self.days == 0
            || self.days & !0x7f != 0
            || self.start_minute >= 1440
            || self.end_minute >= 1440
            || self.start_minute == self.end_minute
            || !valid_zone
        {
            return Err(Problem::new(
                "invalid_schedule_spec",
                "El horario semanal contiene días, horas o una zona no válidos",
                "Elige días, dos horas distintas y un nombre IANA de hasta 64 bytes; el daemon comprobará la zona",
            ));
        }
        Ok(())
    }

    /// Version1 digest over the declared field order, including all policies.
    /// Call validate_structural before using a spec supplied by a client.
    pub fn digest(&self) -> String {
        let mut digest = Sha256::new();
        digest.update(b"liquid-weekly-schedule-v1\0");
        digest.update(serde_json::to_vec(self).expect("schedule scalar fields serialize"));
        digest
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleEdgeKind {
    Open,
    Close,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScheduleTransition {
    pub at_ms: i64,
    pub kind: ScheduleEdgeKind,
    /// Bounded presentation of the local time; not an independently parsed TZ.
    pub local: String,
    pub offset_seconds: i32,
}

impl ScheduleTransition {
    pub fn validate_structural(&self) -> Result<(), Problem> {
        if !timestamp_valid(self.at_ms)
            || !bounded_text(&self.local, 40)
            || !(-86_400..=86_400).contains(&self.offset_seconds)
        {
            return Err(Problem::new(
                "invalid_schedule_transition",
                "La transición del horario excede sus límites",
                "Actualiza la vista previa; conserva el borrador y no ejecutes efectos a partir de esta transición",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SchedulePosition {
    pub allowed: bool,
    pub last_transition: ScheduleTransition,
}

impl SchedulePosition {
    pub fn validate_structural(&self) -> Result<(), Problem> {
        self.last_transition.validate_structural()?;
        if self.allowed != (self.last_transition.kind == ScheduleEdgeKind::Open) {
            return Err(Problem::new(
                "invalid_schedule_position",
                "El estado del horario contradice su última transición",
                "Actualiza la vista previa; este estado no autoriza continuar el perfil",
            ));
        }
        Ok(())
    }
}

/// A calendar forecast, never an acknowledgement of transfer effects.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SchedulePreview {
    pub request_id: Uuid,
    pub spec: WeeklySchedule,
    pub spec_digest: String,
    pub tzdb_version: String,
    pub tzdb_sha256: String,
    pub computed_at_ms: i64,
    pub current: SchedulePosition,
    pub next: Vec<ScheduleTransition>,
    pub stamp: String,
    pub omitted_windows: u16,
}

impl SchedulePreview {
    pub fn matches(&self, request_id: Uuid, spec: &WeeklySchedule, limit: u8) -> bool {
        self.validate_structural().is_ok()
            && self.request_id == request_id
            && &self.spec == spec
            && usize::from(limit) == self.next.len()
            && (1..=4).contains(&limit)
    }
    /// Validates shape, bounds and chronology. The core alone proves the zone,
    /// omitted windows, latest civil edge and binding represented by stamp.
    pub fn validate_structural(&self) -> Result<(), Problem> {
        self.spec.validate_structural()?;
        self.current.validate_structural()?;
        let mut previous = self.computed_at_ms;
        let mut previous_kind = self.current.last_transition.kind;
        let ordered = !self.next.is_empty()
            && self.next.len() <= MAX_SCHEDULE_PREVIEW
            && self.next.iter().all(|transition| {
                let valid = transition.validate_structural().is_ok()
                    && transition.at_ms > previous
                    && transition.kind != previous_kind;
                previous = transition.at_ms;
                previous_kind = transition.kind;
                valid
            });
        if self.request_id.is_nil()
            || !timestamp_valid(self.computed_at_ms)
            || !hex64(&self.spec_digest)
            || self.spec_digest != self.spec.digest()
            || !bounded_text(&self.tzdb_version, 16)
            || !hex64(&self.tzdb_sha256)
            || !hex64(&self.stamp)
            || self.next.is_empty()
            || self.next.len() > MAX_SCHEDULE_PREVIEW
            || self.omitted_windows > MAX_SCHEDULE_WINDOWS
            || self.current.last_transition.at_ms > self.computed_at_ms
            || !ordered
        {
            return Err(Problem::new(
                "invalid_schedule_preview",
                "La vista previa del horario no es coherente con su solicitud y sus límites",
                "Conserva el horario y solicita una nueva vista previa al mismo daemon antes de activarlo",
            ));
        }
        Ok(())
    }
}

fn timestamp_valid(value: i64) -> bool {
    (MIN_SCHEDULE_TIMESTAMP_MS..=MAX_SCHEDULE_TIMESTAMP_MS).contains(&value)
}

fn bounded_text(value: &str, maximum: usize) -> bool {
    value.len() <= maximum && !value.trim().is_empty() && !value.chars().any(char::is_control)
}

fn hex64(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleAction {
    Save,
    Enable,
    Disable,
    Remove,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleChange {
    Save {
        spec: WeeklySchedule,
    },
    Enable {
        expected_profile_revision: u64,
        preview_stamp: String,
    },
    Disable,
    Remove,
}
impl ScheduleChange {
    pub fn action(&self) -> ScheduleAction {
        match self {
            Self::Save { .. } => ScheduleAction::Save,
            Self::Enable { .. } => ScheduleAction::Enable,
            Self::Disable => ScheduleAction::Disable,
            Self::Remove => ScheduleAction::Remove,
        }
    }
    pub fn validate_structural(&self) -> Result<(), Problem> {
        match self {
            Self::Save { spec } => spec.validate_structural(),
            Self::Enable {
                expected_profile_revision,
                preview_stamp,
            } if *expected_profile_revision > i64::MAX as u64 || !hex64(preview_stamp) => {
                Err(invalid_state())
            }
            _ => Ok(()),
        }
    }
    /// Versioned intent includes CAS revision and change; request nonce is separate.
    /// Validate client-supplied changes before calling this bounded digest.
    pub fn digest(&self, expected_revision: u64) -> String {
        let mut digest = Sha256::new();
        digest.update(b"liquid-schedule-change-v1\0");
        digest.update(
            serde_json::to_vec(&(expected_revision, self))
                .expect("schedule change scalar fields serialize"),
        );
        digest
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleResult {
    #[default]
    Idle,
    Saved,
    Disabled,
    Removed,
    Paused,
    Continued,
    SkippedManual,
    WaitingBarrier,
    DeferredQuota,
    ManualOverride,
    ClockBehind,
    NeedsReview,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SchedulePause {
    pub request_id: Uuid,
    pub profile_revision: u64,
    pub epoch: u64,
}
impl SchedulePause {
    /// Ownership includes unsettled writes; finishing a barrier does not change its identity.
    pub fn matches_profile(&self, profile: &crate::ProfileControl) -> bool {
        profile.admission_paused
            && profile.action == Some(crate::ProfileControlAction::Pause)
            && profile.request_id == Some(self.request_id)
            && profile.revision == self.profile_revision
            && profile.epoch == self.epoch
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScheduleRequest {
    pub request_id: Uuid,
    pub action: ScheduleAction,
    pub expected_revision: u64,
    pub intent_digest: String,
}

/// Policy revision identifies explicit mutations. Runtime progress never changes
/// spec/enabled/tzdb/last_request within that revision; no wall clock is read.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScheduleState {
    pub revision: u64,
    pub spec: Option<WeeklySchedule>,
    pub enabled: bool,
    pub tzdb_version: String,
    pub tzdb_sha256: String,
    pub watermark: Option<ScheduleTransition>,
    pub owned_pause: Option<SchedulePause>,
    pub override_until_ms: Option<i64>,
    pub last_result: ScheduleResult,
    pub last_request: Option<ScheduleRequest>,
    pub last_effect_request_id: Option<Uuid>,
}
impl ScheduleState {
    /// Whether a manual pause can take over an observed, settled scheduled pause.
    /// Merely seeing a paused profile does not establish automatic ownership.
    pub fn owns_profile_pause(&self, control: &crate::ProfileControl) -> bool {
        self.enabled
            && self.validate_structural().is_ok()
            && control.validate().is_ok()
            && control.phase == crate::ProfileControlPhase::Paused
            && self
                .owned_pause
                .as_ref()
                .is_some_and(|owner| owner.matches_profile(control))
    }

    pub fn validate_structural(&self) -> Result<(), Problem> {
        if self.revision == 0 {
            return if self == &Self::default() {
                Ok(())
            } else {
                Err(invalid_state())
            };
        }
        if self.revision > i64::MAX as u64 {
            return Err(invalid_state());
        }
        if let Some(spec) = &self.spec {
            spec.validate_structural()?;
        }
        let has_tzdb = bounded_text(&self.tzdb_version, 16) && hex64(&self.tzdb_sha256);
        if ((!self.tzdb_version.is_empty() || !self.tzdb_sha256.is_empty() || self.spec.is_some())
            && !has_tzdb)
            || (self.enabled && (self.spec.is_none() || self.watermark.is_none()))
            || self
                .override_until_ms
                .is_some_and(|value| !timestamp_valid(value))
            || self
                .last_effect_request_id
                .is_some_and(|value| value.is_nil())
        {
            return Err(invalid_state());
        }
        if let Some(edge) = &self.watermark {
            edge.validate_structural()?;
        }
        if let Some(owner) = &self.owned_pause
            && (!self.enabled
                || owner.request_id.is_nil()
                || owner.profile_revision == 0
                || owner.profile_revision > i64::MAX as u64
                || owner.epoch == 0
                || owner.epoch > owner.profile_revision
                || self.last_effect_request_id != Some(owner.request_id)
                || self.override_until_ms.is_some())
        {
            return Err(invalid_state());
        }
        let Some(request) = &self.last_request else {
            return Err(invalid_state());
        };
        if request.request_id.is_nil()
            || request.expected_revision > i64::MAX as u64
            || request.expected_revision.checked_add(1) != Some(self.revision)
            || !hex64(&request.intent_digest)
        {
            return Err(invalid_state());
        }
        Ok(())
    }
    pub fn same_policy(&self, previous: &Self) -> bool {
        self.revision == previous.revision
            && self.spec == previous.spec
            && self.enabled == previous.enabled
            && self.tzdb_version == previous.tzdb_version
            && self.tzdb_sha256 == previous.tzdb_sha256
            && self.last_request == previous.last_request
    }
    pub fn validate_progress_from(&self, previous: &Self) -> Result<(), Problem> {
        self.validate_structural()?;
        previous.validate_structural()?;
        let regresses = match (&previous.watermark, &self.watermark) {
            (Some(_), None) => true,
            (Some(before), Some(after)) => {
                after.at_ms < before.at_ms || (after.at_ms == before.at_ms && after != before)
            }
            _ => false,
        };
        if !self.same_policy(previous) || regresses {
            return Err(invalid_state());
        }
        Ok(())
    }
    pub fn acknowledges(&self, command: &crate::Command) -> bool {
        let crate::Command::UpdateSchedule {
            request_id,
            expected_revision,
            change,
        } = command
        else {
            return false;
        };
        self.matches_update(*request_id, *expected_revision, change)
    }
    pub fn matches_update(
        &self,
        request_id: Uuid,
        expected_revision: u64,
        change: &ScheduleChange,
    ) -> bool {
        let applied = match change {
            ScheduleChange::Save { spec } => self.spec.as_ref() == Some(spec) && !self.enabled,
            ScheduleChange::Enable { .. } => self.enabled && self.spec.is_some(),
            ScheduleChange::Disable => !self.enabled,
            ScheduleChange::Remove => self.spec.is_none() && !self.enabled,
        };
        applied
            && self.validate_structural().is_ok()
            && change.validate_structural().is_ok()
            && self.last_request.as_ref().is_some_and(|request| {
                request.request_id == request_id
                    && request.action == change.action()
                    && request.expected_revision == expected_revision
                    && expected_revision.checked_add(1) == Some(self.revision)
                    && request.intent_digest == change.digest(expected_revision)
            })
    }
    pub fn waiting_barrier(&self) -> bool {
        self.last_result == ScheduleResult::WaitingBarrier
    }
}

fn invalid_state() -> Problem {
    Problem::new(
        "invalid_schedule_state",
        "El horario o su recibo no es coherente",
        "Conserva el borrador y la solicitud; consulta el mismo perfil antes de repetir una operación",
    )
}

pub fn parse_schedule_hhmm(value: &str) -> Result<u16, Problem> {
    let bytes = value.as_bytes();
    if bytes.len() == 5
        && bytes[2] == b':'
        && [bytes[0], bytes[1], bytes[3], bytes[4]]
            .iter()
            .all(u8::is_ascii_digit)
    {
        let hour = u16::from(bytes[0] - b'0') * 10 + u16::from(bytes[1] - b'0');
        let minute = u16::from(bytes[3] - b'0') * 10 + u16::from(bytes[4] - b'0');
        if hour < 24 && minute < 60 {
            return Ok(hour * 60 + minute);
        }
    }
    Err(Problem::new(
        "invalid_schedule_time",
        "La hora debe usar HH:MM",
        "Usa una hora de 00:00 a 23:59, con dos dígitos por campo",
    ))
}

/// Invalid minute values are explicitly unavailable, never wrapped into a day.
pub fn format_schedule_hhmm(value: u16) -> String {
    if value >= 1440 {
        return "--:--".into();
    }
    format!("{:02}:{:02}", value / 60, value % 60)
}

pub fn format_schedule_timestamp_ms(value: i64) -> Result<String, Problem> {
    if !timestamp_valid(value) {
        return Err(invalid_state());
    }
    let value = time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(value) * 1_000_000)
        .map_err(|_| invalid_state())?;
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        value.year(),
        value.month() as u8,
        value.day(),
        value.hour(),
        value.minute(),
        value.second(),
        value.millisecond()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> WeeklySchedule {
        WeeklySchedule {
            days: 31,
            start_minute: 540,
            end_minute: 1080,
            zone: "America/Mexico_City".into(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        }
    }
    fn transition(at_ms: i64, kind: ScheduleEdgeKind) -> ScheduleTransition {
        ScheduleTransition {
            at_ms,
            kind,
            local: "2026-10-31T09:00:00".into(),
            offset_seconds: -21600,
        }
    }
    fn preview() -> SchedulePreview {
        let spec = spec();
        SchedulePreview {
            request_id: Uuid::new_v4(),
            spec_digest: spec.digest(),
            spec,
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            computed_at_ms: 0,
            current: SchedulePosition {
                allowed: true,
                last_transition: transition(-1, ScheduleEdgeKind::Open),
            },
            next: vec![transition(1, ScheduleEdgeKind::Close)],
            stamp: "b".repeat(64),
            omitted_windows: 0,
        }
    }

    fn saved_state() -> (ScheduleState, crate::Command) {
        let change = ScheduleChange::Save { spec: spec() };
        let request_id = Uuid::new_v4();
        let command = crate::Command::UpdateSchedule {
            request_id,
            expected_revision: 0,
            change: change.clone(),
        };
        let state = ScheduleState {
            revision: 1,
            spec: Some(spec()),
            enabled: false,
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            last_result: ScheduleResult::Saved,
            last_request: Some(ScheduleRequest {
                request_id,
                action: change.action(),
                expected_revision: 0,
                intent_digest: change.digest(0),
            }),
            ..Default::default()
        };
        (state, command)
    }

    #[test]
    fn schedule_state_requires_a_receipt_and_preserves_policy_during_runtime_progress() {
        ScheduleState::default().validate_structural().unwrap();
        let (state, command) = saved_state();
        state.validate_structural().unwrap();
        assert!(state.acknowledges(&command));
        let mut progressed = state.clone();
        progressed.last_result = ScheduleResult::NeedsReview;
        progressed.override_until_ms = Some(0);
        progressed.validate_progress_from(&state).unwrap();
        for mutation in 0..10 {
            let mut value = state.clone();
            match mutation {
                0 => value.last_request = None,
                1 => value.last_request.as_mut().unwrap().request_id = Uuid::nil(),
                2 => value.last_request.as_mut().unwrap().expected_revision = 1,
                3 => value.last_request.as_mut().unwrap().intent_digest = "A".repeat(64),
                4 => value.tzdb_sha256.clear(),
                5 => value.enabled = true,
                6 => {
                    value.owned_pause = Some(SchedulePause {
                        request_id: Uuid::new_v4(),
                        profile_revision: 1,
                        epoch: 1,
                    })
                }
                7 => value.override_until_ms = Some(i64::MAX),
                8 => value.last_effect_request_id = Some(Uuid::nil()),
                _ => value.revision = 0,
            }
            assert!(value.validate_structural().is_err(), "mutation {mutation}");
        }
        let mut changed = state.clone();
        changed.spec.as_mut().unwrap().days = 127;
        changed.validate_structural().unwrap();
        assert!(changed.validate_progress_from(&state).is_err());
        let mut changed = state.clone();
        changed.tzdb_version = "2026g".into();
        assert!(changed.validate_progress_from(&state).is_err());
        let mut changed = state.clone();
        changed.last_request.as_mut().unwrap().request_id = Uuid::new_v4();
        assert!(!changed.acknowledges(&command));
        assert!(changed.validate_progress_from(&state).is_err());
        let mut encoded = serde_json::to_value(crate::Snapshot::default()).unwrap();
        encoded.as_object_mut().unwrap().remove("schedule");
        assert!(serde_json::from_value::<crate::Snapshot>(encoded).is_err());
    }

    #[test]
    fn a_runtime_observation_cannot_replay_an_earlier_civil_edge() {
        let (mut state, _) = saved_state();
        state.watermark = Some(transition(10, ScheduleEdgeKind::Close));
        state.validate_structural().unwrap();
        let mut forward = state.clone();
        forward.watermark = Some(transition(20, ScheduleEdgeKind::Open));
        forward.validate_progress_from(&state).unwrap();
        for edge in [
            None,
            Some(transition(9, ScheduleEdgeKind::Open)),
            Some(transition(10, ScheduleEdgeKind::Open)),
        ] {
            let mut older = state.clone();
            older.watermark = edge;
            assert!(older.validate_progress_from(&state).is_err());
        }
    }

    #[test]
    fn schedule_mutation_digest_binds_change_and_revision_but_nonce_is_separate() {
        let (state, command) = saved_state();
        let crate::Command::UpdateSchedule { change, .. } = &command else {
            unreachable!()
        };
        assert_ne!(change.digest(0), change.digest(1));
        assert_ne!(change.digest(0), ScheduleChange::Disable.digest(0));
        assert!(hex64(&change.digest(0)));
        let replay = command.clone();
        assert!(state.acknowledges(&replay));
        let crate::Command::UpdateSchedule { request_id, .. } = &command else {
            unreachable!()
        };
        assert!(!state.acknowledges(&crate::Command::UpdateSchedule {
            request_id: *request_id,
            expected_revision: 1,
            change: change.clone()
        }));
        assert!(
            ScheduleChange::Enable {
                expected_profile_revision: 0,
                preview_stamp: "a".repeat(64)
            }
            .validate_structural()
            .is_ok()
        );
        assert!(
            ScheduleChange::Enable {
                expected_profile_revision: u64::MAX,
                preview_stamp: "a".repeat(64)
            }
            .validate_structural()
            .is_err()
        );
        assert!(
            ScheduleChange::Enable {
                expected_profile_revision: 0,
                preview_stamp: "A".repeat(64)
            }
            .validate_structural()
            .is_err()
        );
    }

    #[test]
    fn shared_calendar_text_helpers_are_strict_and_utc_formats_are_bounded() {
        for (text, minute) in [("00:00", 0), ("09:05", 545), ("23:59", 1439)] {
            assert_eq!(parse_schedule_hhmm(text).unwrap(), minute);
            assert_eq!(format_schedule_hhmm(minute), text);
        }
        for text in [
            "9:05",
            "09:5",
            "24:00",
            "23:60",
            " 09:05",
            "09:05\n",
            "０９:０５",
        ] {
            assert!(parse_schedule_hhmm(text).is_err());
        }
        assert_eq!(format_schedule_hhmm(1440), "--:--");
        assert_eq!(
            format_schedule_timestamp_ms(0).unwrap(),
            "1970-01-01T00:00:00.000Z"
        );
        assert_eq!(
            format_schedule_timestamp_ms(-1).unwrap(),
            "1969-12-31T23:59:59.999Z"
        );
        assert_eq!(
            format_schedule_timestamp_ms(MIN_SCHEDULE_TIMESTAMP_MS).unwrap(),
            "0001-01-01T00:00:00.000Z"
        );
        assert_eq!(
            format_schedule_timestamp_ms(MAX_SCHEDULE_TIMESTAMP_MS).unwrap(),
            "9999-12-31T23:59:59.999Z"
        );
        assert!(format_schedule_timestamp_ms(i64::MIN).is_err());
        assert!(format_schedule_timestamp_ms(i64::MAX).is_err());
    }

    #[test]
    fn required_policies_serialize_explicitly_and_digest_uses_fixed_v1_field_order() {
        let spec = spec();
        let encoded = serde_json::to_string(&spec).unwrap();
        assert_eq!(
            encoded,
            r#"{"days":31,"start_minute":540,"end_minute":1080,"zone":"America/Mexico_City","gap":"skip_window","fold":"earlier","misfire":"reconcile_latest"}"#
        );
        assert_eq!(
            serde_json::from_str::<WeeklySchedule>(&encoded).unwrap(),
            spec
        );
        assert!(hex64(&spec.digest()));
        // Independently frozen from the literal JSON above and the versioned
        // prefix using .NET SHA256, not generated by WeeklySchedule::digest.
        assert_eq!(
            spec.digest(),
            "4df1fce855c48b48d41abca145869843caac45461d780ab6d6462d5f9cd14ec0"
        );
        let mut changed = spec.clone();
        changed.days = 127;
        assert_ne!(spec.digest(), changed.digest());
        let mut value = serde_json::to_value(&spec).unwrap();
        value.as_object_mut().unwrap().remove("gap");
        assert!(serde_json::from_value::<WeeklySchedule>(value).is_err());
        let mut value = serde_json::to_value(&spec).unwrap();
        value["gap"] = serde_json::json!("skip_edge");
        assert!(serde_json::from_value::<WeeklySchedule>(value).is_err());
    }

    #[test]
    fn spec_bounds_accept_overnight_and_alias_syntax_but_never_paths_or_unicode_zones() {
        for zone in ["UTC", "Etc/GMT+5", "America/Argentina/Buenos_Aires", "A"] {
            let mut value = spec();
            value.zone = zone.into();
            value.start_minute = 1439;
            value.end_minute = 0;
            value.validate_structural().unwrap();
        }
        for zone in [
            "",
            "/UTC",
            "America//Havana",
            "America/Havana/",
            "../UTC",
            "Etc/..",
            "C:/UTC",
            "C:\\UTC",
            "./UTC",
            "America/México",
            "UTC\n",
            "UTC\0",
        ] {
            let mut value = spec();
            value.zone = zone.into();
            assert!(value.validate_structural().is_err(), "zone {zone:?}");
        }
        let mut boundary = spec();
        boundary.zone = "A".repeat(64);
        boundary.validate_structural().unwrap();
        boundary.zone.push('A');
        assert!(boundary.validate_structural().is_err());
        for mutation in 0..5 {
            let mut value = spec();
            match mutation {
                0 => value.days = 0,
                1 => value.days = 128,
                2 => value.start_minute = 1440,
                3 => value.end_minute = 1440,
                _ => value.end_minute = value.start_minute,
            }
            assert!(value.validate_structural().is_err());
        }
    }

    #[test]
    fn transition_checks_utc_endpoints_offsets_and_text_bytes_without_parsing_local_calendar() {
        let mut value = transition(MIN_SCHEDULE_TIMESTAMP_MS, ScheduleEdgeKind::Open);
        value.offset_seconds = -86400;
        value.local = "é".repeat(20);
        value.validate_structural().unwrap();
        value.at_ms = MAX_SCHEDULE_TIMESTAMP_MS;
        value.offset_seconds = 86400;
        value.validate_structural().unwrap();
        for mutation in 0..7 {
            let mut invalid = value.clone();
            match mutation {
                0 => invalid.at_ms = MIN_SCHEDULE_TIMESTAMP_MS - 1,
                1 => invalid.at_ms = MAX_SCHEDULE_TIMESTAMP_MS + 1,
                2 => invalid.offset_seconds = -86401,
                3 => invalid.offset_seconds = 86401,
                4 => invalid.offset_seconds = i32::MIN,
                5 => invalid.local.push('x'),
                _ => invalid.local = "UTC\u{1b}[2J".into(),
            }
            assert!(
                invalid.validate_structural().is_err(),
                "mutation {mutation}"
            );
        }
    }

    #[test]
    fn preview_correlates_spec_and_bounds_forecasts_without_treating_them_as_effects() {
        let original = preview();
        original.validate_structural().unwrap();
        assert_eq!(
            serde_json::from_str::<SchedulePreview>(&serde_json::to_string(&original).unwrap())
                .unwrap(),
            original
        );
        for mutation in 0..14 {
            let mut value = original.clone();
            match mutation {
                0 => value.request_id = Uuid::nil(),
                1 => value.spec.days = 127,
                2 => value.spec_digest = "a".repeat(64),
                3 => value.tzdb_sha256 = "A".repeat(64),
                4 => value.stamp = "0".repeat(63),
                5 => value.tzdb_version = "x".repeat(17),
                6 => value.tzdb_version.clear(),
                7 => value.next.clear(),
                8 => value.next = vec![transition(1, ScheduleEdgeKind::Close); 5],
                9 => value.next[0].at_ms = 0,
                10 => value.current.last_transition.at_ms = 1,
                11 => value.current.allowed = false,
                12 => value.omitted_windows = 66,
                _ => value.computed_at_ms = i64::MIN,
            }
            assert!(value.validate_structural().is_err(), "mutation {mutation}");
        }
        let mut ordered = original;
        ordered.next = (1..=4)
            .map(|at| {
                transition(
                    at,
                    if at % 2 == 0 {
                        ScheduleEdgeKind::Open
                    } else {
                        ScheduleEdgeKind::Close
                    },
                )
            })
            .collect();
        ordered.omitted_windows = 65;
        ordered.validate_structural().unwrap();
        ordered.next.swap(1, 2);
        assert!(ordered.validate_structural().is_err());
        ordered.next.swap(1, 2);
        ordered.next[1].at_ms = ordered.next[0].at_ms;
        assert!(ordered.validate_structural().is_err());
    }

    #[test]
    fn effective_preview_edges_alternate_from_the_current_position() {
        let mut value = preview();
        value.next.push(transition(2, ScheduleEdgeKind::Open));
        value.validate_structural().unwrap();
        let mut same_as_current = value.clone();
        same_as_current.next[0].kind = ScheduleEdgeKind::Open;
        assert!(same_as_current.validate_structural().is_err());
        let mut repeated_neighbor = value;
        repeated_neighbor.next[1].kind = ScheduleEdgeKind::Close;
        assert!(repeated_neighbor.validate_structural().is_err());
    }
}
