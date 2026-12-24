//! Local form/receipt state; all civil-time decisions come from the daemon.
use liquid_protocol::{
    Command, FoldPolicy, GapPolicy, MisfirePolicy, ScheduleChange, SchedulePreview, ScheduleState,
    Uuid, WeeklySchedule,
    client::ClientView,
    controls::{ControlFailure, ControlPhase},
    format_schedule_hhmm, parse_schedule_hhmm,
    schedule_client::PendingScheduleUpdate,
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Days,
    Start,
    End,
    Zone,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub days: u8,
    pub start: String,
    pub end: String,
    pub zone: String,
}
impl Default for Draft {
    fn default() -> Self {
        Self {
            days: 31,
            start: "09:00".into(),
            end: "18:00".into(),
            zone: "UTC".into(),
        }
    }
}
impl Draft {
    pub fn from_spec(spec: &WeeklySchedule) -> Self {
        Self {
            days: spec.days,
            start: format_schedule_hhmm(spec.start_minute),
            end: format_schedule_hhmm(spec.end_minute),
            zone: spec.zone.clone(),
        }
    }
    pub fn spec(&self) -> Result<WeeklySchedule, Field> {
        if self.days == 0 || self.days > 127 {
            return Err(Field::Days);
        }
        let start_minute = parse_schedule_hhmm(&self.start).map_err(|_| Field::Start)?;
        let end_minute = parse_schedule_hhmm(&self.end).map_err(|_| Field::End)?;
        if start_minute == end_minute {
            return Err(Field::End);
        }
        let spec = WeeklySchedule {
            days: self.days,
            start_minute,
            end_minute,
            zone: self.zone.clone(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        };
        spec.validate_structural().map_err(|_| Field::Zone)?;
        Ok(spec)
    }
}
struct PreviewRequest {
    request_id: Uuid,
    spec: WeeklySchedule,
    revision: u64,
    profile_revision: u64,
    watermark: Option<liquid_protocol::ScheduleTransition>,
    after: Option<u64>,
    started: Instant,
}
pub struct PreviewLease {
    pub value: SchedulePreview,
    revision: u64,
    profile_revision: u64,
    watermark: Option<liquid_protocol::ScheduleTransition>,
    started: Instant,
}

/// Presentation chooses the language at render time. Daemon codes and local
/// validation categories survive refreshes without parsing diagnostic text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelError {
    Failure(ControlFailure),
    PreviewChanged,
    ReadTimedOut,
}

#[derive(Default)]
pub struct Model {
    pub draft: Draft,
    pub dirty: bool,
    pub observed: Option<ScheduleState>,
    pub base_revision: Option<u64>,
    pub preview: Option<PreviewLease>,
    pub showing_preview: bool,
    pub pending: Option<PendingScheduleUpdate>,
    pub error: Option<ModelError>,
    pub invalid_field: Option<Field>,
    pub notice: Option<&'static str>,
    connected: bool,
    current: bool,
    profile_revision: Option<u64>,
    dispatching: bool,
    read_after: Option<(u64, Instant)>,
    preview_request: Option<PreviewRequest>,
    last_preview_usable: bool,
    handled_update: Option<Uuid>,
}
impl Model {
    pub fn edit(&mut self, draft: Draft) {
        if self.draft != draft {
            self.draft = draft;
            self.dirty = true;
            self.preview = None;
            self.invalid_field = None;
            self.error = None;
            self.notice = None;
        }
    }
    pub fn operation_pending(&self) -> bool {
        self.dispatching
            || self.read_after.is_some()
            || self.preview_request.is_some()
            || self
                .pending
                .as_ref()
                .is_some_and(|value| value.is_waiting())
    }
    pub fn mutation_blocked(&self) -> bool {
        self.operation_pending()
            || self
                .pending
                .as_ref()
                .is_some_and(|value| !value.is_finished())
    }
    pub fn current(&self) -> bool {
        self.current
    }
    pub fn can_read(&self) -> bool {
        self.connected
            && !self.dispatching
            && self.read_after.is_none()
            && self.preview_request.is_none()
    }
    pub fn stale_revision(&self) -> bool {
        self.observed
            .as_ref()
            .is_none_or(|value| Some(value.revision) != self.base_revision)
    }
    pub fn preview_usable(&self, now: Instant) -> bool {
        let Some(lease) = &self.preview else {
            return false;
        };
        let until_edge = lease.value.next.first().map_or(0, |edge| {
            edge.at_ms.saturating_sub(lease.value.computed_at_ms)
        });
        let valid_for = Duration::from_millis(u64::try_from(until_edge).unwrap_or(0))
            .min(Duration::from_secs(30));
        self.current
            && now.saturating_duration_since(lease.started) < valid_for
            && self.base_revision == Some(lease.revision)
            && self.profile_revision == Some(lease.profile_revision)
            && self.observed.as_ref().is_some_and(|state| {
                state.revision == lease.revision && state.watermark == lease.watermark
            })
            && self.draft.spec().is_ok_and(|spec| spec == lease.value.spec)
    }
    pub fn enable_change(&self, now: Instant) -> Option<ScheduleChange> {
        if self.mutation_blocked() || !self.preview_usable(now) {
            return None;
        }
        let lease = self.preview.as_ref()?;
        let state = self.observed.as_ref()?;
        (state.spec.as_ref() == Some(&lease.value.spec)
            && state.tzdb_sha256 == lease.value.tzdb_sha256
            && state.tzdb_version == lease.value.tzdb_version)
            .then(|| ScheduleChange::Enable {
                expected_profile_revision: lease.profile_revision,
                preview_stamp: lease.value.stamp.clone(),
            })
    }
    pub fn read(&mut self) -> Option<Command> {
        if !self.can_read() {
            return None;
        }
        self.dispatching = true;
        self.error = None;
        Some(Command::GetSchedule)
    }
    pub fn request_preview(&mut self, now: Instant) -> Option<Command> {
        if !self.can_read() || self.mutation_blocked() || !self.current || self.stale_revision() {
            return None;
        }
        let spec = match self.draft.spec() {
            Ok(value) => value,
            Err(field) => {
                self.invalid_field = Some(field);
                return None;
            }
        };
        let (Some(revision), Some(profile_revision)) = (self.base_revision, self.profile_revision)
        else {
            return None;
        };
        let request_id = Uuid::new_v4();
        self.preview = None;
        self.error = None;
        self.invalid_field = None;
        self.showing_preview = true;
        self.dispatching = true;
        self.preview_request = Some(PreviewRequest {
            request_id,
            spec: spec.clone(),
            revision,
            profile_revision,
            watermark: self
                .observed
                .as_ref()
                .and_then(|state| state.watermark.clone()),
            after: None,
            started: now,
        });
        Some(Command::PreviewSchedule {
            request_id,
            spec,
            limit: 4,
        })
    }
    pub fn change(&mut self, change: ScheduleChange) -> Option<Command> {
        if !self.current || self.mutation_blocked() || self.stale_revision() {
            return None;
        }
        if change.validate_structural().is_err() {
            return None;
        }
        match &change {
            ScheduleChange::Save { spec } if self.draft.spec().as_ref() != Ok(spec) => return None,
            ScheduleChange::Enable { .. }
                if self.enable_change(Instant::now()).as_ref() != Some(&change) =>
            {
                return None;
            }
            ScheduleChange::Disable | ScheduleChange::Remove
                if self
                    .observed
                    .as_ref()
                    .is_none_or(|state| state.spec.is_none()) =>
            {
                return None;
            }
            _ => {}
        }
        let expected_revision = self.base_revision?;
        self.dispatching = true;
        if !matches!(change, ScheduleChange::Enable { .. }) {
            self.preview = None;
        }
        self.error = None;
        self.notice = None;
        Some(Command::UpdateSchedule {
            request_id: Uuid::new_v4(),
            expected_revision,
            change,
        })
    }
    pub fn queued(&mut self, command: &Command, after: u64) {
        self.dispatching = false;
        match command {
            Command::GetSchedule => self.read_after = Some((after, Instant::now())),
            Command::PreviewSchedule { request_id, .. } => {
                if let Some(request) = &mut self.preview_request
                    && request.request_id == *request_id
                {
                    request.after = Some(after);
                }
            }
            Command::UpdateSchedule { .. } => {
                self.pending = PendingScheduleUpdate::new(command, after)
            }
            _ => {}
        }
    }
    pub fn failed(&mut self, command: &Command, error: String) {
        self.dispatching = false;
        self.error = Some(ModelError::Failure(ControlFailure::local(error, false)));
        if matches!(command, Command::PreviewSchedule { .. }) {
            self.preview_request = None;
        }
        if matches!(command, Command::GetSchedule) {
            self.read_after = None;
        }
    }
    pub fn reconnected(&mut self) {
        self.connected = false;
        self.current = false;
        self.preview = None;
        self.preview_request = None;
        self.read_after = None;
        self.dispatching = false;
        if let Some(pending) = &mut self.pending
            && !pending.is_finished()
        {
            pending.connection_replaced(0);
        }
    }
    pub fn discard_tracking(&mut self) {
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.is_indeterminate())
        {
            self.pending = None;
            self.preview = None;
            self.notice = Some("discarded");
        }
    }
    pub fn observe(&mut self, view: &ClientView, now: Instant) -> bool {
        let old_current = self.current;
        let old_profile = self.profile_revision;
        self.connected = view.connected;
        self.current =
            view.snapshot_current() && view.schedule_error.is_none() && view.schedule.is_some();
        if let Some(error) = &view.schedule_error
            && self.error.is_none()
        {
            self.error = Some(ModelError::Failure(error.clone()));
        }
        self.profile_revision = view.profile_control.as_ref().map(|value| value.revision);
        let mut changed = old_current != self.current
            || old_profile != self.profile_revision
            || self.observed != view.schedule;
        if !self.connected || old_profile != self.profile_revision {
            self.preview = None;
        }
        if let Some(state) = &view.schedule {
            if !self.dirty
                && self
                    .pending
                    .as_ref()
                    .is_none_or(|pending| pending.is_finished())
                && self
                    .observed
                    .as_ref()
                    .is_none_or(|old| old.revision != state.revision)
            {
                if let Some(spec) = &state.spec {
                    self.draft = Draft::from_spec(spec);
                }
                self.base_revision = Some(state.revision);
            }
            self.observed = Some(state.clone());
        }
        if let Some((after, _)) = self.read_after
            && let Some(read) = view
                .last_schedule_read
                .as_ref()
                .filter(|read| read.completed_command == after.wrapping_add(1))
        {
            self.read_after = None;
            self.preview = None;
            changed = true;
            match &read.result {
                Ok(state) => {
                    self.base_revision = Some(state.revision);
                    self.observed = Some(state.clone());
                    if !self.dirty
                        && let Some(spec) = &state.spec
                    {
                        self.draft = Draft::from_spec(spec);
                    }
                    self.error = None;
                    self.notice = Some("refreshed");
                }
                Err(error) => self.error = Some(ModelError::Failure(error.clone())),
            }
        }
        if self.preview_request.as_ref().is_some_and(|request| {
            request.after.is_some_and(|after| {
                view.last_schedule_preview.as_ref().is_some_and(|outcome| {
                    outcome.completed_command == after.wrapping_add(1)
                        && outcome.request_id == request.request_id
                })
            })
        }) {
            let request = self.preview_request.take().expect("matched preview");
            let outcome = view
                .last_schedule_preview
                .as_ref()
                .expect("matched preview");
            changed = true;
            match &outcome.result {
                Ok(value)
                    if value.matches(request.request_id, &request.spec, 4)
                        && self.base_revision == Some(request.revision)
                        && self.profile_revision == Some(request.profile_revision)
                        && self.draft.spec().as_ref() == Ok(&request.spec)
                        && self.observed.as_ref().is_some_and(|state| {
                            state.revision == request.revision
                                && state.watermark == request.watermark
                        }) =>
                {
                    self.preview = Some(PreviewLease {
                        value: value.clone(),
                        revision: request.revision,
                        profile_revision: request.profile_revision,
                        watermark: request.watermark,
                        started: request.started,
                    });
                    self.error = None;
                }
                Ok(_) => self.error = Some(ModelError::PreviewChanged),
                Err(error) => self.error = Some(ModelError::Failure(error.clone())),
            }
        }
        if let Some(pending) = &mut self.pending {
            changed |= pending.reconcile(view);
            if pending.record().is_some()
                && self.handled_update != Some(pending.intent().request_id)
            {
                let state = pending.record().expect("confirmed record");
                self.base_revision = Some(state.revision);
                if self
                    .observed
                    .as_ref()
                    .is_none_or(|observed| observed.revision <= state.revision)
                {
                    self.observed = Some(state.clone());
                }
                self.dirty = self.draft.spec().ok().as_ref() != state.spec.as_ref();
                // A scoped receipt confirms the policy even while its write
                // barrier is pending. A snapshot alone never supplies it.
                if matches!(
                    pending.intent().change,
                    ScheduleChange::Enable { .. } | ScheduleChange::Remove
                ) {
                    self.showing_preview = false;
                    self.preview = None;
                    self.preview_request = None;
                }
                self.notice = Some("confirmed");
                self.error = None;
                self.handled_update = Some(pending.intent().request_id);
                changed = true;
            }
            if pending.phase() == ControlPhase::Rejected {
                let error = pending.failure().cloned().map(ModelError::Failure);
                if self.error != error {
                    self.error = error;
                    changed = true;
                }
            }
        }
        // Completed receipts are retained by observed state/notice. Only an
        // unresolved intention keeps the operation guard across later reads.
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.is_finished())
        {
            self.pending = None;
        }
        let read_expired = self.read_after.is_some_and(|(_, started)| {
            now.saturating_duration_since(started) >= Duration::from_secs(30)
        });
        let preview_expired = self.preview_request.as_ref().is_some_and(|value| {
            now.saturating_duration_since(value.started) >= Duration::from_secs(30)
        });
        if read_expired || preview_expired {
            self.read_after = None;
            self.preview_request = None;
            self.error = Some(ModelError::ReadTimedOut);
            changed = true;
        }
        let usable = self.preview_usable(now);
        changed |= self.last_preview_usable != usable;
        self.last_preview_usable = usable;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{
        Reply, ScheduleAction, ScheduleEdgeKind, SchedulePosition, ScheduleRequest, ScheduleResult,
        ScheduleTransition,
        schedule_client::{SchedulePreviewOutcome, ScheduleReadOutcome, ScheduleUpdateOutcome},
    };
    fn saved(spec: WeeklySchedule, revision: u64, request_id: Uuid) -> ScheduleState {
        let change = ScheduleChange::Save { spec: spec.clone() };
        ScheduleState {
            revision,
            spec: Some(spec),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            last_result: ScheduleResult::Saved,
            last_request: Some(ScheduleRequest {
                request_id,
                action: ScheduleAction::Save,
                expected_revision: revision - 1,
                intent_digest: change.digest(revision - 1),
            }),
            ..Default::default()
        }
    }
    fn view(state: ScheduleState) -> ClientView {
        ClientView {
            connected: true,
            schedule: Some(state.clone()),
            profile_control: Some(Default::default()),
            snapshot: liquid_protocol::Snapshot {
                schedule: state,
                ..Default::default()
            },
            ..Default::default()
        }
    }
    fn ready() -> (Model, ClientView, Instant) {
        let now = Instant::now();
        let mut model = Model::default();
        let view = view(saved(Draft::default().spec().unwrap(), 1, Uuid::new_v4()));
        model.observe(&view, now);
        (model, view, now)
    }
    fn install_preview(model: &mut Model, view: &mut ClientView, now: Instant) {
        let command = model.request_preview(now).unwrap();
        model.queued(&command, 0);
        let Command::PreviewSchedule {
            request_id, spec, ..
        } = &command
        else {
            unreachable!()
        };
        let edge = |at_ms, kind| ScheduleTransition {
            at_ms,
            kind,
            local: "1970-01-01T00:00:00".into(),
            offset_seconds: 0,
        };
        let preview = SchedulePreview {
            request_id: *request_id,
            spec: spec.clone(),
            spec_digest: spec.digest(),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            computed_at_ms: 0,
            current: SchedulePosition {
                allowed: false,
                last_transition: edge(0, ScheduleEdgeKind::Close),
            },
            next: (1..=4)
                .map(|index| {
                    edge(
                        index * 60000,
                        if index % 2 == 1 {
                            ScheduleEdgeKind::Open
                        } else {
                            ScheduleEdgeKind::Close
                        },
                    )
                })
                .collect(),
            stamp: "b".repeat(64),
            omitted_windows: 0,
        };
        view.last_schedule_preview =
            SchedulePreviewOutcome::from_reply(&command, 1, Ok(Reply::SchedulePreview(preview)));
        model.observe(view, now);
    }
    fn enabled_waiting(command: &Command, model: &Model) -> ScheduleState {
        let Command::UpdateSchedule {
            request_id,
            expected_revision,
            change,
        } = command
        else {
            unreachable!()
        };
        let effect = Uuid::new_v4();
        let state = ScheduleState {
            revision: expected_revision + 1,
            spec: Some(model.draft.spec().unwrap()),
            enabled: true,
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            watermark: Some(
                model
                    .preview
                    .as_ref()
                    .unwrap()
                    .value
                    .current
                    .last_transition
                    .clone(),
            ),
            owned_pause: Some(liquid_protocol::SchedulePause {
                request_id: effect,
                profile_revision: 1,
                epoch: 1,
            }),
            last_result: ScheduleResult::WaitingBarrier,
            last_request: Some(ScheduleRequest {
                request_id: *request_id,
                action: change.action(),
                expected_revision: *expected_revision,
                intent_digest: change.digest(*expected_revision),
            }),
            last_effect_request_id: Some(effect),
            ..Default::default()
        };
        assert!(state.acknowledges(command));
        state
    }
    fn observe_waiting_profile(view: &mut ClientView, state: &ScheduleState) {
        view.profile_control = Some(liquid_protocol::ProfileControl {
            revision: 1,
            epoch: 1,
            admission_paused: true,
            phase: liquid_protocol::ProfileControlPhase::Pausing,
            cohort_total: 1,
            pending: 1,
            request_id: state.last_effect_request_id,
            action: Some(liquid_protocol::ProfileControlAction::Pause),
            ..Default::default()
        });
        view.schedule = Some(state.clone());
        view.snapshot.schedule = state.clone();
    }
    #[test]
    fn accepted_enable_leaves_preview_before_barrier_and_remove_keeps_the_draft() {
        let (mut model, mut view, now) = ready();
        install_preview(&mut model, &mut view, now);
        let draft = model.draft.clone();
        let command = model.change(model.enable_change(now).unwrap()).unwrap();
        let mut accepted = enabled_waiting(&command, &model);
        model.queued(&command, 1);
        observe_waiting_profile(&mut view, &accepted);
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&command, 2, Ok(Reply::Schedule(accepted.clone())));
        model.observe(&view, now);
        assert!(!model.showing_preview);
        assert!(model.preview.is_none());
        assert_eq!(model.base_revision, Some(2));
        assert_eq!(model.draft, draft);
        assert_eq!(model.observed.as_ref(), Some(&accepted));
        assert_eq!(
            model.pending.as_ref().unwrap().phase(),
            ControlPhase::AwaitingBarrier
        );
        assert!(model.mutation_blocked());

        accepted.last_result = ScheduleResult::Paused;
        view.schedule = Some(accepted.clone());
        view.snapshot.schedule = accepted.clone();
        let profile = view.profile_control.as_mut().unwrap();
        profile.phase = liquid_protocol::ProfileControlPhase::Paused;
        profile.pending = 0;
        profile.paused = 1;
        model.observe(&view, now);
        assert!(model.pending.is_none());
        assert_eq!(model.observed.as_ref(), Some(&accepted));
        assert!(!model.showing_preview);
        assert_eq!(model.draft, draft);

        install_preview(&mut model, &mut view, now);
        assert!(model.showing_preview);
        let remove = model.change(ScheduleChange::Remove).unwrap();
        model.queued(&remove, 2);
        let Command::UpdateSchedule {
            request_id,
            expected_revision,
            change,
        } = &remove
        else {
            unreachable!()
        };
        let removed = ScheduleState {
            revision: 3,
            last_result: ScheduleResult::Removed,
            last_request: Some(ScheduleRequest {
                request_id: *request_id,
                action: change.action(),
                expected_revision: *expected_revision,
                intent_digest: change.digest(*expected_revision),
            }),
            last_effect_request_id: accepted.last_effect_request_id,
            ..Default::default()
        };
        assert!(removed.acknowledges(&remove));
        view.schedule = Some(removed.clone());
        view.snapshot.schedule = removed.clone();
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&remove, 3, Ok(Reply::Schedule(removed)));
        model.observe(&view, now);
        assert!(!model.showing_preview);
        assert!(model.preview.is_none());
        assert_eq!(model.draft, draft);
        assert_eq!(model.base_revision, Some(3));
        assert!(model.observed.as_ref().unwrap().spec.is_none());
    }
    #[test]
    fn unknown_enable_stays_in_preview_until_exact_get_confirms_its_receipt() {
        let (mut model, mut view, now) = ready();
        install_preview(&mut model, &mut view, now);
        let draft = model.draft.clone();
        let command = model.change(model.enable_change(now).unwrap()).unwrap();
        let accepted = enabled_waiting(&command, &model);
        let request_id = accepted.last_request.as_ref().unwrap().request_id;
        model.queued(&command, 1);
        observe_waiting_profile(&mut view, &accepted);
        view.last_schedule_update = ScheduleUpdateOutcome::from_reply(
            &command,
            2,
            Ok(Reply::Error(liquid_protocol::Problem::new(
                "schedule_indeterminate",
                "Policy persisted; acknowledgement unknown",
                "Read the retained request before acting",
            ))),
        );
        model.observe(&view, now);
        assert!(model.showing_preview);
        assert!(model.preview.is_none());
        assert!(model.pending.as_ref().unwrap().is_indeterminate());
        assert!(model.pending.as_ref().unwrap().record().is_none());
        assert_eq!(
            model.pending.as_ref().unwrap().intent().request_id,
            request_id
        );
        assert_eq!(model.base_revision, Some(1));
        assert!(model.notice.is_none());
        assert!(model.enable_change(now).is_none());
        assert_eq!(model.draft, draft);
        assert!(model.can_read());

        let read = model.read().unwrap();
        model.queued(&read, 2);
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 3,
            result: Ok(accepted.clone()),
        });
        model.observe(&view, now);
        assert!(!model.showing_preview);
        assert!(model.preview.is_none());
        assert_eq!(model.base_revision, Some(2));
        assert_eq!(model.draft, draft);
        let pending = model.pending.as_ref().unwrap();
        assert_eq!(pending.intent().request_id, request_id);
        assert_eq!(pending.record(), Some(&accepted));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        assert_eq!(model.notice, Some("confirmed"));
    }
    #[test]
    fn activation_requires_exact_saved_spec_preview_and_profile_revision_with_expiry() {
        let (mut model, mut view, now) = ready();
        assert!(model.enable_change(now).is_none());
        install_preview(&mut model, &mut view, now);
        assert!(matches!(
            model.enable_change(now),
            Some(ScheduleChange::Enable {
                expected_profile_revision: 0,
                ..
            })
        ));
        assert!(model.enable_change(now + Duration::from_secs(31)).is_none());
        view.profile_control = Some(liquid_protocol::ProfileControl {
            revision: 1,
            epoch: 1,
            admission_paused: true,
            phase: liquid_protocol::ProfileControlPhase::Paused,
            request_id: Some(Uuid::new_v4()),
            action: Some(liquid_protocol::ProfileControlAction::Pause),
            ..Default::default()
        });
        model.observe(&view, now);
        assert!(model.preview.is_none());
        assert!(model.enable_change(now).is_none());
        install_preview(&mut model, &mut view, now);
        let mut draft = model.draft.clone();
        draft.end = "19:00".into();
        model.edit(draft.clone());
        assert!(model.preview.is_none());
        assert!(model.enable_change(now).is_none());
        install_preview(&mut model, &mut view, now);
        assert!(model.preview_usable(now), "unsaved draft may be forecast");
        assert!(
            model.enable_change(now).is_none(),
            "unsaved draft must not be enabled"
        );
        assert_eq!(model.draft, draft);
    }
    #[test]
    fn conflict_refresh_rebases_only_revision_and_preserves_the_edited_draft() {
        let (mut model, mut view, now) = ready();
        let mut draft = model.draft.clone();
        draft.end = "19:00".into();
        model.edit(draft.clone());
        let command = model
            .change(ScheduleChange::Save {
                spec: draft.spec().unwrap(),
            })
            .unwrap();
        model.queued(&command, 0);
        let mut foreign_spec = draft.spec().unwrap();
        foreign_spec.days = 127;
        let latest = saved(foreign_spec, 2, Uuid::new_v4());
        view.schedule = Some(latest.clone());
        view.snapshot.schedule = latest.clone();
        view.last_schedule_update = ScheduleUpdateOutcome::from_reply(
            &command,
            1,
            Ok(Reply::Error(liquid_protocol::Problem::new(
                "schedule_conflict",
                "Changed",
                "Refresh",
            ))),
        );
        model.observe(&view, now);
        assert_eq!(model.draft, draft);
        assert_eq!(model.base_revision, Some(1));
        assert!(model.stale_revision());
        assert!(
            model
                .change(ScheduleChange::Save {
                    spec: draft.spec().unwrap()
                })
                .is_none()
        );
        let read = model.read().unwrap();
        model.queued(&read, 1);
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 2,
            result: Ok(latest),
        });
        model.observe(&view, now);
        assert_eq!(model.draft, draft);
        assert_eq!(model.base_revision, Some(2));
        assert!(!model.stale_revision());
        assert!(model.error.is_none());
    }
    #[test]
    fn unknown_save_is_not_retried_or_confirmed_by_snapshot_and_exact_get_keeps_its_nonce() {
        let (mut model, mut view, now) = ready();
        let mut draft = model.draft.clone();
        draft.zone = "America/Mexico_City".into();
        model.edit(draft.clone());
        let command = model
            .change(ScheduleChange::Save {
                spec: draft.spec().unwrap(),
            })
            .unwrap();
        model.queued(&command, 0);
        let Command::UpdateSchedule { request_id, .. } = command.clone() else {
            unreachable!()
        };
        let accepted = saved(draft.spec().unwrap(), 2, request_id);
        view.schedule = Some(accepted.clone());
        view.snapshot.schedule = accepted.clone();
        view.last_schedule_update = ScheduleUpdateOutcome::from_reply(
            &command,
            1,
            Ok(Reply::Error(liquid_protocol::Problem::new(
                "schedule_indeterminate",
                "Committed",
                "Refresh",
            ))),
        );
        model.observe(&view, now);
        assert!(model.pending.as_ref().unwrap().is_indeterminate());
        assert_eq!(
            model.pending.as_ref().unwrap().intent().request_id,
            request_id
        );
        assert!(
            model
                .change(ScheduleChange::Save {
                    spec: draft.spec().unwrap()
                })
                .is_none()
        );
        assert!(model.preview.is_none());
        model.reconnected();
        assert_eq!(model.draft, draft);
        view.last_schedule_update = None;
        model.observe(&view, now);
        let read = model.read().unwrap();
        model.queued(&read, 0);
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 1,
            result: Ok(accepted.clone()),
        });
        model.observe(&view, now);
        assert!(model.pending.is_none());
        assert_eq!(model.base_revision, Some(2));
        assert!(!model.dirty);
        assert_eq!(
            model
                .observed
                .as_ref()
                .unwrap()
                .last_request
                .as_ref()
                .unwrap()
                .request_id,
            request_id
        );
        assert_eq!(model.draft, draft);
        assert!(model.preview.is_none());
    }
    #[test]
    fn draft_back_and_disable_or_remove_never_create_a_continue_command() {
        let (mut model, mut view, now) = ready();
        install_preview(&mut model, &mut view, now);
        let draft = model.draft.clone();
        model.showing_preview = false;
        assert_eq!(model.draft, draft);
        assert!(model.preview_usable(now));
        let disable = model.change(ScheduleChange::Disable).unwrap();
        assert!(matches!(
            disable,
            Command::UpdateSchedule {
                change: ScheduleChange::Disable,
                ..
            }
        ));
        model.failed(&disable, "Not queued".into());
        let remove = model.change(ScheduleChange::Remove).unwrap();
        assert!(matches!(
            remove,
            Command::UpdateSchedule {
                change: ScheduleChange::Remove,
                ..
            }
        ));
        assert_eq!(model.draft, draft);
        assert!(!model.showing_preview);
    }
    #[test]
    fn draft_validation_identifies_the_actionable_field_and_overnight_is_valid() {
        let mut draft = Draft {
            days: 0,
            ..Default::default()
        };
        assert_eq!(draft.spec(), Err(Field::Days));
        draft.days = 1;
        draft.start = "9:00".into();
        assert_eq!(draft.spec(), Err(Field::Start));
        draft.start = "18:00".into();
        draft.end = "18:00".into();
        assert_eq!(draft.spec(), Err(Field::End));
        draft.end = "06:00".into();
        assert!(draft.spec().is_ok());
        draft.zone = "../UTC".into();
        assert_eq!(draft.spec(), Err(Field::Zone));
    }
    #[test]
    fn preview_failure_retains_unicode_problem_and_draft_for_render_time_language() {
        let (mut model, mut view, now) = ready();
        let mut draft = model.draft.clone();
        draft.zone = "America/Mexico_City".into();
        model.edit(draft.clone());
        let command = model.request_preview(now).unwrap();
        model.queued(&command, 0);
        let problem = liquid_protocol::Problem::new(
            "schedule_zone_unknown",
            "Zone inconnue à vérifier; schedule_conflict is only diagnostic text",
            "Préserver le brouillon",
        );
        view.last_schedule_preview =
            SchedulePreviewOutcome::from_reply(&command, 1, Ok(Reply::Error(problem.clone())));
        model.observe(&view, now);
        let Some(ModelError::Failure(error)) = &model.error else {
            panic!("typed daemon failure retained");
        };
        assert_eq!(error.problem.as_ref(), Some(&problem));
        assert_eq!(error.code(), Some("schedule_zone_unknown"));
        assert_eq!(model.draft, draft);
        assert!(model.preview.is_none());
        assert!(model.showing_preview);
        assert!(model.can_read());
    }
    #[test]
    fn rejected_update_keeps_code_without_interpreting_translated_diagnostic() {
        let (mut model, mut view, now) = ready();
        let mut draft = model.draft.clone();
        draft.days = 63;
        model.edit(draft.clone());
        let command = model
            .change(ScheduleChange::Save {
                spec: draft.spec().unwrap(),
            })
            .unwrap();
        model.queued(&command, 0);
        let problem = liquid_protocol::Problem::new(
            "storage_quota_exceeded",
            "Texto traducido: schedule_indeterminate",
            "Revisar Recursos",
        );
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&command, 1, Ok(Reply::Error(problem.clone())));
        model.observe(&view, now);
        let Some(ModelError::Failure(error)) = &model.error else {
            panic!("typed rejection retained");
        };
        assert_eq!(error.problem.as_ref(), Some(&problem));
        assert_eq!(error.code(), Some("storage_quota_exceeded"));
        assert!(!error.indeterminate);
        assert!(model.pending.is_none());
        assert_eq!(model.base_revision, Some(1));
        assert_eq!(model.draft, draft);
        assert!(!model.mutation_blocked());
    }
    #[test]
    fn bounded_read_failure_is_a_local_category_and_does_not_replace_the_draft() {
        let (mut model, view, now) = ready();
        let mut draft = model.draft.clone();
        draft.start = "18:00".into();
        draft.end = "06:00".into();
        model.edit(draft.clone());
        let command = model.read().unwrap();
        model.queued(&command, 0);
        model.observe(&view, now + Duration::from_secs(31));
        assert_eq!(model.error, Some(ModelError::ReadTimedOut));
        assert_eq!(model.draft, draft);
        assert_eq!(model.base_revision, Some(1));
        assert!(!model.operation_pending());
        assert!(model.can_read());
    }
}
