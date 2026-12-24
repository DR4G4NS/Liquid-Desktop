//! Transfer recipes, global defaults and previewed job edits; control plane only.
use crate::{
    field_options::{Changed, EditorKind, FieldBase, FieldEditor},
    locale::Language,
    options,
    theme::*,
};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{InputEvent, InputState},
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    Command, Job, Uuid,
    client::{
        AppliedOptionsOutcome, ClientView, ConfigurationOutcome, InspectionOutcome, OptionsOutcome,
    },
    controls::{ControlFailure, ControlKind},
    inspection::InspectionRecord,
    library::RetiredRecord,
    options::{
        ConfigurationOperation, ConfigurationValue, JobOptionsPatch, OptionsPreview, Override,
        PolicyOrigins, PolicyOverrides, TransferDefaults, TransferOverrides, TransferProfile,
        TransferProfileConfig, TransferProfileSummary,
    },
    queues::OptionOrigin,
};
use std::time::{Duration, Instant};

fn locale(lang: Language) -> Locale {
    lang
}
fn ctext(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(lang), key)
}
fn cformat(lang: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(locale(lang), key, args)
}
fn configuration_origins(origins: &PolicyOrigins, lang: Language) -> String {
    liquid_i18n::source_lines(locale(lang), origins).join(" · ")
}
fn job_identity(job: &Job, lang: Language) -> String {
    cformat(
        lang,
        "configuration-gui-job-identity",
        &[
            ("name", Arg::Message(&liquid_i18n::display_value(&job.name))),
            ("id", Arg::Text(&job.id.to_string())),
            ("revision", Arg::Text(&job.revision.to_string())),
        ],
    )
}
fn preview_policy(policy: &liquid_protocol::TransferPolicy, lang: Language) -> String {
    let rate = policy
        .bytes_per_second
        .map(|value| liquid_i18n::bandwidth_cap(locale(lang), Some(value)))
        .unwrap_or_else(|| ctext(lang, "configuration-gui-no-own-cap"));
    cformat(
        lang,
        "configuration-gui-preview-policy",
        &[
            (
                "mode",
                Arg::Message(&liquid_i18n::transfer_mode(locale(lang), policy.mode)),
            ),
            ("streams", Arg::Number(policy.max_streams)),
            ("rate", Arg::Message(&rate)),
        ],
    )
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum ConfigurationError {
    Local(&'static str),
    Control(ControlFailure),
    Technical(String),
}
impl ConfigurationError {
    fn text(&self, lang: Language) -> String {
        match self {
            Self::Local(key) => ctext(lang, key),
            Self::Control(failure) => liquid_i18n::configuration_failure(locale(lang), failure),
            Self::Technical(value) => {
                liquid_i18n::control_failure(locale(lang), &ControlFailure::local(value, false))
            }
        }
    }
}

/// One explicit editor read. Its ordinal is the command emitted by the parent,
/// not a Snapshot revision or another client's response for the same UUID.
#[derive(Clone)]
pub(crate) struct JobRefresh {
    id: Uuid,
    minimum_revision: u64,
    after: Option<u64>,
    started: Instant,
}
impl JobRefresh {
    pub(crate) fn new(id: Uuid, minimum_revision: u64) -> Self {
        Self {
            id,
            minimum_revision,
            after: None,
            started: Instant::now(),
        }
    }
    pub(crate) fn queued(&mut self, after: u64) {
        self.after = Some(after);
    }
    pub(crate) fn outcome(
        &self,
        outcome: &InspectionOutcome,
    ) -> Option<Result<InspectionRecord, ControlFailure>> {
        if outcome.id != self.id
            || self.after.and_then(|after| after.checked_add(1)) != Some(outcome.completed_command)
        {
            return None;
        }
        Some(outcome.result.clone().and_then(|record| match &record {
            InspectionRecord::Job(job) if job.id == self.id && job.revision > 0 && job.revision >= self.minimum_revision => Ok(record),
            InspectionRecord::Retired(receipt) if receipt.matches(self.id, receipt.previous_revision) && receipt.previous_revision >= self.minimum_revision => Ok(record),
            _ => Err(ControlFailure::local("The inspected record is older than the captured editor revision. Refresh this UUID; edited fields are kept.", true)),
        }))
    }
    pub(crate) fn ended_without_reply(&self, view: &ClientView) -> bool {
        (!view.connected && view.error.is_some())
            || self.started.elapsed() >= Duration::from_secs(30)
    }
}

pub(crate) fn observed_editor_job(
    current: &mut Option<Box<Job>>,
    retired: &mut Option<RetiredRecord>,
    view: &ClientView,
    id: Uuid,
) -> bool {
    let mut changed = false;
    for receipt in view.events.iter().filter_map(|event| match &event.change {
        liquid_protocol::EventChange::Retired { receipt } if receipt.id == id => Some(receipt),
        _ => None,
    }) {
        if receipt.matches(id, receipt.previous_revision) && retired.as_ref() != Some(receipt) {
            *retired = Some(receipt.clone());
            changed = true;
        }
    }
    if retired.is_some() {
        return changed;
    }
    for job in
        view.snapshot
            .jobs
            .iter()
            .filter(|job| job.id == id)
            .chain(view.events.iter().filter_map(|event| match &event.change {
                liquid_protocol::EventChange::Job { job } if job.id == id => Some(job.as_ref()),
                _ => None,
            }))
    {
        // Only control metadata is retained here. Progress belongs to the
        // sequenced detail/catalog projections; equal revisions cannot rebase edits.
        if job.revision > 0
            && current
                .as_ref()
                .is_none_or(|old| job.revision > old.revision && job.generation >= old.generation)
        {
            *current = Some(Box::new(job.clone()));
            changed = true;
        }
    }
    changed
}

/// A read may race a newer event in the same client view. Never move a captured
/// precondition backwards, or turn a receipt back into an executable Job.
pub(crate) fn editor_refresh_current(
    current: Option<&Job>,
    retired: Option<&RetiredRecord>,
    inspected: &Job,
) -> bool {
    retired.is_none()
        && current.is_none_or(|job| {
            inspected.id == job.id
                && inspected.revision >= job.revision
                && inspected.generation >= job.generation
        })
}

#[derive(Clone)]
pub enum ConfigurationEvent {
    Send(Box<Command>),
    Back,
}
enum Page {
    Profiles,
    Profile { original: Option<TransferProfile> },
    Defaults { revision: u64 },
    Job(Box<Job>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DraftExit {
    Wait,
    Preserve,
    CloseClean,
}
fn draft_exit(pending: bool, dirty: bool) -> DraftExit {
    if pending {
        DraftExit::Wait
    } else if dirty {
        DraftExit::Preserve
    } else {
        DraftExit::CloseClean
    }
}
#[derive(Clone)]
enum PendingKind {
    Configuration(ConfigurationOperation),
    Preview {
        request: Uuid,
        job: Uuid,
        revision: u64,
        patch: JobOptionsPatch,
    },
    Apply {
        job: Uuid,
        revision: u64,
    },
}
#[derive(Clone)]
struct Pending {
    kind: PendingKind,
    after: Option<u64>,
}
impl Pending {
    fn configuration(
        &self,
        outcome: &ConfigurationOutcome,
    ) -> Option<Result<ConfigurationValue, ConfigurationError>> {
        matches!(&self.kind,PendingKind::Configuration(op) if *op==outcome.operation)
            .then_some(())?;
        self.later(outcome.completed_command).then(|| {
            outcome
                .result
                .clone()
                .map_err(ConfigurationError::Control)
                .and_then(|value| {
                    if configuration_value_matches(outcome.operation, &value) {
                        Ok(value)
                    } else {
                        Err(ConfigurationError::Local(
                            "configuration-gui-reply-mismatch",
                        ))
                    }
                })
        })
    }
    fn preview(
        &self,
        outcome: &OptionsOutcome,
    ) -> Option<Result<OptionsPreview, ConfigurationError>> {
        let PendingKind::Preview {
            request,
            job,
            revision,
            ..
        } = &self.kind
        else {
            return None;
        };
        (outcome.request_id == *request && self.later(outcome.completed_command)).then(|| {
            outcome
                .result
                .clone()
                .map_err(ConfigurationError::Control)
                .and_then(|p| {
                    if p.request_id == *request
                        && p.job_id == Some(*job)
                        && p.job_revision == Some(*revision)
                        && p.batch_id.is_none()
                        && p.batch_revision.is_none()
                    {
                        Ok(p)
                    } else {
                        Err(ConfigurationError::Local(
                            "configuration-gui-preview-mismatch",
                        ))
                    }
                })
        })
    }
    fn applied(&self, outcome: &AppliedOptionsOutcome) -> Option<Result<Job, ConfigurationError>> {
        let PendingKind::Apply { job, revision } = &self.kind else {
            return None;
        };
        (outcome.job_id == *job
            && outcome.expected_revision == *revision
            && self.later(outcome.completed_command))
        .then(|| {
            outcome
                .result
                .clone()
                .map_err(ConfigurationError::Control)
                .and_then(|value| {
                    if value.id == *job && value.revision > *revision {
                        Ok(value)
                    } else {
                        Err(ConfigurationError::Local(
                            "configuration-gui-apply-mismatch",
                        ))
                    }
                })
        })
    }
    fn later(&self, sequence: u64) -> bool {
        self.after.is_some_and(|after| sequence > after)
    }
}

/// The editor owns its delivered Apply error even after `sync` has consumed
/// the typed pending outcome. Another page or UUID cannot claim it.
fn job_editor_error_owner(
    job: Option<Uuid>,
    editor_present: bool,
    has_error: bool,
) -> Option<(ControlKind, Uuid)> {
    (editor_present && has_error).then_some(())?;
    Some((ControlKind::ApplyJobOptions, job?))
}

fn take_applied_outcome(
    pending: &mut Option<Pending>,
    outcome: &AppliedOptionsOutcome,
) -> Option<Result<Job, ConfigurationError>> {
    let result = pending.as_ref()?.applied(outcome)?;
    *pending = None;
    Some(result)
}

/// Only validated current DTOs replace the retained configuration graph.
/// These checks bind projections and bounds; inheritance remains daemon-owned.
fn configuration_graph_current(view: &ClientView) -> bool {
    use liquid_protocol::{
        options::{MAX_TRANSFER_PROFILES, validate_directory},
        queues::MAX_QUEUES,
    };
    let snapshot = &view.snapshot;
    if !view.snapshot_current()
        || snapshot.transfer_defaults.validate().is_err()
        || snapshot.transfer_defaults.revision == 0
        || snapshot.transfer_profiles.len() > MAX_TRANSFER_PROFILES
        || snapshot.queues.len() > MAX_QUEUES
    {
        return false;
    }
    for (index, summary) in snapshot.transfer_profiles.iter().enumerate() {
        let profile = &summary.profile;
        if profile.id.is_nil()
            || profile.revision == 0
            || profile.config.validate().is_err()
            || summary.policy.validate().is_err()
            || summary
                .directory
                .as_ref()
                .is_some_and(|path| validate_directory(path).is_err())
            || snapshot.transfer_profiles[..index]
                .iter()
                .any(|old| old.profile.id == profile.id)
        {
            return false;
        }
    }
    for (index, summary) in snapshot.queues.iter().enumerate() {
        let queue = &summary.queue;
        if queue.id.is_nil()
            || queue.revision == 0
            || queue.config.validate().is_err()
            || summary.effective_policy.validate().is_err()
            || snapshot.queues[..index]
                .iter()
                .any(|old| old.queue.id == queue.id)
        {
            return false;
        }
        let selected_profile = if let Some(id) = queue.config.profile {
            let Some(profile) = snapshot
                .transfer_profiles
                .iter()
                .find(|value| value.profile.id == id)
            else {
                return false;
            };
            Some(liquid_protocol::options::ProfileSelection {
                id,
                revision: profile.profile.revision,
            })
        } else {
            None
        };
        if let Some(resolved) = &summary.resolved
            && (resolved.policy.validate().is_err()
                || resolved.policy != summary.effective_policy
                // QueueConfig permits legacy absolute directory paths up to4096B;
                // a resolved value must not inherit the newer512B override limit.
                || resolved.directory.as_ref().is_some_and(|path|
                    !path.is_absolute() || path.to_string_lossy().len()>4096)
                || resolved.stamp.global_revision != snapshot.transfer_defaults.revision
                || resolved.stamp.queue != queue.selection()
                || resolved.stamp.profile != selected_profile)
        {
            return false;
        }
    }
    true
}
struct GraphObservation {
    current: bool,
    changed: bool,
}
fn adopt_configuration_graph(
    defaults: &mut TransferDefaults,
    profiles: &mut Vec<TransferProfileSummary>,
    stamps: &mut Vec<liquid_protocol::options::ConfigurationStamp>,
    view: &ClientView,
) -> GraphObservation {
    if !configuration_graph_current(view) {
        return GraphObservation {
            current: false,
            changed: false,
        };
    }
    let next = &view.snapshot;
    let next_stamps = next
        .queues
        .iter()
        .filter_map(|queue| queue.resolved.as_ref().map(|value| value.stamp.clone()))
        .collect::<Vec<_>>();
    let changed = *defaults != next.transfer_defaults
        || *stamps != next_stamps
        || profiles.len() != next.transfer_profiles.len()
        || profiles
            .iter()
            .zip(&next.transfer_profiles)
            .any(|(old, new)| {
                old.profile != new.profile
                    || old.policy != new.policy
                    || old.origins != new.origins
                    || old.directory != new.directory
                    || old.directory_origin != new.directory_origin
            });
    if changed {
        *defaults = next.transfer_defaults.clone();
        *profiles = next.transfer_profiles.clone();
        *stamps = next_stamps;
    }
    GraphObservation {
        current: true,
        changed,
    }
}

pub struct ConfigurationView {
    stamps: Vec<liquid_protocol::options::ConfigurationStamp>,
    lang: Language,
    connected: bool,
    page: Page,
    profiles: Vec<TransferProfileSummary>,
    defaults: TransferDefaults,
    observed_job: Option<Box<Job>>,
    retired_job: Option<RetiredRecord>,
    job_read: Option<JobRefresh>,
    selected: Option<Uuid>,
    name: Entity<InputState>,
    name_baseline: String,
    editor: Option<Entity<FieldEditor>>,
    dirty: bool,
    pending: Option<Pending>,
    preview: Option<OptionsPreview>,
    preview_patch: Option<JobOptionsPatch>,
    create_intent: Option<(TransferProfileConfig, Uuid)>,
    removal: Option<TransferProfile>,
    error: Option<ConfigurationError>,
    notice: Option<&'static str>,
    focus: FocusHandle,
    subscriptions: Vec<Subscription>,
}
impl EventEmitter<ConfigurationEvent> for ConfigurationView {}
impl ConfigurationView {
    pub fn control_error_owner(&self) -> Option<(ControlKind, Uuid)> {
        let job = match &self.page {
            Page::Job(job) => Some(job.id),
            _ => None,
        };
        job_editor_error_owner(job, self.editor.is_some(), self.error.is_some())
    }

    pub fn new(lang: Language, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            stamps: vec![],
            lang,
            connected: false,
            page: Page::Profiles,
            profiles: vec![],
            defaults: TransferDefaults::default(),
            observed_job: None,
            retired_job: None,
            job_read: None,
            selected: None,
            name: options::input(String::new(), window, cx),
            name_baseline: String::new(),
            editor: None,
            dirty: false,
            pending: None,
            preview: None,
            preview_patch: None,
            create_intent: None,
            removal: None,
            error: None,
            notice: None,
            focus: cx.focus_handle().tab_stop(true),
            subscriptions: vec![],
        }
    }
    pub fn pending(&self) -> bool {
        self.pending.is_some() || self.job_read.is_some()
    }
    pub fn draft_label(&self, cx: &App) -> Option<String> {
        (self.dirty && self.editor.is_some()).then(|| match &self.page {
            Page::Defaults { revision } => cformat(
                self.lang,
                "configuration-gui-draft-defaults",
                &[("revision", Arg::Text(&revision.to_string()))],
            ),
            Page::Profile { original } => {
                let identity = original
                    .as_ref()
                    .map(|profile| {
                        cformat(
                            self.lang,
                            "configuration-gui-profile-identity",
                            &[
                                ("id", Arg::Text(&profile.id.to_string())),
                                ("revision", Arg::Text(&profile.revision.to_string())),
                            ],
                        )
                    })
                    .unwrap_or_else(|| ctext(self.lang, "configuration-gui-new"));
                cformat(
                    self.lang,
                    "configuration-gui-draft-profile",
                    &[
                        (
                            "name",
                            Arg::Message(&liquid_i18n::display_value(&self.name.read(cx).value())),
                        ),
                        ("identity", Arg::Message(&identity)),
                    ],
                )
            }
            Page::Job(job) => job_identity(job, self.lang),
            Page::Profiles => ctext(self.lang, "configuration-gui-profiles"),
        })
    }
    pub fn discard_saved(&mut self, cx: &mut Context<Self>) {
        if self.pending() {
            return;
        }
        self.clear_editor();
        self.create_intent = None;
        self.removal = None;
        self.error = None;
        self.notice = None;
        self.page = Page::Profiles;
        cx.notify();
    }
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }
    pub fn focus_target(&self) -> FocusHandle {
        self.focus.clone()
    }
    pub fn set_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        self.lang = lang;
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.set_language(lang, cx));
        }
        cx.notify();
    }
    fn can_open(&mut self, cx: &mut Context<Self>) -> bool {
        if self.pending() {
            return false;
        }
        if self.editor.is_some() && self.dirty {
            self.error = Some(ConfigurationError::Local(
                "configuration-gui-finish-the-current-form-or-go-back-before-opening-another",
            ));
            cx.notify();
            return false;
        }
        self.clear_editor();
        true
    }
    pub fn profiles(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dirty {
            self.clear_editor();
            self.page = Page::Profiles;
        } else if !matches!(self.page, Page::Profile { .. }) {
            self.error = Some(ConfigurationError::Local(
                "configuration-gui-another-draft-is-kept-and-shown-with-its-name-and",
            ));
        }
        self.focus(window, cx);
        cx.notify();
    }
    pub fn defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.connected || !self.can_open(cx) {
            return;
        }
        let overrides = TransferOverrides {
            policy: PolicyOverrides::from_policy(&self.defaults.policy),
            directory: Override::Set(self.defaults.directory.clone()),
        };
        self.install_editor(
            EditorKind::Defaults,
            &overrides,
            FieldBase {
                policy: self.defaults.policy.clone(),
                directory: self.defaults.directory.clone(),
                origins: Some(PolicyOrigins::uniform(OptionOrigin::GlobalRevision {
                    revision: self.defaults.revision,
                })),
                directory_origin: OptionOrigin::GlobalRevision {
                    revision: self.defaults.revision,
                },
            },
            window,
            cx,
        );
        self.page = Page::Defaults {
            revision: self.defaults.revision,
        };
        self.error = None;
        self.focus(window, cx);
        cx.notify();
    }
    pub fn job(&mut self, job: &Job, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_open(cx) {
            return;
        }
        self.load_job(job.clone(), window, cx);
    }
    fn load_job(&mut self, job: Job, window: &mut Window, cx: &mut Context<Self>) {
        self.observed_job = Some(Box::new(job.clone()));
        self.retired_job = None;
        let filename = job
            .destination
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| job.name.clone());
        self.install_editor(
            EditorKind::Job {
                filename,
                allow_directory: job.generation == 0,
            },
            &TransferOverrides::default(),
            FieldBase {
                policy: job.policy.clone(),
                directory: Some(job.destination.clone()),
                origins: Some(
                    job.placement
                        .policy_origins
                        .clone()
                        .unwrap_or_else(|| PolicyOrigins::uniform(job.placement.policy_origin)),
                ),
                directory_origin: job.placement.directory_origin,
            },
            window,
            cx,
        );
        self.page = Page::Job(Box::new(job));
        self.preview = None;
        self.preview_patch = None;
        self.error = None;
        self.focus(window, cx);
        cx.notify();
    }
    fn install_editor(
        &mut self,
        kind: EditorKind,
        overrides: &TransferOverrides,
        base: FieldBase,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editor = cx.new(|cx| FieldEditor::new(self.lang, kind, overrides, base, window, cx));
        self.subscriptions.clear();
        self.subscriptions
            .push(cx.subscribe(&editor, |this, _, _: &Changed, cx| {
                this.preview = None;
                this.preview_patch = None;
                this.dirty = true;
                cx.notify();
            }));
        self.editor = Some(editor);
        self.dirty = false;
    }
    fn edit_profile(
        &mut self,
        profile: Option<TransferProfile>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_open(cx) {
            return;
        }
        let overrides = profile
            .as_ref()
            .map(|p| p.config.overrides.clone())
            .unwrap_or_default();
        self.install_editor(
            EditorKind::Transfer,
            &overrides,
            global_field_base(&self.defaults),
            window,
            cx,
        );
        let value = profile
            .as_ref()
            .map(|p| p.config.name.clone())
            .unwrap_or_default();
        self.name_baseline = value.clone();
        self.name
            .update(cx, |state, cx| state.set_value(value, window, cx));
        self.subscriptions
            .push(cx.subscribe(&self.name, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if this.name.read(cx).value().as_ref() != this.name_baseline {
                        this.dirty = true;
                    }
                    cx.notify();
                }
            }));
        self.dirty = profile.is_none();
        self.page = Page::Profile { original: profile };
        self.error = None;
        self.removal = None;
        self.name.read(cx).focus_handle(cx).focus(window, cx);
        cx.notify();
    }
    pub fn command_queued(&mut self, after: u64, cx: &mut Context<Self>) {
        if let Some(read) = &mut self.job_read {
            read.queued(after);
        }
        if let Some(p) = &mut self.pending {
            p.after = Some(after);
        }
        cx.notify();
    }
    pub fn command_failed(&mut self, error: String, cx: &mut Context<Self>) {
        self.pending = None;
        self.job_read = None;
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.readonly(false, cx));
        }
        self.error = Some(ConfigurationError::Technical(error));
        cx.notify();
    }
    pub fn reconnected(&mut self, cx: &mut Context<Self>) {
        self.connected = false;
        self.pending = None;
        self.job_read = None;
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.readonly(false, cx));
        }
        cx.notify();
    }
    fn send(&mut self, command: Command, kind: PendingKind, cx: &mut Context<Self>) {
        if !self.connected || self.pending() {
            return;
        }
        self.pending = Some(Pending { kind, after: None });
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.readonly(true, cx));
        }
        self.error = None;
        cx.emit(ConfigurationEvent::Send(Box::new(command)));
        cx.notify();
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        if self.pending() || !self.connected {
            return;
        }
        let Some(editor) = &self.editor else {
            return;
        };
        let overrides = match editor.read(cx).transfer(cx) {
            Ok(value) => value,
            Err(()) => {
                self.error = Some(ConfigurationError::Local(
                    "configuration-gui-check-custom-fields-and-the-absolute-directory-inherit-differs-from",
                ));
                cx.notify();
                return;
            }
        };
        let (command, operation) = match &self.page {
            Page::Profile { original } => {
                let config = TransferProfileConfig {
                    name: self.name.read(cx).value().trim().into(),
                    overrides,
                };
                if config.validate().is_err() {
                    self.error = Some(ConfigurationError::Local(
                        "configuration-gui-use-a-1-128-byte-name-without-controls-and-valid",
                    ));
                    cx.notify();
                    return;
                }
                if let Some(profile) = original {
                    (
                        Command::PatchTransferProfile {
                            id: profile.id,
                            expected_revision: profile.revision,
                            config,
                        },
                        ConfigurationOperation::PatchProfile {
                            id: profile.id,
                            revision: profile.revision,
                        },
                    )
                } else {
                    let key = self
                        .create_intent
                        .as_ref()
                        .filter(|(old, _)| *old == config)
                        .map(|(_, key)| *key)
                        .unwrap_or_else(Uuid::new_v4);
                    self.create_intent = Some((config.clone(), key));
                    (
                        Command::CreateTransferProfile {
                            config,
                            idempotency_key: key,
                        },
                        ConfigurationOperation::CreateProfile { key },
                    )
                }
            }
            Page::Defaults { revision } => {
                let (
                    Override::Set(mode),
                    Override::Set(max_streams),
                    Override::Set(bytes_per_second),
                    Override::Set(directory),
                ) = (
                    overrides.policy.mode,
                    overrides.policy.max_streams,
                    overrides.policy.bytes_per_second,
                    overrides.directory,
                )
                else {
                    return;
                };
                (
                    Command::SetTransferDefaults {
                        defaults: TransferDefaults {
                            revision: *revision,
                            policy: liquid_protocol::TransferPolicy {
                                mode,
                                max_streams,
                                bytes_per_second,
                            },
                            directory,
                        },
                        expected_revision: *revision,
                    },
                    ConfigurationOperation::SetDefaults {
                        revision: *revision,
                    },
                )
            }
            _ => return,
        };
        self.send(command, PendingKind::Configuration(operation), cx);
    }
    fn preview_job(&mut self, cx: &mut Context<Self>) {
        let Page::Job(job) = &self.page else {
            return;
        };
        if self.pending() || !self.connected || self.job_stale(job) {
            return;
        }
        let Some(editor) = &self.editor else {
            return;
        };
        let patch = match editor.read(cx).job_patch(cx) {
            Ok(p) => p,
            Err(()) => {
                self.error = Some(ConfigurationError::Local(
                    "configuration-gui-invalid-options",
                ));
                cx.notify();
                return;
            }
        };
        let id = job.id;
        let revision = job.revision;
        let request = Uuid::new_v4();
        self.preview = None;
        self.preview_patch = None;
        self.send(
            Command::PreviewJobOptions {
                request_id: request,
                id,
                expected_revision: revision,
                patch: patch.clone(),
            },
            PendingKind::Preview {
                request,
                job: id,
                revision,
                patch,
            },
            cx,
        );
    }
    fn refresh_preconditions(&mut self, cx: &mut Context<Self>) {
        if self.pending() || !self.connected {
            return;
        }
        if let Page::Job(job) = &self.page {
            let id = job.id;
            self.job_read = Some(JobRefresh::new(id, job.revision));
            self.preview = None;
            self.preview_patch = None;
            self.error = None;
            self.notice =
                Some("configuration-gui-reading-this-uuid-revision-edited-fields-are-kept");
            if let Some(editor) = &self.editor {
                editor.update(cx, |editor, cx| editor.readonly(true, cx));
            }
            cx.emit(ConfigurationEvent::Send(Box::new(Command::Inspect { id })));
            cx.notify();
            return;
        }
        let base = match &mut self.page {
            Page::Profile { original } => {
                if let Some(profile) = original {
                    let Some(current) = self.profiles.iter().find(|p| p.profile.id == profile.id)
                    else {
                        self.error = Some(ConfigurationError::Local(
                            "configuration-gui-profile-is-no-longer-available-fields-are-kept-no-change",
                        ));
                        cx.notify();
                        return;
                    };
                    *profile = current.profile.clone();
                }
                global_field_base(&self.defaults)
            }
            Page::Defaults { revision } => {
                *revision = self.defaults.revision;
                global_field_base(&self.defaults)
            }
            Page::Job(_) => return,
            Page::Profiles => return,
        };
        if let Some(editor) = &self.editor {
            editor.update(cx, |e, cx| {
                e.readonly(false, cx);
                e.set_base(
                    base.policy,
                    base.directory,
                    base.origins,
                    base.directory_origin,
                    cx,
                );
            });
        }
        self.preview = None;
        self.preview_patch = None;
        self.error = None;
        self.notice = Some(
            "configuration-gui-revision-and-base-refreshed-name-keep-inherit-customize-choices-and",
        );
        cx.notify();
    }
    fn apply_job(&mut self, cx: &mut Context<Self>) {
        let (Page::Job(job), Some(preview), Some(patch)) =
            (&self.page, &self.preview, &self.preview_patch)
        else {
            return;
        };
        if self.pending()
            || !self.connected
            || self.job_stale(job)
            || !stamp_current(&preview.resolved.stamp, &self.stamps)
        {
            return;
        }
        let id = job.id;
        let revision = job.revision;
        self.send(
            Command::ApplyJobOptions {
                id,
                expected_revision: revision,
                patch: patch.clone(),
                stamp: preview.resolved.stamp.clone(),
            },
            PendingKind::Apply { job: id, revision },
            cx,
        );
    }
    fn job_stale(&self, job: &Job) -> bool {
        self.retired_job.is_some()
            || self
                .observed_job
                .as_ref()
                .is_some_and(|current| current.id != job.id || current.revision != job.revision)
    }
    pub fn sync(&mut self, view: &ClientView, window: &mut Window, cx: &mut Context<Self>) {
        let graph = adopt_configuration_graph(
            &mut self.defaults,
            &mut self.profiles,
            &mut self.stamps,
            view,
        );
        let mut changed = self.connected != graph.current || graph.changed;
        self.connected = graph.current;
        if let Page::Job(job) = &self.page {
            changed |=
                observed_editor_job(&mut self.observed_job, &mut self.retired_job, view, job.id);
        }
        let refreshed = view.last_inspection.as_ref().and_then(|outcome| {
            self.job_read
                .as_ref()
                .and_then(|read| read.outcome(outcome))
        });
        if let Some(result) = refreshed {
            self.job_read = None;
            self.notice = None;
            if let Some(editor) = &self.editor {
                editor.update(cx, |editor, cx| editor.readonly(false, cx));
            }
            match result {
                Ok(InspectionRecord::Job(current))
                    if editor_refresh_current(
                        self.observed_job.as_deref(),
                        self.retired_job.as_ref(),
                        &current,
                    ) =>
                {
                    if let Page::Job(job) = &mut self.page {
                        **job = current.as_ref().clone();
                        self.observed_job = Some(current.clone());
                        self.retired_job = None;
                        if let Some(editor) = &self.editor {
                            editor.update(cx, |editor, cx| {
                                editor.refresh_job_generation(current.generation, cx);
                                editor.set_base(
                                    current.policy.clone(),
                                    Some(current.destination.clone()),
                                    Some(current.placement.policy_origins.clone().unwrap_or_else(
                                        || PolicyOrigins::uniform(current.placement.policy_origin),
                                    )),
                                    current.placement.directory_origin,
                                    cx,
                                );
                            });
                        }
                        self.preview = None;
                        self.preview_patch = None;
                        self.error = None;
                        self.notice = Some(
                            "configuration-gui-revision-inspected-keep-inherit-customize-and-values-are-kept-request",
                        );
                    }
                }
                Ok(InspectionRecord::Job(_)) => {
                    self.error = Some(ConfigurationError::Local(
                        "configuration-gui-the-read-was-superseded-by-a-newer-change-fields-are",
                    ))
                }
                Ok(InspectionRecord::Retired(receipt)) => {
                    self.retired_job = Some(receipt);
                    self.error = Some(ConfigurationError::Local(
                        "configuration-gui-this-uuid-was-retired-draft-kept-no-executable-job-can",
                    ));
                }
                Err(error) => self.error = Some(ConfigurationError::Control(error)),
            }
            changed = true;
        } else if self
            .job_read
            .as_ref()
            .is_some_and(|read| read.ended_without_reply(view))
        {
            self.job_read = None;
            self.notice = None;
            if let Some(editor) = &self.editor {
                editor.update(cx, |editor, cx| editor.readonly(false, cx));
            }
            self.error = Some(ConfigurationError::Local(
                "configuration-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid",
            ));
            changed = true;
        }
        if self.selected.is_none() {
            self.selected = self.profiles.first().map(|s| s.profile.id);
        }
        let config = view
            .last_configuration
            .as_ref()
            .and_then(|o| self.pending.as_ref().and_then(|p| p.configuration(o)));
        if let Some(result) = config {
            let pending = self.pending.take();
            match result {
                Ok(value) => {
                    self.error = None;
                    self.dirty = false;
                    match value {
                        ConfigurationValue::Profile(profile) => {
                            self.selected = Some(profile.id);
                            self.create_intent = None;
                            self.editor = None;
                            self.subscriptions.clear();
                            self.page = Page::Profiles;
                        }
                        ConfigurationValue::Removed { id } => {
                            self.removal = None;
                            if self.selected == Some(id) {
                                self.selected = None;
                            }
                        }
                        ConfigurationValue::Defaults(defaults) => {
                            self.page = Page::Defaults {
                                revision: defaults.revision,
                            };
                            if let Some(editor) = &self.editor {
                                editor.update(cx, |e, cx| {
                                    e.readonly(false, cx);
                                    e.set_base(
                                        defaults.policy.clone(),
                                        defaults.directory.clone(),
                                        Some(PolicyOrigins::uniform(
                                            OptionOrigin::GlobalRevision {
                                                revision: defaults.revision,
                                            },
                                        )),
                                        OptionOrigin::GlobalRevision {
                                            revision: defaults.revision,
                                        },
                                        cx,
                                    );
                                });
                            }
                        }
                    }
                    self.notice = Some(
                        "configuration-gui-configuration-saved-options-already-applied-to-jobs-and-batches-are",
                    );
                }
                Err(error) => {
                    self.error = Some(error);
                    if let Some(editor) = &self.editor {
                        editor.update(cx, |e, cx| e.readonly(false, cx));
                    }
                }
            }
            let _ = pending;
            cx.notify();
        }
        let preview = view
            .last_options
            .as_ref()
            .and_then(|o| self.pending.as_ref().and_then(|p| p.preview(o)));
        if let Some(result) = preview {
            let pending = self.pending.take();
            match result {
                Ok(preview) => {
                    let patch = pending.and_then(|p| match p.kind {
                        PendingKind::Preview { patch, .. } => Some(patch),
                        _ => None,
                    });
                    if patch.as_ref()
                        == self
                            .editor
                            .as_ref()
                            .and_then(|e| e.read(cx).job_patch(cx).ok())
                            .as_ref()
                    {
                        self.preview_patch = patch;
                        self.preview = Some(preview);
                        self.error = None;
                    } else {
                        self.error = Some(ConfigurationError::Local(
                            "configuration-gui-draft-changed-request-a-new-preview",
                        ));
                    }
                }
                Err(error) => {
                    self.error = Some(error);
                    if let Some(e) = &self.editor {
                        e.update(cx, |e, cx| e.readonly(false, cx));
                    }
                }
            }
            cx.notify();
        }
        let applied = view
            .last_job_options
            .as_ref()
            .and_then(|o| take_applied_outcome(&mut self.pending, o));
        if let Some(result) = applied {
            match result {
                Ok(job) => {
                    self.editor = None;
                    self.load_job(job, window, cx);
                    self.notice = Some(
                        "configuration-gui-options-applied-with-revision-and-provenance-execution-was-not-restart",
                    );
                }
                Err(error) => {
                    self.error = Some(error);
                    self.preview = None;
                    self.preview_patch = None;
                    if let Some(e) = &self.editor {
                        e.update(cx, |e, cx| e.readonly(false, cx));
                    }
                }
            }
            cx.notify();
        }
        if changed {
            cx.notify();
        }
    }
    pub fn back(&mut self, cx: &mut Context<Self>) {
        let exit = draft_exit(self.pending(), self.dirty);
        if exit == DraftExit::Wait {
            return;
        }
        if self.removal.take().is_some() {
            cx.notify();
            return;
        }
        if exit == DraftExit::Preserve {
            cx.emit(ConfigurationEvent::Back);
            return;
        }
        self.discard(cx);
    }
    fn clear_editor(&mut self) {
        self.job_read = None;
        self.observed_job = None;
        self.retired_job = None;
        self.editor = None;
        self.preview = None;
        self.preview_patch = None;
        self.subscriptions.clear();
        self.dirty = false;
    }
    fn discard(&mut self, cx: &mut Context<Self>) {
        if self.pending() {
            return;
        }
        let profiles = matches!(self.page, Page::Profile { .. });
        self.clear_editor();
        self.create_intent = None;
        self.error = None;
        if profiles {
            self.page = Page::Profiles;
            cx.notify();
        } else {
            cx.emit(ConfigurationEvent::Back);
        }
    }
}
fn global_field_base(defaults: &TransferDefaults) -> FieldBase {
    let origin = OptionOrigin::GlobalRevision {
        revision: defaults.revision,
    };
    FieldBase {
        policy: defaults.policy.clone(),
        directory: defaults.directory.clone(),
        origins: Some(PolicyOrigins::uniform(origin)),
        directory_origin: origin,
    }
}
fn stamp_current(
    stamp: &liquid_protocol::options::ConfigurationStamp,
    current: &[liquid_protocol::options::ConfigurationStamp],
) -> bool {
    current.iter().any(|value| value == stamp)
}
fn configuration_value_matches(
    operation: ConfigurationOperation,
    value: &ConfigurationValue,
) -> bool {
    match (operation, value) {
        (ConfigurationOperation::CreateProfile { .. }, ConfigurationValue::Profile(_)) => true,
        (
            ConfigurationOperation::PatchProfile { id, revision },
            ConfigurationValue::Profile(profile),
        ) => profile.id == id && profile.revision > revision,
        (
            ConfigurationOperation::RemoveProfile { id, .. },
            ConfigurationValue::Removed { id: removed },
        ) => id == *removed,
        (
            ConfigurationOperation::SetDefaults { revision },
            ConfigurationValue::Defaults(defaults),
        ) => defaults.revision > revision,
        _ => false,
    }
}
fn note(id: &'static str, value: impl Into<SharedString>) -> Stateful<Div> {
    let value = value.into();
    div()
        .id(id)
        .accessibility_id(id)
        .role(Role::Label)
        .aria_value(value.clone())
        .text_size(px(12.))
        .text_color(color(TEXT_SECONDARY))
        .min_w(px(0.))
        .whitespace_normal()
        .child(value)
}
impl ConfigurationView {
    fn configuration_header(&self, busy: bool) -> Stateful<Div> {
        div()
            .id("transfer-configuration")
            .max_w(px(980.))
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .overflow_y_scroll()
            .p_5()
            .gap_3()
            .child(
                div()
                    .id("configuration-heading")
                    .role(Role::Heading)
                    .aria_level(2)
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(match self.page {
                        Page::Profiles => ctext(self.lang, "configuration-gui-transfer-profiles"),
                        Page::Profile { .. } => {
                            ctext(self.lang, "configuration-gui-edit-transfer-profile")
                        }
                        Page::Defaults { .. } => {
                            ctext(self.lang, "configuration-gui-global-transfer-defaults")
                        }
                        Page::Job(_) => ctext(self.lang, "configuration-gui-effective-job-options"),
                    }),
            )
            .child(note(
                "recipe-purpose",
                ctext(
                    self.lang,
                    "configuration-gui-these-are-recipes-within-the-daemon-profile-they-do-not",
                ),
            ))
            .when_some(self.error.clone(), |p, error| {
                let error = error.text(self.lang);
                p.child(
                    div()
                        .id("configuration-error")
                        .role(Role::Alert)
                        .aria_label(error.clone())
                        .text_color(color(ERROR_TEXT))
                        .whitespace_normal()
                        .child(error),
                )
            })
            .when_some(self.notice, |p, key| {
                let notice = ctext(self.lang, key);
                p.child(
                    div()
                        .id("configuration-notice")
                        .role(Role::Status)
                        .aria_label(notice.clone())
                        .text_color(color(SUCCESS_TEXT))
                        .whitespace_normal()
                        .child(notice),
                )
            })
            .when(busy, |p| {
                p.child(note(
                    "configuration-pending",
                    ctext(
                        self.lang,
                        "configuration-gui-waiting-for-confirmation-the-form-is-kept",
                    ),
                ))
            })
    }

    fn profile_removal(
        &self,
        panel: Stateful<Div>,
        profile: TransferProfile,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        panel
            .child(note(
                "removal-scope",
                cformat(
                    self.lang,
                    "configuration-gui-remove-confirmation",
                    &[
                        (
                            "name",
                            Arg::Message(&liquid_i18n::display_value(&profile.config.name)),
                        ),
                        ("revision", Arg::Text(&profile.revision.to_string())),
                    ],
                ),
            ))
            .child(
                Button::new("remove-profile-confirm")
                    .danger()
                    .label(ctext(self.lang, "configuration-gui-confirm-removal"))
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.send(
                            Command::RemoveTransferProfile {
                                id: profile.id,
                                expected_revision: profile.revision,
                            },
                            PendingKind::Configuration(ConfigurationOperation::RemoveProfile {
                                id: profile.id,
                                revision: profile.revision,
                            }),
                            cx,
                        )
                    })),
            )
            .child(
                Button::new("remove-profile-back")
                    .ghost()
                    .label(ctext(self.lang, "configuration-gui-keep"))
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
            )
    }

    fn configuration_editor(
        &self,
        mut panel: Stateful<Div>,
        editor: &Entity<FieldEditor>,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if matches!(self.page, Page::Profile { .. }) {
            panel = panel.child(
                field_input(&self.name)
                    .id("transfer-profile-name")
                    .aria_label(ctext(self.lang, "configuration-gui-transfer-profile-name"))
                    .readonly(busy),
            );
        }
        if let Page::Job(job) = &self.page {
            panel=panel.child(note("options-job-identity", job_identity(job,self.lang))).child(note("options-edit-help", ctext(self.lang, "configuration-gui-keep-preserves-value-and-origin-reset-takes-the-current-chain"))).when(self.job_stale(job),|p|p.child(note("options-job-stale", ctext(self.lang, "configuration-gui-job-changed-draft-kept-refresh-this-uuid-revision-before-applying"))));
        }
        panel = panel.child(editor.clone());
        let mut actions = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_2()
            .when(self.lang.is_rtl(), |r| r.flex_row_reverse());
        if matches!(self.page, Page::Job(_)) {
            if let Some(preview) = &self.preview {
                panel = panel
                    .child(
                        div()
                            .id("job-options-preview")
                            .role(Role::Region)
                            .aria_label(ctext(self.lang, "configuration-gui-daemon-preview"))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(note(
                                "preview-origins",
                                configuration_origins(&preview.resolved.origins, self.lang),
                            ))
                            .child(note(
                                "preview-policy",
                                preview_policy(&preview.resolved.policy, self.lang),
                            ))
                            .child(note(
                                "preview-destination",
                                cformat(
                                    self.lang,
                                    "configuration-gui-proposed-destination",
                                    &[
                                        (
                                            "destination",
                                            Arg::Message(&liquid_i18n::display_value(
                                                &preview
                                                    .destination
                                                    .as_ref()
                                                    .map(|path| path.to_string_lossy().into_owned())
                                                    .unwrap_or_default(),
                                            )),
                                        ),
                                        (
                                            "origin",
                                            Arg::Message(&liquid_i18n::option_origin(
                                                locale(self.lang),
                                                preview.resolved.directory_origin,
                                            )),
                                        ),
                                    ],
                                ),
                            )),
                    )
                    .child(
                        Button::new("apply-job-options")
                            .primary()
                            .label(ctext(self.lang, "configuration-gui-apply-this-preview"))
                            .disabled(
                                busy || !self.connected
                                    || matches!(&self.page,Page::Job(j) if self.job_stale(j))
                                    || !stamp_current(&preview.resolved.stamp, &self.stamps),
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.apply_job(cx))),
                    )
                    .child(
                        Button::new("edit-job-options-again")
                            .ghost()
                            .label(ctext(self.lang, "configuration-gui-continue-editing"))
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.preview = None;
                                this.preview_patch = None;
                                if let Some(e) = &this.editor {
                                    e.update(cx, |e, cx| e.readonly(false, cx));
                                }
                                cx.notify();
                            })),
                    );
            } else {
                actions = actions.child(
                    Button::new("preview-job-options")
                        .primary()
                        .icon(Glyph::Search)
                        .h(px(36.))
                        .px_4()
                        .label(ctext(
                            self.lang,
                            "configuration-gui-preview-effective-options",
                        ))
                        .disabled(
                            busy || !self.connected
                                || matches!(&self.page,Page::Job(j) if self.job_stale(j)),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.preview_job(cx))),
                );
            }
        } else {
            actions = actions.child(
                Button::new("save-transfer-configuration")
                    .primary()
                    .icon(Glyph::Check)
                    .h(px(36.))
                    .px_4()
                    .label(ctext(self.lang, "configuration-gui-save-configuration"))
                    .disabled(busy || !self.connected)
                    .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
            );
        }
        panel.child(
            actions
                .child(
                    Button::new("configuration-refresh-preconditions")
                        .ghost()
                        .icon(Glyph::RefreshCw)
                        .label(ctext(
                            self.lang,
                            "configuration-gui-refresh-revision-and-base-keep-fields",
                        ))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_preconditions(cx))),
                )
                .child(
                    Button::new("configuration-editor-back")
                        .ghost()
                        .icon(Glyph::ArrowLeft)
                        .label(ctext(self.lang, "configuration-gui-back-keep-edit"))
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                )
                .child(
                    Button::new("configuration-editor-discard")
                        .ghost()
                        .text_color(color(ERROR_TEXT))
                        .label(ctext(self.lang, "configuration-gui-discard-local-edit"))
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.discard(cx))),
                ),
        )
    }

    fn profile_list(
        &self,
        mut panel: Stateful<Div>,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        panel = panel.child(
            div().flex().child(
                Button::new("new-transfer-profile")
                    .primary()
                    .icon(Glyph::Plus)
                    .h(px(36.))
                    .px_4()
                    .label(ctext(self.lang, "configuration-gui-new-profile"))
                    .disabled(busy || !self.connected)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.edit_profile(None, window, cx)),
                    ),
            ),
        );
        for (index, summary) in self.profiles.iter().enumerate() {
            let id = summary.profile.id;
            panel = panel.child(
                choice(
                    Button::new(("transfer-profile-row", index)),
                    self.selected == Some(id),
                )
                .icon(Glyph::Layers)
                .h(px(44.))
                .px_4()
                .justify_start()
                .label(liquid_i18n::display_value(&summary.profile.config.name))
                .disabled(busy)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected = Some(id);
                    cx.notify();
                })),
            );
        }
        if let Some(summary) = self
            .profiles
            .iter()
            .find(|p| Some(p.profile.id) == self.selected)
            .cloned()
        {
            let profile = summary.profile.clone();
            let remove = profile.clone();
            panel = panel
                .child(note(
                    "profile-sources",
                    cformat(
                        self.lang,
                        "configuration-gui-profile-summary",
                        &[
                            (
                                "name",
                                Arg::Message(&liquid_i18n::display_value(&profile.config.name)),
                            ),
                            ("revision", Arg::Text(&profile.revision.to_string())),
                            (
                                "origins",
                                Arg::Message(&configuration_origins(&summary.origins, self.lang)),
                            ),
                        ],
                    ),
                ))
                .child(note(
                    "profile-policy",
                    cformat(
                        self.lang,
                        "configuration-gui-profile-mode",
                        &[
                            (
                                "mode",
                                Arg::Message(&liquid_i18n::transfer_mode(
                                    locale(self.lang),
                                    summary.policy.mode,
                                )),
                            ),
                            ("streams", Arg::Number(summary.policy.max_streams)),
                        ],
                    ),
                ))
                .child(
                    Button::new("edit-transfer-profile")
                        .ghost()
                        .justify_start()
                        .icon(Glyph::Settings)
                        .label(ctext(self.lang, "configuration-gui-edit-profile"))
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.edit_profile(Some(profile.clone()), window, cx)
                        })),
                )
                .child(
                    Button::new("remove-transfer-profile")
                        .ghost()
                        .justify_start()
                        .text_color(color(ERROR_TEXT))
                        .label(ctext(self.lang, "configuration-gui-remove-profile-2"))
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.removal = Some(remove.clone());
                            cx.notify();
                        })),
                );
        }
        panel.child(
            Button::new("configuration-back")
                .ghost()
                .justify_start()
                .icon(Glyph::ArrowLeft)
                .label(ctext(self.lang, "configuration-gui-back"))
                .disabled(busy)
                .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
        )
    }
}

impl Render for ConfigurationView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.pending();
        let panel = self.configuration_header(busy);
        if let Some(profile) = self.removal.clone() {
            return self.profile_removal(panel, profile, busy, cx);
        }
        if let Some(editor) = &self.editor {
            return self.configuration_editor(panel, editor, busy, cx);
        }
        self.profile_list(panel, busy, cx)
    }
}
#[cfg(test)]
mod tests {
    use super::{
        ConfigurationError, DraftExit, JobRefresh, Pending, PendingKind, adopt_configuration_graph,
        draft_exit, editor_refresh_current, global_field_base, job_editor_error_owner,
        observed_editor_job, stamp_current, take_applied_outcome,
    };
    use liquid_protocol::{
        Job, JobState, Problem, Uuid, Verification,
        client::{AppliedOptionsOutcome, ClientView, ConfigurationOutcome, InspectionOutcome},
        controls::ControlFailure,
        inspection::InspectionRecord,
        library::RetiredRecord,
        options::ConfigurationOperation,
    };
    fn held_job() -> Job {
        Job {
            id: Uuid::new_v4(),
            revision: 4,
            generation: 1,
            name: "held.bin".into(),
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
        }
    }
    #[test]
    fn explicit_editor_read_requires_its_exact_uuid_command_and_minimum_revision() {
        let job = held_job();
        let mut read = JobRefresh::new(job.id, job.revision);
        let mut outcome = InspectionOutcome {
            id: job.id,
            completed_command: 11,
            result: Ok(InspectionRecord::Job(Box::new(job.clone()))),
        };
        assert!(
            read.outcome(&outcome).is_none(),
            "an unqueued read owns no outcome"
        );
        read.queued(10);
        assert!(matches!(
            read.outcome(&outcome),
            Some(Ok(InspectionRecord::Job(_)))
        ));
        outcome.completed_command = 12;
        assert!(
            read.outcome(&outcome).is_none(),
            "a later unrelated read is not this refresh"
        );
        outcome.completed_command = 11;
        outcome.id = Uuid::new_v4();
        assert!(read.outcome(&outcome).is_none());
        outcome.id = job.id;
        let mut old = job.clone();
        old.revision -= 1;
        outcome.result = Ok(InspectionRecord::Job(Box::new(old)));
        assert!(matches!(read.outcome(&outcome), Some(Err(_))));
        outcome.result = Ok(InspectionRecord::Job(Box::new(held_job())));
        assert!(
            matches!(read.outcome(&outcome), Some(Err(_))),
            "payload UUID must match too"
        );
        outcome.result = Err(ControlFailure::transport(
            "job_not_found: inspect the same UUID",
        ));
        assert_eq!(
            read.outcome(&outcome).unwrap().unwrap_err().message,
            "job_not_found: inspect the same UUID"
        );
    }
    #[test]
    fn cold_editor_retains_baseline_and_only_new_metadata_invalidates_it() {
        let job = held_job();
        let mut current = Some(Box::new(job.clone()));
        let mut retired = None;
        let mut view = ClientView::default();
        assert!(!observed_editor_job(
            &mut current,
            &mut retired,
            &view,
            job.id
        ));
        assert_eq!(
            current.as_ref().unwrap().revision,
            job.revision,
            "absence from hot Snapshot retains a cold UUID"
        );
        assert!(editor_refresh_current(current.as_deref(), None, &job));
        let mut newer = job.clone();
        newer.revision += 1;
        view.events.push(liquid_protocol::DurableEvent {
            sequence: 1,
            change: liquid_protocol::EventChange::Job {
                job: Box::new(newer.clone()),
            },
        });
        assert!(observed_editor_job(
            &mut current,
            &mut retired,
            &view,
            job.id
        ));
        assert!(
            !editor_refresh_current(current.as_deref(), None, &job),
            "a racing old read cannot rebase onto stale metadata"
        );
        assert!(editor_refresh_current(current.as_deref(), None, &newer));
        let mut wrong_generation = newer.clone();
        wrong_generation.revision += 1;
        wrong_generation.generation = 0;
        view.events.clear();
        view.snapshot.jobs = vec![wrong_generation];
        assert!(!observed_editor_job(
            &mut current,
            &mut retired,
            &view,
            job.id
        ));
        assert_eq!(current.as_ref().unwrap().revision, newer.revision);
        let mut equal_revision = newer.clone();
        equal_revision.received = 500;
        view.snapshot.jobs = vec![equal_revision];
        assert!(!observed_editor_job(
            &mut current,
            &mut retired,
            &view,
            job.id
        ));
        assert_eq!(
            current.as_ref().unwrap().received,
            0,
            "editor metadata does not replace sequenced progress"
        );
    }
    #[test]
    fn editor_receipt_is_terminal_and_read_slot_expires_without_mutating() {
        let job = held_job();
        let receipt = RetiredRecord {
            id: job.id,
            previous_revision: job.revision,
            revision: job.revision + 1,
            sequence: 3,
        };
        let mut read = JobRefresh::new(job.id, job.revision);
        read.queued(10);
        assert!(matches!(
            read.outcome(&InspectionOutcome {
                id: job.id,
                completed_command: 11,
                result: Ok(InspectionRecord::Retired(receipt.clone()))
            }),
            Some(Ok(InspectionRecord::Retired(_)))
        ));
        let mut current = Some(Box::new(job.clone()));
        let mut retired = None;
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.events.push(liquid_protocol::DurableEvent {
            sequence: 3,
            change: liquid_protocol::EventChange::Retired {
                receipt: receipt.clone(),
            },
        });
        assert!(observed_editor_job(
            &mut current,
            &mut retired,
            &view,
            job.id
        ));
        assert!(!editor_refresh_current(
            current.as_deref(),
            retired.as_ref(),
            &job
        ));
        assert!(
            !observed_editor_job(&mut current, &mut retired, &view, job.id),
            "replayed receipt changes no state"
        );
        assert!(!read.ended_without_reply(&view));
        read.started = std::time::Instant::now() - std::time::Duration::from_secs(31);
        assert!(read.ended_without_reply(&view));
        let fresh = JobRefresh::new(job.id, job.revision);
        view.connected = false;
        view.error = Some("transport disconnected".into());
        assert!(fresh.ended_without_reply(&view));
        assert_eq!(current.as_ref().unwrap().revision, job.revision);
    }
    #[test]
    fn back_preserves_dirty_configuration_and_waits_for_its_pending_ack() {
        assert_eq!(draft_exit(false, true), DraftExit::Preserve);
        assert_eq!(draft_exit(true, true), DraftExit::Wait);
        assert_eq!(draft_exit(true, false), DraftExit::Wait);
        assert_eq!(draft_exit(false, false), DraftExit::CloseClean);
    }
    #[test]
    fn typed_configuration_failure_localizes_without_losing_create_key_or_original_problem() {
        use crate::locale::Language;
        let key = Uuid::new_v4();
        let pending = Pending {
            kind: PendingKind::Configuration(ConfigurationOperation::CreateProfile { key }),
            after: Some(10),
        };
        let mut problem = Problem::new(
            "revision_conflict",
            "Untranslated diagnostic says invalid_transfer_profile",
            "Keep the recipe fields",
        );
        problem.abbreviated = true;
        let failure = ControlFailure::from_problem(problem.clone(), false);
        let mut outcome = ConfigurationOutcome {
            completed_command: 11,
            operation: ConfigurationOperation::CreateProfile { key },
            result: Err(failure.clone()),
        };
        let error = pending.configuration(&outcome).unwrap().unwrap_err();
        assert_ne!(error.text(Language::Es), error.text(Language::En));
        for lang in [Language::Es, Language::En] {
            let text = error.text(lang);
            assert!(text.contains("revision_conflict"));
            assert!(!text.contains("invalid_transfer_profile"));
            assert!(!text.contains("[configuration-"));
        }
        assert_eq!(error, ConfigurationError::Control(failure));
        let ConfigurationError::Control(retained) = &error else {
            panic!("typed Problem was flattened")
        };
        assert_eq!(retained.problem.as_ref(), Some(&problem));
        assert!(!retained.indeterminate);
        assert!(
            matches!(pending.kind,PendingKind::Configuration(ConfigurationOperation::CreateProfile { key:actual }) if actual==key)
        );
        assert_eq!(pending.after, Some(10));
        outcome.operation = ConfigurationOperation::CreateProfile {
            key: Uuid::new_v4(),
        };
        assert!(pending.configuration(&outcome).is_none());
    }

    #[test]
    fn localized_preview_failure_keeps_keep_inherit_and_set_none_intentions_and_exact_revision() {
        use crate::locale::Language;
        use liquid_protocol::{
            client::OptionsOutcome,
            options::{JobOptionsPatch, Override},
        };
        let mut job = held_job();
        job.revision = 9_007_199_254_740_993;
        let request = Uuid::new_v4();
        let mut patch = JobOptionsPatch::default();
        patch.policy.mode = Some(Override::Inherit);
        patch.policy.bytes_per_second = Some(Override::Set(None));
        let before = patch.clone();
        let pending = Pending {
            kind: PendingKind::Preview {
                request,
                job: job.id,
                revision: job.revision,
                patch,
            },
            after: Some(7),
        };
        let failure = ControlFailure::transport("Synthetic lost preview response");
        let outcome = OptionsOutcome {
            completed_command: 8,
            request_id: request,
            result: Err(failure.clone()),
        };
        let error = pending.preview(&outcome).unwrap().unwrap_err();
        assert_ne!(error.text(Language::Es), error.text(Language::En));
        assert_eq!(error, ConfigurationError::Control(failure));
        for lang in [Language::Es, Language::En] {
            let identity = super::job_identity(&job, lang);
            assert!(identity.contains("9007199254740993"));
            assert!(identity.contains(&job.id.to_string()));
            assert!(!identity.contains("[configuration-"));
        }
        let PendingKind::Preview {
            request: actual,
            job: actual_job,
            revision,
            patch,
        } = &pending.kind
        else {
            unreachable!()
        };
        assert_eq!(*actual, request);
        assert_eq!(*actual_job, job.id);
        assert_eq!(*revision, 9_007_199_254_740_993);
        assert_eq!(patch, &before);
        assert_eq!(patch.policy.max_streams, None);
        assert_eq!(patch.policy.mode, Some(Override::Inherit));
        assert_eq!(patch.policy.bytes_per_second, Some(Override::Set(None)));
        assert_eq!(patch.directory, None);
        assert_eq!(pending.after, Some(7));
    }

    #[test]
    fn untyped_editor_inspection_error_remains_technical_in_both_languages() {
        use crate::locale::Language;
        let id = Uuid::new_v4();
        let mut read = JobRefresh::new(id, 4);
        read.queued(10);
        let raw = "revision_conflict is opaque inspection text, not a classified Problem";
        let outcome = InspectionOutcome {
            completed_command: 11,
            id,
            result: Err(ControlFailure::transport(raw)),
        };
        let error = ConfigurationError::Control(read.outcome(&outcome).unwrap().unwrap_err());
        for lang in [Language::Es, Language::En] {
            let text = error.text(lang);
            assert!(text.contains("opaque inspection text"));
            assert!(text.contains("not a classified Problem"));
            assert!(!text.contains("[configuration-"));
        }
        assert_eq!(
            error,
            ConfigurationError::Control(ControlFailure::transport(raw))
        );
        assert_eq!(read.id, id);
        assert_eq!(read.minimum_revision, 4);
        assert_eq!(read.after, Some(10));
    }

    fn configuration_graph_view() -> ClientView {
        use liquid_protocol::{
            TransferMode, TransferPolicy,
            options::{
                ConfigurationStamp, PolicyOrigins, ProfileSelection, ResolvedOptions,
                TransferProfile, TransferProfileConfig, TransferProfileSummary,
            },
            queues::{OptionOrigin, Queue, QueueSummary},
        };
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.transfer_defaults.revision = 9;
        view.snapshot.transfer_defaults.policy = TransferPolicy {
            mode: TransferMode::Manual,
            max_streams: 4,
            bytes_per_second: Some(8192),
        };
        let profile = TransferProfile {
            id: Uuid::new_v4(),
            revision: 3,
            config: TransferProfileConfig {
                name: "Synthetic graph fixture".into(),
                overrides: Default::default(),
            },
        };
        let selected = ProfileSelection {
            id: profile.id,
            revision: profile.revision,
        };
        let origin = OptionOrigin::GlobalRevision { revision: 9 };
        view.snapshot
            .transfer_profiles
            .push(TransferProfileSummary {
                profile,
                policy: view.snapshot.transfer_defaults.policy.clone(),
                origins: PolicyOrigins::uniform(origin),
                directory: None,
                directory_origin: origin,
            });
        let mut queue = Queue::general();
        queue.config.profile = Some(selected.id);
        let resolved = ResolvedOptions {
            policy: view.snapshot.transfer_defaults.policy.clone(),
            origins: PolicyOrigins::uniform(origin),
            directory: None,
            directory_origin: origin,
            stamp: ConfigurationStamp {
                global_revision: 9,
                queue: queue.selection(),
                profile: Some(selected),
            },
        };
        view.snapshot.queues.push(QueueSummary {
            queue,
            effective_policy: resolved.policy.clone(),
            policy_origin: origin,
            resolved: Some(resolved),
            active: 0,
            waiting: 0,
            held: 0,
        });
        view
    }
    fn assert_retained_graph(
        defaults: &liquid_protocol::options::TransferDefaults,
        profiles: &[liquid_protocol::options::TransferProfileSummary],
        stamps: &[liquid_protocol::options::ConfigurationStamp],
        expected: &ClientView,
    ) {
        assert_eq!(defaults, &expected.snapshot.transfer_defaults);
        assert_eq!(profiles.len(), expected.snapshot.transfer_profiles.len());
        for (actual, expected) in profiles.iter().zip(&expected.snapshot.transfer_profiles) {
            assert_eq!(actual.profile, expected.profile);
            assert_eq!(actual.policy, expected.policy);
            assert_eq!(actual.origins, expected.origins);
            assert_eq!(actual.directory, expected.directory);
            assert_eq!(actual.directory_origin, expected.directory_origin);
        }
        let expected_stamps = expected
            .snapshot
            .queues
            .iter()
            .filter_map(|q| q.resolved.as_ref().map(|value| value.stamp.clone()))
            .collect::<Vec<_>>();
        assert_eq!(stamps, expected_stamps.as_slice());
    }

    #[test]
    fn configuration_graph_keeps_last_valid_values_and_preview_across_failed_list_and_worker_reset()
    {
        use liquid_protocol::options::{JobOptionsPatch, Override, TransferDefaults};
        let mut defaults = TransferDefaults::default();
        let mut profiles = Vec::new();
        let mut stamps = Vec::new();
        let absent = adopt_configuration_graph(
            &mut defaults,
            &mut profiles,
            &mut stamps,
            &ClientView::default(),
        );
        assert!(!absent.current && !absent.changed);
        let view = configuration_graph_view();
        let current = adopt_configuration_graph(&mut defaults, &mut profiles, &mut stamps, &view);
        assert!(current.current && current.changed);
        let preview_stamp = stamps[0].clone();
        let mut dirty = JobOptionsPatch::default();
        dirty.policy.mode = Some(Override::Inherit);
        dirty.policy.bytes_per_second = Some(Override::Set(None));
        let saved_dirty = dirty.clone();
        let failed = ClientView {
            connected: true,
            snapshot_error: Some("Synthetic failed List".into()),
            ..Default::default()
        };
        let failure = adopt_configuration_graph(&mut defaults, &mut profiles, &mut stamps, &failed);
        assert!(!failure.current && !failure.changed);
        assert_retained_graph(&defaults, &profiles, &stamps, &view);
        assert!(stamp_current(&preview_stamp, &stamps));
        assert_eq!(dirty, saved_dirty);
        let replacement = adopt_configuration_graph(
            &mut defaults,
            &mut profiles,
            &mut stamps,
            &ClientView::default(),
        );
        assert!(!replacement.current && !replacement.changed);
        assert_retained_graph(&defaults, &profiles, &stamps, &view);
        assert_eq!(dirty, saved_dirty);
        let mut next = view;
        next.snapshot.transfer_profiles[0].profile.revision += 1;
        next.snapshot.queues[0]
            .resolved
            .as_mut()
            .unwrap()
            .stamp
            .profile
            .as_mut()
            .unwrap()
            .revision += 1;
        let updated = adopt_configuration_graph(&mut defaults, &mut profiles, &mut stamps, &next);
        assert!(updated.current && updated.changed);
        assert_retained_graph(&defaults, &profiles, &stamps, &next);
        assert!(!stamp_current(&preview_stamp, &stamps));
        assert_eq!(dirty, saved_dirty);
    }

    #[test]
    fn invalid_configuration_graph_cannot_replace_observation_or_acknowledge_an_outcome() {
        use liquid_protocol::{
            options::{ConfigurationValue, MAX_TRANSFER_PROFILES, TransferDefaults},
            queues::MAX_QUEUES,
        };
        let mut defaults = TransferDefaults::default();
        let mut profiles = Vec::new();
        let mut stamps = Vec::new();
        let expected = configuration_graph_view();
        assert!(
            adopt_configuration_graph(&mut defaults, &mut profiles, &mut stamps, &expected).current
        );
        for case in 0..5 {
            let mut invalid = configuration_graph_view();
            match case {
                0 => invalid.snapshot.transfer_defaults.policy.max_streams = 0,
                1 => {
                    invalid.snapshot.transfer_profiles = vec![
                        invalid.snapshot.transfer_profiles[0]
                            .clone();
                        MAX_TRANSFER_PROFILES + 1
                    ]
                }
                2 => {
                    invalid.snapshot.queues =
                        vec![invalid.snapshot.queues[0].clone(); MAX_QUEUES + 1]
                }
                3 => {
                    invalid.snapshot.queues[0]
                        .resolved
                        .as_mut()
                        .unwrap()
                        .stamp
                        .profile
                        .as_mut()
                        .unwrap()
                        .revision += 1
                }
                _ => {
                    invalid.snapshot.queues[0]
                        .resolved
                        .as_mut()
                        .unwrap()
                        .policy
                        .max_streams = 0
                }
            }
            let observed =
                adopt_configuration_graph(&mut defaults, &mut profiles, &mut stamps, &invalid);
            assert!(!observed.current && !observed.changed);
            assert_retained_graph(&defaults, &profiles, &stamps, &expected);
        }
        // A legacy queue directory may legitimately exceed the512B override cap.
        // This is DTO validation only, not an on-disk/platform path claim.
        let mut legacy = configuration_graph_view();
        let directory = std::env::temp_dir()
            .join("a".repeat(180))
            .join("b".repeat(180))
            .join("c".repeat(180));
        assert!((513..=4096).contains(&directory.to_string_lossy().len()));
        let queue = &mut legacy.snapshot.queues[0];
        queue.queue.config.directory = Some(directory.clone());
        let resolved = queue.resolved.as_mut().unwrap();
        resolved.directory = Some(directory);
        resolved.directory_origin = liquid_protocol::queues::OptionOrigin::Queue {
            id: queue.queue.id,
            revision: queue.queue.revision,
        };
        assert!(super::configuration_graph_current(&legacy));
        let pending = Pending {
            kind: PendingKind::Configuration(ConfigurationOperation::SetDefaults { revision: 9 }),
            after: Some(10),
        };
        let mut offline = ClientView::default();
        assert!(
            pending
                .configuration(&ConfigurationOutcome {
                    completed_command: 10,
                    operation: ConfigurationOperation::SetDefaults { revision: 9 },
                    result: Ok(ConfigurationValue::Defaults(TransferDefaults {
                        revision: 10,
                        ..defaults.clone()
                    }))
                })
                .is_none()
        );
        offline.last_configuration = Some(ConfigurationOutcome {
            completed_command: 11,
            operation: ConfigurationOperation::SetDefaults { revision: 9 },
            result: Ok(ConfigurationValue::Defaults(TransferDefaults {
                revision: 10,
                ..defaults.clone()
            })),
        });
        assert!(
            !adopt_configuration_graph(&mut defaults, &mut profiles, &mut stamps, &offline).current
        );
        assert!(
            pending
                .configuration(offline.last_configuration.as_ref().unwrap())
                .unwrap()
                .is_ok()
        );
        assert_retained_graph(&defaults, &profiles, &stamps, &expected);
    }

    #[test]
    fn configuration_ack_requires_operation_revision_and_later_sequence() {
        let id = Uuid::new_v4();
        let pending = Pending {
            kind: PendingKind::Configuration(ConfigurationOperation::PatchProfile {
                id,
                revision: 4,
            }),
            after: Some(10),
        };
        let mut reply = ConfigurationOutcome {
            completed_command: 10,
            operation: ConfigurationOperation::PatchProfile { id, revision: 4 },
            result: Err(ControlFailure::transport("test")),
        };
        assert!(pending.configuration(&reply).is_none());
        reply.completed_command = 11;
        assert!(pending.configuration(&reply).is_some());
        reply.operation = ConfigurationOperation::RemoveProfile { id, revision: 4 };
        assert!(pending.configuration(&reply).is_none());
    }
    #[test]
    fn apply_ack_is_bound_to_job_revision_and_sequence() {
        let id = Uuid::new_v4();
        let pending = Pending {
            kind: PendingKind::Apply {
                job: id,
                revision: 3,
            },
            after: Some(8),
        };
        let mut result = AppliedOptionsOutcome {
            completed_command: 9,
            job_id: id,
            expected_revision: 4,
            result: Err(ControlFailure::transport("test")),
        };
        assert!(pending.applied(&result).is_none());
        result.expected_revision = 3;
        assert!(pending.applied(&result).is_some());
        result.job_id = Uuid::new_v4();
        assert!(pending.applied(&result).is_none());
    }
    #[test]
    fn consumed_apply_rejection_stays_in_its_editor_and_fresh_exact_preview_recovers_without_global_error()
     {
        use crate::{app::control_result_presentation, locale::Language};
        use liquid_protocol::{
            Command, Problem, Reply,
            client::{ClientView, OptionsOutcome},
            controls::{ControlOutcome, PendingControl},
            options::{
                ConfigurationStamp, JobOptionsPatch, OptionsPreview, Override, PolicyOrigins,
                ProfileSelection, ResolvedOptions,
            },
            queues::{OptionOrigin, Queue},
        };
        let id = Uuid::new_v4();
        let revision = 4;
        let mut draft = JobOptionsPatch::default();
        draft.policy.max_streams = Some(Override::Set(2));
        let saved_draft = draft.clone();
        let old_stamp = ConfigurationStamp {
            global_revision: 1,
            queue: Queue::general().selection(),
            profile: Some(ProfileSelection {
                id: Uuid::new_v4(),
                revision: 1,
            }),
        };
        let command = Command::ApplyJobOptions {
            id,
            expected_revision: revision,
            patch: draft.clone(),
            stamp: old_stamp.clone(),
        };
        let failure = ControlFailure::from_problem(
            Problem::new(
                "revision_conflict",
                "Profile changed",
                "Refresh the preview",
            ),
            false,
        );
        let typed_outcome = AppliedOptionsOutcome {
            completed_command: 11,
            job_id: id,
            expected_revision: revision,
            result: Err(failure.clone()),
        };
        let mut editor_pending = Some(Pending {
            kind: PendingKind::Apply { job: id, revision },
            after: Some(10),
        });

        // This is the production order: ConfigurationView::sync consumes its
        // typed pending outcome before App reconciles the common control.
        let mut editor_error = take_applied_outcome(&mut editor_pending, &typed_outcome)
            .unwrap()
            .err();
        assert_eq!(
            editor_error,
            Some(ConfigurationError::Control(failure.clone()))
        );
        assert!(editor_pending.is_none());
        let mut control = PendingControl::new(&command, 10).unwrap();
        assert!(control.reconcile(&ClientView {
            connected: true,
            last_control: ControlOutcome::from_reply(
                &command,
                11,
                Ok(Reply::Error(Problem::new(
                    "revision_conflict",
                    "Profile changed",
                    "Refresh the preview"
                )))
            ),
            ..Default::default()
        }));
        let owner = job_editor_error_owner(Some(id), true, editor_error.is_some());
        let app_presentation = control_result_presentation(&control, owner, Language::En);
        assert_eq!(app_presentation, None);
        assert!(job_editor_error_owner(Some(id), false, true).is_none());
        assert!(job_editor_error_owner(None, true, true).is_none());

        // Refreshing the graph and requesting a new preview keep the draft
        // and job revision. A stale Apply result cannot consume that preview.
        let mut fresh_stamp = old_stamp;
        fresh_stamp.profile.as_mut().unwrap().revision += 1;
        let request = Uuid::new_v4();
        editor_pending = Some(Pending {
            kind: PendingKind::Preview {
                request,
                job: id,
                revision,
                patch: draft.clone(),
            },
            after: Some(11),
        });
        assert!(take_applied_outcome(&mut editor_pending, &typed_outcome).is_none());
        let preview = OptionsPreview {
            request_id: request,
            job_id: Some(id),
            job_revision: Some(revision),
            batch_id: None,
            batch_revision: None,
            resolved: ResolvedOptions {
                policy: liquid_protocol::TransferPolicy {
                    max_streams: 2,
                    ..Default::default()
                },
                origins: PolicyOrigins::uniform(OptionOrigin::Explicit),
                directory: None,
                directory_origin: OptionOrigin::Explicit,
                stamp: fresh_stamp.clone(),
            },
            destination: None,
        };
        let mut outcome = OptionsOutcome {
            completed_command: 12,
            request_id: Uuid::new_v4(),
            result: Ok(preview),
        };
        assert!(editor_pending.as_ref().unwrap().preview(&outcome).is_none());
        outcome.request_id = request;
        let accepted = editor_pending
            .as_ref()
            .unwrap()
            .preview(&outcome)
            .unwrap()
            .unwrap();
        editor_error = None;
        assert!(editor_error.is_none());
        assert_eq!(app_presentation, None);
        assert_eq!(draft, saved_draft);
        assert_eq!(accepted.job_revision, Some(revision));
        assert_eq!(accepted.resolved.stamp, fresh_stamp);
    }
    #[test]
    fn preview_ack_rejects_other_requests_and_batch_scope() {
        use liquid_protocol::{
            client::OptionsOutcome,
            options::{
                ConfigurationStamp, JobOptionsPatch, OptionsPreview, PolicyOrigins, ResolvedOptions,
            },
            queues::{OptionOrigin, Queue},
        };
        let request = Uuid::new_v4();
        let job = Uuid::new_v4();
        let selection = Queue::general().selection();
        let preview = OptionsPreview {
            request_id: request,
            job_id: Some(job),
            job_revision: Some(3),
            batch_id: None,
            batch_revision: None,
            resolved: ResolvedOptions {
                policy: Default::default(),
                origins: PolicyOrigins::uniform(OptionOrigin::Explicit),
                directory: None,
                directory_origin: OptionOrigin::Explicit,
                stamp: ConfigurationStamp {
                    global_revision: 1,
                    queue: selection,
                    profile: None,
                },
            },
            destination: None,
        };
        let pending = Pending {
            kind: PendingKind::Preview {
                request,
                job,
                revision: 3,
                patch: JobOptionsPatch::default(),
            },
            after: Some(10),
        };
        let mut outcome = OptionsOutcome {
            completed_command: 11,
            request_id: Uuid::new_v4(),
            result: Ok(preview.clone()),
        };
        assert!(pending.preview(&outcome).is_none());
        outcome.request_id = request;
        assert!(pending.preview(&outcome).unwrap().is_ok());
        let mut other = preview.clone();
        other.batch_id = Some(Uuid::new_v4());
        other.batch_revision = Some(4);
        outcome.result = Ok(other);
        assert!(pending.preview(&outcome).unwrap().is_err());
        let mut other = preview;
        other.request_id = Uuid::new_v4();
        outcome.result = Ok(other);
        assert!(pending.preview(&outcome).unwrap().is_err());
    }
    #[test]
    fn apply_stamp_requires_the_complete_current_graph() {
        use liquid_protocol::{
            options::{ConfigurationStamp, ProfileSelection},
            queues::Queue,
        };
        let profile = Uuid::new_v4();
        let old = ConfigurationStamp {
            global_revision: 2,
            queue: Queue::general().selection(),
            profile: Some(ProfileSelection {
                id: profile,
                revision: 1,
            }),
        };
        let mut current = old.clone();
        assert!(stamp_current(&old, &[current.clone()]));
        current.profile.as_mut().unwrap().revision += 1;
        assert!(!stamp_current(&old, &[current]));
    }
    #[test]
    fn profile_inherit_preview_uses_global_base_not_saved_profile_override() {
        use liquid_protocol::{
            TransferMode, TransferPolicy,
            options::{Override, TransferDefaults, TransferOverrides},
            queues::OptionOrigin,
        };
        let global = TransferDefaults {
            revision: 9,
            policy: TransferPolicy {
                mode: TransferMode::Sequential,
                max_streams: 2,
                bytes_per_second: Some(8192),
            },
            directory: Some("C:/Global".into()),
        };
        let own = TransferOverrides {
            policy: liquid_protocol::options::PolicyOverrides {
                bytes_per_second: Override::Set(Some(1024)),
                ..Default::default()
            },
            directory: Override::Set(Some("C:/Profile".into())),
        };
        let base = global_field_base(&global);
        assert_eq!(base.policy.bytes_per_second, Some(8192));
        assert_eq!(base.directory, global.directory);
        assert_eq!(
            base.directory_origin,
            OptionOrigin::GlobalRevision { revision: 9 }
        );
        assert_eq!(
            base.origins.unwrap().bytes_per_second,
            OptionOrigin::GlobalRevision { revision: 9 }
        );
        assert_eq!(
            own.policy.bytes_per_second,
            Override::Set(Some(1024)),
            "reading the inherited base must not replace a custom draft"
        );
    }
}
