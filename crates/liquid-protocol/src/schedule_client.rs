//! Scoped schedule receipts. Forecasts and background state never accept edits.
use crate::{
    Command, Reply, ScheduleAction, ScheduleChange, SchedulePreview, ScheduleState, Uuid,
    client::ClientView,
    controls::{ControlFailure, ControlPhase},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleUpdateIntent {
    pub request_id: Uuid,
    pub expected_revision: u64,
    pub action: ScheduleAction,
    pub intent_digest: String,
    pub change: ScheduleChange,
}
impl ScheduleUpdateIntent {
    pub fn from_command(command: &Command) -> Option<Self> {
        let Command::UpdateSchedule {
            request_id,
            expected_revision,
            change,
        } = command
        else {
            return None;
        };
        Some(Self {
            request_id: *request_id,
            expected_revision: *expected_revision,
            action: change.action(),
            intent_digest: change.digest(*expected_revision),
            change: change.clone(),
        })
    }
    pub fn accepts(&self, value: &ScheduleState) -> bool {
        self.change.validate_structural().is_ok()
            && self.expected_revision <= i64::MAX as u64
            && self.action == self.change.action()
            && self.intent_digest == self.change.digest(self.expected_revision)
            && value.matches_update(self.request_id, self.expected_revision, &self.change)
    }
}

#[derive(Clone, Debug)]
pub struct ScheduleUpdateOutcome {
    pub completed_command: u64,
    pub operation: ScheduleUpdateIntent,
    pub result: Result<ScheduleState, ControlFailure>,
}
impl ScheduleUpdateOutcome {
    pub fn from_reply(
        command: &Command,
        completed_command: u64,
        reply: Result<Reply, String>,
    ) -> Option<Self> {
        let operation = ScheduleUpdateIntent::from_command(command)?;
        let result = match reply {
            Ok(Reply::Schedule(value)) if operation.accepts(&value) => Ok(value),
            Ok(Reply::Error(problem)) => {
                let indeterminate = problem.code == "schedule_indeterminate";
                Err(ControlFailure::from_problem(problem, indeterminate))
            }
            Err(message) => Err(ControlFailure::transport(message)),
            _ => Err(ControlFailure::local(
                "Unexpected schedule receipt. Preserve this request and refresh the same profile before retrying.",
                true,
            )),
        };
        Some(Self {
            completed_command,
            operation,
            result,
        })
    }
    pub fn needs_observation(&self) -> bool {
        match &self.result {
            Ok(value) => value.waiting_barrier(),
            Err(error) => error.indeterminate,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ScheduleReadOutcome {
    pub completed_command: u64,
    pub result: Result<ScheduleState, ControlFailure>,
}

#[derive(Clone, Debug)]
pub struct SchedulePreviewOutcome {
    pub completed_command: u64,
    pub request_id: Uuid,
    pub spec_digest: String,
    pub limit: u8,
    pub result: Result<SchedulePreview, ControlFailure>,
}
impl SchedulePreviewOutcome {
    pub fn from_reply(
        command: &Command,
        completed_command: u64,
        reply: Result<Reply, String>,
    ) -> Option<Self> {
        let Command::PreviewSchedule {
            request_id,
            spec,
            limit,
        } = command
        else {
            return None;
        };
        let result = match reply {
            Ok(Reply::SchedulePreview(value)) if value.matches(*request_id, spec, *limit) => {
                Ok(value)
            }
            Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error, false)),
            Err(error) => Err(ControlFailure::transport(error)),
            _ => Err(ControlFailure::local(
                "Unexpected schedule preview. Preserve the draft and refresh the same specification.",
                false,
            )),
        };
        Some(Self {
            completed_command,
            request_id: *request_id,
            spec_digest: spec.digest(),
            limit: *limit,
            result,
        })
    }
}

#[derive(Clone, Debug)]
pub struct PendingScheduleUpdate {
    intent: ScheduleUpdateIntent,
    after: u64,
    accept_ack: bool,
    ack_seen: bool,
    accepted: bool,
    read_after: u64,
    read_seen: Option<u64>,
    record: Option<ScheduleState>,
    phase: ControlPhase,
    error: Option<ControlFailure>,
    started: std::time::Instant,
}
impl PendingScheduleUpdate {
    pub fn new(command: &Command, after_issued: u64) -> Option<Self> {
        Some(Self {
            intent: ScheduleUpdateIntent::from_command(command)?,
            after: after_issued,
            accept_ack: true,
            ack_seen: false,
            accepted: false,
            read_after: after_issued.wrapping_add(1),
            read_seen: None,
            record: None,
            phase: ControlPhase::AwaitingAck,
            error: None,
            started: std::time::Instant::now(),
        })
    }
    pub fn intent(&self) -> &ScheduleUpdateIntent {
        &self.intent
    }
    pub fn phase(&self) -> ControlPhase {
        self.phase
    }
    pub fn is_waiting(&self) -> bool {
        matches!(
            self.phase,
            ControlPhase::AwaitingAck | ControlPhase::AwaitingBarrier
        )
    }
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, ControlPhase::Settled | ControlPhase::Rejected)
    }
    pub fn is_indeterminate(&self) -> bool {
        self.phase == ControlPhase::Indeterminate
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_ref().map(|error| error.message.as_str())
    }
    pub fn failure(&self) -> Option<&ControlFailure> {
        self.error.as_ref()
    }
    pub fn record(&self) -> Option<&ScheduleState> {
        self.record.as_ref()
    }
    pub fn failed_send(&mut self, error: String) {
        self.accept_ack = false;
        self.error = Some(ControlFailure::local(error, false));
        self.phase = ControlPhase::Rejected;
    }
    pub fn mark_indeterminate(&mut self, error: String) {
        self.accepted = false;
        self.error = Some(ControlFailure::local(error, true));
        self.phase = ControlPhase::Indeterminate;
    }
    pub fn connection_replaced(&mut self, after_issued: u64) {
        self.after = after_issued;
        self.read_after = after_issued;
        self.accept_ack = false;
        self.ack_seen = false;
        self.read_seen = None;
        self.started = std::time::Instant::now();
        self.mark_indeterminate("Connection replaced. Refresh the retained schedule request; it was not cancelled or repeated.".into());
    }
    fn retain(&mut self, value: &ScheduleState) -> bool {
        if !self.intent.accepts(value)
            || self
                .record
                .as_ref()
                .is_some_and(|old| value.validate_progress_from(old).is_err())
        {
            return false;
        }
        self.record = Some(value.clone());
        self.accepted = true;
        self.error = None;
        self.phase = if value.waiting_barrier() {
            ControlPhase::AwaitingBarrier
        } else {
            ControlPhase::Settled
        };
        true
    }
    pub fn reconcile(&mut self, view: &ClientView) -> bool {
        if self.is_finished() {
            return false;
        }
        let mut changed = false;
        if self.is_waiting()
            && ((!view.connected && view.error.is_some())
                || self.started.elapsed() >= std::time::Duration::from_secs(30))
        {
            self.mark_indeterminate("Connection or acknowledgement wait ended. Refresh this schedule request; no retry was sent.".into());
            changed = true;
        }
        if self.accept_ack
            && !self.ack_seen
            && let Some(outcome) = view.last_schedule_update.as_ref().filter(|outcome| {
                outcome.operation == self.intent
                    && outcome.completed_command == self.after.wrapping_add(1)
            })
        {
            self.ack_seen = true;
            changed = true;
            match &outcome.result {
                Ok(value) if self.retain(value)=>{},
                Ok(_)=>self.mark_indeterminate("The schedule receipt contradicted the retained request. Refresh before retrying.".into()),
                Err(error)=>{self.error=Some(error.clone());self.phase=if error.indeterminate {ControlPhase::Indeterminate}else{ControlPhase::Rejected};},
            }
        }
        if !self.is_finished()
            && let Some(read) = view.last_schedule_read.as_ref().filter(|read| {
                let delta = read.completed_command.wrapping_sub(self.read_after);
                delta > 0 && delta < (1_u64 << 63) && self.read_seen != Some(read.completed_command)
            })
        {
            self.read_seen = Some(read.completed_command);
            if let Ok(value) = &read.result
                && self.intent.accepts(value)
            {
                if !self.retain(value) {
                    self.mark_indeterminate("Schedule progress contradicted its policy receipt. The last valid record is retained.".into());
                }
                changed = true;
            }
        }
        if self.accepted
            && !self.is_finished()
            && let Some(error) = &view.schedule_error
        {
            self.accepted = false;
            let mut error = error.clone();
            error.indeterminate = true;
            self.error = Some(error);
            self.phase = ControlPhase::Indeterminate;
            changed = true;
        }
        if self.accepted
            && !self.is_finished()
            && let Some(value) = &view.schedule
        {
            if self
                .record
                .as_ref()
                .is_some_and(|old| old.same_policy(value))
            {
                if self.record.as_ref() != Some(value) {
                    if !self.retain(value) {
                        self.mark_indeterminate(
                            "Schedule progress was invalid. Refresh this request.".into(),
                        );
                    }
                    changed = true;
                }
            } else if self
                .record
                .as_ref()
                .is_some_and(|old| value.revision >= old.revision)
            {
                self.mark_indeterminate("Another schedule policy superseded this request. Its outcome is not inferred; refresh the profile.".into());
                changed = true;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        FoldPolicy, GapPolicy, MisfirePolicy, ScheduleEdgeKind, SchedulePosition, ScheduleRequest,
        ScheduleResult, ScheduleTransition, WeeklySchedule,
    };
    fn spec() -> WeeklySchedule {
        WeeklySchedule {
            days: 31,
            start_minute: 540,
            end_minute: 1080,
            zone: "UTC".into(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        }
    }
    fn waiting() -> (Command, ScheduleState) {
        let request_id = Uuid::new_v4();
        let change = ScheduleChange::Enable {
            expected_profile_revision: 0,
            preview_stamp: "a".repeat(64),
        };
        let state = ScheduleState {
            revision: 1,
            spec: Some(spec()),
            enabled: true,
            tzdb_version: "2026f".into(),
            tzdb_sha256: "b".repeat(64),
            watermark: Some(ScheduleTransition {
                at_ms: 0,
                kind: ScheduleEdgeKind::Close,
                local: "1970-01-01T00:00:00".into(),
                offset_seconds: 0,
            }),
            last_result: ScheduleResult::WaitingBarrier,
            last_request: Some(ScheduleRequest {
                request_id,
                action: change.action(),
                expected_revision: 0,
                intent_digest: change.digest(0),
            }),
            ..Default::default()
        };
        (
            Command::UpdateSchedule {
                request_id,
                expected_revision: 0,
                change,
            },
            state,
        )
    }
    #[test]
    fn typed_schedule_failures_keep_the_problem_and_classify_only_its_exact_code() {
        let (command, _) = waiting();
        let forecast = Command::PreviewSchedule {
            request_id: Uuid::new_v4(),
            spec: spec(),
            limit: 1,
        };
        for code in [
            "schedule_conflict",
            "another_code",
            "schedule_indeterminate",
        ] {
            let mut problem = crate::Problem::new(
                code,
                "schedule_conflict schedule_indeterminate are also diagnostic text",
                "Read this request",
            );
            problem.abbreviated = true;
            let diagnostic = problem.to_string();
            let outcome =
                ScheduleUpdateOutcome::from_reply(&command, 9, Ok(Reply::Error(problem.clone())))
                    .unwrap();
            let failure = outcome.result.as_ref().unwrap_err();
            assert_eq!(failure.code(), Some(code));
            assert_eq!(failure.problem.as_ref(), Some(&problem));
            assert_eq!(failure.indeterminate, code == "schedule_indeterminate");
            let mut pending = PendingScheduleUpdate::new(&command, 8).unwrap();
            let view = ClientView {
                connected: true,
                last_schedule_update: Some(outcome),
                ..Default::default()
            };
            assert!(pending.reconcile(&view));
            assert_eq!(pending.failure().unwrap().problem.as_ref(), Some(&problem));
            assert_eq!(pending.error(), Some(diagnostic.as_str()));
            assert_eq!(pending.is_indeterminate(), code == "schedule_indeterminate");
            assert_eq!(pending.is_finished(), code != "schedule_indeterminate");
            assert!(pending.record().is_none());

            let failure = SchedulePreviewOutcome::from_reply(
                &forecast,
                10,
                Ok(Reply::Error(problem.clone())),
            )
            .unwrap()
            .result
            .unwrap_err();
            assert_eq!(failure.code(), Some(code));
            assert_eq!(failure.problem, Some(problem));
            assert!(!failure.indeterminate, "a forecast does not mutate policy");
        }
        let outcome = ScheduleUpdateOutcome::from_reply(
            &command,
            9,
            Err("schedule_conflict appeared in a transport diagnostic".into()),
        )
        .unwrap();
        let mut pending = PendingScheduleUpdate::new(&command, 8).unwrap();
        pending.reconcile(&ClientView {
            connected: true,
            last_schedule_update: Some(outcome),
            ..Default::default()
        });
        assert!(pending.is_indeterminate());
        assert!(pending.failure().unwrap().code().is_none());
    }
    #[test]
    fn lost_schedule_receipt_needs_explicit_exact_read_then_background_can_finish_its_barrier() {
        let (command, waiting) = waiting();
        let mut final_state = waiting.clone();
        final_state.last_result = ScheduleResult::Paused;
        let mut pending = PendingScheduleUpdate::new(&command, 8).unwrap();
        let mut view = ClientView {
            connected: true,
            schedule: Some(final_state.clone()),
            last_schedule_update: ScheduleUpdateOutcome::from_reply(
                &command,
                9,
                Ok(Reply::Error(crate::Problem::new(
                    "schedule_indeterminate",
                    "Intent committed",
                    "Refresh after recovery",
                ))),
            ),
            ..Default::default()
        };
        assert!(pending.reconcile(&view));
        assert!(pending.is_indeterminate());
        assert_eq!(
            pending.failure().unwrap().code(),
            Some("schedule_indeterminate")
        );
        let mut foreign = final_state.clone();
        foreign.last_request.as_mut().unwrap().request_id = Uuid::new_v4();
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 10,
            result: Ok(foreign),
        });
        pending.reconcile(&view);
        assert!(pending.is_indeterminate());
        assert!(pending.record().is_none());
        view.schedule = Some(waiting.clone());
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 11,
            result: Ok(waiting),
        });
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        assert!(pending.failure().is_none());
        view.schedule = Some(final_state);
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Settled);
    }
    #[test]
    fn schedule_ack_requires_exact_sequence_nonce_action_digest_and_policy_progress() {
        let (command, state) = waiting();
        let mut pending = PendingScheduleUpdate::new(&command, u64::MAX).unwrap();
        let mut view = ClientView {
            connected: true,
            schedule: Some(state.clone()),
            ..Default::default()
        };
        assert!(!pending.reconcile(&view));
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&command, 1, Ok(Reply::Schedule(state.clone())));
        assert!(!pending.reconcile(&view));
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&command, 0, Ok(Reply::Schedule(state.clone())));
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        let mut contradictory = state.clone();
        contradictory.spec.as_mut().unwrap().days = 127;
        view.schedule = Some(contradictory);
        assert!(pending.reconcile(&view));
        assert!(pending.is_indeterminate());
        assert_eq!(pending.record(), Some(&state));
        pending.connection_replaced(u64::MAX);
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 0,
            result: Ok(state.clone()),
        });
        view.schedule = Some(state.clone());
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        for mutation in 0..3 {
            let mut wrong = state.clone();
            let receipt = wrong.last_request.as_mut().unwrap();
            match mutation {
                0 => receipt.request_id = Uuid::new_v4(),
                1 => receipt.action = ScheduleAction::Save,
                _ => receipt.intent_digest = "c".repeat(64),
            }
            let result =
                ScheduleUpdateOutcome::from_reply(&command, 0, Ok(Reply::Schedule(wrong))).unwrap();
            assert!(result.result.unwrap_err().indeterminate);
        }
        let rejected = ScheduleUpdateOutcome::from_reply(
            &command,
            0,
            Ok(Reply::Error(crate::Problem::new(
                "schedule_conflict",
                "Changed",
                "Refresh",
            ))),
        )
        .unwrap();
        assert!(!rejected.result.unwrap_err().indeterminate);
    }
    #[test]
    fn previews_bind_exact_request_spec_and_requested_count_and_never_confirm_updates() {
        let request_id = Uuid::new_v4();
        let spec = spec();
        let command = Command::PreviewSchedule {
            request_id,
            spec: spec.clone(),
            limit: 1,
        };
        let preview = SchedulePreview {
            request_id,
            spec_digest: spec.digest(),
            spec: spec.clone(),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "b".repeat(64),
            computed_at_ms: 0,
            current: SchedulePosition {
                allowed: false,
                last_transition: ScheduleTransition {
                    at_ms: 0,
                    kind: ScheduleEdgeKind::Close,
                    local: "1970-01-01T00:00:00".into(),
                    offset_seconds: 0,
                },
            },
            next: vec![ScheduleTransition {
                at_ms: 1,
                kind: ScheduleEdgeKind::Open,
                local: "1970-01-01T00:00:00.001".into(),
                offset_seconds: 0,
            }],
            stamp: "a".repeat(64),
            omitted_windows: 0,
        };
        assert!(
            SchedulePreviewOutcome::from_reply(
                &command,
                2,
                Ok(Reply::SchedulePreview(preview.clone()))
            )
            .unwrap()
            .result
            .is_ok()
        );
        for mutation in 0..3 {
            let mut wrong = preview.clone();
            match mutation {
                0 => wrong.request_id = Uuid::new_v4(),
                1 => {
                    wrong.spec.days = 127;
                    wrong.spec_digest = wrong.spec.digest();
                }
                _ => {
                    let mut edge = wrong.next[0].clone();
                    edge.at_ms = 2;
                    edge.kind = ScheduleEdgeKind::Close;
                    wrong.next.push(edge);
                }
            }
            assert!(
                SchedulePreviewOutcome::from_reply(&command, 2, Ok(Reply::SchedulePreview(wrong)))
                    .unwrap()
                    .result
                    .is_err()
            );
        }
        assert!(
            ScheduleUpdateOutcome::from_reply(&command, 2, Ok(Reply::SchedulePreview(preview)))
                .is_none()
        );
    }
}
