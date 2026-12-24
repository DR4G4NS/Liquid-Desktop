//! One selected detail, independently of residency in the control Snapshot.
//! Missing from a Snapshot never acknowledges a mutation or proves retirement.
use crate::{
    Job, Snapshot, Uuid, client::InspectionOutcome, controls::ControlFailure,
    library::RetiredRecord,
};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub enum InspectionRecord {
    Job(Box<Job>),
    Retired(RetiredRecord),
}
impl InspectionRecord {
    pub fn matches(&self, id: Uuid) -> bool {
        match self {
            Self::Job(job) => job.id == id && job.revision > 0,
            Self::Retired(receipt) => receipt.matches(id, receipt.previous_revision),
        }
    }
}

#[derive(Clone)]
enum DetailFailure {
    /// A local continuity cause is distinct from identical remote text.
    Continuity(ControlFailure),
    /// Only a valid Job read behind another Job of the same UUID. Remote
    /// diagnostics, malformed replies and a retired identity never enter here.
    Superseded(ControlFailure),
    Other(ControlFailure),
}
impl DetailFailure {
    fn continuity() -> Self {
        Self::Continuity(ControlFailure::local(EVENT_CONTINUITY_ERROR, true))
    }
    fn failure(&self) -> &ControlFailure {
        match self {
            Self::Continuity(failure) | Self::Superseded(failure) | Self::Other(failure) => failure,
        }
    }
}

const RECOVERY_WINDOW: Duration = Duration::from_secs(10);
const RECOVERY_INTERVAL: Duration = Duration::from_secs(2);
const RECOVERY_LIMIT: u8 = 2;

#[derive(Clone, Default)]
struct DetailRecovery {
    since: Option<Instant>,
    last: Option<Instant>,
    attempted_revision: Option<u64>,
    attempts: u8,
    deadline: Option<Instant>,
}

#[derive(Clone)]
struct InspectedRevision {
    id: Uuid,
    revision: u64,
    generation: u64,
    state: crate::JobState,
}
impl InspectedRevision {
    fn matches(&self, job: &Job) -> bool {
        self.id == job.id
            && self.revision == job.revision
            && self.generation == job.generation
            && self.state == job.state
    }
}

#[derive(Clone, Default)]
pub struct RecordDetail {
    id: Option<Uuid>,
    after: Option<u64>,
    record: Option<InspectionRecord>,
    error: Option<DetailFailure>,
    observed_cursor: u64,
    seen_events: u64,
    reset_epoch: u64,
    continuity_epoch: u64,
    pending_continuity: Option<u64>,
    uncertain: bool,
    recovery: DetailRecovery,
    confirmed: Option<InspectedRevision>,
}
impl RecordDetail {
    pub fn observed_cursor(&self) -> u64 {
        self.observed_cursor
    }
    pub fn uncertain(&self) -> bool {
        self.uncertain
    }
    /// Provenance of the explicit Inspect only. The caller may display a
    /// newer hot/catalog job; confirm that very same revision, not its UUID alone.
    pub fn confirmed_revision(&self, displayed: &Job) -> Option<u64> {
        if self.pending() || self.error.is_some() || self.uncertain {
            return None;
        }
        let confirmed = self.confirmed.as_ref()?;
        (confirmed.matches(displayed) && confirmed.matches(self.job(displayed.id)?))
            .then_some(confirmed.revision)
    }
    /// Loss of event continuity requires a new observation of this UUID. A cold
    /// disappearance alone establishes no state, ownership or control result.
    pub fn observe_view(&mut self, view: &crate::client::ClientView) -> bool {
        let gap = view
            .events
            .iter()
            .find(|event| event.sequence > self.seen_events)
            .is_some_and(|event| self.seen_events.checked_add(1) != Some(event.sequence))
            || (view.events_cursor > self.seen_events && view.events.is_empty());
        let reset = view.event_reset_epoch != self.reset_epoch;
        let mut changed = false;
        if gap || reset {
            self.confirmed = None;
            self.continuity_epoch = self.continuity_epoch.saturating_add(1);
            if matches!(self.record, Some(InspectionRecord::Job(_))) {
                self.uncertain = true;
                // Repairing the stream must not clear a separate failed
                // explicit read (including a remote denial or older receipt).
                if self.error.is_none() {
                    self.error = Some(DetailFailure::continuity());
                }
                changed = true;
            }
        }
        self.reset_epoch = view.event_reset_epoch;
        let hot_changed = self.observe(&view.snapshot);
        let hot_current = hot_changed && view.snapshot.cursor >= view.events_cursor;
        let event_changed = self.observe_events(&view.events);
        if self.uncertain && (hot_current || event_changed) {
            self.uncertain = false;
            if matches!(&self.error, Some(DetailFailure::Continuity(_))) {
                self.error = None;
            }
            changed = true;
        }
        self.seen_events = view.events_cursor;
        if self.uncertain
            && let Some(InspectionRecord::Job(job)) = &mut self.record
        {
            job.metrics = Default::default();
        }
        changed || hot_changed || event_changed
    }
    /// Durable transitions can refresh a selected cold record. They never settle
    /// PendingControl: its acknowledgement/barrier remains separately scoped.
    pub fn observe_events(&mut self, events: &[crate::DurableEvent]) -> bool {
        let Some(id) = self.id else { return false };
        let mut changed = false;
        for event in events {
            match &event.change {
                crate::EventChange::Retired { receipt } if receipt.id == id => {
                    changed |= self.retire(receipt);
                }
                crate::EventChange::Job { job } if job.id == id && job.revision > 0 => {
                    if event.sequence <= self.observed_cursor {
                        continue;
                    }
                    if self.receipt(id).is_some()
                        || self.job(id).is_some_and(|old| {
                            old.revision > job.revision || old.generation > job.generation
                        })
                    {
                        continue;
                    }
                    self.record = Some(InspectionRecord::Job(job.clone()));
                    self.observed_cursor = event.sequence;
                    changed = true;
                }
                _ => {}
            }
        }
        changed
    }
    pub fn select_id(&mut self, id: Uuid) {
        if self.id != Some(id) {
            // A different UUID needs fresh per-record state. The event stream
            // belongs to the profile: an already observed reset or truncated
            // history must not invalidate the Inspect we are about to send.
            *self = Self {
                id: Some(id),
                seen_events: self.seen_events,
                reset_epoch: self.reset_epoch,
                continuity_epoch: self.continuity_epoch,
                ..Self::default()
            };
        }
    }
    pub fn observe_control(&mut self, control: &crate::controls::PendingControl) -> bool {
        let Some(id) = self.id else { return false };
        let Some(record) = control.record().filter(|record| record.matches(id)) else {
            return false;
        };
        match record {
            InspectionRecord::Retired(receipt) => self.retire(receipt),
            InspectionRecord::Job(job) => {
                if self.receipt(id).is_some()
                    || self.job(id).is_some_and(|old| old.revision > job.revision)
                {
                    return false;
                }
                if !self.job(id).is_some_and(|old| {
                    old.revision == job.revision
                        && old.generation == job.generation
                        && self.observed_cursor > 0
                }) {
                    self.record = Some(record.clone());
                    self.observed_cursor = 0;
                }
                true
            }
        }
    }
    pub fn begin(&mut self, id: Uuid, after: u64) {
        self.select_id(id);
        self.confirmed = None;
        self.recovery.deadline = None;
        self.after = Some(after);
        self.pending_continuity = Some(self.continuity_epoch);
        self.error = None;
    }

    /// Begin at most one automatic read per observed revision of the current
    /// selection. A failed episode stays exhausted until explicit observation;
    /// polling the view alone never starts a new budget.
    pub fn begin_superseded_read(&mut self, id: Uuid, after: u64, now: Instant) -> bool {
        if self.pending()
            || self.uncertain
            || !matches!(self.error, Some(DetailFailure::Superseded(_)))
        {
            return false;
        }
        let Some(revision) = self.job(id).map(|job| job.revision) else {
            return false;
        };
        self.begin_bounded_read(id, revision, after, now)
    }

    /// The inspector may have read the job *before* its terminal transition.
    /// Metrics alone do not change a receipt. Only a later visible terminal
    /// revision with a prior explicit receipt is eligible for one more read.
    pub fn terminal_to_confirm(&self, displayed: &Job) -> Option<u64> {
        let prior = self.confirmed.as_ref()?;
        let retained = self.job(displayed.id)?;
        (displayed.state.is_terminal()
            && !self.pending()
            && !self.uncertain
            && self.error.is_none()
            && prior.id == displayed.id
            && displayed.revision > prior.revision
            && displayed.generation >= prior.generation
            && retained.revision == displayed.revision
            && retained.generation == displayed.generation
            && retained.state == displayed.state)
            .then_some(displayed.revision)
    }

    pub fn begin_visible_terminal_read(
        &mut self,
        id: Uuid,
        revision: u64,
        after: u64,
        now: Instant,
    ) -> bool {
        if self.job(id).and_then(|job| self.terminal_to_confirm(job)) != Some(revision) {
            return false;
        }
        self.begin_bounded_read(id, revision, after, now)
    }

    fn begin_bounded_read(&mut self, id: Uuid, revision: u64, after: u64, now: Instant) -> bool {
        let r = &mut self.recovery;
        if r.attempted_revision.is_some_and(|last| revision <= last)
            || r.attempts >= RECOVERY_LIMIT
            || r.last
                .is_some_and(|last| now.saturating_duration_since(last) < RECOVERY_INTERVAL)
        {
            return false;
        }
        let deadline = *r.since.get_or_insert(now) + RECOVERY_WINDOW;
        if now >= deadline {
            return false;
        }
        r.attempted_revision = Some(revision);
        r.last = Some(now);
        r.attempts += 1;
        self.begin(id, after);
        self.recovery.deadline = Some(deadline);
        true
    }

    /// Forget the expired sequence before matching a reply; a late read must
    /// never clear the guard or authorize a control on the retained detail.
    pub fn expire_superseded_read(&mut self, now: Instant) -> bool {
        if self.recovery.deadline.is_none_or(|deadline| now < deadline) {
            return false;
        }
        self.recovery.deadline = None;
        self.after = None;
        self.pending_continuity = None;
        self.error = Some(DetailFailure::Other(ControlFailure::local(
            "Inspection timed out. Refresh this UUID to obtain its current revision.",
            true,
        )));
        true
    }
    pub fn apply(&mut self, outcome: &InspectionOutcome) -> bool {
        if self.id != Some(outcome.id)
            || self.after.and_then(|after| after.checked_add(1)) != Some(outcome.completed_command)
        {
            return false;
        }
        self.after = None;
        self.recovery.deadline = None;
        let continuity_current = self.pending_continuity.take() == Some(self.continuity_epoch);
        match &outcome.result {
            Ok(record) if record.matches(outcome.id) => {
                // An older explicit read must not roll back a newer observed
                // revision or resurrect a receipt already accepted for this id.
                let mut superseded = false;
                let replace = match (&self.record, record) {
                    (Some(InspectionRecord::Retired(_)), InspectionRecord::Job(_)) => false,
                    (Some(InspectionRecord::Job(old)), InspectionRecord::Job(new)) => {
                        superseded =
                            new.revision < old.revision && new.generation <= old.generation;
                        new.revision >= old.revision
                            && new.generation >= old.generation
                            && (new.revision != old.revision
                                || (new.generation == old.generation && new.state == old.state))
                    }
                    _ => true,
                };
                if replace {
                    // Inspect has no event watermark. At an equal revision keep
                    // the sequenced progress observation instead of guessing
                    // whether an in-flight adoption checkpoint preceded it.
                    let same_observed = match (&self.record, record) {
                        (Some(InspectionRecord::Job(old)), InspectionRecord::Job(new)) => {
                            old.revision == new.revision
                                && old.generation == new.generation
                                && self.observed_cursor > 0
                        }
                        _ => false,
                    };
                    if !same_observed {
                        self.record = Some(record.clone());
                        self.observed_cursor = 0;
                    }
                    self.error = None;
                } else if superseded {
                    self.error = Some(DetailFailure::Superseded(ControlFailure::local(
                        "The inspection is older than the selected record; refresh this UUID.",
                        true,
                    )));
                } else {
                    self.error = Some(DetailFailure::Other(ControlFailure::local(
                        "The inspection conflicts with the selected record. Refresh this UUID.",
                        true,
                    )));
                }
            }
            Ok(_) => {
                self.error = Some(DetailFailure::Other(ControlFailure::local(
                    "Inspection response did not match the selected UUID. Refresh this record.",
                    true,
                )))
            }
            Err(error) => self.error = Some(DetailFailure::Other(error.clone())),
        }
        if self.uncertain {
            if continuity_current && self.error.is_none() {
                self.uncertain = false;
            } else {
                if self.error.is_none() {
                    self.error = Some(DetailFailure::continuity());
                }
                if let Some(InspectionRecord::Job(job)) = &mut self.record {
                    job.metrics = Default::default();
                }
            }
        }
        if self.error.is_none() && !self.uncertain {
            self.recovery.since = None;
            self.recovery.attempts = 0;
            if continuity_current && let Ok(InspectionRecord::Job(job)) = &outcome.result {
                self.confirmed = Some(InspectedRevision {
                    id: job.id,
                    revision: job.revision,
                    generation: job.generation,
                    state: job.state.clone(),
                });
            }
        }
        true
    }
    /// A resident observation can refresh progress, but absence is not deletion.
    pub fn observe(&mut self, snapshot: &Snapshot) -> bool {
        let Some(id) = self.id else { return false };
        if matches!(self.record, Some(InspectionRecord::Retired(_))) {
            return false;
        }
        let Some(job) = snapshot.jobs.iter().find(|job| job.id == id) else {
            return false;
        };
        if snapshot.cursor < self.observed_cursor
            || self
                .job(id)
                .is_some_and(|old| old.revision > job.revision || old.generation > job.generation)
        {
            return false;
        }
        if self.job(id).is_some_and(|old| {
            old.revision == job.revision
                && (old.generation != job.generation
                    || old.state != job.state
                    || (snapshot.cursor == self.observed_cursor
                        && old.durable_bytes != job.durable_bytes))
        }) {
            return false;
        }
        self.record = Some(InspectionRecord::Job(Box::new(job.clone())));
        self.observed_cursor = snapshot.cursor;
        true
    }
    pub fn job(&self, id: Uuid) -> Option<&Job> {
        if self.id != Some(id) {
            return None;
        }
        match &self.record {
            Some(InspectionRecord::Job(job)) => Some(job),
            _ => None,
        }
    }
    pub fn receipt(&self, id: Uuid) -> Option<&RetiredRecord> {
        if self.id != Some(id) {
            return None;
        }
        match &self.record {
            Some(InspectionRecord::Retired(receipt)) => Some(receipt),
            _ => None,
        }
    }
    pub fn pending(&self) -> bool {
        self.after.is_some()
    }
    pub fn error(&self) -> Option<&str> {
        self.failure().map(|failure| failure.message.as_str())
    }
    pub fn failure(&self) -> Option<&ControlFailure> {
        self.error.as_ref().map(DetailFailure::failure)
    }
    pub fn failed_send(&mut self, error: String) {
        self.recovery.deadline = None;
        self.after = None;
        self.pending_continuity = None;
        self.error = Some(DetailFailure::Other(ControlFailure::transport(error)));
    }
    pub fn retire(&mut self, receipt: &RetiredRecord) -> bool {
        if self.id != Some(receipt.id) || !receipt.matches(receipt.id, receipt.previous_revision) {
            return false;
        }
        self.record = Some(InspectionRecord::Retired(receipt.clone()));
        self.confirmed = None;
        self.recovery = DetailRecovery::default();
        self.observed_cursor = receipt.sequence;
        self.after = None;
        self.pending_continuity = None;
        self.uncertain = false;
        self.error = None;
        true
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

const EVENT_CONTINUITY_ERROR: &str = "Event observations lost continuity. This is the last known record, not a current execution state. Refresh this same UUID; no pending operation was confirmed.";

pub fn select_job<'a>(
    detail: &'a RecordDetail,
    snapshot: &'a Snapshot,
    id: Option<Uuid>,
) -> Option<&'a Job> {
    let id = id?;
    if detail.receipt(id).is_some() {
        return None;
    }
    let selected = detail.job(id);
    match snapshot.jobs.iter().find(|job| job.id == id) {
        Some(resident)
            if selected.is_none_or(|selected| resident.revision >= selected.revision) =>
        {
            Some(resident)
        }
        _ => selected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{JobState, Problem, client::ClientView};

    fn record(id: Uuid) -> Job {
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
            revision: (1u64 << 53) + 1,
            generation: 0,
            name: "retained.bin".into(),
            source: "https://example.test".into(),
            destination: "retained.bin".into(),
            state: JobState::Held,
            received: 0,
            total: None,
            local_sha256: None,
            problem: None,
        }
    }

    fn exact(job: &Job, sequence: u64) -> InspectionOutcome {
        InspectionOutcome {
            id: job.id,
            completed_command: sequence,
            result: Ok(InspectionRecord::Job(Box::new(job.clone()))),
        }
    }

    #[test]
    fn selecting_a_cold_record_keeps_the_observed_stream_position() {
        let first = record(Uuid::new_v4());
        let next = record(Uuid::new_v4());
        // On attaching to a busy profile the retained stream can start at
        // a snapshot/reset instead of carrying all earlier durable events.
        let mut view = ClientView {
            events_cursor: 512,
            event_reset_epoch: 1,
            ..Default::default()
        };
        let mut detail = RecordDetail::default();
        detail.observe_view(&view);
        detail.begin(first.id, 0);
        detail.observe_view(&view);
        assert!(detail.apply(&exact(&first, 1)));
        assert_eq!(detail.confirmed_revision(&first), Some(first.revision));

        detail.begin(next.id, 1);
        assert_eq!(detail.confirmed_revision(&first), None);
        detail.observe_view(&view);
        assert!(detail.apply(&exact(&next, 2)));
        assert_eq!(detail.confirmed_revision(&next), Some(next.revision));

        // A real gap *after* issuing Inspect still invalidates the receipt.
        detail.begin(first.id, 2);
        view.events_cursor += 1;
        detail.observe_view(&view);
        assert!(detail.apply(&exact(&first, 3)));
        assert_eq!(detail.confirmed_revision(&first), None);
    }

    fn superseded() -> (RecordDetail, Job, Job) {
        let old = record(Uuid::new_v4());
        let mut current = old.clone();
        current.revision += 1;
        current.state = JobState::Completed;
        let mut detail = RecordDetail::default();
        detail.begin(old.id, 0);
        assert!(detail.observe(&Snapshot {
            cursor: 2,
            jobs: vec![current.clone()],
            ..Default::default()
        }));
        assert!(detail.apply(&exact(&old, 1)));
        assert!(detail.error().is_some());
        assert_eq!(detail.job(current.id).unwrap().revision, current.revision);
        (detail, old, current)
    }

    #[test]
    fn superseded_inspect_badges_require_explicit_provenance_for_the_displayed_revision() {
        let (mut detail, _, current) = superseded();
        assert_eq!(detail.confirmed_revision(&current), None);
        let now = Instant::now();
        assert!(detail.begin_superseded_read(current.id, 1, now));
        assert!(detail.apply(&exact(&current, 2)));
        assert_eq!(detail.confirmed_revision(&current), Some(current.revision));
        let mut progress = current.clone();
        progress.received += 1;
        assert!(detail.observe(&Snapshot {
            cursor: 3,
            jobs: vec![progress.clone()],
            ..Default::default()
        }));
        assert_eq!(detail.confirmed_revision(&progress), Some(current.revision));
        let mut next = progress.clone();
        next.revision += 1;
        assert_eq!(
            detail.confirmed_revision(&next),
            None,
            "a newer catalog row is not the inspected revision"
        );
        assert!(detail.observe(&Snapshot {
            cursor: 4,
            jobs: vec![next.clone()],
            ..Default::default()
        }));
        assert_eq!(
            detail.confirmed_revision(&current),
            None,
            "the retained detail advanced too"
        );
        assert_eq!(
            detail.confirmed_revision(&next),
            None,
            "hot observation is not an explicit receipt"
        );
        detail.begin(next.id, 2);
        assert_eq!(detail.confirmed_revision(&next), None);
        assert!(detail.apply(&exact(&next, 3)));
        assert_eq!(detail.confirmed_revision(&next), Some(next.revision));
        let mut foreign = next.clone();
        foreign.id = Uuid::new_v4();
        assert_eq!(detail.confirmed_revision(&foreign), None);
        let mut contradictory = next.clone();
        contradictory.generation += 1;
        assert_eq!(detail.confirmed_revision(&contradictory), None);
        detail.observe_view(&ClientView {
            event_reset_epoch: 1,
            snapshot: Snapshot {
                cursor: 5,
                jobs: vec![next.clone()],
                ..Default::default()
            },
            ..Default::default()
        });
        assert_eq!(
            detail.confirmed_revision(&next),
            None,
            "stream recovery is not an Inspect"
        );
        detail.begin(next.id, 3);
        assert!(detail.apply(&exact(&next, 4)));
        assert!(detail.retire(&RetiredRecord {
            id: next.id,
            previous_revision: next.revision,
            revision: next.revision + 1,
            sequence: 6,
        }));
        assert_eq!(detail.confirmed_revision(&next), None);
    }

    #[test]
    fn superseded_inspect_later_terminal_revision_gets_one_explicit_receipt() {
        let t = Instant::now();
        for terminal in [
            JobState::Completed,
            JobState::Failed,
            JobState::Interrupted,
            JobState::Cancelled,
        ] {
            let mut job = record(Uuid::new_v4());
            job.state = JobState::Transferring;
            let mut detail = RecordDetail::default();
            detail.begin(job.id, 0);
            assert!(detail.apply(&exact(&job, 1)));
            job.received += 1;
            detail.observe(&Snapshot {
                cursor: 1,
                jobs: vec![job.clone()],
                ..Default::default()
            });
            assert_eq!(
                detail.terminal_to_confirm(&job),
                None,
                "progress is not a new revision"
            );
            job.revision += 1;
            detail.observe(&Snapshot {
                cursor: 2,
                jobs: vec![job.clone()],
                ..Default::default()
            });
            assert_eq!(
                detail.terminal_to_confirm(&job),
                None,
                "an active transition is not terminal"
            );
            job.revision += 1;
            job.state = terminal;
            detail.observe(&Snapshot {
                cursor: 3,
                jobs: vec![job.clone()],
                ..Default::default()
            });
            assert_eq!(detail.terminal_to_confirm(&job), Some(job.revision));
            assert_eq!(detail.confirmed_revision(&job), None);
            assert!(detail.begin_visible_terminal_read(job.id, job.revision, 1, t));
            assert!(!detail.begin_visible_terminal_read(job.id, job.revision, 1, t));
            assert_eq!(detail.job(job.id).unwrap().state, job.state);
            let mut denied = detail.clone();
            let failure =
                ControlFailure::from_problem(Problem::new("forbidden", "denied", "refresh"), false);
            assert!(denied.apply(&InspectionOutcome {
                id: job.id,
                completed_command: 2,
                result: Err(failure.clone())
            }));
            assert_eq!(denied.failure(), Some(&failure));
            assert_eq!(denied.confirmed_revision(&job), None);
            assert!(!denied.begin_visible_terminal_read(
                job.id,
                job.revision,
                2,
                t + RECOVERY_INTERVAL
            ));
            assert!(detail.apply(&exact(&job, 2)));
            assert_eq!(detail.confirmed_revision(&job), Some(job.revision));
            assert!(!detail.begin_visible_terminal_read(
                job.id,
                job.revision,
                2,
                t + RECOVERY_INTERVAL
            ));
        }
    }

    #[test]
    fn superseded_inspect_only_a_fresh_correlated_read_can_clear_the_guard() {
        let (mut detail, old, current) = superseded();
        let now = Instant::now();
        assert!(!detail.begin_superseded_read(Uuid::new_v4(), 1, now));
        assert!(detail.begin_superseded_read(current.id, 1, now));
        assert!(detail.pending());
        assert!(!detail.begin_superseded_read(current.id, 1, now));
        assert!(!detail.apply(&exact(&current, 1)));
        assert!(!detail.apply(&exact(&record(Uuid::new_v4()), 2)));
        assert!(detail.pending());
        assert!(detail.apply(&exact(&old, 2)));
        assert!(detail.error().is_some());
        assert!(!detail.begin_superseded_read(current.id, 2, now + RECOVERY_INTERVAL));
        detail.begin(current.id, 2); // An explicit refresh remains available.
        assert!(detail.apply(&exact(&current, 3)));
        assert!(!detail.pending() && detail.error().is_none());
        assert_eq!(
            detail.observed_cursor(),
            2,
            "the read has no event watermark"
        );
    }

    #[test]
    fn superseded_inspect_churn_is_bounded_and_a_late_reply_cannot_enable_control() {
        let (mut detail, old, mut current) = superseded();
        let t = Instant::now();
        assert!(detail.begin_superseded_read(current.id, 1, t));
        assert!(detail.apply(&exact(&old, 2)));
        for cursor in 3..=4 {
            current.revision += 1;
            detail.observe(&Snapshot {
                cursor,
                jobs: vec![current.clone()],
                ..Default::default()
            });
        }
        assert!(!detail.begin_superseded_read(current.id, 2, t));
        assert!(detail.begin_superseded_read(current.id, 2, t + RECOVERY_INTERVAL));
        let mut expired = detail.clone();
        assert!(!expired.expire_superseded_read(t + RECOVERY_INTERVAL));
        assert!(expired.expire_superseded_read(t + RECOVERY_WINDOW));
        assert!(expired.error().is_some() && !expired.pending());
        assert!(
            !expired.apply(&exact(&current, 3)),
            "expired read is no longer authorized"
        );
        assert!(!expired.begin_superseded_read(current.id, 3, t + RECOVERY_WINDOW));
        expired.begin(current.id, 3);
        assert!(expired.apply(&exact(&current, 4)));
        assert!(expired.error().is_none());
        assert!(detail.apply(&exact(&old, 3)));
        current.revision += 1;
        detail.observe(&Snapshot {
            cursor: 5,
            jobs: vec![current.clone()],
            ..Default::default()
        });
        for delta in [RECOVERY_INTERVAL * 2, RECOVERY_WINDOW * 2] {
            assert!(!detail.begin_superseded_read(current.id, 3, t + delta));
        }
    }

    #[test]
    fn superseded_inspect_never_retries_remote_failures_gaps_or_conflicting_receipts() {
        let (mut detail, _, current) = superseded();
        let t = Instant::now();
        let remote = ControlFailure::from_problem(
            Problem::new(
                "forbidden",
                detail.error().unwrap(),
                "Use an authorized profile.",
            ),
            false,
        );
        detail.begin(current.id, 1);
        assert!(detail.apply(&InspectionOutcome {
            id: current.id,
            completed_command: 2,
            result: Err(remote.clone())
        }));
        assert!(!detail.begin_superseded_read(current.id, 2, t));
        assert_eq!(detail.failure(), Some(&remote));
        let healthy_stream = ClientView {
            event_reset_epoch: 1,
            snapshot: Snapshot {
                cursor: 3,
                jobs: vec![current.clone()],
                ..Default::default()
            },
            ..Default::default()
        };
        detail.observe_view(&healthy_stream);
        assert!(!detail.uncertain());
        assert_eq!(
            detail.failure(),
            Some(&remote),
            "stream repair must never clear permission denial"
        );
        detail.begin(current.id, 2);
        let mut conflict = current.clone();
        conflict.state = JobState::Paused;
        assert!(detail.apply(&exact(&conflict, 3)));
        assert!(detail.error().is_some());
        assert!(!detail.begin_superseded_read(current.id, 3, t));
        let (mut gapped, _, job) = superseded();
        gapped.observe_view(&ClientView {
            event_reset_epoch: 1,
            ..Default::default()
        });
        assert!(gapped.uncertain());
        assert!(!gapped.begin_superseded_read(job.id, 3, t));
        let current_stream = ClientView {
            event_reset_epoch: 1,
            snapshot: Snapshot {
                cursor: 3,
                jobs: vec![job.clone()],
                ..Default::default()
            },
            ..Default::default()
        };
        gapped.observe_view(&current_stream);
        assert!(
            !gapped.uncertain() && gapped.error().is_some(),
            "a repaired stream alone must not unlock the superseded explicit read"
        );
        assert!(gapped.begin_superseded_read(job.id, 3, t));
        let receipt = RetiredRecord {
            id: current.id,
            previous_revision: current.revision,
            revision: current.revision + 1,
            sequence: 77,
        };
        assert!(detail.retire(&receipt));
        detail.begin(current.id, 3);
        assert!(detail.apply(&exact(&current, 4)));
        assert_eq!(detail.receipt(current.id), Some(&receipt));
        assert!(!detail.begin_superseded_read(current.id, 4, t));
    }

    #[test]
    fn inspection_failure_retains_full_problem_after_completion_and_ignores_foreign_outcomes() {
        let id = Uuid::new_v4();
        let sequence = (1u64 << 53) + 9;
        let original = record(id);
        let mut detail = RecordDetail::default();
        detail.begin(id, sequence);
        assert!(detail.apply(&InspectionOutcome {
            id,
            completed_command: sequence + 1,
            result: Ok(InspectionRecord::Job(Box::new(original.clone()))),
        }));
        let prefix = "library_cursor_stale is diagnostic text ";
        let message = prefix.to_owned() + &"m".repeat(512 - prefix.len());
        let action = "a".repeat(512);
        let mut problem = Problem::new("another_code", &message, &action);
        problem.abbreviated = true;
        let canonical = serde_json::to_vec(&problem).unwrap();
        let failure = ControlFailure::from_problem(problem.clone(), false);
        detail.begin(id, sequence + 1);
        assert!(detail.apply(&InspectionOutcome {
            id,
            completed_command: sequence + 2,
            result: Err(failure.clone()),
        }));
        assert!(!detail.pending());
        assert_eq!(detail.failure(), Some(&failure));
        assert_eq!(detail.error(), Some(failure.message.as_str()));
        assert_eq!(detail.failure().unwrap().code(), Some("another_code"));
        assert!(!detail.failure().unwrap().indeterminate);
        assert_eq!(
            serde_json::to_vec(detail.failure().unwrap().problem.as_ref().unwrap()).unwrap(),
            canonical
        );
        assert_eq!(detail.job(id).unwrap().revision, original.revision);
        for (other_id, other_sequence) in [(Uuid::new_v4(), sequence + 3), (id, sequence + 3)] {
            assert!(!detail.apply(&InspectionOutcome {
                id: other_id,
                completed_command: other_sequence,
                result: Err(ControlFailure::transport("unrelated read")),
            }));
            assert_eq!(detail.failure(), Some(&failure));
        }
        let diagnostic = "library_cursor_stale is untrusted transport text";
        detail.failed_send(diagnostic.into());
        let transport = detail.failure().unwrap();
        assert!(
            transport.indeterminate && transport.problem.is_none() && transport.code().is_none()
        );
        assert_eq!(detail.error(), Some(diagnostic));
        detail.begin(id, sequence + 2);
        assert!(detail.apply(&InspectionOutcome {
            id,
            completed_command: sequence + 3,
            result: Ok(InspectionRecord::Job(Box::new(record(Uuid::new_v4())))),
        }));
        let local = detail.failure().unwrap();
        assert!(local.indeterminate && local.problem.is_none() && local.code().is_none());
        assert_eq!(detail.job(id).unwrap().revision, original.revision);
        assert_eq!(detail.job(id).unwrap().id, id);
    }

    #[test]
    fn continuity_recovery_cannot_clear_an_unrelated_failure_with_identical_diagnostic_text() {
        for failure in [
            ControlFailure::transport(EVENT_CONTINUITY_ERROR),
            ControlFailure::from_problem(
                Problem::new(
                    "another_code",
                    EVENT_CONTINUITY_ERROR,
                    "Keep the explicit read failure",
                ),
                false,
            ),
        ] {
            let id = Uuid::new_v4();
            let original = record(id);
            let mut detail = RecordDetail::default();
            detail.begin(id, 0);
            assert!(detail.apply(&InspectionOutcome {
                id,
                completed_command: 1,
                result: Ok(InspectionRecord::Job(Box::new(original.clone()))),
            }));
            let gap = ClientView {
                events_cursor: 2,
                ..Default::default()
            };
            assert!(detail.observe_view(&gap));
            assert!(detail.uncertain());
            assert!(matches!(&detail.error, Some(DetailFailure::Continuity(_))));
            detail.begin(id, 1);
            assert!(detail.apply(&InspectionOutcome {
                id,
                completed_command: 2,
                result: Err(failure.clone()),
            }));
            assert!(detail.uncertain());
            let current = ClientView {
                events_cursor: 2,
                snapshot: Snapshot {
                    cursor: 2,
                    jobs: vec![original],
                    ..Default::default()
                },
                ..Default::default()
            };
            assert!(detail.observe_view(&current));
            assert!(!detail.uncertain());
            assert_eq!(
                detail.failure(),
                Some(&failure),
                "Fresh event continuity is not a successful explicit read"
            );
            assert_eq!(detail.error(), Some(failure.message.as_str()));
            assert!(matches!(&detail.error, Some(DetailFailure::Other(_))));
        }
    }
}
