//! Native product queues. Persistence, inheritance and admission belong to the daemon.
use crate::{
    configuration::{JobRefresh, editor_refresh_current, observed_editor_job},
    field_options::{Changed, EditorKind, FieldBase, FieldEditor},
    locale::Language,
    options::{self},
    theme::*,
};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::InputState,
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    Command, Job, JobState, TransferPolicy, Uuid,
    client::{ClientView, QueueOutcome},
    controls::{ControlFailure, ControlKind, ControlPhase, PendingControl},
    inspection::InspectionRecord,
    library::RetiredRecord,
    options::{
        Override, PolicyOverrides, PolicyPatch, ResolvedOptions, TransferDefaults,
        TransferOverrides, TransferProfileSummary,
    },
    queues::{
        GENERAL_QUEUE_ID, OptionOrigin, Priority, Queue, QueueConfig, QueueOperation,
        QueueSelection, QueueSummary,
    },
};

fn locale(lang: Language) -> Locale {
    lang
}
fn qtext(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(lang), key)
}
fn qformat(lang: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(locale(lang), key, args)
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum PreviewError {
    Local(&'static str),
    InvalidOptions,
    Technical(String),
    Configuration(ControlFailure),
}
impl PreviewError {
    fn present(&self, lang: Language) -> String {
        match self {
            Self::Local(key) => qtext(lang, key),
            Self::InvalidOptions => options::invalid_options(lang),
            Self::Technical(message) => {
                liquid_i18n::queue_failure(locale(lang), &ControlFailure::local(message, false))
            }
            Self::Configuration(failure) => match &failure.problem {
                Some(problem) => liquid_i18n::queue_problem_detail(locale(lang), problem),
                None => liquid_i18n::queue_failure(locale(lang), failure),
            },
        }
    }
}
impl From<String> for PreviewError {
    fn from(message: String) -> Self {
        Self::Technical(message)
    }
}
impl From<&str> for PreviewError {
    fn from(message: &str) -> Self {
        Self::Technical(message.into())
    }
}
impl From<ControlFailure> for PreviewError {
    fn from(failure: ControlFailure) -> Self {
        Self::Configuration(failure)
    }
}

#[derive(Clone)]
pub struct QueueChoice {
    pub fields: Option<PolicyOverrides>,
    pub patch: Option<PolicyPatch>,
    pub resolved: Option<ResolvedOptions>,
    pub selection: QueueSelection,
    pub name: String,
    pub priority: Priority,
    pub inherit_policy: bool,
    pub inherit_directory: bool,
    pub effective_policy: TransferPolicy,
    pub policy_origin: OptionOrigin,
    pub directory: Option<std::path::PathBuf>,
}
impl QueueChoice {
    pub(crate) fn has_custom_options(&self) -> bool {
        self.selection.queue_id != GENERAL_QUEUE_ID
            || self.priority != Priority::Normal
            || self.inherit_directory
            || !self.inherit_policy
            || self
                .fields
                .as_ref()
                .is_some_and(|fields| !fields.is_empty())
            || self.patch.is_some()
    }

    pub fn add_options(
        &self,
        destination: std::path::PathBuf,
        policy: TransferPolicy,
    ) -> liquid_protocol::queues::QueueAddOptions {
        liquid_protocol::queues::QueueAddOptions {
            fields: self.fields.clone(),
            configuration_stamp: self.resolved.as_ref().map(|r| r.stamp.clone()),
            selection: self.selection,
            priority: self.priority,
            destination: if self.inherit_directory {
                liquid_protocol::queues::QueueDestination::Inherited {
                    name: destination.to_string_lossy().into_owned(),
                }
            } else {
                liquid_protocol::queues::QueueDestination::Explicit { path: destination }
            },
            policy_override: (self.fields.is_none() && !self.inherit_policy).then_some(policy),
        }
    }
}

#[derive(Clone)]
pub enum QueuesEvent {
    OpenProfiles,
    Send(Command),
    Choose(Option<QueueChoice>),
    ChooseLinks(Option<QueueChoice>),
    BackToLinks,
    Back,
}

#[derive(Clone)]
enum Purpose {
    Browse,
    Add,
    Links {
        reviewing: bool,
        batch: Option<(Uuid, u64)>,
    },
    Assign {
        id: Uuid,
        revision: u64,
        name: String,
    },
}

struct Draft {
    original: Option<Queue>,
    name: Entity<InputState>,
    active: Entity<InputState>,
    aggregate: Entity<InputState>,
    priority: Priority,
    profile: Option<Uuid>,
    overrides: Entity<FieldEditor>,
}
struct PendingPreview {
    request: Uuid,
    after: Option<u64>,
    choice: QueueChoice,
    batch: Option<(Uuid, u64)>,
}

#[derive(Clone)]
struct Pending {
    operation: Option<QueueOperation>,
    after: Option<u64>,
}
impl Pending {
    fn outcome(&self, result: &QueueOutcome) -> Option<Result<Option<Queue>, ControlFailure>> {
        (self.operation == Some(result.operation)
            && self.after.is_some_and(|n| result.completed_command > n))
        .then(|| result.result.clone())
    }
}

fn assignment_control_owner(
    purpose: &Purpose,
    pending: Option<&Pending>,
    control: &PendingControl,
) -> Option<(ControlKind, Uuid)> {
    let Purpose::Assign { id, revision, .. } = purpose else {
        return None;
    };
    pending.filter(|pending| pending.operation.is_none() && pending.after.is_some())?;
    (control.is_finished()
        && control.intent().kind == ControlKind::SetJobQueue
        && control.intent().id == *id
        && control.intent().expected_revision == Some(*revision))
    .then_some((ControlKind::SetJobQueue, *id))
}

fn assignment_failure(control: &PendingControl) -> Option<PreviewError> {
    control.failure().cloned().map(PreviewError::Configuration)
}

/// Update only the job precondition. Queue selection and priority are the
/// user's draft, owned separately by QueuesView and never copied from a read.
fn adopt_assignment_revision(purpose: &mut Purpose, current: &Job) -> bool {
    let Purpose::Assign { id, revision, name } = purpose else {
        return false;
    };
    if current.id != *id || current.revision < *revision || !can_assign(current) {
        return false;
    }
    *revision = current.revision;
    *name = current.name.clone();
    true
}

#[derive(Clone)]
struct CreationIntent {
    config: QueueConfig,
    key: Uuid,
}
impl CreationIntent {
    fn for_config(config: QueueConfig, previous: Option<&Self>) -> Self {
        let key = previous
            .filter(|old| old.config == config)
            .map(|old| old.key)
            .unwrap_or_else(Uuid::new_v4);
        Self { config, key }
    }
}

struct QueueObservation {
    current: bool,
    changed: bool,
}
fn adopt_queue_observation(
    summaries: &mut Vec<QueueSummary>,
    profiles: &mut Vec<TransferProfileSummary>,
    defaults: &mut TransferDefaults,
    view: &ClientView,
) -> QueueObservation {
    if !view.snapshot_current()
        || !liquid_protocol::queues::configuration_snapshot_valid(&view.snapshot)
    {
        return QueueObservation {
            current: false,
            changed: false,
        };
    }
    let changed = *defaults != view.snapshot.transfer_defaults
        || profiles.len() != view.snapshot.transfer_profiles.len()
        || profiles
            .iter()
            .zip(&view.snapshot.transfer_profiles)
            .any(|(old, new)| {
                old.profile != new.profile
                    || old.policy != new.policy
                    || old.origins != new.origins
                    || old.directory != new.directory
                    || old.directory_origin != new.directory_origin
            })
        || summaries.len() != view.snapshot.queues.len()
        || summaries
            .iter()
            .zip(&view.snapshot.queues)
            .any(|(old, new)| {
                old.queue != new.queue
                    || old.resolved != new.resolved
                    || old.active != new.active
                    || old.waiting != new.waiting
                    || old.held != new.held
                    || old.effective_policy != new.effective_policy
                    || old.policy_origin != new.policy_origin
            });
    if changed {
        *summaries = view.snapshot.queues.clone();
        *profiles = view.snapshot.transfer_profiles.clone();
        *defaults = view.snapshot.transfer_defaults.clone();
    }
    QueueObservation {
        current: true,
        changed,
    }
}
fn queue_row(summary: &QueueSummary, lang: Language) -> String {
    qformat(
        lang,
        "queues-gui-row",
        &[
            (
                "name",
                Arg::Message(&liquid_i18n::display_value(&summary.queue.config.name)),
            ),
            ("active", Arg::Number(summary.active)),
            ("waiting", Arg::Number(summary.waiting)),
            ("held", Arg::Number(summary.held)),
        ],
    )
}
fn queue_details(queue: &Queue, lang: Language) -> String {
    qformat(
        lang,
        "queues-gui-details",
        &[
            (
                "name",
                Arg::Message(&liquid_i18n::display_value(&queue.config.name)),
            ),
            ("revision", Arg::Text(&queue.revision.to_string())),
            ("active", Arg::Number(queue.config.active_jobs)),
            (
                "priority",
                Arg::Message(&liquid_i18n::priority(locale(lang), queue.config.priority)),
            ),
        ],
    )
}
fn queue_policy(summary: &QueueSummary, lang: Language) -> String {
    qformat(
        lang,
        "queues-gui-effective-policy",
        &[
            (
                "origin",
                Arg::Message(&origin_label(summary.policy_origin, lang)),
            ),
            (
                "mode",
                Arg::Message(&liquid_i18n::transfer_mode(
                    locale(lang),
                    summary.effective_policy.mode,
                )),
            ),
            ("streams", Arg::Number(summary.effective_policy.max_streams)),
        ],
    )
}
fn queue_rate(policy: &TransferPolicy, lang: Language) -> String {
    qformat(
        lang,
        "queues-gui-rate",
        &[(
            "rate",
            Arg::Message(
                &policy
                    .bytes_per_second
                    .map(|rate| liquid_i18n::bandwidth_cap(locale(lang), Some(rate)))
                    .unwrap_or_else(|| {
                        qtext(lang, "queues-gui-no-own-cap-aggregate-ceilings-still-apply")
                    }),
            ),
        )],
    )
}

pub struct QueuesView {
    lang: Language,
    summaries: Vec<QueueSummary>,
    profiles: Vec<TransferProfileSummary>,
    defaults: TransferDefaults,
    selection_fields: Option<Entity<FieldEditor>>,
    selector_subscription: Option<Subscription>,
    preview_pending: Option<PendingPreview>,
    selected: Option<Uuid>,
    connected: bool,
    purpose: Purpose,
    draft: Option<Draft>,
    intent: Option<CreationIntent>,
    pending: Option<Pending>,
    job_read: Option<JobRefresh>,
    observed_job: Option<Box<Job>>,
    retired_job: Option<RetiredRecord>,
    assignment_needs_refresh: bool,
    removal: Option<Queue>,
    priority: Priority,
    inherit_directory: bool,
    error: Option<PreviewError>,
    notice: Option<&'static str>,
    focus: FocusHandle,
}
impl EventEmitter<QueuesEvent> for QueuesView {}

impl QueuesView {
    pub fn new(lang: Language, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            lang,
            summaries: Vec::new(),
            profiles: vec![],
            defaults: TransferDefaults::default(),
            selection_fields: None,
            selector_subscription: None,
            preview_pending: None,
            selected: None,
            connected: false,
            purpose: Purpose::Browse,
            draft: None,
            intent: None,
            pending: None,
            job_read: None,
            observed_job: None,
            retired_job: None,
            assignment_needs_refresh: false,
            removal: None,
            priority: Priority::Normal,
            inherit_directory: false,
            error: None,
            notice: None,
            focus: cx.focus_handle().tab_stop(true),
        }
    }
    pub fn operation_pending(&self) -> bool {
        self.pending.is_some() || self.preview_pending.is_some() || self.job_read.is_some()
    }
    pub(crate) fn protects_drop(&self) -> bool {
        !matches!(self.purpose, Purpose::Browse)
            || self.draft.is_some()
            || self.intent.is_some()
            || self.removal.is_some()
            || self.operation_pending()
    }
    pub fn focus_target(&self) -> FocusHandle {
        self.focus.clone()
    }
    pub fn set_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        self.lang = lang;
        if let Some(fields) = &self.selection_fields {
            fields.update(cx, |f, cx| f.set_language(lang, cx));
        }
        if let Some(draft) = &self.draft {
            draft.overrides.update(cx, |f, cx| f.set_language(lang, cx));
        }
        cx.notify();
    }
    pub fn choose_for_add(
        &mut self,
        previous: Option<&QueueChoice>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.operation_pending() {
            return;
        }
        self.purpose = Purpose::Add;
        self.observed_job = None;
        self.retired_job = None;
        self.assignment_needs_refresh = false;
        self.removal = None;
        self.error = None;
        self.selected = previous
            .map(|c| c.selection.queue_id)
            .or(Some(GENERAL_QUEUE_ID));
        self.priority = previous.map_or(Priority::Normal, |c| c.priority);
        self.inherit_directory = previous.is_some_and(|c| c.inherit_directory);
        self.init_selector(previous, false, window, cx);
        self.focus.focus(window, cx);
        cx.notify();
    }
    pub fn choose_for_job(&mut self, job: &Job, window: &mut Window, cx: &mut Context<Self>) {
        if self.operation_pending() || !can_assign(job) {
            return;
        }
        self.purpose = Purpose::Assign {
            id: job.id,
            revision: job.revision,
            name: job.name.clone(),
        };
        self.observed_job = Some(Box::new(job.clone()));
        self.retired_job = None;
        self.assignment_needs_refresh = false;
        self.selected = Some(job.placement.queue_id);
        self.priority = job.placement.priority;
        self.inherit_directory = false;
        self.removal = None;
        self.error = None;
        self.focus.focus(window, cx);
        cx.notify();
    }
    pub fn choose_for_links(
        &mut self,
        previous: Option<&QueueChoice>,
        reviewing: bool,
        batch: Option<(Uuid, u64)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.operation_pending() {
            return;
        }
        self.choose_for_add(previous, window, cx);
        self.purpose = Purpose::Links { reviewing, batch };
        self.init_selector(previous, reviewing, window, cx);
        if reviewing {
            self.inherit_directory = previous.is_some_and(|choice| choice.inherit_directory);
        }
        cx.notify();
    }
    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.operation_pending() {
            return;
        }
        if self.removal.take().is_some() || self.draft.take().is_some() {
            self.focus.focus(window, cx);
            cx.notify();
        } else {
            cx.emit(if matches!(self.purpose, Purpose::Links { .. }) {
                QueuesEvent::BackToLinks
            } else {
                QueuesEvent::Back
            });
        }
    }
    pub fn command_queued(&mut self, after: u64, cx: &mut Context<Self>) {
        if let Some(read) = &mut self.job_read {
            read.queued(after);
        }
        if let Some(p) = &mut self.pending {
            p.after = Some(after);
        }
        if let Some(p) = &mut self.preview_pending {
            p.after = Some(after);
        }
        cx.notify();
    }
    pub fn command_failed(&mut self, message: String, cx: &mut Context<Self>) {
        self.pending = None;
        self.preview_pending = None;
        self.job_read = None;
        self.assignment_needs_refresh |= matches!(self.purpose, Purpose::Assign { .. });
        if let Some(fields) = &self.selection_fields {
            fields.update(cx, |f, cx| f.readonly(false, cx));
        }
        if let Some(draft) = &self.draft {
            draft
                .overrides
                .update(cx, |fields, cx| fields.readonly(false, cx));
        }
        self.error = Some(message.into());
        cx.notify();
    }
    /// SetJobQueue is completed by the app's operation-scoped control tracker.
    /// An unrelated queue/configuration command or Snapshot cannot finish it.
    pub fn job_assignment_finished(
        &mut self,
        control: &PendingControl,
        cx: &mut Context<Self>,
    ) -> Option<(ControlKind, Uuid)> {
        let owner = assignment_control_owner(&self.purpose, self.pending.as_ref(), control)?;
        self.pending = None;
        self.error = assignment_failure(control);
        if matches!(control.phase(), ControlPhase::Settled) {
            self.notice =
                Some("queues-gui-queue-and-priority-applied-to-the-job-its-destination-is-kept");
            self.purpose = Purpose::Browse;
            self.observed_job = None;
            self.retired_job = None;
            self.assignment_needs_refresh = false;
        } else if matches!(control.phase(), ControlPhase::Reconciled) {
            self.assignment_needs_refresh = true;
            if let Some(job) = control.job()
                && editor_refresh_current(
                    self.observed_job.as_deref(),
                    self.retired_job.as_ref(),
                    job,
                )
                && adopt_assignment_revision(&mut self.purpose, job)
            {
                self.observed_job = Some(Box::new(job.clone()));
                self.assignment_needs_refresh = false;
            }
            if let Some(receipt) = control.receipt() {
                self.retired_job = Some(receipt.clone());
            }
            self.notice = Some(
                "queues-gui-current-state-was-inspected-the-original-request-remains-unconfirmed-revie",
            );
        } else {
            self.assignment_needs_refresh = true;
        }
        cx.notify();
        Some(owner)
    }
    pub fn reconnected(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.preview_pending = None;
        self.job_read = None;
        self.assignment_needs_refresh |= matches!(self.purpose, Purpose::Assign { .. });
        self.connected = false;
        if let Some(fields) = &self.selection_fields {
            fields.update(cx, |fields, cx| fields.readonly(false, cx));
        }
        if let Some(draft) = &self.draft {
            draft
                .overrides
                .update(cx, |fields, cx| fields.readonly(false, cx));
        }
        self.error = Some(PreviewError::Local(
            if matches!(self.purpose, Purpose::Assign { .. }) {
                "queues-gui-connection-renewed-selection-kept-inspect-current-job-state-before-applyin"
            } else {
                "queues-gui-connection-renewed-draft-kept-review-the-queue-and-save-again-to"
            },
        ));
        cx.notify();
    }
    pub fn sync(&mut self, view: &ClientView, cx: &mut Context<Self>) {
        let observation = adopt_queue_observation(
            &mut self.summaries,
            &mut self.profiles,
            &mut self.defaults,
            view,
        );
        let mut changed = self.connected != observation.current || observation.changed;
        self.connected = observation.current;
        if let Purpose::Assign { id, revision, .. } = &self.purpose {
            changed |=
                observed_editor_job(&mut self.observed_job, &mut self.retired_job, view, *id);
            if self.retired_job.is_some()
                || self
                    .observed_job
                    .as_ref()
                    .is_some_and(|job| job.revision != *revision)
            {
                self.assignment_needs_refresh = true;
            }
        }
        let refreshed = view.last_inspection.as_ref().and_then(|outcome| {
            self.job_read
                .as_ref()
                .and_then(|read| read.outcome(outcome))
        });
        if let Some(result) = refreshed {
            self.job_read = None;
            self.notice = None;
            self.assignment_needs_refresh = true;
            match result {
                Ok(InspectionRecord::Job(job))
                    if editor_refresh_current(
                        self.observed_job.as_deref(),
                        self.retired_job.as_ref(),
                        &job,
                    ) && adopt_assignment_revision(&mut self.purpose, &job) =>
                {
                    self.observed_job = Some(job);
                    self.assignment_needs_refresh = false;
                    self.error = None;
                    self.notice = Some(
                        "queues-gui-uuid-revision-inspected-chosen-queue-and-priority-are-kept-review-before",
                    );
                }
                Ok(InspectionRecord::Job(_)) => {
                    self.error = Some(PreviewError::Local(
                        "queues-gui-the-job-changed-after-the-read-or-is-still-active-selection",
                    ))
                }
                Ok(InspectionRecord::Retired(receipt)) => {
                    self.retired_job = Some(receipt);
                    self.error = Some(PreviewError::Local(
                        "queues-gui-this-uuid-was-retired-selection-kept-no-executable-job-can-accept",
                    ));
                }
                Err(error) => self.error = Some(error.into()),
            }
            changed = true;
        } else if self
            .job_read
            .as_ref()
            .is_some_and(|read| read.ended_without_reply(view))
        {
            self.job_read = None;
            self.notice = None;
            self.assignment_needs_refresh = true;
            self.error = Some(PreviewError::Local(
                "queues-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid-again",
            ));
            changed = true;
        }
        if observation.current {
            self.refresh_selector_base(cx);
            self.refresh_editor_base(cx);
        }
        let result = view.last_options.as_ref().and_then(|outcome| {
            self.preview_pending
                .as_ref()
                .filter(|p| {
                    p.request == outcome.request_id
                        && p.after
                            .is_some_and(|after| outcome.completed_command > after)
                })
                .map(|_| outcome.result.clone())
        });
        if let Some(result) = result {
            let pending = self.preview_pending.take().unwrap();
            if let Some(editor) = &self.selection_fields {
                editor.update(cx, |f, cx| f.readonly(false, cx));
            }
            match result {
                Ok(preview)
                    if pending.choice.inherit_directory && preview.resolved.directory.is_none() =>
                {
                    self.error = Some(PreviewError::Local(
                        "queues-gui-preview-has-no-directory-choose-a-custom-destination-or-configure-an",
                    ))
                }
                Ok(preview)
                    if preview.request_id == pending.request
                        && preview.resolved.stamp.queue == pending.choice.selection
                        && preview.job_id.is_none()
                        && preview.batch_id == pending.batch.map(|b| b.0)
                        && preview.batch_revision == pending.batch.map(|b| b.1) =>
                {
                    let mut choice = pending.choice;
                    choice.effective_policy = preview.resolved.policy.clone();
                    choice.policy_origin = preview.resolved.origins.summary();
                    choice.directory = preview.resolved.directory.clone();
                    choice.resolved = Some(preview.resolved);
                    self.error = None;
                    cx.emit(if matches!(self.purpose, Purpose::Links { .. }) {
                        QueuesEvent::ChooseLinks(Some(choice))
                    } else {
                        QueuesEvent::Choose(Some(choice))
                    });
                }
                Ok(_) => {
                    self.error = Some(PreviewError::Local(
                        "queues-gui-preview-does-not-match-this-selection-request-it-again-the-draft",
                    ))
                }
                Err(error) => self.error = Some(error.into()),
            }
            changed = true;
        }
        if self.selected.is_none() {
            self.selected = self.summaries.first().map(|s| s.queue.id);
        }
        let outcome = view
            .last_queue
            .as_ref()
            .and_then(|o| self.pending.as_ref().and_then(|p| p.outcome(o)));
        if let Some(outcome) = outcome {
            let pending = self.pending.take();
            match outcome {
                Ok(Some(queue)) => {
                    self.selected = Some(queue.id);
                    self.draft = None;
                    self.removal = None;
                    self.intent = None;
                    self.error = None;
                    self.notice = Some(
                        "queues-gui-queue-saved-existing-jobs-keep-their-destination-and-applied-policy",
                    );
                }
                Ok(None) => {
                    if matches!(
                        pending.and_then(|p| p.operation),
                        Some(QueueOperation::Remove { .. })
                    ) {
                        self.removal = None;
                        self.selected = Some(GENERAL_QUEUE_ID);
                    }
                    self.error = None;
                    self.notice = Some("queues-gui-queue-removed-no-files-were-deleted");
                }
                Err(error) => {
                    self.error = Some(error.into());
                    if let Some(d) = &self.draft {
                        d.overrides.update(cx, |f, cx| f.readonly(false, cx));
                    }
                }
            }
            changed = true;
        }
        if changed {
            cx.notify();
        }
    }
    fn selected(&self) -> Option<&QueueSummary> {
        self.summaries
            .iter()
            .find(|s| Some(s.queue.id) == self.selected)
    }
    fn edit(&mut self, queue: Option<Queue>, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending.is_some() {
            return;
        }
        let config = queue
            .as_ref()
            .map(|q| q.config.clone())
            .unwrap_or(QueueConfig {
                profile: None,
                overrides: Default::default(),
                name: String::new(),
                priority: Priority::Normal,
                active_jobs: 4,
                aggregate_bytes_per_second: None,
                directory: None,
                policy: None,
            });
        self.draft = Some(Draft {
            original: queue,
            name: options::input(config.name, window, cx),
            active: options::input(config.active_jobs.to_string(), window, cx),
            aggregate: options::input(
                liquid_i18n::queue_rate_input(config.aggregate_bytes_per_second),
                window,
                cx,
            ),
            priority: config.priority,
            profile: config.profile,
            overrides: {
                let mut fields = config.overrides.clone();
                if let Some(policy) = &config.policy {
                    fields.policy = PolicyOverrides::from_policy(policy);
                }
                if let Some(directory) = &config.directory {
                    fields.directory = Override::Set(Some(directory.clone()));
                }
                let (base, directory, origins, origin) = self.profile_base(config.profile);
                cx.new(|cx| {
                    FieldEditor::new(
                        self.lang,
                        EditorKind::Transfer,
                        &fields,
                        FieldBase {
                            policy: base,
                            directory,
                            origins: Some(origins),
                            directory_origin: origin,
                        },
                        window,
                        cx,
                    )
                })
            },
        });
        self.removal = None;
        self.error = None;
        self.notice = None;
        self.draft
            .as_ref()
            .unwrap()
            .name
            .read(cx)
            .focus_handle(cx)
            .focus(window, cx);
        cx.notify();
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() || !self.connected {
            return;
        }
        let Some(d) = &self.draft else {
            return;
        };
        let config = read_config(d, cx);
        let config = match config {
            Ok(c) => c,
            Err(key) => {
                self.error = Some(PreviewError::Local(key));
                cx.notify();
                return;
            }
        };
        let (command, operation) = if let Some(queue) = &d.original {
            (
                Command::PatchQueue {
                    id: queue.id,
                    expected_revision: queue.revision,
                    config,
                },
                QueueOperation::Patch {
                    id: queue.id,
                    revision: queue.revision,
                },
            )
        } else {
            let intent = CreationIntent::for_config(config, self.intent.as_ref());
            let key = intent.key;
            let command = Command::CreateQueue {
                config: intent.config.clone(),
                idempotency_key: key,
            };
            self.intent = Some(intent);
            (command, QueueOperation::Create { key })
        };
        self.send(command, Some(operation), cx);
    }
    fn profile_base(
        &self,
        profile: Option<Uuid>,
    ) -> (
        TransferPolicy,
        Option<std::path::PathBuf>,
        liquid_protocol::options::PolicyOrigins,
        OptionOrigin,
    ) {
        if let Some(summary) =
            profile.and_then(|id| self.profiles.iter().find(|s| s.profile.id == id))
        {
            return (
                summary.policy.clone(),
                summary.directory.clone(),
                summary.origins.clone(),
                summary.directory_origin,
            );
        }
        let origin = OptionOrigin::GlobalRevision {
            revision: self.defaults.revision,
        };
        (
            self.defaults.policy.clone(),
            self.defaults.directory.clone(),
            liquid_protocol::options::PolicyOrigins::uniform(origin),
            origin,
        )
    }
    fn refresh_editor_base(&mut self, cx: &mut Context<Self>) {
        if !self.connected {
            return;
        }
        if let Some(draft) = &self.draft {
            if draft
                .profile
                .is_some_and(|id| !self.profiles.iter().any(|p| p.profile.id == id))
            {
                return;
            }
            let (base, dir, origins, origin) = self.profile_base(draft.profile);
            draft.overrides.update(cx, |fields, cx| {
                fields.set_base(base, dir, Some(origins), origin, cx)
            });
        }
    }
    fn refresh_queue_precondition(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.operation_pending() || !self.connected {
            return;
        }
        let Some(draft) = &mut self.draft else {
            return;
        };
        if let Some(original) = &mut draft.original {
            let Some(current) = self.summaries.iter().find(|s| s.queue.id == original.id) else {
                self.error = Some(PreviewError::Local(
                    "queues-gui-queue-is-no-longer-available-fields-are-kept-no-change-was",
                ));
                cx.notify();
                return;
            };
            if let Some(next) = liquid_i18n::refreshed_queue_rate_input(
                &draft.aggregate.read(cx).value(),
                original.config.aggregate_bytes_per_second,
                current.queue.config.aggregate_bytes_per_second,
            ) {
                draft
                    .aggregate
                    .update(cx, |input, cx| input.set_value(next, window, cx));
            }
            *original = current.queue.clone();
        }
        self.refresh_editor_base(cx);
        self.error = None;
        self.notice = Some(
            "queues-gui-revision-and-base-refreshed-edited-name-priority-ceiling-recipe-and-overri",
        );
        cx.notify();
    }
    fn init_selector(
        &mut self,
        previous: Option<&QueueChoice>,
        patch: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let summary = self.selected().cloned();
        let resolved = summary.as_ref().and_then(|s| s.resolved.clone());
        let base = resolved
            .as_ref()
            .map(|r| r.policy.clone())
            .or_else(|| summary.as_ref().map(|s| s.effective_policy.clone()))
            .unwrap_or_else(|| self.defaults.policy.clone());
        let dir = resolved
            .as_ref()
            .map(|r| r.directory.clone())
            .unwrap_or_else(|| {
                summary
                    .as_ref()
                    .and_then(|s| s.queue.config.directory.clone())
            });
        let fields = previous.and_then(|c| c.fields.clone()).unwrap_or_else(|| {
            if previous.is_some_and(|c| !c.inherit_policy) {
                PolicyOverrides::from_policy(&previous.unwrap().effective_policy)
            } else {
                PolicyOverrides::default()
            }
        });
        let editor = cx.new(|cx| {
            FieldEditor::new(
                self.lang,
                if patch {
                    EditorKind::PatchOnly
                } else {
                    EditorKind::PolicyOnly
                },
                &TransferOverrides {
                    policy: fields,
                    directory: Override::Inherit,
                },
                FieldBase {
                    policy: base,
                    directory: dir,
                    origins: resolved.as_ref().map(|r| r.origins.clone()),
                    directory_origin: resolved
                        .as_ref()
                        .map_or(OptionOrigin::Explicit, |r| r.directory_origin),
                },
                window,
                cx,
            )
        });
        if patch && let Some(previous) = previous.and_then(|choice| choice.patch.as_ref()) {
            editor.update(cx, |fields, cx| fields.apply_patch(previous, window, cx));
        }
        self.selector_subscription =
            Some(cx.subscribe(&editor, |_, _, _: &Changed, cx| cx.notify()));
        self.selection_fields = Some(editor);
    }
    fn refresh_selector_base(&mut self, cx: &mut Context<Self>) {
        if !self.connected {
            return;
        }
        if let (Some(editor), Some(summary)) = (&self.selection_fields, self.selected())
            && let Some(resolved) = &summary.resolved
        {
            let r = resolved.clone();
            editor.update(cx, |f, cx| {
                f.set_base(
                    r.policy,
                    r.directory,
                    Some(r.origins),
                    r.directory_origin,
                    cx,
                )
            });
        }
    }
    fn send(
        &mut self,
        command: Command,
        operation: Option<QueueOperation>,
        cx: &mut Context<Self>,
    ) {
        if self.pending.is_some() || !self.connected {
            return;
        }
        self.pending = Some(Pending {
            operation,
            after: None,
        });
        if let Some(d) = &self.draft {
            d.overrides.update(cx, |f, cx| f.readonly(true, cx));
        }
        self.error = None;
        self.notice = None;
        cx.emit(QueuesEvent::Send(command));
        cx.notify();
    }
    fn apply_choice(&mut self, cx: &mut Context<Self>) {
        if self.operation_pending() || !self.connected {
            return;
        }
        let Some(summary) = self.selected().cloned() else {
            return;
        };
        if let Purpose::Assign { id, revision, .. } = self.purpose {
            if self.assignment_needs_refresh {
                return;
            }
            self.send(
                Command::SetJobQueue {
                    id,
                    expected_revision: Some(revision),
                    selection: summary.queue.selection(),
                    priority: self.priority,
                    inherit_policy: false,
                },
                None,
                cx,
            );
            return;
        }
        let Some(editor) = &self.selection_fields else {
            return;
        };
        let batch = match self.purpose {
            Purpose::Links { batch, .. } => batch,
            _ => None,
        };
        let fields = if batch.is_none() {
            match editor.read(cx).policy(cx) {
                Ok(fields) => Some(fields),
                Err(()) => {
                    self.error = Some(PreviewError::InvalidOptions);
                    cx.notify();
                    return;
                }
            }
        } else {
            None
        };
        let patch = if batch.is_some() {
            match editor.read(cx).patch(cx) {
                Ok(fields) => Some(fields),
                Err(()) => {
                    self.error = Some(PreviewError::InvalidOptions);
                    cx.notify();
                    return;
                }
            }
        } else {
            None
        };
        let choice = QueueChoice {
            fields: fields.clone(),
            patch: patch.clone(),
            resolved: None,
            selection: summary.queue.selection(),
            name: summary.queue.config.name,
            priority: self.priority,
            inherit_policy: true,
            inherit_directory: self.inherit_directory,
            effective_policy: summary.effective_policy,
            policy_origin: summary.policy_origin,
            directory: summary
                .resolved
                .as_ref()
                .map(|r| r.directory.clone())
                .unwrap_or(summary.queue.config.directory),
        };
        let request = Uuid::new_v4();
        let command = if let Some((id, revision)) = batch {
            Command::PreviewBatchOptions {
                request_id: request,
                id,
                expected_revision: revision,
                selection: choice.selection,
                patch: patch.unwrap(),
                inherit_directory: choice.inherit_directory,
            }
        } else {
            Command::PreviewOptions {
                request_id: request,
                selection: choice.selection,
                fields: fields.unwrap(),
            }
        };
        self.preview_pending = Some(PendingPreview {
            request,
            after: None,
            choice,
            batch,
        });
        editor.update(cx, |f, cx| f.readonly(true, cx));
        self.error = None;
        cx.emit(QueuesEvent::Send(command));
        cx.notify();
    }
    fn refresh_assignment(&mut self, cx: &mut Context<Self>) {
        if self.operation_pending() || !self.connected {
            return;
        }
        let Purpose::Assign { id, revision, .. } = self.purpose else {
            return;
        };
        self.job_read = Some(JobRefresh::new(id, revision));
        self.error = None;
        self.notice = Some("queues-gui-reading-this-uuid-revision-queue-and-priority-are-kept");
        cx.emit(QueuesEvent::Send(Command::Inspect { id }));
        cx.notify();
    }
    fn editor(&self, cx: &mut Context<Self>) -> Div {
        let d = self.draft.as_ref().unwrap();
        let busy = self.operation_pending();
        let mut panel=div().flex().flex_col().gap_3().child(heading(qtext(self.lang, "queues-gui-edit-queue-and-inheritance")))
            .child(field("queue-name",qtext(self.lang, "queues-gui-name"),&d.name,busy))
            .child(field("queue-active",qtext(self.lang, "queues-gui-active-job-ceiling-1-64"),&d.active,busy))
            .child(field("queue-aggregate-rate",qtext(self.lang,"queues-common-rate-field"),&d.aggregate,busy))
            .child(note(qtext(self.lang,"queues-common-rate-scope")))
            .child(self.priority_buttons(d.priority,true,cx))
            .child(note(qtext(self.lang, "queues-gui-priority-and-ceiling-affect-subsequent-admissions-active-jobs-are-not-pree")))
            .child(note(qtext(self.lang, "queues-gui-reusable-transfer-profile")))
            .child(Button::new("queue-profile-none").ghost().small().label(qtext(self.lang, "queues-gui-no-recipe-global-base")).toggled(d.profile.is_none()).disabled(busy).on_click(cx.listener(|this,_,_,cx|{if let Some(d)=&mut this.draft{d.profile=None;}this.refresh_editor_base(cx);cx.notify();})));
        for (index, summary) in self.profiles.iter().enumerate() {
            let id = summary.profile.id;
            panel = panel.child(
                Button::new(("queue-profile", index))
                    .ghost()
                    .small()
                    .label(liquid_i18n::display_value(&summary.profile.config.name))
                    .toggled(d.profile == Some(id))
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(d) = &mut this.draft {
                            d.profile = Some(id);
                        }
                        this.refresh_editor_base(cx);
                        cx.notify();
                    })),
            );
        }
        panel
            .child(d.overrides.clone())
            .child(
                Button::new("queue-save")
                    .primary()
                    .label(qtext(self.lang, "queues-gui-save-queue"))
                    .disabled(busy || !self.connected)
                    .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
            )
            .child(
                Button::new("queue-editor-back")
                    .ghost()
                    .label(qtext(self.lang, "queues-gui-back"))
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| this.back(window, cx))),
            )
            .child(
                Button::new("queue-refresh-precondition")
                    .ghost()
                    .label(qtext(
                        self.lang,
                        "queues-gui-refresh-revision-and-base-keep-fields",
                    ))
                    .disabled(busy || !self.connected)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.refresh_queue_precondition(window, cx)
                    })),
            )
    }
    fn priority_buttons(&self, selected: Priority, editing: bool, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(note(qtext(self.lang, "queues-gui-admission-priority")))
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [Priority::Low, Priority::Normal, Priority::High]
                        .into_iter()
                        .enumerate()
                        .map(|(i, p)| {
                            Button::new((
                                if editing {
                                    "queue-edit-priority"
                                } else {
                                    "queue-choice-priority"
                                },
                                i,
                            ))
                            .map(|b| choice(b, p == selected))
                            .label(liquid_i18n::priority(locale(self.lang), p))
                            .h(px(36.))
                            .px_4()
                            .when(p == selected, |b| b.icon(Glyph::Check))
                            .when(p != selected, |b| b.bg(color(PANEL)))
                            .disabled(self.operation_pending())
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if editing {
                                        if let Some(d) = &mut this.draft {
                                            d.priority = p;
                                        }
                                    } else {
                                        this.priority = p;
                                    }
                                    cx.notify();
                                },
                            ))
                        }),
                ),
            )
    }
}

fn read_config(d: &Draft, cx: &App) -> Result<QueueConfig, &'static str> {
    const OTHER: &str = "queues-gui-use-a-1-128-byte-name-an-absolute-directory-up-to";
    let config = QueueConfig {
        aggregate_bytes_per_second: liquid_i18n::parse_queue_rate_input(
            &d.aggregate.read(cx).value(),
        )?,
        name: d.name.read(cx).value().trim().into(),
        priority: d.priority,
        active_jobs: d
            .active
            .read(cx)
            .value()
            .trim()
            .parse()
            .map_err(|_| OTHER)?,
        profile: d.profile,
        overrides: d.overrides.read(cx).transfer(cx).map_err(|_| OTHER)?,
        directory: None,
        policy: None,
    };
    config.validate().map_err(|_| OTHER)?;
    Ok(config)
}
pub fn can_assign(job: &Job) -> bool {
    matches!(
        job.state,
        JobState::Held
            | JobState::Queued
            | JobState::Paused
            | JobState::Interrupted
            | JobState::Failed
            | JobState::Completed
            | JobState::Cancelled
    )
}
pub fn origin_label(origin: OptionOrigin, lang: Language) -> String {
    liquid_i18n::option_origin(locale(lang), origin)
}
pub fn choice_stale(choice: &QueueChoice, summaries: &[QueueSummary]) -> bool {
    summaries
        .iter()
        .find(|s| s.queue.id == choice.selection.queue_id)
        .is_none_or(|s| {
            s.queue.revision != choice.selection.expected_revision
                || choice.resolved.as_ref().is_some_and(|resolved| {
                    s.resolved
                        .as_ref()
                        .is_none_or(|current| current.stamp != resolved.stamp)
                })
        })
}
pub fn initial_choice(pristine: bool, summaries: &[QueueSummary]) -> Option<QueueChoice> {
    if !pristine {
        return None;
    }
    let summary = summaries.iter().find(|s| s.queue.id == GENERAL_QUEUE_ID)?;
    let resolved = summary.resolved.as_ref()?;
    Some(QueueChoice {
        fields: Some(PolicyOverrides::default()),
        patch: None,
        resolved: Some(resolved.clone()),
        selection: summary.queue.selection(),
        name: summary.queue.config.name.clone(),
        priority: Priority::Normal,
        inherit_policy: true,
        inherit_directory: resolved.directory.is_some(),
        effective_policy: resolved.policy.clone(),
        policy_origin: resolved.origins.summary(),
        directory: resolved.directory.clone(),
    })
}
pub fn adopt_initial_choice(
    initialized: &mut bool,
    pristine: bool,
    connected: bool,
    choice: &mut Option<QueueChoice>,
    summaries: &[QueueSummary],
) -> bool {
    if *initialized
        || !connected
        || !summaries
            .iter()
            .any(|s| s.queue.id == GENERAL_QUEUE_ID && s.resolved.is_some())
    {
        return false;
    }
    *initialized = true;
    if choice.is_some() {
        return false;
    }
    if let Some(initial) = initial_choice(pristine, summaries) {
        *choice = Some(initial);
        true
    } else {
        false
    }
}
fn note(value: impl Into<SharedString>) -> Div {
    div()
        .min_w(px(0.))
        .whitespace_normal()
        .text_size(px(13.))
        .text_color(color(TEXT_SECONDARY))
        .child(value.into())
}
fn heading(value: String) -> AnyElement {
    div()
        .id(SharedString::from(value.clone()))
        .role(Role::Heading)
        .aria_label(value.clone())
        .aria_level(2)
        .text_size(px(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(value)
        .into_any_element()
}
fn field(id: &'static str, label: String, input: &Entity<InputState>, readonly: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(note(label.clone()))
        .child(
            field_input(input)
                .id(id)
                .aria_label(label)
                .readonly(readonly),
        )
}

impl QueuesView {
    fn queue_header(&self, busy: bool) -> Stateful<Div> {
        div()
            .id("queues-workspace")
            .role(Role::Region)
            .aria_label(qtext(self.lang, "queues-gui-queues"))
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .px_6()
            .pb_6()
            .gap_3()
            .when(!self.connected, |panel| {
                panel.child(note(qtext(
                    self.lang,
                    if self.summaries.is_empty() {
                        "queues-gui-observation-unavailable"
                    } else {
                        "queues-gui-observation-last-known"
                    },
                )))
            })
            .when_some(
                self.error.as_ref().map(|error| error.present(self.lang)),
                |this, message| {
                    this.child(
                        div()
                            .id("queue-error")
                            .role(Role::Alert)
                            .aria_label(message.clone())
                            .min_w(px(0.))
                            .whitespace_normal()
                            .text_color(color(ERROR_TEXT))
                            .child(message),
                    )
                },
            )
            .when_some(
                self.notice.map(|key| qtext(self.lang, key)),
                |this, message| {
                    this.child(
                        div()
                            .id("queue-notice")
                            .role(Role::Status)
                            .aria_label(message.clone())
                            .text_color(color(SUCCESS_TEXT))
                            .child(message),
                    )
                },
            )
            .when(busy, |this| {
                this.child(note(qtext(
                    self.lang,
                    "queues-gui-waiting-for-daemon-confirmation-draft-kept",
                )))
            })
    }

    fn queue_removal(
        &self,
        panel: Stateful<Div>,
        queue: &Queue,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let confirmation = queue.clone();
        panel
            .child(note(qformat(
                self.lang,
                "queues-gui-remove-confirmation",
                &[
                    (
                        "name",
                        Arg::Message(&liquid_i18n::display_value(&queue.config.name)),
                    ),
                    ("revision", Arg::Text(&queue.revision.to_string())),
                ],
            )))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("queue-remove-confirm")
                            .danger()
                            .label(qtext(self.lang, "queues-gui-confirm-removal"))
                            .disabled(busy || !self.connected)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let current = this.selected();
                                if current.is_some_and(|s| {
                                    s.queue.id == confirmation.id
                                        && s.queue.revision == confirmation.revision
                                }) {
                                    this.send(
                                        Command::RemoveQueue {
                                            id: confirmation.id,
                                            expected_revision: confirmation.revision,
                                        },
                                        Some(QueueOperation::Remove {
                                            id: confirmation.id,
                                            revision: confirmation.revision,
                                        }),
                                        cx,
                                    );
                                } else {
                                    this.error = Some(PreviewError::Local(
                                        "queues-gui-queue-changed-review-it-again-before-removal",
                                    ));
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        Button::new("queue-remove-back")
                            .ghost()
                            .label(qtext(self.lang, "queues-gui-back"))
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, window, cx| this.back(window, cx))),
                    ),
            )
    }

    fn queue_list(
        &self,
        panel: Stateful<Div>,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let panel = panel.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new("queue-new")
                        .primary().icon(Glyph::Plus).h(px(40.)).px_4().font_weight(FontWeight::SEMIBOLD)
                        .tooltip(qtext(self.lang, "queues-gui-groups-within-this-daemon-profile-the-global-ceiling-still-applies-capture"))
                        .label(qtext(self.lang, "queues-gui-new-queue"))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|this, _, window, cx| this.edit(None, window, cx))),
                )
                .child(
                    Button::new("open-transfer-profiles")
                        .icon(Glyph::Settings).h(px(40.))
                        .label(qtext(self.lang, "queues-gui-transfer-profiles"))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(QueuesEvent::OpenProfiles))),
                )
                .child(div().flex_1())
                .child(
                    Button::new("queue-back")
                        .ghost().icon(Glyph::ChevronLeft).h(px(34.))
                        .label(if matches!(self.purpose, Purpose::Links { .. }) {
                            qtext(self.lang, "queues-gui-back-to-links")
                        } else {
                            qtext(self.lang, "queues-gui-back-to-downloads")
                        })
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, window, cx| this.back(window, cx))),
                ),
        );
        let mut queues = div().flex().flex_col().gap_1().flex_shrink_0();
        for (index, summary) in self.summaries.iter().enumerate() {
            let id = summary.queue.id;
            let selected = self.selected == Some(id);
            let description = queue_row(summary, self.lang);
            queues = queues.child(
                Button::new(("queue-row", index))
                    .ghost()
                    .icon(Glyph::Layers)
                    .h(px(46.))
                    .w_full()
                    .justify_start()
                    .gap_3()
                    .cursor_pointer()
                    .px_4()
                    .rounded(px(10.))
                    .accessibility_label(description.clone())
                    .tooltip(description.clone())
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(14.))
                            .child(description),
                    )
                    .toggled(selected)
                    .when(selected, |b| {
                        b.bg(color(SELECTION)).text_color(color(PRIMARY))
                    })
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = Some(id);
                        this.refresh_selector_base(cx);
                        this.error = None;
                        this.notice = None;
                        cx.notify();
                    })),
            );
        }
        panel.child(queues)
    }

    fn queue_details(
        &self,
        summary: &QueueSummary,
        effective_directory: Option<&std::path::Path>,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let edit_queue = summary.queue.clone();
        let remove_queue = summary.queue.clone();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .px_5()
            .py_4()
            .rounded(px(12.))
            .bg(color(PANEL))
            .flex_shrink_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .flex_wrap()
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(liquid_i18n::display_value(&summary.queue.config.name)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(px(8.))
                            .py_1()
                            .px_2()
                            .bg(color(RAISED))
                            .text_color(color(TEXT_SECONDARY))
                            .text_size(px(13.))
                            .child(gpui_kit::component::Icon::new(Glyph::Gauge).size_4())
                            .child(format!(
                                "{} / {}",
                                summary.active, summary.queue.config.active_jobs
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(color(TEXT_SECONDARY))
                            .child(format!(
                                "{} · {}",
                                qtext(self.lang, "queues-gui-admission-priority"),
                                liquid_i18n::priority(
                                    locale(self.lang),
                                    summary.queue.config.priority
                                )
                            )),
                    ),
            )
            .when(
                summary.queue.config.aggregate_bytes_per_second.is_some(),
                |panel| {
                    panel.child(note(liquid_i18n::queue_aggregate_line(
                        locale(self.lang),
                        summary.queue.config.aggregate_bytes_per_second,
                    )))
                },
            )
            .when(!matches!(self.purpose, Purpose::Browse), |panel| {
                panel.child(note(queue_policy(summary, self.lang)))
            })
            .when(
                summary.effective_policy.bytes_per_second.is_some(),
                |panel| panel.child(note(queue_rate(&summary.effective_policy, self.lang))),
            )
            .child(note(qformat(
                self.lang,
                "queues-gui-directory-value",
                &[(
                    "directory",
                    Arg::Message(
                        &effective_directory
                            .map(|path| liquid_i18n::display_value(&path.to_string_lossy()))
                            .unwrap_or_else(|| qtext(self.lang, "queues-gui-no-default-directory")),
                    ),
                )],
            )))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("queue-edit")
                            .tooltip(queue_details(&summary.queue, self.lang))
                            .icon(Glyph::Settings)
                            .label(qtext(self.lang, "queues-gui-edit-queue"))
                            .disabled(busy || !self.connected)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.edit(Some(edit_queue.clone()), window, cx)
                            })),
                    )
                    .when(summary.queue.id != GENERAL_QUEUE_ID, |row| {
                        row.child(
                            Button::new("queue-remove")
                                .ghost()
                                .icon(Glyph::Trash)
                                .text_color(color(ERROR_TEXT))
                                .label(qtext(self.lang, "queues-gui-remove-queue"))
                                .disabled(
                                    busy || !self.connected || summary.queue.id == GENERAL_QUEUE_ID,
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.removal = Some(remove_queue.clone());
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .into_any_element()
    }

    fn queue_options(
        &self,
        mut panel: Stateful<Div>,
        summary: &QueueSummary,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let effective_directory = summary
            .resolved
            .as_ref()
            .map_or(&summary.queue.config.directory, |r| &r.directory)
            .as_deref();
        panel = panel
            .child(self.queue_details(summary, effective_directory, busy, cx))
            .child(self.priority_buttons(self.priority, false, cx))
            .when(!matches!(self.purpose, Purpose::Assign { .. }), |panel| {
                panel.when_some(self.selection_fields.as_ref(), |p, fields| {
                    p.child(fields.clone())
                })
            });
        if let Purpose::Assign { name, .. } = &self.purpose {
            panel = panel.child(note(qformat(
                self.lang,
                "queues-gui-assignment-scope",
                &[("name", Arg::Message(&liquid_i18n::display_value(name)))],
            )));
            if self.assignment_needs_refresh {
                panel = panel.child(note(qtext(self.lang, "queues-gui-the-job-revision-changed-or-is-unconfirmed-refresh-this-uuid-before")));
            }
            panel = panel.child(
                Button::new("queue-refresh-job-precondition")
                    .ghost()
                    .label(qtext(
                        self.lang,
                        "queues-gui-refresh-job-revision-keep-selection",
                    ))
                    .disabled(busy || !self.connected)
                    .on_click(cx.listener(|this, _, _, cx| this.refresh_assignment(cx))),
            );
        } else if effective_directory.is_some()
            || self.inherit_directory
            || matches!(
                self.purpose,
                Purpose::Links {
                    reviewing: true,
                    ..
                }
            )
        {
            panel = panel.child(
                Button::new("queue-choice-directory")
                    .ghost()
                    .icon(Glyph::FolderOpen)
                    .justify_start()
                    .label(
                        if matches!(
                            self.purpose,
                            Purpose::Links {
                                reviewing: true,
                                ..
                            }
                        ) {
                            if self.inherit_directory {
                                qtext(
                                    self.lang,
                                    "queues-gui-replace-directories-of-all-pending-entries",
                                )
                            } else {
                                qtext(self.lang, "queues-gui-keep-every-pending-destination")
                            }
                        } else if self.inherit_directory {
                            qtext(self.lang, "queues-gui-destination-inherit-queue-directory")
                        } else {
                            qtext(self.lang, "queues-gui-destination-custom-path")
                        },
                    )
                    .disabled(busy || (effective_directory.is_none() && !self.inherit_directory))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.inherit_directory = !this.inherit_directory;
                        cx.notify();
                    })),
            );
        }
        panel = panel.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new("queue-use")
                        .primary()
                        .icon(Glyph::Check)
                        .h(px(40.))
                        .px_4()
                        .font_weight(FontWeight::SEMIBOLD)
                        .label(if matches!(self.purpose, Purpose::Assign { .. }) {
                            qtext(self.lang, "queues-gui-apply-to-job")
                        } else {
                            if matches!(self.purpose, Purpose::Links { .. }) {
                                qtext(self.lang, "queues-gui-review-selection-in-links")
                            } else {
                                qtext(self.lang, "queues-gui-use-when-adding")
                            }
                        })
                        .disabled(
                            busy || !self.connected
                                || (matches!(self.purpose, Purpose::Assign { .. })
                                    && self.assignment_needs_refresh),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.apply_choice(cx))),
                )
                .when(
                    !matches!(
                        self.purpose,
                        Purpose::Assign { .. }
                            | Purpose::Links {
                                reviewing: true,
                                ..
                            }
                    ),
                    |body| {
                        body.child(
                            Button::new("queue-use-legacy")
                                .ghost()
                                .label(qtext(self.lang, "queues-gui-general-with-explicit-options"))
                                .disabled(busy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    cx.emit(if matches!(this.purpose, Purpose::Links { .. }) {
                                        QueuesEvent::ChooseLinks(None)
                                    } else {
                                        QueuesEvent::Choose(None)
                                    })
                                })),
                        )
                    },
                ),
        );
        panel
    }
}

impl Render for QueuesView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.operation_pending();
        let panel = self.queue_header(busy);
        if self.draft.is_some() {
            return panel.child(self.editor(cx));
        }
        if let Some(queue) = &self.removal {
            return self.queue_removal(panel, queue, busy, cx);
        }
        let panel = self.queue_list(panel, busy, cx);
        match self.selected() {
            Some(summary) => self.queue_options(panel, summary, busy, cx),
            None => panel,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CreationIntent, Pending, PreviewError, Purpose, adopt_assignment_revision,
        adopt_initial_choice, adopt_queue_observation, assignment_control_owner,
        assignment_failure, choice_stale, initial_choice, origin_label, queue_details, queue_rate,
        queue_row,
    };
    fn plain(value: &str) -> String {
        value
            .chars()
            .filter(|ch| !('\u{2066}'..='\u{2069}').contains(ch))
            .collect()
    }

    #[test]
    fn typed_queue_failure_keeps_create_key_full_public_problem_and_foreign_receipt_guard() {
        use liquid_protocol::{Problem, controls::ControlFailure};
        let mut config = Queue::general().config;
        config.name = "Cola café".into();
        let intent = CreationIntent::for_config(config, None);
        let operation = QueueOperation::Create { key: intent.key };
        let pending = Pending {
            operation: Some(operation),
            after: Some(10),
        };
        let message = "m".repeat(512);
        let action = "a".repeat(512);
        let mut problem = Problem::new("queue_fixture_unknown", &message, &action);
        problem.abbreviated = true;
        let failure = ControlFailure::from_problem(problem.clone(), false);
        let mut result = QueueOutcome {
            completed_command: 10,
            operation,
            result: Err(failure.clone()),
        };
        assert!(pending.outcome(&result).is_none());
        result.completed_command = 11;
        result.operation = QueueOperation::Create {
            key: Uuid::new_v4(),
        };
        assert!(pending.outcome(&result).is_none());
        result.operation = operation;
        let error = PreviewError::Configuration(pending.outcome(&result).unwrap().unwrap_err());
        for language in [Language::Es, Language::En] {
            let shown = error.present(language);
            assert!(
                shown.contains("queue_fixture_unknown")
                    && shown.contains(&message)
                    && shown.contains(&action)
            );
            assert!(!shown.contains("[queues-") && !shown.contains('\u{fffd}'));
        }
        assert_ne!(error.present(Language::Es), error.present(Language::En));
        assert!(
            matches!(&error, PreviewError::Configuration(value) if value.problem.as_ref() == Some(&problem) && !value.indeterminate)
        );
        let retry = CreationIntent::for_config(intent.config.clone(), Some(&intent));
        assert_eq!(retry.key, intent.key);
        assert_eq!(retry.config, intent.config);
    }

    #[test]
    fn job_assignment_keeps_typed_rejection_under_exact_uuid_kind_and_large_revision() {
        use liquid_protocol::{
            Command, Problem, Reply,
            client::ClientView,
            controls::{ControlKind, ControlOutcome, PendingControl},
        };
        let id = Uuid::new_v4();
        let revision = (1_u64 << 53) + 17;
        let purpose = Purpose::Assign {
            id,
            revision,
            name: "Trabajo café".into(),
        };
        let pending = Pending {
            operation: None,
            after: Some(10),
        };
        let command = Command::SetJobQueue {
            id,
            expected_revision: Some(revision),
            selection: Queue::general().selection(),
            priority: liquid_protocol::queues::Priority::High,
            inherit_policy: false,
        };
        let problem = Problem::new(
            "queue_not_found",
            "Keep the exact public diagnostic",
            "Review this queue",
        );
        let mut control = PendingControl::new(&command, 10).unwrap();
        control.reconcile(&ClientView {
            connected: false,
            last_control: ControlOutcome::from_reply(
                &command,
                11,
                Ok(Reply::Error(problem.clone())),
            ),
            ..Default::default()
        });
        assert_eq!(
            assignment_control_owner(&purpose, Some(&pending), &control),
            Some((ControlKind::SetJobQueue, id))
        );
        let failure = assignment_failure(&control).unwrap();
        assert!(
            matches!(&failure, PreviewError::Configuration(value) if value.problem.as_ref() == Some(&problem) && !value.indeterminate)
        );
        assert_ne!(failure.present(Language::Es), failure.present(Language::En));
        assert!(failure.present(Language::En).contains(&problem.action));
        assert!(
            assignment_control_owner(
                &Purpose::Assign {
                    id,
                    revision: revision + 1,
                    name: "foreign revision".into()
                },
                Some(&pending),
                &control
            )
            .is_none()
        );
        assert!(
            matches!(purpose, Purpose::Assign { revision: kept, ref name, .. } if kept == revision && name == "Trabajo café")
        );
    }

    #[test]
    fn queue_graph_keeps_last_values_and_patch_stamp_across_failed_list_and_worker_reset() {
        use liquid_protocol::{
            Snapshot,
            client::ClientView,
            options::{
                Override, PolicyPatch, TransferDefaults, TransferProfile, TransferProfileConfig,
                TransferProfileSummary,
            },
        };
        let mut summary = resolved_general();
        let directory = std::env::temp_dir().join("liquid-queue-observation-fixture");
        summary.resolved.as_mut().unwrap().directory = Some(directory.clone());
        let origin = OptionOrigin::GlobalRevision { revision: 7 };
        let profile = TransferProfileSummary {
            profile: TransferProfile {
                id: Uuid::new_v4(),
                revision: 3,
                config: TransferProfileConfig {
                    name: "Receta café".into(),
                    overrides: Default::default(),
                },
            },
            policy: summary.effective_policy.clone(),
            origins: PolicyOrigins::uniform(origin),
            directory: Some(directory.clone()),
            directory_origin: origin,
        };
        let mut view = ClientView {
            connected: true,
            snapshot: Snapshot {
                transfer_defaults: TransferDefaults {
                    revision: 7,
                    policy: summary.effective_policy.clone(),
                    directory: Some(directory),
                },
                transfer_profiles: vec![profile.clone()],
                queues: vec![summary],
                ..Default::default()
            },
            ..Default::default()
        };
        let (mut queues, mut profiles, mut defaults) =
            (vec![], vec![], TransferDefaults::default());
        let observed = adopt_queue_observation(&mut queues, &mut profiles, &mut defaults, &view);
        assert!(observed.current && observed.changed);
        let mut staged = initial_choice(true, &queues).unwrap();
        staged.fields = None;
        staged.patch = Some(PolicyPatch {
            mode: None,
            max_streams: Some(Override::Inherit),
            bytes_per_second: Some(Override::Set(None)),
        });
        let original_patch = staged.patch.clone();
        let original_stamp = staged.resolved.as_ref().unwrap().stamp.clone();
        let saved_defaults = defaults.clone();
        let saved_queue = queues[0].queue.clone();
        view.snapshot_error = Some("List failed".into());
        view.snapshot = Snapshot::default();
        for unavailable in [&view, &ClientView::default()] {
            let observed =
                adopt_queue_observation(&mut queues, &mut profiles, &mut defaults, unavailable);
            assert!(!observed.current && !observed.changed);
            assert_eq!(defaults, saved_defaults);
            assert_eq!(queues[0].queue, saved_queue);
            assert_eq!(profiles[0].profile, profile.profile);
            assert_eq!(profiles[0].directory_origin, profile.directory_origin);
            assert_eq!(staged.patch, original_patch);
            assert_eq!(staged.resolved.as_ref().unwrap().stamp, original_stamp);
            assert!(!choice_stale(&staged, &queues));
        }
        view.snapshot_error = None;
        view.snapshot.transfer_defaults = saved_defaults;
        view.snapshot.transfer_defaults.revision = 8;
        view.snapshot.transfer_profiles = profiles.clone();
        view.snapshot.queues = queues.clone();
        view.snapshot.queues[0]
            .resolved
            .as_mut()
            .unwrap()
            .stamp
            .global_revision = 8;
        let observed = adopt_queue_observation(&mut queues, &mut profiles, &mut defaults, &view);
        assert!(observed.current && observed.changed && choice_stale(&staged, &queues));
        assert_eq!(staged.patch, original_patch);
        assert_eq!(staged.resolved.as_ref().unwrap().stamp, original_stamp);
        view.snapshot.queues[0]
            .resolved
            .as_mut()
            .unwrap()
            .stamp
            .global_revision = 9;
        assert!(!adopt_queue_observation(&mut queues, &mut profiles, &mut defaults, &view).current);
        assert_eq!(defaults.revision, 8);
        // A current-looking Snapshot, stale List or replacement worker is no ACK.
        let operation = QueueOperation::Patch {
            id: saved_queue.id,
            revision: saved_queue.revision,
        };
        let pending = Pending {
            operation: Some(operation),
            after: Some(10),
        };
        assert!(
            view.last_queue
                .as_ref()
                .and_then(|outcome| pending.outcome(outcome))
                .is_none()
        );
        let outcome = QueueOutcome {
            operation,
            completed_command: 11,
            result: Ok(Some(saved_queue.clone())),
        };
        assert_eq!(
            pending.outcome(&outcome).unwrap().unwrap().unwrap(),
            saved_queue
        );
    }

    #[test]
    fn queue_presentation_keeps_exact_large_cas_utf8_counts_and_opaque_diagnostics() {
        let mut summary = resolved_general();
        summary.queue.config.name = "Cola café ñ".into();
        summary.queue.revision = (1_u64 << 53) + 17;
        summary.active = 64;
        summary.waiting = 10001;
        summary.held = 10000;
        summary.effective_policy.bytes_per_second = Some(u64::MAX - 7);
        let original = (summary.queue.clone(), summary.effective_policy.clone());
        for language in [Language::Es, Language::En] {
            let row = plain(&queue_row(&summary, language));
            let details = plain(&queue_details(&summary.queue, language));
            let rate = plain(&queue_rate(&summary.effective_policy, language));
            assert!(
                row.contains("Cola café ñ")
                    && row.contains("64")
                    && row.contains("10001")
                    && row.contains("10000")
            );
            assert!(details.contains(&summary.queue.revision.to_string()));
            assert!(rate.contains(&(u64::MAX - 7).to_string()));
            let diagnostic =
                PreviewError::Technical("queue_not_found\u{1b}[31m\u{202e}opaque".into());
            let shown = diagnostic.present(language);
            assert!(shown.contains("queue_not_found"));
            assert!(!shown.chars().any(char::is_control) && !shown.contains('\u{202e}'));
            assert!(matches!(diagnostic, PreviewError::Technical(_)));
            assert!(
                !row.contains("[queues-")
                    && !details.contains("[queues-")
                    && !rate.contains("[queues-")
            );
        }
        assert_eq!(summary.queue, original.0);
        assert_eq!(summary.effective_policy, original.1);
    }
    #[test]
    fn preview_failure_keeps_problem_until_render_and_legacy_replacement_has_no_typed_owner() {
        let mut problem = liquid_protocol::Problem::new(
            "configuration_conflict",
            "Keep this technical diagnostic",
            "Review the current configuration",
        );
        problem.abbreviated = true;
        let failure =
            liquid_protocol::controls::ControlFailure::from_problem(problem.clone(), false);
        let mut error = super::PreviewError::Configuration(failure);
        let spanish = error.present(crate::locale::Language::Es);
        let english = error.present(crate::locale::Language::En);
        assert_ne!(spanish, english);
        assert!(spanish.contains("configuration_conflict"));
        assert!(english.contains("configuration_conflict"));
        assert!(!spanish.contains("[configuration-"));
        assert!(!english.contains("[configuration-"));
        let super::PreviewError::Configuration(stored) = &error else {
            panic!("preview retains its canonical failure")
        };
        assert_eq!(stored.problem.as_ref(), Some(&problem));
        let technical = "configuration_conflict in a legacy message is not a canonical code";
        error = technical.into();
        assert!(matches!(error, super::PreviewError::Technical(_)));
        assert!(
            error
                .present(crate::locale::Language::Es)
                .contains(technical)
        );
        assert!(
            error
                .present(crate::locale::Language::En)
                .contains(technical)
        );
    }

    #[test]
    fn assignment_refresh_adopts_only_a_current_stable_job_precondition() {
        use liquid_protocol::{Job, JobState, Verification};
        let mut job = Job {
            id: Uuid::new_v4(),
            revision: 5,
            generation: 1,
            name: "cold held.bin".into(),
            source: "http://127.0.0.1/fixture".into(),
            destination: "held.bin".into(),
            state: JobState::Held,
            received: 0,
            durable_bytes: 0,
            resumable: true,
            total: Some(1024),
            expected_sha256: None,
            local_sha256: None,
            verification: Verification::NotRequested,
            problem: None,
            placement: Default::default(),
            policy: Default::default(),
            metrics: Default::default(),
            mirror_origins: vec![],
        };
        let mut purpose = Purpose::Assign {
            id: job.id,
            revision: 4,
            name: "old label".into(),
        };
        assert!(adopt_assignment_revision(&mut purpose, &job));
        assert!(
            matches!(&purpose, Purpose::Assign { revision: 5, name, .. } if name == "cold held.bin")
        );
        job.revision = 4;
        assert!(!adopt_assignment_revision(&mut purpose, &job));
        job.revision = 6;
        job.state = JobState::Transferring;
        assert!(!adopt_assignment_revision(&mut purpose, &job));
        job.state = JobState::Paused;
        job.id = Uuid::new_v4();
        assert!(!adopt_assignment_revision(&mut purpose, &job));
        assert!(
            matches!(&purpose, Purpose::Assign { revision: 5, name, .. } if name == "cold held.bin")
        );
        assert!(!adopt_assignment_revision(&mut Purpose::Browse, &job));
        // The helper cannot overwrite the separate selected queue or priority,
        // and returns no Command: inspecting a revision never applies the draft.
    }
    use crate::locale::Language;
    use liquid_protocol::{
        Uuid,
        client::QueueOutcome,
        options::{
            ConfigurationStamp, PolicyOrigins, PolicyOverrides, ProfileSelection, ResolvedOptions,
        },
        queues::{OptionOrigin, Queue, QueueOperation, QueueSummary},
    };
    #[test]
    fn queue_ack_requires_operation_identity_revision_and_later_sequence() {
        let id = Uuid::new_v4();
        let operation = QueueOperation::Patch { id, revision: 3 };
        let pending = Pending {
            operation: Some(operation),
            after: Some(10),
        };
        let mut outcome = QueueOutcome {
            operation,
            completed_command: 10,
            result: Ok(Some(Queue::general())),
        };
        assert!(pending.outcome(&outcome).is_none());
        outcome.completed_command = 11;
        assert!(pending.outcome(&outcome).is_some());
        outcome.operation = QueueOperation::Patch { id, revision: 4 };
        assert!(pending.outcome(&outcome).is_none());
        outcome.operation = QueueOperation::Patch {
            id: Uuid::new_v4(),
            revision: 3,
        };
        assert!(pending.outcome(&outcome).is_none());
    }
    #[test]
    fn assignment_is_not_completed_by_a_later_queue_ack() {
        let pending = Pending {
            operation: None,
            after: Some(10),
        };
        let outcome = QueueOutcome {
            operation: QueueOperation::Patch {
                id: Uuid::new_v4(),
                revision: 4,
            },
            completed_command: 11,
            result: Ok(Some(Queue::general())),
        };
        assert!(pending.outcome(&outcome).is_none());
    }
    #[test]
    fn assignment_error_owner_requires_its_pending_uuid_operation_and_revision() {
        use liquid_protocol::{
            Command, Problem, Reply,
            client::ClientView,
            controls::{ControlKind, ControlOutcome, PendingControl},
            queues::Priority,
        };
        let id = Uuid::new_v4();
        let purpose = Purpose::Assign {
            id,
            revision: 4,
            name: "kept draft".into(),
        };
        let pending = Pending {
            operation: None,
            after: Some(10),
        };
        let command = Command::SetJobQueue {
            id,
            expected_revision: Some(4),
            selection: Queue::general().selection(),
            priority: Priority::High,
            inherit_policy: false,
        };
        let mut control = PendingControl::new(&command, 10).unwrap();
        control.reconcile(&ClientView {
            connected: true,
            last_control: ControlOutcome::from_reply(
                &command,
                11,
                Ok(Reply::Error(Problem::new(
                    "revision_conflict",
                    "Profile changed",
                    "Review the queue",
                ))),
            ),
            ..Default::default()
        });
        assert_eq!(
            assignment_control_owner(&purpose, Some(&pending), &control),
            Some((ControlKind::SetJobQueue, id))
        );
        assert!(assignment_control_owner(&purpose, None, &control).is_none());
        assert!(
            assignment_control_owner(
                &Purpose::Assign {
                    id: Uuid::new_v4(),
                    revision: 4,
                    name: "other".into()
                },
                Some(&pending),
                &control
            )
            .is_none()
        );
        assert!(
            assignment_control_owner(
                &Purpose::Assign {
                    id,
                    revision: 5,
                    name: "new revision".into()
                },
                Some(&pending),
                &control
            )
            .is_none()
        );
        assert!(assignment_control_owner(&Purpose::Browse, Some(&pending), &control).is_none());
        assert!(
            matches!(purpose, Purpose::Assign { revision: 4, ref name, .. } if name == "kept draft")
        );
    }
    #[test]
    fn create_retry_key_binds_complete_config_and_success_allows_new_intention() {
        let original = CreationIntent::for_config(Queue::general().config, None);
        let retry = CreationIntent::for_config(original.config.clone(), Some(&original));
        assert_eq!(retry.key, original.key);
        let mut changed = original.config.clone();
        changed.active_jobs = 1;
        let mut cap_only = original.config.clone();
        cap_only.aggregate_bytes_per_second = Some(1);
        assert_ne!(
            CreationIntent::for_config(cap_only, Some(&original)).key,
            original.key
        );
        assert_ne!(
            CreationIntent::for_config(changed, Some(&original)).key,
            original.key
        );
        assert_ne!(
            CreationIntent::for_config(original.config.clone(), None).key,
            original.key
        );
    }
    #[test]
    fn provenance_names_applied_revision_without_computing_inheritance() {
        let id = Uuid::new_v4();
        let label = plain(&origin_label(
            OptionOrigin::Queue { id, revision: 7 },
            Language::Es,
        ));
        assert!(label.contains(&id.to_string()) && label.contains("r7"));
        assert_ne!(
            origin_label(OptionOrigin::Global, Language::En),
            origin_label(OptionOrigin::Explicit, Language::En)
        );
    }
    fn resolved_general() -> QueueSummary {
        let queue = Queue::general();
        let origin = OptionOrigin::GlobalRevision { revision: 7 };
        let policy = liquid_protocol::TransferPolicy {
            mode: liquid_protocol::TransferMode::Manual,
            max_streams: 3,
            bytes_per_second: Some(2048),
        };
        let resolved = ResolvedOptions {
            policy: policy.clone(),
            origins: PolicyOrigins::uniform(origin),
            directory: Some("C:/Transfers".into()),
            directory_origin: origin,
            stamp: ConfigurationStamp {
                global_revision: 7,
                queue: queue.selection(),
                profile: None,
            },
        };
        QueueSummary {
            queue,
            active: 0,
            waiting: 0,
            held: 0,
            effective_policy: policy,
            policy_origin: origin,
            resolved: Some(resolved),
        }
    }
    #[test]
    fn pristine_add_and_capture_adopt_daemon_global_policy_directory_and_stamp() {
        let summary = resolved_general();
        let choice = initial_choice(true, std::slice::from_ref(&summary)).unwrap();
        let resolved = summary.resolved.as_ref().unwrap();
        assert_eq!(choice.effective_policy, resolved.policy);
        assert_eq!(choice.directory, resolved.directory);
        assert!(choice.inherit_directory);
        let options = choice.add_options(
            "descarga".into(),
            liquid_protocol::TransferPolicy::default(),
        );
        assert_eq!(options.fields, Some(PolicyOverrides::default()));
        assert_eq!(options.configuration_stamp, Some(resolved.stamp.clone()));
        assert!(options.policy_override.is_none());
        assert!(
            matches!(options.destination,liquid_protocol::queues::QueueDestination::Inherited{name} if name=="descarga")
        );
        let mut initialized = false;
        let mut binding = None;
        assert!(adopt_initial_choice(
            &mut initialized,
            true,
            true,
            &mut binding,
            std::slice::from_ref(&summary)
        ));
        assert_eq!(binding.unwrap().directory, resolved.directory);
    }
    #[test]
    fn late_snapshot_never_reinterprets_dirty_or_explicit_legacy_drafts() {
        let summary = resolved_general();
        let mut initialized = false;
        let mut binding = None;
        assert!(!adopt_initial_choice(
            &mut initialized,
            false,
            true,
            &mut binding,
            std::slice::from_ref(&summary)
        ));
        assert!(initialized);
        assert!(binding.is_none());
        assert!(
            !adopt_initial_choice(
                &mut initialized,
                true,
                true,
                &mut binding,
                std::slice::from_ref(&summary)
            ),
            "a later empty render cannot reinterpret a started draft"
        );
        initialized = true;
        binding = None;
        assert!(
            !adopt_initial_choice(
                &mut initialized,
                true,
                true,
                &mut binding,
                std::slice::from_ref(&summary)
            ),
            "explicit legacy selection stays explicit"
        );
        initialized = false;
        binding = initial_choice(true, std::slice::from_ref(&summary));
        let before = binding
            .as_ref()
            .unwrap()
            .resolved
            .as_ref()
            .unwrap()
            .stamp
            .clone();
        assert!(!adopt_initial_choice(
            &mut initialized,
            true,
            true,
            &mut binding,
            &[summary]
        ));
        assert_eq!(binding.unwrap().resolved.unwrap().stamp, before);
    }
    #[test]
    fn recipe_revision_invalidates_a_preview_even_when_queue_revision_is_unchanged() {
        let mut summary = resolved_general();
        let profile = Uuid::new_v4();
        summary.queue.config.profile = Some(profile);
        summary.resolved.as_mut().unwrap().stamp.profile = Some(ProfileSelection {
            id: profile,
            revision: 2,
        });
        let choice = initial_choice(true, std::slice::from_ref(&summary)).unwrap();
        assert!(!choice_stale(&choice, std::slice::from_ref(&summary)));
        let queue_revision = summary.queue.revision;
        summary.resolved.as_mut().unwrap().stamp.profile = Some(ProfileSelection {
            id: profile,
            revision: 3,
        });
        assert_eq!(summary.queue.revision, queue_revision);
        assert!(choice_stale(&choice, &[summary]));
    }
}
