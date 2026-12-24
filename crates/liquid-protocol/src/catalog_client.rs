//! One retained catalog page and one read request, shared by desktop and TUI.
//! A hot Snapshot is an overlay, never evidence that an absent row was removed.
use crate::{
    Command, EventChange, Job, Snapshot, Uuid,
    catalog::{JobEntry, JobPage, JobQuery, JobRevision, PageDirection},
    client::ClientView,
    controls::{ControlPhase, PendingControl},
    inspection::RecordDetail,
};
use std::time::{Duration, Instant};

#[derive(Clone)]
struct PendingPage {
    request_id: Uuid,
    query: JobQuery,
    after: u64,
    started: Instant,
}

/// Only a current page can establish that a search or the whole catalog is empty.
/// A previous page may remain visible during refresh or a connection failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageStatus {
    Loading,
    Unavailable,
    Current,
}

#[derive(Clone, Default)]
pub struct CatalogView {
    page: Option<Box<JobPage>>,
    query: JobQuery,
    pending: Option<PendingPage>,
    error: Option<String>,
    stale: bool,
    events_cursor: u64,
    event_reset_epoch: u64,
}

impl CatalogView {
    pub fn page_status(&self, connected: bool, observation_failed: bool) -> PageStatus {
        if observation_failed || self.error.is_some() {
            PageStatus::Unavailable
        } else if !connected || self.pending.is_some() {
            PageStatus::Loading
        } else if self.stale {
            PageStatus::Unavailable
        } else if self.page.is_none() {
            PageStatus::Loading
        } else {
            PageStatus::Current
        }
    }

    pub fn page(&self) -> Option<&JobPage> {
        self.page.as_deref()
    }
    /// The scope of the retained page; a pending request does not relabel it.
    pub fn query(&self) -> &JobQuery {
        &self.query
    }
    pub fn pending(&self) -> bool {
        self.pending.is_some()
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub fn stale(&self) -> bool {
        self.stale
    }
    pub fn initial_request(&mut self, after_issued: u64) -> Option<Command> {
        if self.page.is_some() || self.pending.is_some() || self.error.is_some() {
            return None;
        }
        self.request(self.query.clone(), after_issued)
    }
    /// Refresh deliberately returns to the first page of the applied scope.
    pub fn refresh(&mut self, after_issued: u64) -> Option<Command> {
        let mut query = self.query.clone();
        query.cursor = None;
        self.request(query, after_issued)
    }
    /// New filters/searches begin at the first page, preserving the old page
    /// and its scope until the matching read actually succeeds.
    pub fn apply_query(&mut self, mut query: JobQuery, after_issued: u64) -> Option<Command> {
        query.cursor = None;
        self.request(query, after_issued)
    }
    pub fn navigate(&mut self, direction: PageDirection, after_issued: u64) -> Option<Command> {
        if self.pending.is_some() || self.stale || self.error.is_some() {
            return None;
        }
        let page = self.page.as_ref()?;
        let cursor = match direction {
            PageDirection::Older => page.older.clone(),
            PageDirection::Newer => page.newer.clone(),
        }?;
        let mut query = self.query.clone();
        query.cursor = Some(cursor);
        self.request(query, after_issued)
    }
    fn request(&mut self, query: JobQuery, after_issued: u64) -> Option<Command> {
        if self.pending.is_some() {
            return None;
        }
        if let Err(error) = query.validate() {
            self.error = Some(error.to_string());
            return None;
        }
        let request_id = Uuid::new_v4();
        self.pending = Some(PendingPage {
            request_id,
            query: query.clone(),
            after: after_issued,
            started: Instant::now(),
        });
        self.error = None;
        Some(Command::ListJobs { request_id, query })
    }
    pub fn failed_send(&mut self, error: String) {
        self.pending = None;
        self.error = Some(error);
    }
    pub fn reconcile(&mut self, view: &ClientView) -> bool {
        let was_stale = self.stale;
        let mut changed = false;
        if let Some(pending) = &self.pending {
            if let Some(outcome) = view.last_jobs.as_ref().filter(|outcome| {
                outcome.request_id == pending.request_id
                    && outcome.query == pending.query
                    && outcome.completed_command > pending.after
            }) {
                let pending = self.pending.take().expect("matched pending catalog read");
                match &outcome.result {
                    Ok(page) if page.matches(pending.request_id, &pending.query) => {
                        self.query = pending.query;
                        self.page = Some(page.clone());
                        self.events_cursor = page.event_cursor;
                        self.event_reset_epoch = view.event_reset_epoch;
                        self.error = None;
                        self.stale = false;
                    }
                    Ok(_) => {
                        self.error = Some("Catalog response did not match the requested page. Refresh this scope before navigating.".into());
                    }
                    Err(error) => {
                        self.error = Some(error.clone());
                    }
                }
                changed = true;
            } else if (!view.connected && view.error.is_some())
                || pending.started.elapsed() >= Duration::from_secs(30)
            {
                self.pending = None;
                self.error = Some("Catalog read ended without a response. Refresh to read the first page of the same scope; the retained page and edits are unchanged.".into());
                changed = true;
            }
        }
        if view.connected
            && let Some(page) = &self.page
            && newer_revision(
                view.snapshot.catalog.epochs.revision_for(&self.query),
                page.revision,
            )
            && !self.stale
        {
            self.stale = true;
            changed = true;
        }
        if let Some(page) = self.page.as_mut() {
            for hot in view.snapshot.jobs.iter().take(crate::catalog::MAX_HOT_JOBS) {
                if let Some(entry) = page.entries.iter_mut().find(|entry| entry.job.id == hot.id) {
                    let (updated, invalid) = merge_observation(entry, hot, view.snapshot.cursor);
                    changed |= updated;
                    if invalid || !self.query.matches_job(&entry.job) {
                        self.stale = true;
                    }
                }
            }
        }
        changed |= self.observe_events(view);
        changed || was_stale != self.stale
    }
    fn observe_events(&mut self, view: &ClientView) -> bool {
        let Some(page) = self.page.as_mut() else {
            return false;
        };
        let was_stale = self.stale;
        let mut changed = false;
        if view.event_reset_epoch != self.event_reset_epoch {
            self.event_reset_epoch = view.event_reset_epoch;
            self.stale = true;
        }
        if view.events.len() > 128 {
            self.stale = true;
        }
        for event in view.events.iter().take(128) {
            if event.sequence <= self.events_cursor {
                continue;
            }
            if self.events_cursor.checked_add(1) != Some(event.sequence) {
                self.stale = true;
            }
            self.events_cursor = event.sequence;
            match &event.change {
                EventChange::Job { job } => {
                    if let Some(entry) =
                        page.entries.iter_mut().find(|entry| entry.job.id == job.id)
                    {
                        let (updated, invalid) = merge_observation(entry, job, event.sequence);
                        changed |= updated;
                        self.stale |= invalid;
                        if !self.query.matches_job(&entry.job) {
                            self.stale = true;
                        }
                    }
                }
                EventChange::Retired { receipt } => {
                    if !receipt.matches(receipt.id, receipt.previous_revision) {
                        self.stale = true;
                        continue;
                    }
                    let before = page.entries.len();
                    page.entries.retain(|entry| entry.job.id != receipt.id);
                    changed |= page.entries.len() != before;
                    self.stale = true;
                }
            }
        }
        if view.events_cursor > self.events_cursor {
            self.events_cursor = view.events_cursor;
            self.stale = true;
        }
        changed || was_stale != self.stale
    }
}

fn merge_observation(entry: &mut JobEntry, incoming: &Job, cursor: u64) -> (bool, bool) {
    let current = &entry.job;
    if cursor < entry.observed_cursor || incoming.revision < current.revision {
        return (false, false);
    }
    if incoming.revision == 0
        || incoming.generation < current.generation
        || (incoming.revision == current.revision
            && (incoming.generation != current.generation || incoming.state != current.state))
    {
        return (false, true);
    }
    if cursor == entry.observed_cursor && incoming.durable_bytes != current.durable_bytes {
        return (false, true);
    }
    let received = if cursor == entry.observed_cursor {
        current.received.max(incoming.received)
    } else {
        incoming.received
    };
    // A newer durable cursor may reset ledger coverage during Resume adoption,
    // even at the same generation/control revision. Never take max(durable).
    entry.job = incoming.clone();
    entry.job.received = received;
    entry.observed_cursor = cursor;
    (true, false)
}

fn newer_revision(observed: JobRevision, page: JobRevision) -> bool {
    observed.membership > page.membership
        || observed
            .states
            .zip(page.states)
            .is_some_and(|(new, old)| new > old)
        || observed
            .names
            .zip(page.names)
            .is_some_and(|(new, old)| new > old)
        || observed
            .queues
            .zip(page.queues)
            .is_some_and(|(new, old)| new > old)
}

/// Present a cold page row and its live overlay with the same receipt/barrier
/// ordering in both clients. No read, promotion or transfer starts here.
pub fn select_catalog_job<'a>(
    pending: Option<&'a PendingControl>,
    detail: &'a RecordDetail,
    snapshot: &'a Snapshot,
    page: Option<&'a JobPage>,
    id: Option<Uuid>,
) -> Option<&'a Job> {
    let id = id?;
    if detail.receipt(id).is_some() {
        return None;
    }
    if let Some(control) = pending.filter(|control| control.intent().id == id) {
        if control.receipt().is_some() {
            return None;
        }
        if control.phase() == ControlPhase::AwaitingBarrier {
            return control.job();
        }
    }
    let row = page.and_then(|page| page.entries.iter().find(|entry| entry.job.id == id));
    let detailed = detail.job(id).map(|job| (job, detail.observed_cursor()));
    let resident = snapshot
        .jobs
        .iter()
        .find(|job| job.id == id)
        .filter(|resident| {
            // Raw Snapshot DTOs must not bypass the validation that already kept a
            // page/detail observation. Equal-cursor ledger conflicts are not more
            // progress, and equal revisions cannot disagree on state/generation.
            row.map(|entry| (&entry.job, entry.observed_cursor))
                .into_iter()
                .chain(detailed)
                .all(|(validated, cursor)| {
                    if snapshot.cursor < cursor {
                        return false;
                    }
                    if resident.revision < validated.revision {
                        return true;
                    }
                    resident.generation >= validated.generation
                        && (resident.revision != validated.revision
                            || (resident.generation == validated.generation
                                && resident.state == validated.state))
                        && (snapshot.cursor != cursor
                            || resident.revision != validated.revision
                            || resident.durable_bytes == validated.durable_bytes)
                })
        });
    row.map(|entry| (&entry.job, entry.observed_cursor))
        .into_iter()
        .chain(detailed)
        .chain(resident.map(|job| (job, snapshot.cursor)))
        .max_by_key(|(job, cursor)| (job.revision, job.generation, *cursor, job.received))
        .map(|(job, _)| job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        JobState, Reply,
        catalog::{CatalogEpochs, JobCursor, JobEntry, JobFilter},
        client::{InspectionOutcome, JobsOutcome},
        controls::ControlOutcome,
        inspection::InspectionRecord,
        library::RetiredRecord,
    };

    fn job(ordinal: u64) -> Job {
        Job {
            id: Uuid::from_u128(u128::from(ordinal)),
            revision: 1,
            generation: 0,
            name: format!("stage-{ordinal}.bin"),
            source: "http://127.0.0.1".into(),
            destination: format!("stage-{ordinal}.bin").into(),
            state: JobState::Held,
            placement: Default::default(),
            mirror_origins: vec![],
            policy: Default::default(),
            metrics: Default::default(),
            expected_sha256: None,
            verification: Default::default(),
            durable_bytes: 0,
            resumable: false,
            received: 0,
            total: None,
            local_sha256: None,
            problem: None,
        }
    }
    fn page(command: &Command, ordinal: u64) -> JobPage {
        let Command::ListJobs { request_id, query } = command else {
            panic!("page query")
        };
        let revision = CatalogEpochs {
            membership: 1,
            ..Default::default()
        }
        .revision_for(query);
        let cursor = |direction| JobCursor {
            revision,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: ordinal,
            direction,
        };
        JobPage {
            request_id: *request_id,
            query: query.clone(),
            revision,
            total: 1000,
            event_cursor: 0,
            entries: vec![JobEntry {
                job: job(ordinal),
                ordinal,
                observed_cursor: 0,
            }],
            older: (ordinal > 1).then(|| cursor(PageDirection::Older)),
            newer: (ordinal < 1000).then(|| cursor(PageDirection::Newer)),
        }
    }
    fn view(command: &Command, sequence: u64, result: Result<JobPage, String>) -> ClientView {
        let Command::ListJobs { request_id, query } = command else {
            panic!("page query")
        };
        let mut snapshot = Snapshot::default();
        snapshot.catalog.epochs.membership = 1;
        ClientView {
            connected: true,
            snapshot,
            last_jobs: Some(JobsOutcome {
                completed_command: sequence,
                request_id: *request_id,
                query: query.clone(),
                result: result.map(Box::new),
            }),
            ..Default::default()
        }
    }
    #[test]
    fn page_status_requires_a_successful_read_and_a_live_observation() {
        use PageStatus::*;
        let mut catalog = CatalogView::default();
        assert_eq!(catalog.page_status(false, false), Loading);
        assert_eq!(catalog.page_status(true, false), Loading);
        assert_eq!(catalog.page_status(false, true), Unavailable);

        let first = catalog.initial_request(0).unwrap();
        assert_eq!(catalog.page_status(true, false), Loading);
        assert!(catalog.reconcile(&view(&first, 1, Ok(page(&first, 8)))));
        assert_eq!(catalog.page_status(true, false), Current);
        assert_eq!(catalog.page_status(true, true), Unavailable);
        assert_eq!(catalog.page_status(false, false), Loading);

        let refresh = catalog.refresh(1).unwrap();
        assert_eq!(catalog.page_status(true, false), Loading);
        assert!(catalog.reconcile(&view(&refresh, 2, Err("failed".into()))));
        assert_eq!(catalog.page_status(true, false), Unavailable);
        assert!(catalog.page().is_some());

        let retry = catalog.refresh(2).unwrap();
        assert_eq!(catalog.page_status(true, false), Loading);
        assert!(catalog.reconcile(&view(&retry, 3, Ok(page(&retry, 9)))));
        assert_eq!(catalog.page_status(true, false), Current);
    }

    #[test]
    fn exact_read_scope_and_sequence_keep_old_page_and_query_until_matching_success() {
        let mut catalog = CatalogView::default();
        let initial = catalog.initial_request(4).unwrap();
        assert!(catalog.initial_request(4).is_none());
        let first = page(&initial, 999);
        assert!(!catalog.reconcile(&view(&initial, 4, Ok(first.clone()))));
        let foreign = Command::ListJobs {
            request_id: Uuid::new_v4(),
            query: JobQuery::default(),
        };
        assert!(!catalog.reconcile(&view(&foreign, 5, Ok(page(&foreign, 998)))));
        assert!(catalog.reconcile(&view(&initial, 5, Ok(first))));
        let query = JobQuery {
            search: "stage".into(),
            filter: JobFilter::State(JobState::Held),
            ..Default::default()
        };
        let second = catalog.apply_query(query.clone(), 5).unwrap();
        assert_eq!(catalog.query(), &JobQuery::default());
        assert_eq!(catalog.page().unwrap().entries[0].ordinal, 999);
        assert!(!catalog.reconcile(&view(&initial, 6, Ok(page(&initial, 997)))));
        assert!(catalog.reconcile(&view(&second, 6, Ok(page(&second, 999)))));
        assert_eq!(catalog.query(), &query);
        assert!(catalog.error().is_none());
    }
    #[test]
    fn two_edges_cross_more_than_129_pages_without_breadcrumbs_or_snapshot_fallback() {
        // Synthetic bounded page replies exercise client navigation; they do
        // not claim Store capacity, production10k behavior or performance.
        let mut catalog = CatalogView::default();
        let initial = catalog.initial_request(0).unwrap();
        catalog.reconcile(&view(&initial, 1, Ok(page(&initial, 900))));
        for index in 0..200 {
            let command = catalog.navigate(PageDirection::Older, index + 1).unwrap();
            catalog.reconcile(&view(&command, index + 2, Ok(page(&command, 899 - index))));
            assert_eq!(catalog.page().unwrap().entries.len(), 1);
            assert!(catalog.pending.is_none());
        }
        assert_eq!(catalog.page().unwrap().entries[0].ordinal, 700);
        for index in 0..200 {
            let command = catalog.navigate(PageDirection::Newer, index + 201).unwrap();
            catalog.reconcile(&view(
                &command,
                index + 202,
                Ok(page(&command, 701 + index)),
            ));
        }
        assert_eq!(catalog.page().unwrap().entries[0].ordinal, 900);
        let refresh = catalog.refresh(402).unwrap();
        assert!(matches!(
            refresh,
            Command::ListJobs {
                query: JobQuery { cursor: None, .. },
                ..
            }
        ));
    }
    #[test]
    fn epochs_only_mark_relevant_newer_membership_and_preserve_selected_page_on_error() {
        let mut catalog = CatalogView::default();
        let initial = catalog.initial_request(0).unwrap();
        catalog.reconcile(&view(&initial, 1, Ok(page(&initial, 8))));
        let mut observed = ClientView {
            connected: true,
            ..Default::default()
        };
        observed.snapshot.catalog.epochs = CatalogEpochs {
            membership: 1,
            states: 40,
            names: 50,
            queues: 60,
        };
        assert!(!catalog.reconcile(&observed));
        assert!(!catalog.stale());
        observed.snapshot.catalog.epochs.membership = 0;
        assert!(
            !catalog.reconcile(&observed),
            "older Snapshot cannot invalidate a newer page"
        );
        observed.snapshot.catalog.epochs.membership = 2;
        assert!(catalog.reconcile(&observed));
        assert!(catalog.stale());
        assert!(catalog.navigate(PageDirection::Older, 1).is_none());
        let refresh = catalog.refresh(1).unwrap();
        catalog.reconcile(&view(
            &refresh,
            2,
            Err("job_cursor_stale: refresh scope".into()),
        ));
        assert_eq!(catalog.page().unwrap().entries[0].ordinal, 8);
        assert_eq!(catalog.query(), &JobQuery::default());
        assert!(catalog.error().is_some());
        assert!(!catalog.pending());
    }
    #[test]
    fn bounded_read_failure_and_invalid_page_do_not_auto_retry_or_replace_the_old_scope() {
        let mut catalog = CatalogView::default();
        assert!(catalog.initial_request(0).is_some());
        catalog.pending.as_mut().unwrap().started = Instant::now() - Duration::from_secs(31);
        assert!(catalog.reconcile(&ClientView::default()));
        assert!(!catalog.pending());
        assert!(catalog.initial_request(0).is_none());
        let retry = catalog.refresh(0).unwrap();
        let mut malformed = page(&retry, 3);
        malformed.entries[0].job.revision = 0;
        catalog.reconcile(&view(&retry, 1, Ok(malformed)));
        assert!(catalog.page().is_none());
        assert!(catalog.error().is_some());
        let next = catalog.refresh(1).unwrap();
        catalog.failed_send("queue full".into());
        assert!(!catalog.reconcile(&view(&next, 2, Ok(page(&next, 3)))));
        assert!(catalog.page().is_none());
    }
    #[test]
    fn cold_row_uses_newest_observation_and_receipt_without_requiring_hot_membership() {
        let command = Command::ListJobs {
            request_id: Uuid::new_v4(),
            query: JobQuery::default(),
        };
        let page = page(&command, 2);
        let id = page.entries[0].job.id;
        let mut detail = RecordDetail::default();
        let mut snapshot = Snapshot::default();
        assert_eq!(
            select_catalog_job(None, &detail, &snapshot, Some(&page), Some(id))
                .unwrap()
                .revision,
            1
        );
        let mut hot = job(2);
        hot.revision = 2;
        hot.received = 128;
        snapshot.jobs.push(hot);
        assert_eq!(
            select_catalog_job(None, &detail, &snapshot, Some(&page), Some(id))
                .unwrap()
                .received,
            128
        );
        detail.begin(id, 0);
        let mut inspected = job(2);
        inspected.revision = 3;
        detail.apply(&InspectionOutcome {
            completed_command: 1,
            id,
            result: Ok(InspectionRecord::Job(Box::new(inspected))),
        });
        assert_eq!(
            select_catalog_job(None, &detail, &snapshot, Some(&page), Some(id))
                .unwrap()
                .revision,
            3
        );
        detail.retire(&RetiredRecord {
            id,
            previous_revision: 3,
            revision: 4,
            sequence: 1,
        });
        assert!(select_catalog_job(None, &detail, &snapshot, Some(&page), Some(id)).is_none());
    }
    #[test]
    fn barrier_ack_precedes_an_advanced_page_or_hot_state() {
        let mut actual = job(2);
        let id = actual.id;
        actual.revision = 2;
        actual.state = JobState::Pausing;
        let command = Command::Pause {
            id,
            expected_revision: Some(1),
        };
        let mut pending = PendingControl::new(&command, 0).unwrap();
        pending.reconcile(&ClientView {
            last_control: ControlOutcome::from_reply(&command, 1, Ok(Reply::Job(actual))),
            ..Default::default()
        });
        let page_command = Command::ListJobs {
            request_id: Uuid::new_v4(),
            query: JobQuery::default(),
        };
        let mut page = page(&page_command, 2);
        page.entries[0].job.revision = 3;
        page.entries[0].job.state = JobState::Paused;
        let snapshot = Snapshot {
            jobs: vec![page.entries[0].job.clone()],
            ..Default::default()
        };
        assert_eq!(
            select_catalog_job(
                Some(&pending),
                &RecordDetail::default(),
                &snapshot,
                Some(&page),
                Some(id)
            )
            .unwrap()
            .state,
            JobState::Pausing
        );
    }
    #[test]
    fn durable_events_refresh_only_retained_rows_after_the_transaction_floor() {
        let mut catalog = CatalogView::default();
        let initial = catalog.initial_request(0).unwrap();
        let mut first = page(&initial, 4);
        first.event_cursor = 10;
        first.entries[0].observed_cursor = 10;
        catalog.reconcile(&view(&initial, 1, Ok(first)));
        let mut complete = job(4);
        complete.revision = 2;
        complete.generation = 1;
        complete.state = JobState::Completed;
        complete.received = 32;
        complete.durable_bytes = 32;
        let mut observed = ClientView {
            connected: true,
            events_cursor: 12,
            events: vec![
                crate::DurableEvent {
                    sequence: 10,
                    change: EventChange::Job {
                        job: Box::new(job(4)),
                    },
                },
                crate::DurableEvent {
                    sequence: 11,
                    change: EventChange::Job {
                        job: Box::new(complete.clone()),
                    },
                },
                crate::DurableEvent {
                    sequence: 12,
                    change: EventChange::Job {
                        job: Box::new(job(99)),
                    },
                },
            ],
            ..Default::default()
        };
        observed.snapshot.catalog.epochs.membership = 1;
        assert!(catalog.reconcile(&observed));
        assert_eq!(catalog.page().unwrap().entries.len(), 1);
        assert_eq!(
            catalog.page().unwrap().entries[0].job.state,
            JobState::Completed
        );
        assert!(
            !catalog.stale(),
            "All query does not become stale just because one row completes"
        );
        complete.received = 32;
        complete.durable_bytes = 32;
        observed.events = vec![crate::DurableEvent {
            sequence: 13,
            change: EventChange::Job {
                job: Box::new(complete),
            },
        }];
        observed.events_cursor = 13;
        catalog.reconcile(&observed);
        assert_eq!(catalog.page().unwrap().entries[0].job.received, 32);
        assert_eq!(catalog.page().unwrap().entries[0].job.durable_bytes, 32);
    }
    #[test]
    fn event_gap_reset_and_filter_movement_require_explicit_refresh_without_relabeling_scope() {
        let mut catalog = CatalogView::default();
        let query = JobQuery {
            filter: JobFilter::State(JobState::Held),
            ..Default::default()
        };
        let initial = catalog.apply_query(query.clone(), 0).unwrap();
        let mut first = page(&initial, 4);
        first.event_cursor = 10;
        first.entries[0].observed_cursor = 10;
        catalog.reconcile(&view(&initial, 1, Ok(first)));
        let mut updated = job(4);
        updated.revision = 2;
        updated.state = JobState::Queued;
        let observed = ClientView {
            connected: true,
            events_cursor: 12,
            events: vec![crate::DurableEvent {
                sequence: 12,
                change: EventChange::Job {
                    job: Box::new(updated),
                },
            }],
            ..Default::default()
        };
        assert!(catalog.reconcile(&observed));
        assert!(catalog.stale());
        assert_eq!(catalog.query(), &query);
        assert_eq!(
            catalog.page().unwrap().entries[0].job.state,
            JobState::Queued
        );
        assert!(catalog.navigate(PageDirection::Older, 1).is_none());
        let refresh = catalog.refresh(1).unwrap();
        let mut fresh = page(&refresh, 4);
        fresh.event_cursor = 12;
        fresh.entries[0].observed_cursor = 12;
        catalog.reconcile(&view(&refresh, 2, Ok(fresh)));
        assert!(!catalog.stale());
        assert!(catalog.reconcile(&ClientView {
            connected: true,
            event_reset_epoch: 1,
            ..Default::default()
        }));
        assert!(catalog.stale());
    }
    #[test]
    fn retirement_event_removes_cached_metadata_without_inserting_unseen_jobs() {
        let mut catalog = CatalogView::default();
        let initial = catalog.initial_request(0).unwrap();
        catalog.reconcile(&view(&initial, 1, Ok(page(&initial, 4))));
        let id = job(4).id;
        let observed = ClientView {
            connected: true,
            events_cursor: 1,
            events: vec![crate::DurableEvent {
                sequence: 1,
                change: EventChange::Retired {
                    receipt: RetiredRecord {
                        id,
                        previous_revision: 1,
                        revision: 2,
                        sequence: 1,
                    },
                },
            }],
            ..Default::default()
        };
        assert!(catalog.reconcile(&observed));
        assert!(catalog.page().unwrap().entries.is_empty());
        assert!(catalog.stale());
        assert_eq!(
            catalog.page().unwrap().total,
            1000,
            "retained query total remains its snapshot value until explicit refresh"
        );
    }
    #[test]
    fn newer_durable_cursor_allows_resume_ledger_reset_and_stale_snapshot_cannot_restore_old_coverage()
     {
        let detail = RecordDetail::default();
        let mut catalog = CatalogView::default();
        let initial = catalog.initial_request(0).unwrap();
        let mut first = page(&initial, 4);
        first.event_cursor = 10;
        let entry = &mut first.entries[0];
        entry.observed_cursor = 10;
        entry.job.revision = 3;
        entry.job.generation = 2;
        entry.job.state = JobState::Transferring;
        entry.job.received = 4096;
        entry.job.durable_bytes = 4096;
        let old = entry.job.clone();
        let id = old.id;
        catalog.reconcile(&view(&initial, 1, Ok(first)));
        let mut reset = old.clone();
        reset.received = 0;
        reset.durable_bytes = 0;
        let mut observed = ClientView {
            connected: true,
            events_cursor: 11,
            snapshot: Snapshot {
                cursor: 10,
                jobs: vec![old.clone()],
                ..Default::default()
            },
            events: vec![crate::DurableEvent {
                sequence: 11,
                change: EventChange::Job {
                    job: Box::new(reset.clone()),
                },
            }],
            ..Default::default()
        };
        catalog.reconcile(&observed);
        let current =
            select_catalog_job(None, &detail, &observed.snapshot, catalog.page(), Some(id))
                .unwrap();
        assert_eq!(
            (current.revision, current.generation, current.durable_bytes),
            (3, 2, 0)
        );
        assert_eq!(catalog.page().unwrap().entries[0].observed_cursor, 11);
        reset.received = 512;
        reset.durable_bytes = 256;
        observed.events_cursor = 12;
        observed.events = vec![crate::DurableEvent {
            sequence: 12,
            change: EventChange::Job {
                job: Box::new(reset),
            },
        }];
        catalog.reconcile(&observed);
        let current =
            select_catalog_job(None, &detail, &observed.snapshot, catalog.page(), Some(id))
                .unwrap();
        assert_eq!((current.received, current.durable_bytes), (512, 256));
        assert_eq!(
            catalog.page().unwrap().event_cursor,
            10,
            "query transaction highwater remains provenance, separate from row observations"
        );
        assert_eq!(catalog.page().unwrap().entries[0].observed_cursor, 12);
        assert!(!catalog.stale());
        observed.events.clear();
        observed.snapshot.cursor = 12;
        assert!(catalog.reconcile(&observed));
        assert!(
            catalog.stale(),
            "different durable coverage at the same cursor is inconsistent; refresh instead of taking a maximum"
        );
        assert_eq!(catalog.page().unwrap().entries[0].job.durable_bytes, 256);
        let current =
            select_catalog_job(None, &detail, &observed.snapshot, catalog.page(), Some(id))
                .unwrap();
        assert_eq!((current.received, current.durable_bytes), (512, 256));
        observed.snapshot.jobs[0].durable_bytes = 256;
        observed.snapshot.jobs[0].state = JobState::Paused;
        assert_eq!(
            select_catalog_job(None, &detail, &observed.snapshot, catalog.page(), Some(id))
                .unwrap()
                .state,
            JobState::Transferring,
        );
        observed.snapshot.jobs[0].state = JobState::Transferring;
        observed.snapshot.jobs[0].generation += 1;
        assert_eq!(
            select_catalog_job(None, &detail, &observed.snapshot, catalog.page(), Some(id))
                .unwrap()
                .generation,
            2,
        );
    }
}
