//! Command-scoped client state. A command acknowledgement and a completed disk
//! barrier are distinct; absence from a Snapshot proves neither.
use crate::{
    Command, Job, JobState, Problem, ProfileControl, ProfileControlAction, Reply, Uuid,
    client::ClientView, inspection::InspectionRecord, library::RetiredRecord,
};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Start,
    Pause,
    Resume,
    Retry,
    Cancel,
    RenewSource,
    ReplaceSource,
    SetPolicy,
    SetMirrors,
    SetJobQueue,
    ApplyJobOptions,
}
impl ControlKind {
    pub fn label(self, english: bool) -> &'static str {
        match (self, english) {
            (Self::Start, false) => "Iniciar",
            (Self::Start, true) => "Start",
            (Self::Pause, false) => "Pausar",
            (Self::Pause, true) => "Pause",
            (Self::Resume, false) => "Reanudar",
            (Self::Resume, true) => "Resume",
            (Self::Retry, false) => "Reiniciar",
            (Self::Retry, true) => "Retry",
            (Self::Cancel, false) => "Cancelar",
            (Self::Cancel, true) => "Cancel",
            (Self::RenewSource, false) => "Renovar enlace",
            (Self::RenewSource, true) => "Renew source",
            (Self::ReplaceSource, false) => "Reemplazar enlace",
            (Self::ReplaceSource, true) => "Replace source",
            (Self::SetPolicy, false) => "Aplicar política",
            (Self::SetPolicy, true) => "Apply policy",
            (Self::SetMirrors, false) => "Aplicar fuentes",
            (Self::SetMirrors, true) => "Apply mirrors",
            (Self::SetJobQueue, false) => "Asignar cola",
            (Self::SetJobQueue, true) => "Assign queue",
            (Self::ApplyJobOptions, false) => "Aplicar opciones",
            (Self::ApplyJobOptions, true) => "Apply options",
        }
    }
    pub fn needs_barrier(self, state: &JobState) -> bool {
        matches!(self, Self::Pause | Self::Cancel)
            && matches!(
                state,
                JobState::Pausing | JobState::Cancelling | JobState::Finalizing
            )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum AckExpectation {
    Any,
    Policy(crate::TransferPolicy),
    Queue(Uuid, crate::queues::Priority),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlIntent {
    pub kind: ControlKind,
    pub id: Uuid,
    pub expected_revision: Option<u64>,
    pub fingerprint: String,
    expectation: AckExpectation,
}
impl ControlIntent {
    pub fn from_command(command: &Command) -> Option<Self> {
        use ControlKind as K;
        let (kind, id, revision, expectation) = match command {
            Command::Start {
                id,
                expected_revision,
            } => (K::Start, *id, *expected_revision, AckExpectation::Any),
            Command::Pause {
                id,
                expected_revision,
            } => (K::Pause, *id, *expected_revision, AckExpectation::Any),
            Command::Resume {
                id,
                expected_revision,
            } => (K::Resume, *id, *expected_revision, AckExpectation::Any),
            Command::Retry {
                id,
                expected_revision,
            } => (K::Retry, *id, *expected_revision, AckExpectation::Any),
            Command::Cancel {
                id,
                expected_revision,
            } => (K::Cancel, *id, *expected_revision, AckExpectation::Any),
            Command::RenewSource {
                id,
                expected_revision,
                ..
            } => (K::RenewSource, *id, *expected_revision, AckExpectation::Any),
            Command::ReplaceSource {
                id,
                expected_revision,
                ..
            } => (
                K::ReplaceSource,
                *id,
                *expected_revision,
                AckExpectation::Any,
            ),
            Command::SetPolicy {
                id,
                expected_revision,
                policy,
            } => (
                K::SetPolicy,
                *id,
                *expected_revision,
                AckExpectation::Policy(policy.clone()),
            ),
            Command::SetMirrors {
                id,
                expected_revision,
                ..
            } => (K::SetMirrors, *id, *expected_revision, AckExpectation::Any),
            Command::SetJobQueue {
                id,
                expected_revision,
                selection,
                priority,
                ..
            } => (
                K::SetJobQueue,
                *id,
                *expected_revision,
                AckExpectation::Queue(selection.queue_id, *priority),
            ),
            Command::ApplyJobOptions {
                id,
                expected_revision,
                ..
            } => (
                K::ApplyJobOptions,
                *id,
                Some(*expected_revision),
                AckExpectation::Any,
            ),
            _ => return None,
        };
        let serialized = serde_json::to_vec(command).ok()?;
        let mut hasher = Sha256::new();
        hasher.update(b"liquid-control-v1\0");
        hasher.update(serialized);
        let fingerprint = hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Some(Self {
            kind,
            id,
            expected_revision: revision,
            fingerprint,
            expectation,
        })
    }
    fn accepts(&self, job: &Job) -> bool {
        if job.id != self.id || job.revision == 0 {
            return false;
        }
        if let Some(expected) = self.expected_revision {
            if job.revision < expected {
                return false;
            }
            if job.revision == expected
                && !match self.kind {
                    ControlKind::Start => job.state == JobState::Queued,
                    ControlKind::Pause => matches!(job.state, JobState::Paused | JobState::Pausing),
                    ControlKind::Cancel => matches!(
                        job.state,
                        JobState::Completed | JobState::Cancelled | JobState::Finalizing
                    ),
                    _ => false,
                }
            {
                return false;
            }
        }
        let state_ok = match self.kind {
            ControlKind::Start
            | ControlKind::Resume
            | ControlKind::Retry
            | ControlKind::RenewSource
            | ControlKind::ReplaceSource => job.state == JobState::Queued,
            ControlKind::Pause => matches!(job.state, JobState::Paused | JobState::Pausing),
            ControlKind::Cancel => matches!(
                job.state,
                JobState::Completed
                    | JobState::Cancelled
                    | JobState::Cancelling
                    | JobState::Finalizing
            ),
            _ => true,
        };
        state_ok
            && match &self.expectation {
                AckExpectation::Any => true,
                AckExpectation::Policy(policy) => job.policy == *policy,
                AckExpectation::Queue(id, priority) => {
                    job.placement.queue_id == *id && job.placement.priority == *priority
                }
            }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlFailure {
    pub indeterminate: bool,
    pub message: String,
    /// Retained canonical fields; display text is never an error discriminator.
    pub problem: Option<Problem>,
}
impl ControlFailure {
    pub fn from_problem(problem: Problem, indeterminate: bool) -> Self {
        Self {
            indeterminate,
            message: problem.to_string(),
            problem: Some(problem),
        }
    }
    pub fn transport(message: impl Into<String>) -> Self {
        Self::local(message, true)
    }
    pub fn local(message: impl Into<String>, indeterminate: bool) -> Self {
        Self {
            indeterminate,
            message: message.into(),
            problem: None,
        }
    }
    pub fn code(&self) -> Option<&str> {
        self.problem.as_ref().map(|problem| problem.code.as_str())
    }
}
impl std::fmt::Display for ControlFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}
impl std::error::Error for ControlFailure {}
#[derive(Clone, Debug)]
pub struct ControlOutcome {
    pub completed_command: u64,
    pub operation: ControlIntent,
    pub result: Result<InspectionRecord, ControlFailure>,
}
impl ControlOutcome {
    pub fn from_reply(
        command: &Command,
        completed_command: u64,
        reply: Result<Reply, String>,
    ) -> Option<Self> {
        let operation = ControlIntent::from_command(command)?;
        Some(Self::from_intent(operation, completed_command, reply))
    }
    pub(crate) fn from_intent(
        operation: ControlIntent,
        completed_command: u64,
        reply: Result<Reply, String>,
    ) -> Self {
        let result = match reply {
            Ok(Reply::Job(job)) if operation.accepts(&job) => {
                Ok(InspectionRecord::Job(Box::new(job)))
            }
            Ok(Reply::RetiredRecord(receipt))
                if receipt.matches(operation.id, receipt.previous_revision) =>
            {
                Ok(InspectionRecord::Retired(receipt))
            }
            Ok(Reply::Error(error)) => Err(ControlFailure::from_problem(error, false)),
            Err(message) => Err(ControlFailure::transport(message)),
            _ => Err(ControlFailure::local(
                "Unexpected control response. Inspect the same UUID before retrying; the request is not confirmed.",
                true,
            )),
        };
        Self {
            completed_command,
            operation,
            result,
        }
    }
    pub fn needs_observation(&self) -> bool {
        match &self.result {
            Ok(InspectionRecord::Job(job)) => self.operation.kind.needs_barrier(&job.state),
            Err(error) => error.indeterminate,
            _ => false,
        }
    }
}
#[derive(Clone, Debug)]
pub struct ControlObservation {
    pub command_sequence: u64,
    pub operation: ControlIntent,
    pub record: Result<InspectionRecord, String>,
    pub exhausted: bool,
}
impl ControlObservation {
    pub fn from_reply(
        outcome: &ControlOutcome,
        reply: Result<Reply, String>,
        exhausted: bool,
    ) -> Self {
        let minimum = match &outcome.result {
            Ok(InspectionRecord::Job(job)) => job.revision,
            _ => outcome.operation.expected_revision.unwrap_or(1),
        };
        let record = match reply {
            Ok(Reply::Job(job))
                if job.id == outcome.operation.id
                    && job.revision >= minimum
                    && job.revision > 0 =>
            {
                Ok(InspectionRecord::Job(Box::new(job)))
            }
            Ok(Reply::RetiredRecord(receipt))
                if receipt.matches(outcome.operation.id, receipt.previous_revision) =>
            {
                Ok(InspectionRecord::Retired(receipt))
            }
            Ok(Reply::Error(error)) => Err(error.to_string()),
            Err(error) => Err(error),
            _ => Err("Unexpected state observation. Inspect the same UUID to reconcile.".into()),
        };
        Self {
            command_sequence: outcome.completed_command,
            operation: outcome.operation.clone(),
            record,
            exhausted,
        }
    }
    pub(crate) fn needs_more(&self) -> bool {
        match &self.record {
            Ok(InspectionRecord::Job(job)) => self.operation.kind.needs_barrier(&job.state),
            Ok(InspectionRecord::Retired(_)) => false,
            Err(_) => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlPhase {
    AwaitingAck,
    AwaitingBarrier,
    Indeterminate,
    Settled,
    Rejected,
    Reconciled,
}

/// A bounded, explicit policy intention. Its nonce is preserved on uncertainty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileControlIntent {
    pub request_id: Uuid,
    pub action: ProfileControlAction,
    pub expected_revision: u64,
}
impl ProfileControlIntent {
    pub fn from_command(command: &Command) -> Option<Self> {
        let (request_id, expected_revision, action) = match command {
            Command::PauseProfile {
                request_id,
                expected_revision,
            } => (*request_id, *expected_revision, ProfileControlAction::Pause),
            Command::ContinueProfile {
                request_id,
                expected_revision,
            } => (
                *request_id,
                *expected_revision,
                ProfileControlAction::Continue,
            ),
            _ => return None,
        };
        Some(Self {
            request_id,
            action,
            expected_revision,
        })
    }
    pub fn accepts(&self, control: &ProfileControl) -> bool {
        control.matches_operation(self.request_id, self.action, self.expected_revision)
    }
}

#[derive(Clone, Debug)]
pub struct ProfileControlOutcome {
    pub completed_command: u64,
    pub operation: ProfileControlIntent,
    pub result: Result<ProfileControl, ControlFailure>,
}
impl ProfileControlOutcome {
    pub fn from_reply(
        command: &Command,
        completed_command: u64,
        reply: Result<Reply, String>,
    ) -> Option<Self> {
        let operation = ProfileControlIntent::from_command(command)?;
        let result = match reply {
            Ok(Reply::ProfileControl(value)) if operation.accepts(&value) => Ok(value),
            // A committed intent followed by a failed owner-stop/read must
            // preserve uncertainty and its nonce rather than claim rejection.
            Ok(Reply::Error(error)) => {
                let indeterminate = error.code == "profile_control_indeterminate";
                Err(ControlFailure::from_problem(error, indeterminate))
            }
            Err(message) => Err(ControlFailure::transport(message)),
            _ => Err(ControlFailure::local(
                "Unexpected profile-control receipt. Consult the same profile before retrying; this request is not confirmed.",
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
            Ok(control) => !control.barriers_complete(),
            Err(error) => error.indeterminate,
        }
    }
}

/// Acceptance is scoped to a command sequence and nonce. A background Snapshot
/// can finish an acknowledged barrier, but cannot resolve a lost response.
#[derive(Clone, Debug)]
pub struct PendingProfileControl {
    intent: ProfileControlIntent,
    after: u64,
    ack_seen: bool,
    accept_ack: bool,
    accepted: bool,
    read_after: u64,
    read_seen: Option<u64>,
    record: Option<ProfileControl>,
    error: Option<ControlFailure>,
    phase: ControlPhase,
    started: std::time::Instant,
}
impl PendingProfileControl {
    pub fn new(command: &Command, after_issued: u64) -> Option<Self> {
        Some(Self {
            intent: ProfileControlIntent::from_command(command)?,
            after: after_issued,
            ack_seen: false,
            accept_ack: true,
            accepted: false,
            read_after: after_issued.wrapping_add(1),
            read_seen: None,
            record: None,
            error: None,
            phase: ControlPhase::AwaitingAck,
            started: std::time::Instant::now(),
        })
    }
    pub fn intent(&self) -> &ProfileControlIntent {
        &self.intent
    }
    pub fn phase(&self) -> ControlPhase {
        self.phase
    }
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, ControlPhase::Settled | ControlPhase::Rejected)
    }
    pub fn is_waiting(&self) -> bool {
        matches!(
            self.phase,
            ControlPhase::AwaitingAck | ControlPhase::AwaitingBarrier
        )
    }
    pub fn is_indeterminate(&self) -> bool {
        self.phase == ControlPhase::Indeterminate
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_ref().map(|failure| failure.message.as_str())
    }
    pub fn failure(&self) -> Option<&ControlFailure> {
        self.error.as_ref()
    }
    pub fn record(&self) -> Option<&ProfileControl> {
        self.record.as_ref()
    }
    pub fn failed_send(&mut self, error: String) {
        self.error = Some(ControlFailure::local(error, false));
        self.phase = ControlPhase::Rejected;
        self.accept_ack = false;
    }
    pub fn mark_indeterminate(&mut self, error: String) {
        self.error = Some(ControlFailure::local(error, true));
        self.phase = ControlPhase::Indeterminate;
    }
    pub fn connection_replaced(&mut self, after_issued: u64) {
        self.after = after_issued;
        self.read_after = after_issued;
        self.accept_ack = false;
        self.accepted = false;
        self.ack_seen = false;
        self.read_seen = None;
        self.started = std::time::Instant::now();
        self.mark_indeterminate("Connection replaced. Refresh this profile to reconcile the retained request; it was not cancelled or retried.".into());
    }
    fn retain_receipt(&mut self, value: &ProfileControl) -> bool {
        if !self.intent.accepts(value) {
            return false;
        }
        if let Some(previous) = &self.record
            && value.validate_progress_from(previous).is_err()
        {
            return false;
        }
        self.record = Some(value.clone());
        self.accepted = true;
        self.error = None;
        self.phase = if value.barriers_complete() {
            ControlPhase::Settled
        } else {
            ControlPhase::AwaitingBarrier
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
            self.mark_indeterminate("Connection or bounded acknowledgement wait ended. Refresh this profile; the retained request was not cancelled or retried.".into());
            changed = true;
        }
        if self.accept_ack
            && !self.ack_seen
            && let Some(outcome) = view.last_profile_control.as_ref().filter(|outcome| {
                outcome.operation == self.intent
                    && outcome.completed_command == self.after.wrapping_add(1)
            })
        {
            self.ack_seen = true;
            changed = true;
            match &outcome.result {
                Ok(value) if self.retain_receipt(value) => {}
                Ok(_) => self.mark_indeterminate(
                    "The receipt did not match this profile request. Refresh before retrying."
                        .into(),
                ),
                Err(error) => {
                    self.error = Some(error.clone());
                    self.phase = if error.indeterminate {
                        ControlPhase::Indeterminate
                    } else {
                        ControlPhase::Rejected
                    };
                }
            }
        }
        if !self.is_finished()
            && let Some(read) = view.last_profile_control_read.as_ref().filter(|read| {
                let delta = read.completed_command.wrapping_sub(self.read_after);
                delta > 0 && delta < (1_u64 << 63) && self.read_seen != Some(read.completed_command)
            })
        {
            self.read_seen = Some(read.completed_command);
            if let Ok(value) = &read.result
                && self.intent.accepts(value)
            {
                if !self.retain_receipt(value) {
                    self.accepted = false;
                    self.mark_indeterminate("The profile receipt contradicts previous cohort progress. Refresh the retained request; its last valid receipt is kept.".into());
                }
                changed = true;
            }
        }
        if self.accepted
            && !self.is_finished()
            && let Some(error) = &view.profile_control_error
        {
            self.accepted = false;
            self.error = Some(ControlFailure {
                indeterminate: true,
                ..error.clone()
            });
            self.phase = ControlPhase::Indeterminate;
            changed = true;
        }
        if self.accepted
            && !self.is_finished()
            && let Some(value) = &view.profile_control
        {
            if self
                .record
                .as_ref()
                .is_some_and(|previous| previous.same_request(value))
            {
                if self.record.as_ref() != Some(value) {
                    if !self.retain_receipt(value) {
                        self.accepted = false;
                        self.mark_indeterminate("The profile observation contradicts previous cohort progress. Refresh this request; its last valid receipt is kept.".into());
                    }
                    changed = true;
                }
            } else if self
                .record
                .as_ref()
                .is_some_and(|previous| value.revision >= previous.revision)
            {
                self.mark_indeterminate("Another profile request superseded this barrier observation. Refresh to reconcile; its outcome is not inferred.".into());
                self.accepted = false;
                changed = true;
            }
        }
        changed
    }
}
impl ControlPhase {
    pub fn label(self, english: bool) -> &'static str {
        match (self, english) {
            (Self::AwaitingAck, false) => "Esperando confirmación",
            (Self::AwaitingAck, true) => "Awaiting acknowledgement",
            (Self::AwaitingBarrier, false) => "Esperando barrera durable",
            (Self::AwaitingBarrier, true) => "Awaiting durable barrier",
            (Self::Indeterminate, false) => "Resultado sin confirmar; consulta el estado",
            (Self::Indeterminate, true) => "Unconfirmed outcome; inspect current state",
            (Self::Settled, false) => "Estado confirmado",
            (Self::Settled, true) => "Confirmed state",
            (Self::Rejected, false) => "Solicitud rechazada",
            (Self::Rejected, true) => "Request rejected",
            (Self::Reconciled, false) => "Estado consultado; no prueba la aceptación original",
            (Self::Reconciled, true) => "State inspected; original acceptance is unproven",
        }
    }
}
#[derive(Clone, Debug)]
pub struct PendingControl {
    intent: ControlIntent,
    after: u64,
    ack_sequence: Option<u64>,
    accept_ack: bool,
    accepted: bool,
    record: Option<InspectionRecord>,
    error: Option<ControlFailure>,
    phase: ControlPhase,
    started: std::time::Instant,
}
impl PendingControl {
    pub fn new(command: &Command, after_issued: u64) -> Option<Self> {
        Some(Self {
            intent: ControlIntent::from_command(command)?,
            after: after_issued,
            ack_sequence: None,
            accept_ack: true,
            accepted: false,
            record: None,
            error: None,
            phase: ControlPhase::AwaitingAck,
            started: std::time::Instant::now(),
        })
    }
    pub fn intent(&self) -> &ControlIntent {
        &self.intent
    }
    pub fn phase(&self) -> ControlPhase {
        self.phase
    }
    pub fn is_finished(&self) -> bool {
        matches!(
            self.phase,
            ControlPhase::Settled | ControlPhase::Rejected | ControlPhase::Reconciled
        )
    }
    pub fn is_waiting(&self) -> bool {
        matches!(
            self.phase,
            ControlPhase::AwaitingAck | ControlPhase::AwaitingBarrier
        )
    }
    pub fn is_indeterminate(&self) -> bool {
        self.phase == ControlPhase::Indeterminate
    }
    pub fn allows_inspection(&self) -> bool {
        self.is_indeterminate()
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_ref().map(|failure| failure.message.as_str())
    }
    pub fn failure(&self) -> Option<&ControlFailure> {
        self.error.as_ref()
    }
    pub fn record(&self) -> Option<&InspectionRecord> {
        self.record.as_ref()
    }
    pub fn job(&self) -> Option<&Job> {
        match &self.record {
            Some(InspectionRecord::Job(job)) => Some(job),
            _ => None,
        }
    }
    pub fn receipt(&self) -> Option<&RetiredRecord> {
        match &self.record {
            Some(InspectionRecord::Retired(receipt)) => Some(receipt),
            _ => None,
        }
    }
    pub fn failed_send(&mut self, error: String) {
        self.error = Some(ControlFailure::local(error, false));
        self.phase = ControlPhase::Rejected;
        self.accept_ack = false;
    }
    pub fn mark_indeterminate(&mut self, error: String) {
        self.error = Some(ControlFailure::local(error, true));
        self.phase = ControlPhase::Indeterminate;
    }
    pub fn connection_replaced(&mut self, after_issued: u64) {
        self.after = after_issued;
        self.ack_sequence = None;
        self.accept_ack = false;
        self.accepted = false;
        self.started = std::time::Instant::now();
        self.mark_indeterminate("Connection replaced. Inspect this UUID; the original request was not cancelled or retried.".into());
    }
    fn retain(&mut self, record: &InspectionRecord) -> bool {
        if !record.matches(self.intent.id) {
            return false;
        }
        if let InspectionRecord::Job(job) = record
            && self
                .intent
                .expected_revision
                .is_some_and(|expected| job.revision < expected)
        {
            return false;
        }
        let valid = match (&self.record, record) {
            (Some(InspectionRecord::Retired(old)), InspectionRecord::Retired(new)) => old == new,
            (Some(InspectionRecord::Retired(_)), InspectionRecord::Job(_)) => false,
            (Some(InspectionRecord::Job(old)), InspectionRecord::Job(new)) => {
                new.revision >= old.revision
            }
            _ => true,
        };
        if valid {
            self.record = Some(record.clone());
        }
        valid
    }
    pub fn reconcile(&mut self, view: &ClientView) -> bool {
        let mut changed = false;
        if self.is_waiting()
            && ((!view.connected && view.error.is_some())
                || self.started.elapsed() >= std::time::Duration::from_secs(30))
        {
            self.mark_indeterminate("Connection or bounded acknowledgement wait ended. Inspect the same UUID; the request was not cancelled or retried.".into());
            changed = true;
        }
        if self.accept_ack
            && self.ack_sequence.is_none()
            && let Some(outcome) = view
                .last_control
                .as_ref()
                .filter(|o| o.operation == self.intent && o.completed_command > self.after)
        {
            self.ack_sequence = Some(outcome.completed_command);
            changed = true;
            match &outcome.result {
                Ok(record) => {
                    if self.retain(record) {
                        self.accepted = true;
                        self.error = None;
                        self.phase = if self
                            .job()
                            .is_some_and(|job| self.intent.kind.needs_barrier(&job.state))
                        {
                            ControlPhase::AwaitingBarrier
                        } else {
                            ControlPhase::Settled
                        };
                    } else {
                        self.mark_indeterminate("Control result identity/revision did not match the captured request. Inspect this UUID before retrying.".into());
                    }
                }
                Err(error) => {
                    self.error = Some(error.clone());
                    self.phase = if error.indeterminate {
                        ControlPhase::Indeterminate
                    } else {
                        ControlPhase::Rejected
                    };
                }
            }
        }
        if !self.is_finished()
            && let Some(observation) = view.last_control_observation.as_ref().filter(|o| {
                Some(o.command_sequence) == self.ack_sequence && o.operation == self.intent
            })
        {
            match &observation.record {
                Ok(record) if self.retain(record) => {
                    changed = true;
                    if self.accepted
                        && !self
                            .job()
                            .is_some_and(|job| self.intent.kind.needs_barrier(&job.state))
                    {
                        self.phase = ControlPhase::Settled;
                        self.error = None;
                    } else if observation.exhausted {
                        self.mark_indeterminate("The bounded observation ended without a final barrier state. Inspect this UUID; no cancellation was assumed.".into());
                    }
                }
                Err(error) => {
                    self.mark_indeterminate(error.clone());
                    changed = true;
                }
                _ => {}
            }
            if observation.exhausted && !self.is_finished() {
                self.mark_indeterminate("The bounded observation ended without a final barrier state. Inspect this UUID; no cancellation was assumed.".into());
                changed = true;
            }
        }
        if self.is_indeterminate()
            && let Some(inspected) = view.last_inspection.as_ref().filter(|o| {
                o.id == self.intent.id
                    && o.completed_command > self.after
                    && self
                        .ack_sequence
                        .is_none_or(|seq| o.completed_command > seq)
            })
            && let Ok(record) = &inspected.result
            && self.retain(record)
        {
            self.phase = ControlPhase::Reconciled;
            self.error = None;
            changed = true;
        }
        changed
    }
}

/// One shared presentation rule: a receipt wins, and an acknowledged in-flight
/// barrier stays visible until its scoped final observation has arrived.
pub fn select_controlled_job<'a>(
    pending: Option<&'a PendingControl>,
    detail: &'a crate::inspection::RecordDetail,
    snapshot: &'a crate::Snapshot,
    id: Option<Uuid>,
) -> Option<&'a Job> {
    let id = id?;
    if detail.receipt(id).is_some() {
        return None;
    }
    if let Some(control) = pending.filter(|control| control.intent.id == id) {
        if control.receipt().is_some() {
            return None;
        }
        if control.phase() == ControlPhase::AwaitingBarrier
            && let Some(job) = control.job()
        {
            return Some(job);
        }
    }
    crate::inspection::select_job(detail, snapshot, Some(id))
}

#[cfg(test)]
mod profile_tests {
    use super::*;

    fn job(id: Uuid) -> Job {
        Job {
            placement: Default::default(),
            mirror_origins: vec![],
            policy: Default::default(),
            metrics: Default::default(),
            expected_sha256: None,
            verification: Default::default(),
            durable_bytes: 0,
            resumable: false,
            id,
            revision: 2,
            generation: 0,
            name: "file.bin".into(),
            source: "https://example.invalid".into(),
            destination: "file.bin".into(),
            state: JobState::Paused,
            received: 0,
            total: None,
            local_sha256: None,
            problem: None,
        }
    }

    #[test]
    fn finished_rejections_keep_exact_problem_for_job_and_profile_controls() {
        for code in ["revision_conflict", "another_code"] {
            let id = Uuid::new_v4();
            let nonce = Uuid::new_v4();
            let job_command = Command::Pause {
                id,
                expected_revision: Some(1),
            };
            let profile_command = command(nonce);
            let mut problem = Problem::new(
                code,
                "revision_conflict profile_control_indeterminate are diagnostic text",
                "Keep the draft and inspect the captured revision",
            );
            problem.abbreviated = true;
            let diagnostic = problem.to_string();
            let mut job_pending = PendingControl::new(&job_command, 8).unwrap();
            let mut profile_pending = PendingProfileControl::new(&profile_command, 8).unwrap();
            let mut view = ClientView {
                connected: true,
                last_control: ControlOutcome::from_reply(
                    &job_command,
                    9,
                    Ok(Reply::Error(problem.clone())),
                ),
                last_profile_control: ProfileControlOutcome::from_reply(
                    &profile_command,
                    9,
                    Ok(Reply::Error(problem.clone())),
                ),
                ..Default::default()
            };
            assert!(job_pending.reconcile(&view));
            assert!(profile_pending.reconcile(&view));
            for failure in [
                job_pending.failure().unwrap(),
                profile_pending.failure().unwrap(),
            ] {
                assert_eq!(failure.problem.as_ref(), Some(&problem));
                assert_eq!(failure.code(), Some(code));
                assert!(!failure.indeterminate);
            }
            assert_eq!(job_pending.error(), Some(diagnostic.as_str()));
            assert_eq!(profile_pending.error(), Some(diagnostic.as_str()));
            assert_eq!(job_pending.phase(), ControlPhase::Rejected);
            assert_eq!(profile_pending.phase(), ControlPhase::Rejected);
            assert!(job_pending.is_finished() && profile_pending.is_finished());

            view.snapshot.jobs = vec![job(id)];
            view.profile_control = Some(paused(nonce, false));
            view.last_inspection = Some(crate::client::InspectionOutcome {
                completed_command: 10,
                id,
                result: Ok(InspectionRecord::Job(Box::new(job(id)))),
            });
            view.last_profile_control_read = Some(crate::client::ProfileControlReadOutcome {
                completed_command: 10,
                result: Ok(paused(nonce, false)),
            });
            assert!(!job_pending.reconcile(&view));
            assert!(!profile_pending.reconcile(&view));
            assert_eq!(
                job_pending.failure().unwrap().problem.as_ref(),
                Some(&problem)
            );
            assert_eq!(
                profile_pending.failure().unwrap().problem.as_ref(),
                Some(&problem)
            );
        }
    }

    #[test]
    fn local_and_transport_failures_never_infer_codes_for_pending_controls() {
        let id = Uuid::new_v4();
        let nonce = Uuid::new_v4();
        let job_command = Command::Pause {
            id,
            expected_revision: Some(1),
        };
        let profile_command = command(nonce);
        let diagnostic = "revision_conflict profile_control_indeterminate";
        let mut job_pending = PendingControl::new(&job_command, 0).unwrap();
        let mut profile_pending = PendingProfileControl::new(&profile_command, 0).unwrap();
        job_pending.failed_send(diagnostic.into());
        profile_pending.failed_send(diagnostic.into());
        for failure in [
            job_pending.failure().unwrap(),
            profile_pending.failure().unwrap(),
        ] {
            assert!(failure.code().is_none());
            assert!(!failure.indeterminate);
        }
        assert!(job_pending.is_finished() && profile_pending.is_finished());
        job_pending.mark_indeterminate(diagnostic.into());
        profile_pending.mark_indeterminate(diagnostic.into());
        for failure in [
            job_pending.failure().unwrap(),
            profile_pending.failure().unwrap(),
        ] {
            assert!(failure.code().is_none());
            assert!(failure.indeterminate);
        }

        let mut job_pending = PendingControl::new(&job_command, 8).unwrap();
        let mut profile_pending = PendingProfileControl::new(&profile_command, 8).unwrap();
        let view = ClientView {
            connected: true,
            last_control: ControlOutcome::from_reply(&job_command, 9, Err(diagnostic.into())),
            last_profile_control: ProfileControlOutcome::from_reply(
                &profile_command,
                9,
                Err(diagnostic.into()),
            ),
            ..Default::default()
        };
        job_pending.reconcile(&view);
        profile_pending.reconcile(&view);
        assert!(job_pending.is_indeterminate() && profile_pending.is_indeterminate());
        assert_eq!(job_pending.intent().id, id);
        assert_eq!(profile_pending.intent().request_id, nonce);
        for failure in [
            job_pending.failure().unwrap(),
            profile_pending.failure().unwrap(),
        ] {
            assert!(failure.problem.is_none());
            assert!(failure.code().is_none());
            assert_eq!(failure.message, diagnostic);
            assert!(failure.indeterminate);
        }
    }

    #[test]
    fn lost_job_ack_ignores_snapshot_and_requires_fresh_exact_inspection() {
        let id = Uuid::new_v4();
        let command = Command::Pause {
            id,
            expected_revision: Some(1),
        };
        let mut pending = PendingControl::new(&command, 8).unwrap();
        let mut view = ClientView {
            connected: true,
            snapshot: crate::Snapshot {
                jobs: vec![job(id)],
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(!pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingAck);
        view.last_control =
            ControlOutcome::from_reply(&command, 9, Err("revision_conflict transport text".into()));
        assert!(pending.reconcile(&view));
        assert!(pending.is_indeterminate());
        assert!(pending.failure().unwrap().code().is_none());
        assert!(pending.record().is_none());
        assert!(
            !pending.reconcile(&view),
            "snapshot is not an acknowledgement"
        );
        for (inspected_id, sequence) in [(Uuid::new_v4(), 10), (id, 9)] {
            view.last_inspection = Some(crate::client::InspectionOutcome {
                completed_command: sequence,
                id: inspected_id,
                result: Ok(InspectionRecord::Job(Box::new(job(inspected_id)))),
            });
            assert!(!pending.reconcile(&view));
            assert!(pending.is_indeterminate());
        }
        view.last_inspection = Some(crate::client::InspectionOutcome {
            completed_command: 10,
            id,
            result: Ok(InspectionRecord::Job(Box::new(job(id)))),
        });
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Reconciled);
        assert_eq!(pending.job().unwrap().id, id);
        assert!(pending.failure().is_none());
        assert!(pending.error().is_none());
    }

    #[test]
    fn failure_codes_come_only_from_the_retained_problem_not_its_diagnostic() {
        let mut problem = Problem::new(
            "another_code",
            "schedule_conflict and profile_control_indeterminate are diagnostic text",
            "Keep the structured code",
        );
        problem.abbreviated = true;
        let diagnostic = problem.to_string();
        let failure = ControlFailure::from_problem(problem.clone(), false);
        assert_eq!(failure.code(), Some("another_code"));
        assert_eq!(failure.problem.as_ref(), Some(&problem));
        assert_eq!(failure.message, diagnostic);
        assert_eq!(failure.to_string(), diagnostic);
        assert!(!failure.indeterminate);
        for failure in [
            ControlFailure::transport(diagnostic.clone()),
            ControlFailure::local(diagnostic.clone(), false),
        ] {
            assert!(failure.code().is_none());
            assert!(failure.problem.is_none());
            assert_eq!(failure.message, diagnostic);
        }
        assert!(ControlFailure::transport("not connected").indeterminate);
        assert!(!ControlFailure::local("not queued", false).indeterminate);
    }

    #[test]
    fn contradictory_snapshot_or_exact_read_keeps_acknowledged_cohort_and_requires_reconciliation()
    {
        for direct_read in [false, true] {
            for mutation in 0..3 {
                let id = Uuid::new_v4();
                let command = command(id);
                let mut previous = paused(id, true);
                previous.cohort_total = 3;
                previous.pending = 1;
                previous.paused = 1;
                previous.skipped = 1;
                let mut pending = PendingProfileControl::new(&command, 0).unwrap();
                let mut view = ClientView {
                    connected: true,
                    profile_control: Some(previous.clone()),
                    last_profile_control: ProfileControlOutcome::from_reply(
                        &command,
                        1,
                        Ok(Reply::ProfileControl(previous.clone())),
                    ),
                    ..Default::default()
                };
                assert!(pending.reconcile(&view));
                assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
                let mut invalid = previous.clone();
                match mutation {
                    0 => {
                        invalid.cohort_total = 0;
                        invalid.pending = 0;
                        invalid.paused = 0;
                        invalid.skipped = 0;
                        invalid.phase = crate::ProfileControlPhase::Paused;
                    }
                    1 => {
                        invalid.pending = 2;
                        invalid.paused = 0;
                    }
                    _ => {
                        invalid.skipped = 0;
                        invalid.paused = 2;
                    }
                }
                invalid.validate().unwrap();
                if direct_read {
                    view.last_profile_control_read =
                        Some(crate::client::ProfileControlReadOutcome {
                            completed_command: 2,
                            result: Ok(invalid),
                        });
                } else {
                    view.profile_control = Some(invalid);
                }
                assert!(pending.reconcile(&view));
                assert!(pending.is_indeterminate());
                assert_eq!(pending.record(), Some(&previous));
                let mut next = previous.clone();
                next.pending = 0;
                next.paused = 0;
                next.skipped = 3;
                next.phase = crate::ProfileControlPhase::Paused;
                view.profile_control = Some(next.clone());
                view.last_profile_control_read = Some(crate::client::ProfileControlReadOutcome {
                    completed_command: 3,
                    result: Ok(next.clone()),
                });
                assert!(pending.reconcile(&view));
                assert_eq!(pending.phase(), ControlPhase::Settled);
                assert_eq!(pending.record(), Some(&next));
            }
        }
    }

    #[test]
    fn durable_intent_error_remains_unknown_until_exact_read_and_final_barrier() {
        let id = Uuid::new_v4();
        let command = command(id);
        let mut pending = PendingProfileControl::new(&command, 8).unwrap();
        let mut view = ClientView {
            connected: true,
            profile_control: Some(paused(id, false)),
            last_profile_control: ProfileControlOutcome::from_reply(
                &command,
                9,
                Ok(Reply::Error(crate::Problem::new(
                    "profile_control_indeterminate",
                    "Durable request; stopping owners failed",
                    "Preserve this request and refresh after recovery",
                ))),
            ),
            ..Default::default()
        };
        let outcome = view.last_profile_control.as_ref().unwrap();
        assert!(outcome.result.as_ref().unwrap_err().indeterminate);
        assert!(outcome.needs_observation());
        assert!(pending.reconcile(&view));
        assert!(
            pending.is_indeterminate(),
            "background Paused is not this failed response's ACK"
        );
        let failure = pending.failure().unwrap();
        assert_eq!(failure.code(), Some("profile_control_indeterminate"));
        assert_eq!(
            failure.problem,
            outcome.result.as_ref().unwrap_err().problem
        );
        assert_eq!(pending.intent().request_id, id);
        view.profile_control = Some(paused(id, true));
        view.last_profile_control_read = Some(crate::client::ProfileControlReadOutcome {
            completed_command: 10,
            result: Ok(paused(id, true)),
        });
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        assert!(pending.failure().is_none());
        view.profile_control = Some(paused(id, false));
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Settled);
    }

    fn paused(request_id: Uuid, pending: bool) -> ProfileControl {
        ProfileControl {
            revision: 1,
            epoch: 1,
            admission_paused: true,
            phase: if pending {
                crate::ProfileControlPhase::Pausing
            } else {
                crate::ProfileControlPhase::Paused
            },
            cohort_total: 1,
            pending: u16::from(pending),
            paused: u16::from(!pending),
            request_id: Some(request_id),
            action: Some(ProfileControlAction::Pause),
            ..Default::default()
        }
    }
    fn command(request_id: Uuid) -> Command {
        Command::PauseProfile {
            request_id,
            expected_revision: 0,
        }
    }

    #[test]
    fn acknowledged_profile_barrier_progresses_without_turning_background_state_into_an_ack() {
        let id = Uuid::new_v4();
        let command = command(id);
        let mut pending = PendingProfileControl::new(&command, u64::MAX).unwrap();
        let mut view = ClientView {
            connected: true,
            profile_control: Some(paused(id, false)),
            ..Default::default()
        };
        assert!(!pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingAck);
        view.last_profile_control = ProfileControlOutcome::from_reply(
            &command,
            0,
            Ok(Reply::ProfileControl(paused(id, true))),
        );
        view.profile_control = Some(paused(id, true));
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        view.profile_control = Some(paused(id, false));
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Settled);
    }

    #[test]
    fn lost_profile_response_needs_fresh_explicit_exact_receipt_even_after_reconnection() {
        let id = Uuid::new_v4();
        let command = command(id);
        let mut pending = PendingProfileControl::new(&command, 4).unwrap();
        let mut view = ClientView {
            connected: true,
            profile_control: Some(paused(id, false)),
            last_profile_control: ProfileControlOutcome::from_reply(
                &command,
                5,
                Err("response lost".into()),
            ),
            ..Default::default()
        };
        assert!(pending.reconcile(&view));
        assert!(pending.is_indeterminate());
        view.last_profile_control_read = Some(crate::client::ProfileControlReadOutcome {
            completed_command: 4,
            result: Ok(paused(id, false)),
        });
        assert!(!pending.reconcile(&view));
        view.last_profile_control_read = Some(crate::client::ProfileControlReadOutcome {
            completed_command: 6,
            result: Ok(paused(Uuid::new_v4(), false)),
        });
        pending.reconcile(&view);
        assert!(pending.is_indeterminate());
        pending.connection_replaced(u64::MAX);
        view.last_profile_control_read = Some(crate::client::ProfileControlReadOutcome {
            completed_command: 0,
            result: Ok(paused(id, false)),
        });
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Settled);
    }

    #[test]
    fn foreign_ack_sequence_cannot_confirm_and_explicit_rejection_is_definitive() {
        let id = Uuid::new_v4();
        let command = command(id);
        let mut pending = PendingProfileControl::new(&command, 10).unwrap();
        let mut view = ClientView {
            connected: true,
            last_profile_control: ProfileControlOutcome::from_reply(
                &command,
                12,
                Ok(Reply::ProfileControl(paused(id, false))),
            ),
            ..Default::default()
        };
        assert!(!pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingAck);
        view.last_profile_control = ProfileControlOutcome::from_reply(
            &command,
            11,
            Ok(Reply::Error(crate::Problem::new(
                "stale_revision",
                "Revision changed",
                "Refresh",
            ))),
        );
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Rejected);
        view.profile_control = Some(paused(id, false));
        assert!(!pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Rejected);
    }
}
