use std::{
    ops::Range,
    path::PathBuf,
    time::{Duration, Instant},
};

#[cfg(all(test, feature = "headless-drop-tests"))]
#[path = "headless_drop.rs"]
mod headless_drop;

#[cfg(all(test, feature = "headless-drop-tests"))]
#[path = "compact_downloads_test.rs"]
mod compact_downloads_test;

#[cfg(all(test, feature = "headless-drop-tests"))]
#[path = "accepted_focus_test.rs"]
mod accepted_focus_test;

#[path = "add_editor.rs"]
pub(crate) mod add_editor;
#[path = "appearance.rs"]
mod appearance;
#[path = "chrome.rs"]
mod chrome;
#[path = "palette.rs"]
mod palette;
#[path = "settings_home.rs"]
mod settings_home;
#[path = "transfer_view.rs"]
pub(crate) mod transfer_view;
use chrome::Layout;
use gpui_kit::assets::IconName as Glyph;
use transfer_view::InspectorTab;

#[path = "selection.rs"]
mod selection;

#[path = "browser_settings.rs"]
mod browser_settings;
#[path = "clipboard_view.rs"]
mod clipboard_view;
#[path = "tools.rs"]
mod profile_tools;
#[path = "refresh.rs"]
mod refresh;
use browser_settings::BrowserSettings;
use liquid_protocol::tool_forms::Group;

use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, WindowExt as ComponentWindowExt,
    button::{Button, ButtonVariants},
    input::{Input, InputContentType, InputEvent, InputState},
    menu::{DropdownMenu, PopupMenuItem},
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    Command, Job, JobState, StartMode, TransferMode, TransferPolicy, Uuid, Verification,
    catalog::{JobFilter, JobPage, JobQuery, PageDirection},
    catalog_client::{CatalogView, PageStatus, select_catalog_job},
    client::{AddOutcome, ClientView, ClientWorker},
    controls::{ControlFailure, ControlKind, ControlPhase, PendingControl},
    inspection::RecordDetail,
    library::{AddAcceptance, RetiredRecord},
    normalize_sha256,
    queues::QueueAddOptions,
};

use crate::{
    automations::{self, AutomationsEvent, AutomationsView},
    configuration::{ConfigurationEvent, ConfigurationView},
    library::{self, LibraryEvent, LibraryView},
    links::{self, LinksEvent, LinksView},
    locale::Language,
    navigation::{
        FOCUS_SLOTS, FocusCandidate, FocusDecision, Navigation, Section, Subview, focus_decision,
    },
    options::{self, PolicyDraft, SettingsEditor, SettingsKind},
    profile_control::{ProfileControlEvent, ProfileControlView},
    queues::{self, QueueChoice, QueuesEvent, QueuesView},
    resources::{self, ResourcesEvent, ResourcesView},
    theme::*,
};

actions!(
    liquid_desktop,
    [
        NewDownload,
        PasteDownload,
        ShowCommands,
        ToggleHelp,
        OpenLinks,
        OpenQueues,
        OpenSettings,
        RefreshBrowserStatus,
        SubmitProfileTool,
        ToggleClipboard,
        ReviewClipboard,
        FilterClipboard,
        BrowserStatusPageDown,
        BrowserStatusPageUp,
        OpenLibrary,
        NextJob,
        PreviousJob,
        MarkJob,
        SearchDownloads,
        OlderDownloads,
        NewerDownloads,
        RefreshDownloads,
        InspectJob,
        RefreshInspection,
        BackToList,
        StartJob,
        PauseJob,
        ResumeJob,
        RetryJob,
        ReplaceSourceJob,
        SaveSettings
    ]
);

pub fn bind_keys(cx: &mut App) {
    automations::bind_keys(cx);
    links::bind_keys(cx);
    resources::bind_keys(cx);
    library::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new("ctrl-enter", SubmitProfileTool, Some("LiquidProfileTools")),
        KeyBinding::new("f9", ToggleClipboard, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-shift-y", ReviewClipboard, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-shift-t", FilterClipboard, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-n", NewDownload, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-v", PasteDownload, Some("LiquidJobList")),
        KeyBinding::new("ctrl-k", ShowCommands, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-p", ShowCommands, Some("LiquidDownloads")),
        KeyBinding::new("f1", ToggleHelp, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-shift-n", OpenLinks, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-shift-q", OpenQueues, Some("LiquidDownloads")),
        KeyBinding::new("f5", RefreshBrowserStatus, Some("LiquidBrowserSettings")),
        KeyBinding::new(
            "pagedown",
            BrowserStatusPageDown,
            Some("LiquidBrowserSettings"),
        ),
        KeyBinding::new("pageup", BrowserStatusPageUp, Some("LiquidBrowserSettings")),
        KeyBinding::new("ctrl-,", OpenSettings, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-shift-l", OpenLibrary, Some("LiquidDownloads")),
        KeyBinding::new("down", NextJob, Some("LiquidJobList")),
        KeyBinding::new("up", PreviousJob, Some("LiquidJobList")),
        KeyBinding::new("space", MarkJob, Some("LiquidJobList")),
        KeyBinding::new("enter", InspectJob, Some("LiquidJobList")),
        KeyBinding::new("ctrl-f", SearchDownloads, Some("LiquidDownloads")),
        KeyBinding::new("ctrl-pagedown", OlderDownloads, Some("LiquidJobList")),
        KeyBinding::new("ctrl-pageup", NewerDownloads, Some("LiquidJobList")),
        KeyBinding::new("ctrl-r", RefreshDownloads, Some("LiquidJobList")),
        KeyBinding::new("escape", BackToList, Some("LiquidDownloads")),
        KeyBinding::new("s", StartJob, Some("LiquidJobList")),
        KeyBinding::new("p", PauseJob, Some("LiquidJobList")),
        KeyBinding::new("r", ResumeJob, Some("LiquidJobList")),
        KeyBinding::new("shift-r", RetryJob, Some("LiquidJobList")),
        KeyBinding::new("u", ReplaceSourceJob, Some("LiquidJobList")),
        KeyBinding::new("p", PauseJob, Some("LiquidJobInspector")),
        KeyBinding::new("s", StartJob, Some("LiquidJobInspector")),
        KeyBinding::new("r", ResumeJob, Some("LiquidJobInspector")),
        KeyBinding::new("shift-r", RetryJob, Some("LiquidJobInspector")),
        KeyBinding::new("u", ReplaceSourceJob, Some("LiquidJobInspector")),
        KeyBinding::new("ctrl-r", RefreshInspection, Some("LiquidJobInspector")),
        KeyBinding::new("ctrl-enter", SaveSettings, Some("LiquidSettingsEditor")),
    ]);
}

#[derive(Clone)]
struct RetryConfirmation {
    id: Uuid,
    revision: u64,
    name: String,
    received: u64,
    durable_bytes: u64,
}

/// Typed failures and local form errors render in the current language.
/// Opaque legacy module errors retain their original diagnostic context.
#[derive(Clone, Debug, PartialEq, Eq)]
enum PresentationError {
    Legacy(String),
    Message(&'static str),
    Control(ControlFailure),
}
impl From<String> for PresentationError {
    fn from(value: String) -> Self {
        Self::Legacy(value)
    }
}
impl From<&str> for PresentationError {
    fn from(value: &str) -> Self {
        Self::Legacy(value.to_owned())
    }
}
impl From<ControlFailure> for PresentationError {
    fn from(value: ControlFailure) -> Self {
        Self::Control(value)
    }
}
impl PresentationError {
    fn text(&self, lang: Language) -> String {
        match self {
            Self::Legacy(value) => value.clone(),
            Self::Message(key) => ftext(lang, key),
            Self::Control(failure) => control_failure_text(failure, lang),
        }
    }
}

impl RetryConfirmation {
    fn command_for(&self, job: &Job) -> Option<Command> {
        (job.id == self.id && job.revision == self.revision && can_retry(job)).then_some(
            Command::Retry {
                id: self.id,
                expected_revision: Some(self.revision),
            },
        )
    }
}

#[derive(Clone)]
struct SourceChange {
    id: Uuid,
    revision: u64,
    name: String,
    origin: String,
    durable_bytes: u64,
    new_url: String,
    renew: bool,
    reviewing: bool,
    pending_after: Option<u64>,
}

impl SourceChange {
    fn new(job: &Job) -> Self {
        Self {
            id: job.id,
            revision: job.revision,
            name: job.name.clone(),
            origin: job.source.clone(),
            durable_bytes: job.durable_bytes,
            new_url: String::new(),
            renew: false,
            reviewing: false,
            pending_after: None,
        }
    }

    fn command_for(&self, job: &Job) -> Option<Command> {
        (self.reviewing
            && self.pending_after.is_none()
            && job.id == self.id
            && job.revision == self.revision
            && if self.renew {
                can_resume(job)
            } else {
                can_retry(job)
            })
        .then(|| {
            if self.renew {
                Command::RenewSource {
                    id: self.id,
                    new_url: self.new_url.clone(),
                    expected_revision: Some(self.revision),
                }
            } else {
                Command::ReplaceSource {
                    id: self.id,
                    new_url: self.new_url.clone(),
                    expected_revision: Some(self.revision),
                }
            }
        })
    }
}

struct AddSubmission {
    url: String,
    destination: PathBuf,
    expected_sha256: Option<String>,
    policy: TransferPolicy,
    queue_options: Option<QueueAddOptions>,
    start_mode: StartMode,
    idempotency_key: Uuid,
    pending_after: Option<u64>,
}

/// Follow changes to the first page. Hot jobs and Add ACKs don't establish
/// page membership; only a correlated ListJobs reply can replace the page.
#[derive(Default)]
struct CatalogFollow {
    accepted: Option<Uuid>,
    attempted_membership: u64,
    last_read: Option<Instant>,
    automatic_page: Option<Uuid>,
    clear_search: bool,
}

impl CatalogFollow {
    /// Wait for an in-flight query to settle, then drop just the text from
    /// its acknowledged scope. Never submit a new draft or overwrite it.
    fn clear_read(&mut self, catalog: &mut CatalogView, after: u64) -> Option<Command> {
        if !self.clear_search || catalog.pending() {
            return None;
        }
        self.clear_search = false;
        let mut query = catalog.query().clone();
        if query.search.is_empty() {
            return None;
        }
        query.search.clear();
        catalog.apply_query(query, after)
    }

    fn next_read(
        &mut self,
        catalog: &mut CatalogView,
        view: &ClientView,
        draft_dirty: bool,
        after: u64,
        now: Instant,
    ) -> Option<Command> {
        if !view.snapshot_current() || draft_dirty || catalog.pending() || catalog.error().is_some()
        {
            return None;
        }
        let page = catalog.page()?;
        if page.query.cursor.is_some() {
            return None;
        }
        if self
            .accepted
            .is_some_and(|id| page.entries.iter().any(|entry| entry.job.id == id))
        {
            self.accepted = None;
        }
        let membership = view.snapshot.catalog.epochs.membership;
        let invalidated =
            membership > page.revision.membership && membership > self.attempted_membership;
        if (!invalidated && self.accepted.is_none())
            || self
                .last_read
                .is_some_and(|last| now.duration_since(last) < Duration::from_secs(2))
        {
            return None;
        }
        let read = catalog.refresh(after)?;
        if let Command::ListJobs { request_id, .. } = &read {
            self.automatic_page = Some(*request_id);
        }
        self.last_read = Some(now);
        self.attempted_membership = self.attempted_membership.max(membership);
        self.accepted = None;
        Some(read)
    }
}

impl AddSubmission {
    fn for_draft(
        url: String,
        destination: PathBuf,
        expected_sha256: Option<String>,
        policy: TransferPolicy,
        start_mode: StartMode,
        previous: Option<&Self>,
    ) -> Self {
        let idempotency_key = previous
            .filter(|old| {
                old.url == url
                    && old.destination == destination
                    && old.expected_sha256 == expected_sha256
                    && old.policy == policy
                    && old.start_mode == start_mode
            })
            .map(|old| old.idempotency_key)
            .unwrap_or_else(Uuid::new_v4);
        Self {
            url,
            destination,
            expected_sha256,
            policy,
            queue_options: None,
            start_mode,
            idempotency_key,
            pending_after: None,
        }
    }

    fn command(&self) -> Command {
        if let Some(options) = &self.queue_options {
            return Command::AddToQueue {
                start_mode: self.start_mode,
                url: self.url.clone(),
                idempotency_key: self.idempotency_key,
                expected_sha256: self.expected_sha256.clone(),
                options: options.clone(),
            };
        }
        Command::Add {
            start_mode: self.start_mode,
            policy: self.policy.clone(),
            url: self.url.clone(),
            destination: self.destination.clone(),
            expected_sha256: self.expected_sha256.clone(),
            idempotency_key: self.idempotency_key,
        }
    }

    fn with_queue(mut self, options: Option<QueueAddOptions>, previous: Option<&Self>) -> Self {
        // Destination/policy bindings are part of the Add intention even when
        // their currently resolved values happen to be equal.
        self.idempotency_key = previous
            .filter(|old| {
                old.url == self.url
                    && old.destination == self.destination
                    && old.expected_sha256 == self.expected_sha256
                    && old.policy == self.policy
                    && old.start_mode == self.start_mode
                    && old.queue_options == options
            })
            .map(|old| old.idempotency_key)
            .unwrap_or_else(Uuid::new_v4);
        self.queue_options = options;
        self
    }

    fn outcome(&self, outcome: &AddOutcome) -> Option<Result<AddAcceptance, ControlFailure>> {
        (outcome.idempotency_key == self.idempotency_key
            && self
                .pending_after
                .is_some_and(|after| outcome.completed_command > after))
        .then(|| outcome.result.clone())
    }
}

fn release_retired_intention(
    submission: &mut Option<AddSubmission>,
    receipt: &mut Option<RetiredRecord>,
) -> bool {
    if receipt.is_none()
        || submission
            .as_ref()
            .is_some_and(|submission| submission.pending_after.is_some())
    {
        return false;
    }
    *submission = None;
    *receipt = None;
    true
}

/// One bounded Settings observation, independent of the worker's hot Snapshot.
/// No jobs, catalogue, profile payloads or drafts are retained here.
#[derive(Clone, Debug, PartialEq, Eq)]
struct HomeValues {
    defaults: liquid_protocol::options::TransferDefaults,
    limits: liquid_protocol::GlobalLimits,
    limits_revision: u64,
    profiles_count: usize,
}
#[derive(Default, Debug, PartialEq, Eq)]
struct HomeObservation {
    last: Option<HomeValues>,
    current: bool,
}
struct HomePresentation {
    status: String,
    defaults: String,
    profiles: String,
    limits: String,
}
impl HomeObservation {
    fn observe(&mut self, view: &ClientView) -> bool {
        let valid = view.snapshot_current()
            && view.snapshot.transfer_defaults.validate().is_ok()
            && view.snapshot.limits.validate().is_ok()
            && view.snapshot.transfer_profiles.len()
                <= liquid_protocol::options::MAX_TRANSFER_PROFILES;
        let mut changed = self.current != valid;
        self.current = valid;
        if valid
            && self.last.as_ref().is_none_or(|last| {
                last.defaults != view.snapshot.transfer_defaults
                    || last.limits != view.snapshot.limits
                    || last.limits_revision != view.snapshot.limits_revision
                    || last.profiles_count != view.snapshot.transfer_profiles.len()
            })
        {
            self.last = Some(HomeValues {
                defaults: view.snapshot.transfer_defaults.clone(),
                limits: view.snapshot.limits.clone(),
                limits_revision: view.snapshot.limits_revision,
                profiles_count: view.snapshot.transfer_profiles.len(),
            });
            changed = true;
        }
        changed
    }
    fn invalidate(&mut self) {
        self.current = false;
    }
    fn presentation(&self, lang: Language) -> HomePresentation {
        let status = ftext(
            lang,
            if self.last.is_none() {
                "resources-home-observation-unavailable"
            } else if self.current {
                "resources-home-observation-current"
            } else {
                "resources-home-observation-last-known"
            },
        );
        let Some(values) = &self.last else {
            let unavailable = ftext(lang, "resources-home-observation-value-unavailable");
            return HomePresentation {
                status,
                defaults: unavailable.clone(),
                profiles: unavailable.clone(),
                limits: unavailable,
            };
        };
        HomePresentation {
            status,
            defaults: fformat(
                lang,
                "resources-home-defaults",
                &[
                    ("revision", Arg::Text(&values.defaults.revision.to_string())),
                    (
                        "mode",
                        Arg::Message(&options::mode_label(values.defaults.policy.mode, lang)),
                    ),
                    ("streams", Arg::Number(values.defaults.policy.max_streams)),
                ],
            ),
            profiles: fformat(
                lang,
                "resources-home-profiles-summary",
                &[("count", Arg::Text(&values.profiles_count.to_string()))],
            ),
            limits: fformat(
                lang,
                "resources-home-limits",
                &[
                    ("revision", Arg::Text(&values.limits_revision.to_string())),
                    ("jobs", Arg::Number(values.limits.active_jobs)),
                    ("streams", Arg::Number(values.limits.global_streams)),
                    ("writers", Arg::Number(values.limits.volume_writers)),
                ],
            ),
        }
    }
}

// Orca coalesces announcements from the same application within 100 ms.
// Keep the most recent phase readable, including a fast terminal failure.
#[derive(Default)]
struct PhaseAnnouncement {
    selected: Option<Uuid>,
    label: Option<String>,
    last_change: Option<Instant>,
    pending: bool,
}

impl PhaseAnnouncement {
    const MIN_INTERVAL: Duration = Duration::from_millis(200);

    fn observe(&mut self, phase: Option<(Uuid, String)>, now: Instant) -> Option<String> {
        let selected = phase.as_ref().map(|(id, _)| *id);
        if self.selected != selected {
            self.selected = selected;
            self.label = None;
        }
        self.pending = false;
        let (_, label) = phase?;
        if self.label.as_ref() != Some(&label) {
            if self
                .last_change
                .is_some_and(|at| now.duration_since(at) < Self::MIN_INTERVAL)
            {
                self.pending = true;
            } else {
                self.last_change = Some(now);
                self.label = Some(label);
            }
        }
        self.label.clone()
    }

    fn due(&self, now: Instant) -> bool {
        self.pending
            && self
                .last_change
                .is_some_and(|at| now.duration_since(at) >= Self::MIN_INTERVAL)
    }
}

struct FilenameLookup {
    source: String,
    after_save: Option<StartMode>,
    worker: liquid_protocol::tool_worker::ToolWorker,
}

pub struct Downloads {
    phase_announcement: PhaseAnnouncement,
    automations: Entity<AutomationsView>,
    automations_pending: bool,
    profile_control: Entity<ProfileControlView>,
    configuration: Entity<ConfigurationView>,
    configuration_pending: bool,
    resources: Entity<ResourcesView>,
    resources_pending: bool,
    navigation: Navigation,
    route_focus: [FocusHandle; FOCUS_SLOTS],
    saved_focus: [Option<WeakFocusHandle>; FOCUS_SLOTS],
    focus_restore_pending: bool,
    accepted_focus: Option<(Uuid, Option<FocusHandle>)>,
    library: Entity<LibraryView>,
    library_pending: bool,
    retired_add: Option<RetiredRecord>,
    worker: ClientWorker,
    command_notice: async_channel::Sender<()>,
    view: ClientView,
    appearance: appearance::State,
    home_observation: HomeObservation,
    browser_settings: BrowserSettings,
    tools: profile_tools::ToolPanel,
    history: liquid_protocol::transfer_history::TransferHistory,
    clipboard: liquid_protocol::clipboard::ClipboardWatch,
    clipboard_status: liquid_protocol::clipboard::WatchStatus,
    browser_card_focus: FocusHandle,
    catalog: CatalogView,
    catalog_follow: CatalogFollow,
    catalog_search: Entity<InputState>,
    catalog_filter: JobFilter,
    catalog_filter_open: bool,
    search_requested: bool,
    catalog_queue: Option<Uuid>,
    catalog_queue_open: bool,
    profile: String,
    lang: Language,
    links: Entity<LinksView>,
    queues: Entity<QueuesView>,
    queue_pending: bool,
    queue_choice: Option<QueueChoice>,
    add_form_initialized: bool,
    compact_form_open: bool,
    help_open: bool,
    add_draft_edited: bool,
    queue_filename: Entity<InputState>,
    batch_pending: bool,
    url: Entity<InputState>,
    destination: Entity<InputState>,
    expected_sha256: Entity<InputState>,
    policy: PolicyDraft,
    show_policy: bool,
    settings: Option<SettingsEditor>,
    source_url: Entity<InputState>,
    source_job: Option<Uuid>,
    source_change: Option<SourceChange>,
    issued_commands: u64,
    show_reference: bool,
    selected: Option<Uuid>,
    selection: selection::MarkedJobs,
    record_detail: RecordDetail,
    origin_query: Option<(Uuid, Uuid, u64)>,
    show_inspector: bool,
    inspector_tab: InspectorTab,
    confirm_cancel: bool,
    confirm_retry: Option<RetryConfirmation>,
    pending_control: Option<PendingControl>,
    control_notice: Option<PendingControl>,
    notice_at: Option<Instant>,
    local_error: Option<PresentationError>,
    drop_issue: Option<links::DropIssue>,
    submission: Option<AddSubmission>,
    root_focus: FocusHandle,
    list_focus: FocusHandle,
    inspector_focus: FocusHandle,
    scroll: UniformListScrollHandle,
    _subscriptions: Vec<Subscription>,
    _refresh: Task<()>,
    picking_destination: bool,
    filename_lookup: Option<FilenameLookup>,
    _picker: Option<Task<()>>,
}

impl Downloads {
    pub fn new(
        profile: String,
        lang: Language,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let owner = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            owner
                .update(cx, |this, cx| this.request_close(window, cx))
                .unwrap_or(true)
        });
        let (command_notice, notices) = async_channel::bounded(1);
        let worker = refresh::spawn_worker(profile.clone(), &command_notice);
        let view = worker.view();
        let mut home_observation = HomeObservation::default();
        home_observation.observe(&view);
        let catalog_search = cx.new(|cx| {
            InputState::new(window, cx).placeholder(dtext(lang, "downloads-gui-search-placeholder"))
        });
        let url = cx
            .new(|cx| InputState::new(window, cx).placeholder(ftext(lang, "forms-gui-link-hint")));
        let destination = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(ftext(lang, "forms-gui-full-destination-file-path"))
        });
        let expected_sha256 = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(ftext(lang, "forms-gui-64-hexadecimal-characters"))
        });
        let source_url = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ftext(lang, "forms-gui-new-http-https-link"))
        });
        let policy = PolicyDraft::new(&TransferPolicy::default(), window, cx);
        let links = cx.new(|cx| LinksView::new(lang, window, cx));
        let queues = cx.new(|cx| QueuesView::new(lang, window, cx));
        let configuration = cx.new(|cx| ConfigurationView::new(lang, window, cx));
        let resources = cx.new(|cx| ResourcesView::new(lang, cx));
        let automations = cx.new(|cx| AutomationsView::new(lang, window, cx));
        let profile_control = cx.new(|_| ProfileControlView::new(lang));
        let library = cx.new(|cx| LibraryView::new(lang, window, cx));
        let route_focus: [FocusHandle; FOCUS_SLOTS] = std::array::from_fn(|_| cx.focus_handle());
        let queue_filename = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ftext(
                lang,
                "forms-gui-file-name-within-the-queue-directory",
            ))
        });
        let mut subscriptions = vec![
            cx.subscribe_in(&url, window, |this, _, event, window, cx| match event {
                InputEvent::Change => {
                    this.add_draft_edited = true;
                    if matches!(this.local_error, Some(PresentationError::Message("forms-gui-enter-a-url-and-the-full-destination-file-path"))) {
                        this.local_error = None;
                    }
                    cx.notify();
                }
                InputEvent::PressEnter { .. } if this.navigation.home() && this.navigation.section == Section::Downloads => {
                    if this.compact_form_open {
                        this.add(window, cx);
                    } else {
                        // First review the destination, queue and any earlier draft.
                        this.open_add(false, window, cx);
                    }
                }
                _ => {}
            }),
            cx.subscribe(&destination,|this,_,event:&InputEvent,cx|{if matches!(event,InputEvent::Change){this.add_draft_edited=true;cx.notify();}}),
            cx.subscribe(&queue_filename,|this,_,event:&InputEvent,cx|{if matches!(event,InputEvent::Change){this.add_draft_edited=true;cx.notify();}}),
            cx.subscribe_in(&links,window, |this, view, event, window,cx| match event {
                LinksEvent::Send(command) => {
                    if this.add_pending() || this.queue_pending || this.configuration_pending || this.resources_pending || this.automations_pending || this.library_pending || this.pending_control.is_some()
                        || this.settings.as_ref().is_some_and(|editor| editor.pending_after.is_some())
                        || this.source_change.as_ref().is_some_and(|change| change.pending_after.is_some())
                    {
                        let error = ftext(this.lang, "forms-gui-wait-for-the-current-operation-s-confirmation-before-changing-the");
                        view.update(cx, |links, cx| links.command_failed(error, cx));
                        return;
                    }
                    let after = this.issued_commands;
                    match this.worker.send(command.as_ref().clone()) {
                        Ok(()) => {
                            this.issued_commands = this.issued_commands.wrapping_add(1);
                            this.batch_pending = true;
                            view.update(cx, |links, cx| links.command_sent(after, cx));
                            cx.notify();
                        }
                        Err(error) => view.update(cx, |links, cx| links.command_failed(error, cx)),
                    }
                }
                LinksEvent::OpenJob(id) => {
                    this.visit_section(Section::Downloads,window,cx);
                    this.select(*id, true, cx);
                }
                LinksEvent::OpenReceipt(receipt)=>this.open_receipt(receipt.clone(),window,cx),
                LinksEvent::ChooseQueue{previous,reviewing,batch}=>{
                    if !this.controls_ready(){view.update(cx,|links,cx|{links.queue_selection_cancelled(cx);links.command_failed(ftext(this.lang, "forms-gui-wait-for-the-current-operation-before-choosing-the-batch-queue"),cx);});return;}
                    this.visit_section(Section::Queues,window,cx);
                    this.queues.update(cx,|queues,cx|queues.choose_for_links(previous.as_deref(),*reviewing,*batch,window,cx));cx.notify();
                }
            }),
            cx.subscribe_in(&queues, window, |this, entity, event, window, cx| match event {
                QueuesEvent::OpenProfiles=>{
                    if !this.controls_ready(){return;}
                    this.open_subview(Subview::Configuration,window,cx);
                    this.configuration.update(cx,|view,cx|view.profiles(window,cx));cx.notify();
                }
                QueuesEvent::Send(command) => {
                    let inspecting = matches!(command, Command::Inspect { .. });
                    if !(this.controls_ready() || inspecting && this.view.connected) {
                        let message=ftext(this.lang, "forms-gui-wait-for-the-current-operation-before-changing-queues");
                        entity.update(cx,|queues,cx|queues.command_failed(message,cx)); return;
                    }
                    let after=this.issued_commands;
                    match this.send_command(command.clone()) {
                        Ok(())=>{if let Command::Inspect{id}=command && this.selected==Some(*id){this.record_detail.begin(*id,after);}this.queue_pending=true;entity.update(cx,|queues,cx|queues.command_queued(after,cx));cx.notify();}
                        Err(error)=>entity.update(cx,|queues,cx|queues.command_failed(error,cx)),
                    }
                }
                QueuesEvent::Choose(choice)=>{
                    this.add_draft_edited=true;this.add_form_initialized=true;
                    if this.add_pending() {return;}
                    this.queue_choice=choice.clone();
                    if this.queue_filename.read(cx).value().trim().is_empty() {
                        let value=PathBuf::from(this.destination.read(cx).value().to_string()).file_name().map(|n|n.to_string_lossy().into_owned()).unwrap_or_default();
                        this.queue_filename.update(cx,|state,cx|state.set_value(value,window,cx));
                    }
                    this.visit_section(Section::Downloads,window,cx);this.show_inspector=false;this.compact_form_open=true;
                    this.saved_focus[this.navigation.focus_slot()]=Some(this.url.read(cx).focus_handle(cx).downgrade());
                    this.url.read(cx).focus_handle(cx).focus(window,cx);cx.notify();
                }
                QueuesEvent::ChooseLinks(choice)=>{
                    this.visit_section(Section::Links,window,cx);
                    this.links.update(cx,|links,cx|links.choose_queue(choice.clone(),window,cx));cx.notify();
                }
                QueuesEvent::BackToLinks=>{
                    this.visit_section(Section::Links,window,cx);
                    this.links.update(cx,|links,cx|{links.queue_selection_cancelled(cx);links.focus_content(window,cx);});cx.notify();
                }
                QueuesEvent::Back=>{this.visit_section(Section::Downloads,window,cx);}
            }),
            cx.subscribe_in(&configuration,window,|this,entity,event,window,cx|match event{
                ConfigurationEvent::Send(command)=>{
                    let inspecting=matches!(command.as_ref(),Command::Inspect{..});
                    if !(this.controls_ready()||inspecting&&this.view.connected){entity.update(cx,|view,cx|view.command_failed(ftext(this.lang, "forms-gui-wait-for-the-current-operation-edits-are-kept"),cx));return;}
                    let after=this.issued_commands;
                    match this.send_command(command.as_ref().clone()) {Ok(())=>{if let Command::Inspect{id}=command.as_ref()&&this.selected==Some(*id){this.record_detail.begin(*id,after);}this.configuration_pending=true;entity.update(cx,|view,cx|view.command_queued(after,cx));},Err(error)=>entity.update(cx,|view,cx|view.command_failed(error,cx))};cx.notify();
                }
                ConfigurationEvent::Back=>{this.back_subview(window,cx);cx.notify();}
            }),
            cx.subscribe_in(&resources,window,|this,entity,event,window,cx|match event{
                ResourcesEvent::Send(command)=>{
                    if !this.controls_ready(){entity.update(cx,|view,cx|view.command_failed(ftext(this.lang, "forms-gui-wait-for-the-current-operation-resource-edits-are-kept"),cx));return;}
                    let after=this.issued_commands;
                    match this.send_command(command.as_ref().clone()) {Ok(())=>{this.resources_pending=true;entity.update(cx,|view,cx|view.command_queued(after,cx));},Err(error)=>entity.update(cx,|view,cx|view.command_failed(error,cx))};cx.notify();
                }
                ResourcesEvent::Back=>{this.back_subview(window,cx);cx.notify();}
            }),
            cx.observe(&profile_control, |_, _, cx| cx.notify()),
            cx.observe(&library, |this, _, cx| {
                if this.show_inspector && this.navigation.section == Section::Downloads {
                    cx.notify();
                }
            }),
            cx.subscribe_in(&profile_control,window,|this,entity,event:&ProfileControlEvent,window,cx|match event {
                ProfileControlEvent::OpenSchedule=>this.visit_section(Section::Automations,window,cx),
                ProfileControlEvent::Send(command)=>{
                    let reading=matches!(command.as_ref(),Command::GetProfileControl);
                    if !(this.controls_ready() || reading && this.view.connected) {
                        entity.update(cx,|view,cx|view.busy(cx));
                        return;
                    }
                    let after=this.issued_commands;
                    match this.send_command(command.as_ref().clone()) {
                        Ok(())=>entity.update(cx,|view,cx|view.queued(command,after,cx)),
                        Err(error)=>entity.update(cx,|view,cx|view.failed(error,cx)),
                    }
                    cx.notify();
                }
            }),
            cx.subscribe_in(&automations,window,|this,entity,event,window,cx|match event {
                AutomationsEvent::Back=>this.visit_section(Section::Downloads,window,cx),
                AutomationsEvent::Send(command)=>{
                    let reading=matches!(command.as_ref(),Command::GetSchedule);
                    if !(this.controls_ready() || reading && this.view.connected) {
                        entity.update(cx,|view,cx|view.failed(command,ftext(this.lang, "forms-gui-wait-for-the-current-operation-the-schedule-draft-is-kept"),cx));return;
                    }
                    let after=this.issued_commands;
                    match this.send_command(command.as_ref().clone()) {
                        Ok(())=>{this.automations_pending=true;entity.update(cx,|view,cx|view.queued(command,after,cx));},
                        Err(error)=>entity.update(cx,|view,cx|view.failed(command,error,cx)),
                    }
                    cx.notify();
                }
            }),
            cx.subscribe(&library,|this,entity,event:&LibraryEvent,cx|match event{
                LibraryEvent::Send(command)=>{
                    if !this.controls_ready(){entity.update(cx,|view,cx|view.command_failed(ftext(this.lang, "forms-gui-wait-for-the-current-operation-the-library-query-or-confirmation"),cx));return;}
                    let after=this.issued_commands;
                    match this.send_command(command.as_ref().clone()) {Ok(())=>{this.library_pending=true;entity.update(cx,|view,cx|view.command_queued(after,cx));},Err(error)=>entity.update(cx,|view,cx|view.command_failed(error,cx))};cx.notify();
                }
            }),
            cx.subscribe_in(&catalog_search, window, |this, input, event, _, cx| {
                match event {
                    InputEvent::PressEnter { .. } => this.apply_catalog_query(cx),
                    InputEvent::Change => {
                        if !input.read(cx).value().is_empty() {
                            this.catalog_follow.clear_search = false;
                        }
                        cx.notify();
                    },
                    _ => {}
                }
            }),
            cx.subscribe_in(&source_url, window, |this, _, event, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.review_source(false, cx);
                }
            }),
            cx.subscribe_in(&destination, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add(window, cx);
                }
            }),
            cx.subscribe_in(&expected_sha256, window, |this, _, event, window, cx| {
                if matches!(event,InputEvent::Change){this.add_draft_edited=true;}
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add(window, cx);
                }
            }),
            cx.subscribe_in(&queue_filename, window, |this,_,event,window,cx|{
                if matches!(event,InputEvent::PressEnter{..}) {this.add(window,cx);}
            }),
            cx.on_focus_lost(window, |this, window, cx| {
                // The dispatch tree has just swapped; honor the owner of the
                // removed Add field before generic focus restoration.
                if !this.focus_accepted_inspector(window,cx) {
                    this.focus_section(window,cx);
                }
            }),
        ];
        for (slot, root) in route_focus.iter().enumerate() {
            subscriptions.push(cx.on_focus_out(root, window, move |this, event, _, _| {
                if event.blurred != this.route_focus[slot] {
                    // A fixed scope captures its own blurred leaf, even if a
                    // navigation button has already taken focus or changed route.
                    this.saved_focus[slot] = Some(event.blurred);
                }
            }));
        }
        let executor = cx.background_executor().clone();
        let mut interval = view.refresh_interval();
        let refresh = cx.spawn_in(window, async move |this, cx| {
            while refresh::wait_for_refresh(executor.timer(interval), &notices).await {
                let Ok(next) = this.update_in(cx, |this, window, cx| {
                    this.refresh(window, cx);
                    this.view.refresh_interval()
                }) else {
                    break;
                };
                interval = next;
            }
        });
        let list_focus = cx.focus_handle().tab_stop(true);
        list_focus.focus(window, cx);
        Self {
            phase_announcement: PhaseAnnouncement::default(),
            configuration,
            configuration_pending: false,
            automations,
            automations_pending: false,
            profile_control,
            resources,
            resources_pending: false,
            navigation: Navigation::default(),
            route_focus,
            saved_focus: std::array::from_fn(|_| None),
            focus_restore_pending: false,
            accepted_focus: None,
            library,
            library_pending: false,
            retired_add: None,
            worker,
            command_notice,
            view,
            appearance: Default::default(),
            home_observation,
            browser_settings: BrowserSettings::default(),
            tools: profile_tools::ToolPanel::new(profile.clone()),
            history: Default::default(),
            clipboard: Default::default(),
            clipboard_status: Default::default(),
            browser_card_focus: cx.focus_handle(),
            catalog: CatalogView::default(),
            catalog_follow: CatalogFollow::default(),
            catalog_search,
            catalog_filter: JobFilter::All,
            catalog_filter_open: false,
            search_requested: false,
            catalog_queue: None,
            catalog_queue_open: false,
            profile,
            lang,
            links,
            queues,
            queue_pending: false,
            queue_choice: None,
            add_form_initialized: false,
            compact_form_open: false,
            help_open: false,
            add_draft_edited: false,
            queue_filename,
            batch_pending: false,
            url,
            destination,
            expected_sha256,
            policy,
            show_policy: false,
            settings: None,
            source_url,
            source_job: None,
            source_change: None,
            issued_commands: 0,
            show_reference: false,
            selected: None,
            record_detail: RecordDetail::default(),
            origin_query: None,
            show_inspector: false,
            inspector_tab: InspectorTab::Overview,
            confirm_cancel: false,
            confirm_retry: None,
            pending_control: None,
            selection: Default::default(),
            control_notice: None,
            notice_at: None,
            local_error: None,
            drop_issue: None,
            submission: None,
            root_focus: cx.focus_handle(),
            list_focus,
            inspector_focus: cx.focus_handle().tab_stop(true),
            scroll: UniformListScrollHandle::new(),
            _subscriptions: subscriptions,
            _refresh: refresh,
            picking_destination: false,
            filename_lookup: None,
            _picker: None,
        }
    }

    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_filename_lookup(window, cx);
        if self
            .notice_at
            .is_some_and(|t| t.elapsed() >= std::time::Duration::from_secs(5))
        {
            self.notice_at = None;
            self.control_notice = None;
            cx.notify();
        }
        let tools_visible = self.navigation.showing(Subview::ProfileTools);
        if self.tools.poll(self.lang, &self.profile, tools_visible) && tools_visible {
            cx.notify();
        }
        if self.browser_settings.poll(&self.profile)
            && self.navigation.showing(Subview::BrowserIntegration)
        {
            cx.notify();
        }
        let clipboard = self.clipboard.status();
        if self.clipboard_status != clipboard {
            self.clipboard_status = clipboard;
            cx.notify();
        }
        let next = self.worker.view();
        let home_changed = self.home_observation.observe(&next);
        let blocked = !self.controls_ready();
        self.profile_control
            .update(cx, |view, cx| view.sync(&next, blocked, cx));
        let previous_page = self.catalog.page().map(|page| page.request_id);
        let catalog_changed = self.catalog.reconcile(&next);
        if let Some(page) = self.catalog.page()
            && Some(page.request_id) != previous_page
            && self.catalog_follow.automatic_page.take() != Some(page.request_id)
            && !page.entries.is_empty()
        {
            self.scroll.scroll_to_item(0, ScrollStrategy::Nearest);
        }
        let detail_changed = sync_record_detail(&mut self.record_detail, &next);
        if queues::adopt_initial_choice(
            &mut self.add_form_initialized,
            !self.add_draft_edited && self.submission.is_none(),
            next.connected,
            &mut self.queue_choice,
            &next.snapshot.queues,
        ) && self
            .queue_choice
            .as_ref()
            .is_some_and(|c| c.inherit_directory)
            && self.queue_filename.read(cx).value().is_empty()
        {
            self.queue_filename.update(cx, |state, cx| {
                state.set_value(ftext(self.lang, "forms-gui-download"), window, cx)
            });
        }
        self.configuration_pending = self.configuration.update(cx, |view, cx| {
            view.sync(&next, window, cx);
            view.pending()
        });
        self.resources_pending = self.resources.update(cx, |view, cx| {
            view.sync(&next, cx);
            view.pending()
        });
        self.library_pending = self.library.update(cx, |view, cx| {
            view.sync(&next, cx);
            view.operation_pending()
        });
        let blocked = !self.controls_ready();
        self.automations_pending = self.automations.update(cx, |view, cx| {
            view.sync(&next, blocked, window, cx);
            view.operation_pending()
        });
        self.queue_pending = self.queues.update(cx, |queues, cx| {
            queues.sync(&next, cx);
            queues.operation_pending()
        });
        self.batch_pending = self.links.update(cx, |links, cx| {
            links.sync(&next, window, cx);
            links.operation_pending()
        });
        let query = self.catalog.query();
        let history_visible = self.navigation.home()
            && self.navigation.section == Section::Downloads
            && !self.compact_form_open;
        let history_changed = if next.snapshot_current() {
            let scope_changed = self.history.set_query(query);
            self.history
                .poll(&self.profile, &next.snapshot, history_visible)
                || scope_changed
        } else {
            self.history.clear();
            false
        };
        let mut changed = history_changed
            || home_changed
            || detail_changed
            || catalog_changed
            || next.snapshot.catalog != self.view.snapshot.catalog
            || next.snapshot.storage != self.view.snapshot.storage
            || next.snapshot.metadata_limits != self.view.snapshot.metadata_limits
            || next.snapshot.storage_budget != self.view.snapshot.storage_budget
            || next.snapshot.cursor != self.view.snapshot.cursor
            || next.snapshot.queues.len() != self.view.snapshot.queues.len()
            || next
                .snapshot
                .queues
                .iter()
                .zip(&self.view.snapshot.queues)
                .any(|(a, b)| a.queue != b.queue || a.resolved != b.resolved)
            || next.snapshot.appearance != self.view.snapshot.appearance
            || next.snapshot.background != self.view.snapshot.background
            || next.snapshot.limits_revision != self.view.snapshot.limits_revision
            || next.snapshot.limits != self.view.snapshot.limits
            || next.completed_commands != self.view.completed_commands
            || next.connected != self.view.connected
            || next.snapshot_error != self.view.snapshot_error
            || next.error != self.view.error
            || next
                .last_add
                .as_ref()
                .map(|outcome| outcome.completed_command)
                != self
                    .view
                    .last_add
                    .as_ref()
                    .map(|outcome| outcome.completed_command)
            || next.snapshot.jobs.len() != self.view.snapshot.jobs.len()
            || next
                .snapshot
                .jobs
                .iter()
                .zip(&self.view.snapshot.jobs)
                .any(|(a, b)| {
                    a.received != b.received
                        || a.revision != b.revision
                        || a.total != b.total
                        || a.durable_bytes != b.durable_bytes
                        || a.resumable != b.resumable
                        || a.expected_sha256 != b.expected_sha256
                        || a.local_sha256 != b.local_sha256
                        || a.verification != b.verification
                        || a.metrics != b.metrics
                        || a.policy != b.policy
                        || a.mirror_origins != b.mirror_origins
                });
        changed |= self.reconcile_pending_control(&next, window, cx);
        changed |= self
            .selection
            .observe(next.last_selection.as_ref(), next.connected);
        if let Some(ack) = &next.last_add {
            changed |= self.observe_add(ack, window, cx);
        }
        self.view = next;
        if self.appearance.observe(&self.view) {
            window.remove_window();
            return;
        }
        if self.appearance.prompt && changed {
            window.refresh();
        }
        if self.view.connected {
            let initial = self
                .catalog_follow
                .clear_read(&mut self.catalog, self.issued_commands)
                .or_else(|| self.catalog.initial_request(self.issued_commands));
            let command = initial.or_else(|| {
                if !self.navigation.home() || self.navigation.section != Section::Downloads {
                    return None;
                }
                let dirty = self.catalog_dirty(cx);
                self.catalog_follow.next_read(
                    &mut self.catalog,
                    &self.view,
                    dirty,
                    self.issued_commands,
                    Instant::now(),
                )
            });
            if let Some(command) = command {
                self.send_catalog_command(command);
                changed = true;
            }
        }
        // An unresolved mutation has its own barrier; never use Inspect as
        // its ACK. A terminal transition is followed only in the open inspector.
        if self.navigation.home()
            && self.navigation.section == Section::Downloads
            && self.view.snapshot_current()
            && self.pending_control.is_none()
            && !self.selection.waiting()
            && !self.batch_pending
            && !self.queue_pending
            && !self.configuration_pending
            && !self.automations_pending
            && !self.resources_pending
            && !self.library_pending
            && let Some(id) = self.selected
        {
            let now = Instant::now();
            let terminal = self
                .show_inspector
                .then(|| self.selected_job())
                .flatten()
                .and_then(|job| self.record_detail.terminal_to_confirm(job));
            if self
                .record_detail
                .begin_superseded_read(id, self.issued_commands, now)
                || terminal.is_some_and(|revision| {
                    self.record_detail.begin_visible_terminal_read(
                        id,
                        revision,
                        self.issued_commands,
                        now,
                    )
                })
            {
                if let Err(error) = self.send_command(Command::Inspect { id }) {
                    self.record_detail.failed_send(error);
                }
                changed = true;
            }
        }
        if self.navigation.section == Section::Downloads
            && self.show_inspector
            && self.library.read(cx).can_show_receipt()
            && self
                .selected
                .is_some_and(|id| receipt_route_allowed(self.pending_control.as_ref(), id))
            && let Some(receipt) = self
                .selected
                .and_then(|id| self.record_detail.receipt(id))
                .cloned()
        {
            self.show_inspector = false;
            self.confirm_cancel = false;
            self.confirm_retry = None;
            self.open_receipt(receipt, window, cx);
            changed = true;
        }
        if changed || self.phase_announcement.due(Instant::now()) {
            cx.notify();
        }
    }

    fn observe_add(
        &mut self,
        ack: &AddOutcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(outcome) = self
            .submission
            .as_ref()
            .and_then(|draft| draft.outcome(ack))
        else {
            return false;
        };
        match outcome {
            Ok(AddAcceptance::Job(id)) => {
                let focused = window.focused(cx);
                let replace_focused_page = self.navigation.home()
                    && self.navigation.section == Section::Downloads
                    && window.viewport_size().width < px(980.)
                    && !self.show_inspector
                    && focused.as_ref().is_none_or(|f| {
                        f == &self.root_focus
                            || self.route_focus[self.navigation.focus_slot()].contains(f, window)
                    });
                self.clear_accepted_inputs(window, cx);
                self.catalog_follow.accepted = Some(id);
                // Closing the editor removes its focused inputs from the tree.
                // Keep keyboard control of the catalog when the inspector is split.
                if self.compact_form_open
                    && !replace_focused_page
                    && self.navigation.home()
                    && self.navigation.section == Section::Downloads
                    && focused.as_ref().is_some_and(|f| {
                        self.route_focus[self.navigation.focus_slot()].contains(f, window)
                    })
                {
                    self.list_focus.focus(window, cx);
                }
                self.compact_form_open = false;
                self.selected = Some(id);
                self.record_detail.clear();
                self.inspector_tab = InspectorTab::Overview;
                self.show_inspector = true;
                self.submission = None;
                self.retired_add = None;
                self.local_error = None;
                if replace_focused_page {
                    self.accepted_focus = Some((id, focused));
                    self.await_accepted_inspector(id, 3, window, cx);
                }
                self.request_inspection(cx);
            }
            Ok(AddAcceptance::Retired(receipt)) => {
                if let Some(submission) = &mut self.submission {
                    submission.pending_after = None;
                }
                self.retired_add = Some(receipt);
                self.local_error = None;
            }
            Err(error) => {
                // A transport failure may hide a durable acceptance. Preserve
                // the complete intention and key for an explicit retry.
                if let Some(submission) = &mut self.submission {
                    submission.pending_after = None;
                }
                self.local_error = Some(error.into());
            }
        }
        true
    }

    fn accepted_panel_visible(&self, id: Uuid, window: &Window) -> bool {
        self.navigation.home()
            && self.navigation.section == Section::Downloads
            && self.selected == Some(id)
            && self.show_inspector
            && self.source_change.is_none()
            && window.viewport_size().width < px(980.)
    }

    fn focus_accepted_inspector(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((id, _)) = self.accepted_focus.as_ref() else {
            return false;
        };
        if !self.accepted_panel_visible(*id, window) {
            self.accepted_focus = None;
            return false;
        }
        let slot = self.navigation.focus_slot();
        if !self.route_focus[slot].contains(&self.inspector_focus, window) {
            return false;
        }
        self.accepted_focus = None;
        self.saved_focus[slot] = Some(self.inspector_focus.downgrade());
        self.inspector_focus.focus(window, cx);
        true
    }

    fn await_accepted_inspector(
        &mut self,
        id: Uuid,
        frames: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.on_next_frame(window, move |this, window, cx| {
            let Some((owner, previous)) = &this.accepted_focus else {
                return;
            };
            if *owner != id {
                return;
            }
            let slot = this.navigation.focus_slot();
            // A user may move to another control between the reply and paint.
            if !this.accepted_panel_visible(id, window)
                || window.focused(cx).as_ref().is_some_and(|current| {
                    Some(current) != previous.as_ref()
                        && current != &this.root_focus
                        && current != &this.route_focus[slot]
                        && current != &this.inspector_focus
                })
            {
                this.accepted_focus = None;
                return;
            }
            if !this.focus_accepted_inspector(window, cx) {
                if frames > 1 {
                    this.await_accepted_inspector(id, frames - 1, window, cx);
                } else {
                    this.accepted_focus = None;
                }
            }
        });
    }

    fn reconcile_pending_control(
        &mut self,
        view: &ClientView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pending) = &mut self.pending_control else {
            return false;
        };
        let mut changed = pending.reconcile(view);
        if self.selected == Some(pending.intent().id) {
            changed |= self.record_detail.observe_control(pending);
        }
        if !pending.is_finished() {
            return changed;
        }
        let pending = self.pending_control.take().expect("finished control");
        let error_owner = match pending.intent().kind {
            ControlKind::ApplyJobOptions => self.configuration.read(cx).control_error_owner(),
            ControlKind::SetJobQueue => {
                let owner = self.queues.update(cx, |queues, cx| {
                    queues.job_assignment_finished(&pending, cx)
                });
                self.queue_pending = self.queues.read(cx).operation_pending();
                owner
            }
            _ => None,
        };
        if let Some((error, _)) = control_result_presentation(&pending, error_owner, self.lang) {
            self.local_error = error.map(|text| {
                pending
                    .failure()
                    .cloned()
                    .map(PresentationError::Control)
                    .unwrap_or_else(|| PresentationError::Legacy(text))
            });
            self.notice_at = (pending.phase() == ControlPhase::Settled).then(Instant::now);
            self.control_notice = Some(pending.clone());
        }
        if self
            .source_change
            .as_mut()
            .and_then(|change| finish_source_edit(change, &pending))
            == Some(true)
        {
            self.source_change = None;
            self.source_job = None;
        }
        if self
            .settings
            .as_mut()
            .and_then(|editor| finish_settings_edit(editor, &pending))
            == Some(true)
        {
            self.settings = None;
            if self.navigation.showing(Subview::JobSettings) {
                self.back_subview(window, cx);
            }
        }
        true
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.add_with_mode(StartMode::Immediate, window, cx);
    }

    fn add_with_mode(
        &mut self,
        start_mode: StartMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picking_destination {
            return;
        }
        if self.retired_add.is_some() {
            self.local_error = Some(PresentationError::Message(
                "forms-gui-this-intention-already-has-a-retired-record-use-prepare-new",
            ));
            cx.notify();
            return;
        }
        if !self.view.connected
            || self
                .source_change
                .as_ref()
                .is_some_and(|change| change.pending_after.is_some())
            || self
                .settings
                .as_ref()
                .is_some_and(|editor| editor.pending_after.is_some())
            || self.add_pending()
            || self.batch_pending
            || self.queue_pending
            || self.configuration_pending
            || self.resources_pending
            || self.automations_pending
            || self.library_pending
        {
            return;
        }
        let url = self.url.read(cx).value().trim().to_string();
        if let Some(source) = liquid_protocol::browser_capture::public_collection(&url) {
            self.review_collection(source, window, cx);
            return;
        }
        let destination = self.active_destination().read(cx).value().to_string();
        if !url.is_empty()
            && destination.is_empty()
            && self.active_destination() == &self.destination
        {
            self.choose_destination(Some(start_mode), window, cx);
            return;
        }
        if url.is_empty() || destination.trim().is_empty() {
            let field = if url.is_empty() {
                &self.url
            } else {
                self.active_destination()
            };
            field.read(cx).focus_handle(cx).focus(window, cx);
            self.local_error = Some(PresentationError::Message(
                "forms-gui-enter-a-url-and-the-full-destination-file-path",
            ));
            cx.notify();
            return;
        }
        if url.len() > 16_384 || destination.len() > 32_768 {
            self.local_error = Some(PresentationError::Message(
                "forms-gui-the-url-or-path-exceeds-the-allowed-length",
            ));
            cx.notify();
            return;
        }
        let reference = self.expected_sha256.read(cx).value().to_string();
        let expected_sha256 = if reference.trim().is_empty() {
            None
        } else {
            match normalize_sha256(&reference) {
                Ok(reference) => Some(reference),
                Err(_) => {
                    self.local_error = Some(PresentationError::Message(
                        "forms-gui-the-sha-256-reference-must-contain-exactly-64-hexadecimal-characters",
                    ));
                    self.show_reference = true;
                    self.expected_sha256
                        .read(cx)
                        .focus_handle(cx)
                        .focus(window, cx);
                    cx.notify();
                    return;
                }
            }
        };
        let destination = PathBuf::from(destination);
        let policy = match self
            .queue_choice
            .as_ref()
            .filter(|q| q.inherit_policy || q.fields.is_some())
            .map(|q| Ok(q.effective_policy.clone()))
            .unwrap_or_else(|| self.policy.read(cx))
        {
            Ok(policy) => policy,
            Err(()) => {
                self.local_error = Some(PresentationError::Message(
                    "forms-gui-use-whole-numbers-1-64-jobs-streams-or-writers-per",
                ));
                self.show_policy = true;
                self.policy
                    .streams
                    .read(cx)
                    .focus_handle(cx)
                    .focus(window, cx);
                cx.notify();
                return;
            }
        };
        // Retries of the same draft retain their key, including a lost reply.
        let queue_options = self
            .queue_choice
            .as_ref()
            .map(|choice| choice.add_options(destination.clone(), policy.clone()));
        let submission = AddSubmission::for_draft(
            url,
            destination,
            expected_sha256,
            policy,
            start_mode,
            self.submission.as_ref(),
        )
        .with_queue(queue_options, self.submission.as_ref());
        let command = submission.command();
        self.submission = Some(submission);
        let after = self.issued_commands;
        self.local_error = self
            .send_command(command)
            .err()
            .map(PresentationError::Legacy);
        if self.local_error.is_none() {
            self.submission.as_mut().unwrap().pending_after = Some(after);
        }
        cx.notify();
    }

    fn add_pending(&self) -> bool {
        self.submission
            .as_ref()
            .is_some_and(|submission| submission.pending_after.is_some())
    }

    fn prepare_new_add(&mut self, cx: &mut Context<Self>) {
        if !release_retired_intention(&mut self.submission, &mut self.retired_add) {
            return;
        }
        self.local_error = None;
        cx.notify();
    }
    fn open_receipt(
        &mut self,
        receipt: RetiredRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.library
            .update(cx, |view, cx| view.show_receipt(receipt, window, cx));
        self.visit_section(Section::Library, window, cx);
    }
    fn selected_job(&self) -> Option<&Job> {
        // Keep the selection for a return to the page, but never offer or
        // route controls for a hidden HTTP row from the filtered list.
        if !self.show_inspector && catalog_selected_elsewhere(self.catalog.page(), self.selected) {
            return None;
        }
        self.catalog_job(self.selected)
    }

    fn catalog_job(&self, id: Option<Uuid>) -> Option<&Job> {
        select_catalog_job(
            self.pending_control.as_ref(),
            &self.record_detail,
            &self.view.snapshot,
            self.catalog.page(),
            id,
        )
    }

    fn send_catalog_command(&mut self, command: Command) {
        if let Err(error) = self.send_command(command) {
            self.catalog.failed_send(error);
        }
    }

    fn catalog_dirty(&self, cx: &App) -> bool {
        catalog_query_dirty(
            self.catalog.query(),
            &self.catalog_filter,
            self.catalog_queue,
            self.catalog_search.read(cx).value().as_ref(),
        )
    }

    fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.catalog_follow.clear_search = true;
        if self.view.connected
            && let Some(command) = self
                .catalog_follow
                .clear_read(&mut self.catalog, self.issued_commands)
        {
            self.send_catalog_command(command);
        }
        cx.notify();
    }

    fn apply_catalog_query(&mut self, cx: &mut Context<Self>) {
        self.catalog_follow.clear_search = false;
        if !self.view.connected {
            return;
        }
        let query = JobQuery {
            filter: self.catalog_filter.clone(),
            search: self.catalog_search.read(cx).value().to_string(),
            queue_id: self.catalog_queue,
            ..Default::default()
        };
        if let Some(command) = self.catalog.apply_query(query, self.issued_commands) {
            self.send_catalog_command(command);
        }
        cx.notify();
    }

    fn refresh_catalog(&mut self, cx: &mut Context<Self>) {
        self.history.invalidate();
        if !self.view.connected {
            return;
        }
        if let Some(command) = self.catalog.refresh(self.issued_commands) {
            self.send_catalog_command(command);
        }
        cx.notify();
    }

    fn apply_catalog_scope(&mut self, cx: &mut Context<Self>) {
        if !self.view.connected {
            return;
        }
        // Changing a filter does not silently submit edited search text.
        let query = JobQuery {
            filter: self.catalog_filter.clone(),
            search: self.catalog.query().search.clone(),
            queue_id: self.catalog_queue,
            ..Default::default()
        };
        if let Some(command) = self.catalog.apply_query(query, self.issued_commands) {
            self.send_catalog_command(command);
        }
        cx.notify();
    }

    fn navigate_catalog(&mut self, direction: PageDirection, cx: &mut Context<Self>) {
        if !self.view.connected || self.catalog_dirty(cx) {
            return;
        }
        if let Some(command) = self.catalog.navigate(direction, self.issued_commands) {
            self.send_catalog_command(command);
        }
        cx.notify();
    }

    fn request_inspection(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected else {
            return;
        };
        if !inspection_allowed(self.pending_control.as_ref(), id) || self.record_detail.pending() {
            return;
        }
        self.record_detail.begin(id, self.issued_commands);
        if let Err(error) = self.send_command(Command::Inspect { id }) {
            self.record_detail.failed_send(error);
        }
        cx.notify();
    }

    fn request_control_inspection(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self
            .pending_control
            .as_ref()
            .filter(|pending| pending.allows_inspection())
            .map(|pending| pending.intent().id)
        else {
            return;
        };
        if self.record_detail.pending() {
            return;
        }
        if self.selected == Some(id) {
            self.request_inspection(cx);
        } else {
            self.local_error = self
                .send_command(Command::Inspect { id })
                .err()
                .map(PresentationError::Legacy);
            cx.notify();
        }
    }

    fn remember_focus(&mut self, window: &Window, cx: &App) {
        let slot = self.navigation.focus_slot();
        if let Some(focused) = window.focused(cx)
            && focused != self.route_focus[slot]
            && self.route_focus[slot].contains(&focused, window)
        {
            self.saved_focus[slot] = Some(focused.downgrade());
        }
    }

    fn focus_section(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.focus_restore_pending {
            return;
        }
        self.focus_restore_pending = true;
        let slot = self.navigation.focus_slot();
        cx.on_next_frame(window, move |this, window, cx| {
            this.focus_restore_pending = false;
            if this
                .accepted_focus
                .as_ref()
                .is_some_and(|(id, _)| this.accepted_panel_visible(*id, window))
            {
                // The receipt's own short-lived callback or focus-lost handler
                // will choose the panel after it has joined the dispatch tree.
                return;
            }
            let target = this.saved_focus[slot]
                .as_ref()
                .and_then(WeakFocusHandle::upgrade);
            let candidate = match &target {
                None => FocusCandidate::Missing,
                Some(target) if this.route_focus[slot].contains(target, window) => {
                    FocusCandidate::Visible
                }
                Some(_) => FocusCandidate::Hidden,
            };
            match focus_decision(
                slot,
                this.navigation.focus_slot(),
                this.root_focus.contains(&this.route_focus[slot], window),
                candidate,
            ) {
                FocusDecision::WaitForFrame => {
                    // on_next_frame can run before the requested view is painted.
                    // One coalesced callback waits for its actual dispatch tree.
                    this.focus_section(window, cx);
                }
                FocusDecision::Restore => {
                    if let Some(target) = target {
                        target.focus(window, cx);
                        if target == this.browser_card_focus {
                            window.focus_next(cx);
                        }
                    }
                }
                FocusDecision::Fallback => this.focus_fallback(window, cx),
            }
        });
    }

    fn focus_fallback(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let slot = self.navigation.focus_slot();
        let target = if self.navigation.showing(Subview::Configuration) {
            self.configuration.read(cx).focus_target()
        } else if self.navigation.showing(Subview::Resources) {
            self.resources.read(cx).focus_target()
        } else if self.navigation.showing(Subview::JobSettings) {
            self.route_focus[slot].clone()
        } else {
            match self.navigation.section {
                Section::Links => self.links.read(cx).focus_target(cx),
                Section::Queues => self.queues.read(cx).focus_target(),
                Section::Downloads
                    if self.show_inspector && window.viewport_size().width < px(980.) =>
                {
                    self.inspector_focus.clone()
                }
                Section::Downloads => self.list_focus.clone(),
                Section::Settings => self.route_focus[slot].clone(),
                Section::Library => self.library.read(cx).focus_target(),
                Section::Automations => self.automations.read(cx).focus_target(),
            }
        };
        if self.route_focus[slot].contains(&target, window) {
            target.focus(window, cx);
        } else {
            self.route_focus[slot].focus(window, cx);
        }
        let needs_first_control = self.navigation.showing(Subview::ProfileTools)
            || self.navigation.showing(Subview::BrowserIntegration)
            || (self.navigation.home()
                && matches!(
                    self.navigation.section,
                    Section::Settings | Section::Queues | Section::Automations
                ));
        if needs_first_control {
            // Focus the first control when a new route only has a panel as
            // its initial target. Returning to a saved control takes the
            // separate restore path above and preserves the user's place.
            window.focus_next(cx);
        }
    }

    fn open_subview(&mut self, view: Subview, window: &mut Window, cx: &mut Context<Self>) {
        if self.navigation.showing(Subview::ProfileTools) && view != Subview::ProfileTools {
            self.tools.leave();
        }
        self.accepted_focus = None;
        self.remember_focus(window, cx);
        self.navigation.open(view);
        if view == Subview::ProfileTools {
            self.history.invalidate();
            self.tools.activate();
        }
        self.focus_section(window, cx);
    }

    fn back_subview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.navigation.showing(Subview::ProfileTools) {
            self.tools.leave();
        }
        self.accepted_focus = None;
        self.remember_focus(window, cx);
        self.navigation.back();
        self.focus_section(window, cx);
    }

    fn visit_section(&mut self, section: Section, window: &mut Window, cx: &mut Context<Self>) {
        if self.navigation.showing(Subview::ProfileTools) {
            self.tools.leave();
        }
        self.accepted_focus = None;
        self.remember_focus(window, cx);
        self.navigation.visit(section);
        self.automations.update(cx, |view, cx| {
            view.set_active(section == Section::Automations, cx);
            if section == Section::Automations {
                view.open(cx);
            }
        });
        if section == Section::Library {
            self.library.update(cx, |view, cx| view.open(cx));
        }
        self.focus_section(window, cx);
        cx.notify();
    }

    fn open_profiles(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.controls_ready() {
            return;
        }
        self.open_subview(Subview::Configuration, window, cx);
        self.configuration
            .update(cx, |view, cx| view.profiles(window, cx));
        cx.notify();
    }

    fn open_queues(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.visit_section(Section::Queues, window, cx);
    }
    fn choose_add_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.controls_ready() {
            return;
        }
        self.visit_section(Section::Queues, window, cx);
        let previous = self.queue_choice.clone();
        self.queues.update(cx, |queues, cx| {
            queues.choose_for_add(previous.as_ref(), window, cx)
        });
        cx.notify();
    }
    fn choose_job_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.controls_ready() {
            return;
        }
        let Some(job) = self
            .selected_job()
            .filter(|job| queues::can_assign(job))
            .cloned()
        else {
            return;
        };
        self.visit_section(Section::Queues, window, cx);
        self.queues
            .update(cx, |queues, cx| queues.choose_for_job(&job, window, cx));
        cx.notify();
    }

    fn choose_destination(
        &mut self,
        after_save: Option<StartMode>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picking_destination {
            return;
        }
        let url = self.url.read(cx).value().trim().to_owned();
        if self.destination.read(cx).value().is_empty()
            && liquid_protocol::browser_capture::remote_filename_hint(&url)
        {
            use liquid_protocol::providers::{ProviderFamily, ProviderRequest, ProviderSource};
            let mut worker = liquid_protocol::tool_worker::ToolWorker::new(self.profile.clone());
            if worker
                .submit_when_ready(
                    Command::Provider(ProviderRequest::Resolve {
                        source: ProviderSource {
                            family: ProviderFamily::Direct,
                            url: url.clone(),
                            account: None,
                        },
                    }),
                    self.view.connected,
                )
                .is_ok()
            {
                self.filename_lookup = Some(FilenameLookup {
                    source: url,
                    after_save,
                    worker,
                });
                self.picking_destination = true;
                cx.notify();
                return;
            }
        }
        self.prompt_destination(
            liquid_protocol::browser_capture::suggested_filename(&url),
            after_save,
            window,
            cx,
        );
    }

    fn finish_filename_lookup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(result) = self
            .filename_lookup
            .as_mut()
            .and_then(|pending| pending.worker.take_result())
        else {
            return;
        };
        self.picking_destination = false;
        let Some(FilenameLookup {
            source, after_save, ..
        }) = self.filename_lookup.take()
        else {
            return;
        };
        cx.notify();
        // A late result must not open a dialog for a different link or draft.
        if !self.compact_form_open
            || !self.navigation.home()
            || self.navigation.section != Section::Downloads
            || self.url.read(cx).value().trim() != source
            || !self.destination.read(cx).value().is_empty()
            || self.active_destination() != &self.destination
        {
            return;
        }
        let hint = match result {
            Ok(liquid_protocol::Reply::Provider(
                liquid_protocol::providers::ProviderReply::Resolution { mut items },
            )) if items.len() == 1 => items
                .pop()
                .map(|item| item.name)
                .filter(|name| liquid_protocol::browser_capture::valid_filename(name)),
            Ok(liquid_protocol::Reply::Error(problem))
                if problem.code == "mega_link" || problem.code == "mega_file_required" =>
            {
                self.local_error = Some(ControlFailure::from_problem(problem, false).into());
                return;
            }
            _ => None,
        };
        self.prompt_destination(hint, after_save, window, cx);
    }

    fn prompt_destination(
        &mut self,
        hint: Option<String>,
        after_save: Option<StartMode>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = self.url.read(cx).value();
        let draft = PathBuf::from(self.destination.read(cx).value().to_string());
        let fallback = crate::path_field::home();
        let directory = draft
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(&fallback);
        let suggested = draft
            .file_name()
            .and_then(|name| name.to_str())
            .or(hint.as_deref());
        let response = cx.prompt_for_new_path(directory, suggested);
        self.picking_destination = true;
        self._picker = Some(cx.spawn_in(window, async move |this, cx| {
            let result = response.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.picking_destination = false;
                match result {
                    Ok(Ok(Some(_)))
                        if !this.compact_form_open
                            || !this.navigation.home()
                            || this.navigation.section != Section::Downloads
                            || this.active_destination() != &this.destination
                            || this.url.read(cx).value() != source
                            || std::path::Path::new(this.destination.read(cx).value().as_ref())
                                != draft =>
                    {
                        // Preserve edits made while the native dialog was open.
                    }
                    Ok(Ok(Some(path))) if crate::path_field::valid_selection(&path).is_some() => {
                        this.destination.update(cx, |input, cx| {
                            input.set_value(path.display().to_string(), window, cx);
                        });
                        this.local_error = None;
                        // "Choose" only edits the destination. A pending Download
                        // or Hold action re-enters normal form validation once.
                        if let Some(mode) = after_save {
                            this.add_with_mode(mode, window, cx);
                        }
                    }
                    Ok(Ok(None)) => (),
                    _ => {
                        this.local_error = Some(PresentationError::Message(
                            "forms-gui-could-not-open-the-file-picker-enter-the-path-in",
                        ))
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
    fn open_transfer_defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.controls_ready() {
            return;
        }
        self.open_subview(Subview::Configuration, window, cx);
        self.configuration
            .update(cx, |view, cx| view.defaults(window, cx));
        cx.notify();
    }
    fn open_job_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.controls_ready() {
            return;
        }
        let Some(job) = self
            .selected_job()
            .filter(|j| can_edit_policy(j) || j.state == JobState::Queued)
            .cloned()
        else {
            return;
        };
        self.open_subview(Subview::Configuration, window, cx);
        self.configuration
            .update(cx, |view, cx| view.job(&job, window, cx));
        cx.notify();
    }

    fn drop_route_occupied(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // This is local input: a disconnected daemon or a running transfer need not
        // prevent capture. An editor, frozen intention or pending operation does.
        !self.navigation.home()
            || window.has_active_dialog(cx)
            || window.has_active_sheet(cx)
            || self.picking_destination
            || self.submission.is_some()
            || self
                .settings
                .as_ref()
                .is_some_and(|editor| editor.pending_after.is_some())
            || self
                .source_change
                .as_ref()
                .is_some_and(|change| change.pending_after.is_some())
            || self.pending_control.is_some()
            || self.batch_pending
            || self.queue_pending
            || self.library_pending
            || self.configuration_pending
            || self.resources_pending
            || self.automations_pending
            || self.selection.waiting()
            || self.profile_control.read(cx).protects_drop()
            || match self.navigation.section {
                Section::Downloads => {
                    self.selection.reviewing()
                        || self.confirm_cancel
                        || self.confirm_retry.is_some()
                        || self.source_change.is_some()
                        || self.catalog_queue_open
                        || self.catalog_filter_open
                }
                Section::Queues => self.queues.read(cx).protects_drop(),
                Section::Automations => self.automations.read(cx).protects_drop(),
                Section::Library => !self.library.read(cx).can_show_receipt(),
                Section::Settings | Section::Links => false,
            }
    }

    fn drop_external_links(
        &mut self,
        offer: &ExternalLinkDrop,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let route_occupied = self.drop_route_occupied(window, cx);
        match self.links.update(cx, |links, cx| {
            links.prepare_external_links(offer, route_occupied, window, cx)
        }) {
            Ok(()) => {
                // The platform reports COPY only for a drop that actually entered
                // the editable capture; acknowledgement is not a batch submission.
                window.prevent_default();
                self.drop_issue = None;
                self.visit_section(Section::Links, window, cx);
                self.saved_focus[self.navigation.focus_slot()] =
                    Some(self.links.read(cx).focus_target(cx).downgrade());
                self.focus_section(window, cx);
            }
            Err(issue) => self.drop_issue = Some(issue),
        }
        cx.notify();
    }

    fn drop_link_files(
        &mut self,
        paths: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The status below describes this offer, not a previous link drop.
        self.drop_issue = None;
        if self.drop_route_occupied(window, cx) {
            self.local_error = Some(PresentationError::Message(
                "forms-gui-finish-the-operation-or-close-its-editor-before-importing-files",
            ));
            cx.notify();
            return;
        }
        let accepted = self.links.update(cx, |links, cx| {
            links.import_paths(paths.paths(), window, cx)
        });
        if accepted {
            // For a completed external-file offer this acknowledges handoff
            // to the bounded import worker, not completion of the file read.
            window.prevent_default();
            self.visit_section(Section::Links, window, cx);
            self.local_error = None;
        } else {
            self.local_error = Some(PresentationError::Message(
                "forms-gui-the-drop-was-not-loaded-check-the-message-in-links",
            ));
        }
        cx.notify();
    }

    fn select(&mut self, id: Uuid, inspect: bool, cx: &mut Context<Self>) {
        if self
            .source_change
            .as_ref()
            .is_some_and(|change| change.pending_after.is_some())
        {
            return;
        }
        self.source_change = None;
        self.selected = Some(id);
        self.show_inspector = inspect;
        self.inspector_tab = InspectorTab::Overview;
        self.confirm_cancel = false;
        self.confirm_retry = None;
        if inspect {
            self.request_inspection(cx);
        } else {
            self.record_detail.clear();
        }
        cx.notify();
    }

    fn move_selection(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self
            .source_change
            .as_ref()
            .is_some_and(|change| change.pending_after.is_some())
        {
            return;
        }
        self.source_change = None;
        let Some((index, id)) = catalog_move_selection(self.catalog.page(), self.selected, forward)
        else {
            return;
        };
        self.select(id, self.show_inspector, cx);
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = self
            .selected_job()
            .filter(|job| self.controls_ready() && can_cancel(job))
        {
            self.local_error = self
                .send_command(Command::Cancel {
                    id: job.id,
                    expected_revision: Some(job.revision),
                })
                .err()
                .map(PresentationError::Legacy);
        }
        self.confirm_cancel = false;
        cx.notify();
    }

    fn request_cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_job().is_some_and(can_cancel) && self.controls_ready() {
            self.confirm_cancel = true;
            self.confirm_retry = None;
            self.inspector_tab = InspectorTab::Overview;
            self.show_inspector = true;
            self.inspector_focus.focus(window, cx);
            cx.notify();
        }
    }

    fn send_simple_control(&mut self, command: Command, cx: &mut Context<Self>) {
        self.local_error = self
            .send_command(command)
            .err()
            .map(PresentationError::Legacy);
        self.confirm_cancel = false;
        self.confirm_retry = None;
        cx.notify();
    }

    fn pause(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = self
            .selected_job()
            .filter(|job| self.controls_ready() && can_pause(job))
        {
            self.send_simple_control(
                Command::Pause {
                    id: job.id,
                    expected_revision: Some(job.revision),
                },
                cx,
            );
        }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = self
            .selected_job()
            .filter(|job| self.controls_ready() && can_start(job))
        {
            self.send_simple_control(
                Command::Start {
                    id: job.id,
                    expected_revision: Some(job.revision),
                },
                cx,
            );
        }
    }

    fn resume(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = self
            .selected_job()
            .filter(|job| self.controls_ready() && can_resume(job))
        {
            self.send_simple_control(
                Command::Resume {
                    id: job.id,
                    expected_revision: Some(job.revision),
                },
                cx,
            );
        }
    }

    fn request_retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(job) = self
            .selected_job()
            .filter(|job| self.controls_ready() && can_retry(job))
        {
            self.confirm_retry = Some(RetryConfirmation {
                id: job.id,
                revision: job.revision,
                name: job.name.clone(),
                received: job.received,
                durable_bytes: job.durable_bytes,
            });
            self.confirm_cancel = false;
            self.inspector_tab = InspectorTab::Overview;
            self.show_inspector = true;
            self.inspector_focus.focus(window, cx);
            cx.notify();
        }
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        let Some(confirmation) = self.confirm_retry.take() else {
            return;
        };
        if let Some(command) = self
            .selected_job()
            .filter(|_| self.controls_ready())
            .and_then(|job| confirmation.command_for(job))
        {
            self.local_error = self
                .send_command(command)
                .err()
                .map(PresentationError::Legacy);
        } else {
            self.local_error = Some(dtext(self.lang, "downloads-gui-retry-stale").into());
        }
        cx.notify();
    }

    fn controls_ready(&self) -> bool {
        self.view.snapshot_current()
            && !self.view.snapshot.catalog.recovering
            && !self.batch_pending
            && !self.queue_pending
            && !self.configuration_pending
            && !self.resources_pending
            && !self.automations_pending
            && !self.library_pending
            && !self.record_detail.pending()
            && !(self.record_detail.uncertain()
                && self
                    .selected
                    .is_some_and(|id| self.record_detail.job(id).is_some()))
            && self.record_detail.error().is_none()
            && !self.add_pending()
            && self.pending_control.is_none()
            && !self.selection.waiting()
            && self
                .source_change
                .as_ref()
                .is_none_or(|change| change.pending_after.is_none())
            && self
                .settings
                .as_ref()
                .is_none_or(|editor| editor.pending_after.is_none())
    }

    fn send_command(&mut self, command: Command) -> Result<(), String> {
        let reconciling = match &command {
            Command::GetProfileControl => self.view.connected,
            Command::GetSchedule => self.view.connected,
            Command::Inspect { id } => self
                .pending_control
                .as_ref()
                .is_some_and(|pending| pending.allows_inspection() && pending.intent().id == *id),
            _ => false,
        };
        let control = PendingControl::new(&command, self.issued_commands);
        if !reconciling
            && (self.batch_pending
                || self.queue_pending
                || self.configuration_pending
                || self.resources_pending
                || self.automations_pending
                || self.library_pending
                || (self.selection.waiting()
                    && (control.is_some() || matches!(command, Command::ControlSelection { .. })))
                || (control.is_some() && self.pending_control.is_some()))
        {
            return Err(dtext(self.lang, "downloads-gui-operation-busy"));
        }
        self.worker.send(command)?;
        if let Some(control) = control {
            if self.selected == Some(control.intent().id) {
                self.record_detail.select_id(control.intent().id);
            }
            self.pending_control = Some(control);
            self.control_notice = None;
            self.notice_at = None;
        }
        self.issued_commands = self.issued_commands.wrapping_add(1);
        Ok(())
    }

    fn inspect_package_origin(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if self.selected != Some(id) || !self.view.connected {
            return;
        }
        let req = Uuid::new_v4();
        match self.send_command(Command::InspectBatchOrigin {
            request_id: req,
            id,
        }) {
            Ok(()) => self.origin_query = Some((req, id, self.issued_commands)),
            Err(e) => self.local_error = Some(e.into()),
        }
        cx.notify();
    }

    fn open_limits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.view.snapshot_current() && !self.controls_ready() {
            return;
        }
        self.open_subview(Subview::Resources, window, cx);
        self.resources.update(cx, |view, cx| view.open(window, cx));
        self.local_error = None;
        cx.notify();
    }

    fn open_policy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.resume_job_settings(window, cx) {
            return;
        }
        let Some(job) = self
            .selected_job()
            .filter(|job| self.controls_ready() && can_edit_policy(job))
            .cloned()
        else {
            return;
        };
        let draft = PolicyDraft::new(&job.policy, window, cx);
        draft.streams.read(cx).focus_handle(cx).focus(window, cx);
        self.settings = Some(SettingsEditor {
            kind: SettingsKind::Policy(draft),
            revision: job.revision,
            job: Some((job.id, job.name)),
            pending_after: None,
        });
        self.open_subview(Subview::JobSettings, window, cx);
        self.local_error = None;
        cx.notify();
    }

    fn open_mirrors(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.resume_job_settings(window, cx) {
            return;
        }
        let Some(job) = self
            .selected_job()
            .filter(|job| {
                self.controls_ready()
                    && can_edit_mirrors(job)
                    && (job.expected_sha256.is_some() || !job.mirror_origins.is_empty())
            })
            .cloned()
        else {
            return;
        };
        let inputs: Vec<_> = (0..4)
            .map(|_| options::input(String::new(), window, cx))
            .collect();
        inputs[0].read(cx).focus_handle(cx).focus(window, cx);
        self.settings = Some(SettingsEditor {
            kind: SettingsKind::Mirrors {
                inputs,
                reviewing: false,
            },
            revision: job.revision,
            job: Some((job.id, job.name)),
            pending_after: None,
        });
        self.open_subview(Subview::JobSettings, window, cx);
        self.local_error = None;
        cx.notify();
    }

    fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .settings
            .as_ref()
            .is_some_and(|editor| editor.pending_after.is_some())
        {
            return;
        }
        self.back_subview(window, cx);
        cx.notify();
    }

    fn resume_job_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.settings.is_none() {
            return false;
        }
        self.open_subview(Subview::JobSettings, window, cx);
        self.root_focus.focus(window, cx);
        self.local_error = Some(PresentationError::Message(
            "forms-gui-the-pending-contextual-edit-was-resumed-save-or-explicitly-discard",
        ));
        cx.notify();
        true
    }

    fn discard_job_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .settings
            .as_ref()
            .is_some_and(|editor| editor.pending_after.is_some())
        {
            return;
        }
        self.settings = None;
        self.local_error = None;
        self.back_subview(window, cx);
        cx.notify();
    }

    fn save_settings(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = &self.settings else {
            return;
        };
        if editor.pending_after.is_some() || !self.view.connected {
            return;
        }
        let current = editor
            .job
            .as_ref()
            .and_then(|(id, _)| self.catalog_job(Some(*id)));
        let stale =
            match &editor.kind {
                SettingsKind::Policy(_) => current
                    .is_none_or(|job| job.revision != editor.revision || !can_edit_policy(job)),
                SettingsKind::Mirrors { .. } => current
                    .is_none_or(|job| job.revision != editor.revision || !can_edit_mirrors(job)),
            };
        if stale {
            self.local_error = Some(PresentationError::Message(
                "forms-gui-the-state-changed-your-draft-is-kept-reopen-these-options",
            ));
            cx.notify();
            return;
        }
        let command = match &editor.kind {
            SettingsKind::Policy(draft) => draft.read(cx).map(|policy| Command::SetPolicy {
                id: editor.job.as_ref().unwrap().0,
                policy,
                expected_revision: Some(editor.revision),
            }),
            SettingsKind::Mirrors { inputs, reviewing } => {
                let urls: Vec<String> = inputs
                    .iter()
                    .map(|input| input.read(cx).value().trim().to_owned())
                    .filter(|url| !url.is_empty())
                    .collect();
                if urls
                    .iter()
                    .any(|url| url.len() > 16_384 || url.chars().any(char::is_control))
                {
                    self.local_error = Some(PresentationError::Message(
                        "forms-gui-each-alternative-must-be-a-single-line-http-https-link",
                    ));
                    cx.notify();
                    return;
                }
                if !*reviewing {
                    if let Some(SettingsEditor {
                        kind: SettingsKind::Mirrors { reviewing, .. },
                        ..
                    }) = &mut self.settings
                    {
                        *reviewing = true;
                    }
                    self.local_error = None;
                    cx.notify();
                    return;
                }
                Ok(Command::SetMirrors {
                    id: editor.job.as_ref().unwrap().0,
                    urls,
                    expected_revision: Some(editor.revision),
                })
            }
        };
        let command = match command {
            Ok(command) => command,
            Err(()) => {
                self.local_error = Some(PresentationError::Message(
                    "forms-gui-use-whole-numbers-1-64-jobs-streams-or-writers-per",
                ));
                cx.notify();
                return;
            }
        };
        let after = self.issued_commands;
        match self.send_command(command) {
            Ok(()) => {
                if let Some(editor) = &mut self.settings {
                    editor.pending_after = Some(after);
                }
                self.local_error = None;
            }
            Err(error) => self.local_error = Some(error.into()),
        }
        cx.notify();
    }

    fn policy_fields(
        &self,
        draft: &PolicyDraft,
        editing: bool,
        waiting: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let prefix = if editing { "edit-policy" } else { "new-policy" };
        let mut modes = div().flex().flex_wrap().gap_2();
        for mode in [
            TransferMode::Auto,
            TransferMode::Sequential,
            TransferMode::Manual,
        ] {
            modes = modes.child(
                Button::new(SharedString::from(format!("{prefix}-{mode:?}")))
                    .label(options::mode_label(mode, self.lang))
                    .map(|button| choice(button, mode == draft.mode))
                    .disabled(waiting)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if editing {
                            if let Some(SettingsEditor {
                                kind: SettingsKind::Policy(draft),
                                pending_after: None,
                                ..
                            }) = &mut this.settings
                            {
                                draft.mode = mode;
                            }
                        } else {
                            this.policy.mode = mode;
                        }
                        cx.notify();
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(modes)
            .child(option_input(
                if editing {
                    "edit-policy-streams"
                } else {
                    "new-policy-streams"
                },
                ftext(self.lang, "forms-gui-stream-ceiling-1-64"),
                &draft.streams,
                waiting,
            ))
            .child(option_input(
                if editing {
                    "edit-policy-rate"
                } else {
                    "new-policy-rate"
                },
                ftext(
                    self.lang,
                    "forms-gui-payload-cap-bytes-s-empty-or-0-for-no-limit",
                ),
                &draft.rate,
                waiting,
            ))
            .child(accessible_note(
                if editing {
                    "edit-policy-help"
                } else {
                    "new-policy-help"
                },
                ftext(
                    self.lang,
                    "forms-gui-automatic-starts-with-one-stream-and-retains-increases-only-after",
                ),
            ))
            .into_any_element()
    }

    fn settings_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(editor) = &self.settings else {
            return div().into_any_element();
        };
        let waiting = editor.pending_after.is_some();
        let title = match &editor.kind {
            SettingsKind::Policy(_) => ftext(self.lang, "forms-gui-transfer-options"),
            SettingsKind::Mirrors { .. } => ftext(self.lang, "forms-gui-alternative-origins"),
        };
        let mut form = div()
            .id("settings-editor")
            .role(Role::Region)
            .aria_label(title.clone())
            .key_context("LiquidSettingsEditor")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .p_5()
            .gap_4()
            .overflow_y_scroll()
            .child(
                div()
                    .id("settings-title")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(title.clone())
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            );
        if let Some((id, name)) = &editor.job {
            form = form.child(detail(
                "settings-job",
                Role::Label,
                ftext(self.lang, "forms-gui-download-2"),
                name.clone(),
                color(TEXT),
            ));
            form = form.child(detail(
                "settings-job-id",
                Role::Label,
                "UUID",
                id.to_string(),
                color(TEXT_SECONDARY),
            ));
        }
        match &editor.kind {
            SettingsKind::Policy(draft) => {
                form = form.child(self.policy_fields(draft, true, waiting, cx))
            }
            SettingsKind::Mirrors { inputs, reviewing } => {
                form = form.child(accessible_note(
                    "mirrors-help",
                    ftext(
                        self.lang,
                        "forms-gui-replace-the-entire-list-with-up-to-four-links-existing",
                    ),
                ));
                if *reviewing {
                    let count = inputs
                        .iter()
                        .filter(|input| !input.read(cx).value().trim().is_empty())
                        .count();
                    form = form
                        .child(detail(
                            "mirrors-review-count",
                            Role::Label,
                            ftext(self.lang, "forms-gui-alternatives-to-save"),
                            count.to_string(),
                            color(TEXT),
                        ))
                        .child(accessible_note(
                            "mirrors-consequence",
                            ftext(
                                self.lang,
                                "forms-gui-saving-does-not-start-a-download-if-the-network-fails",
                            ),
                        ))
                        .child(
                            Button::new("edit-mirrors-again")
                                .ghost()
                                .label(ftext(self.lang, "forms-gui-edit-links"))
                                .disabled(waiting)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if let Some(SettingsEditor {
                                        kind: SettingsKind::Mirrors { inputs, reviewing },
                                        pending_after: None,
                                        ..
                                    }) = &mut this.settings
                                    {
                                        *reviewing = false;
                                        inputs[0].read(cx).focus_handle(cx).focus(window, cx);
                                    }
                                    cx.notify();
                                })),
                        );
                } else {
                    for (index, input) in inputs.iter().enumerate() {
                        let id = [
                            "mirror-url-1",
                            "mirror-url-2",
                            "mirror-url-3",
                            "mirror-url-4",
                        ][index];
                        let label = fformat(
                            self.lang,
                            "forms-gui-alternative-number",
                            &[(
                                "number",
                                Arg::Number(
                                    u16::try_from(index + 1).expect("at most four mirror fields"),
                                ),
                            )],
                        );
                        form = form.child(option_input(id, label, input, waiting));
                    }
                }
            }
        }
        let reviewing_mirrors = matches!(
            editor.kind,
            SettingsKind::Mirrors {
                reviewing: true,
                ..
            }
        );
        let editing_mirrors = matches!(
            editor.kind,
            SettingsKind::Mirrors {
                reviewing: false,
                ..
            }
        );
        form.child(
            div()
                .flex()
                .flex_wrap()
                .gap_3()
                .child(
                    Button::new("save-settings")
                        .primary()
                        .label(if waiting {
                            ftext(self.lang, "forms-gui-waiting-for-confirmation")
                        } else if editing_mirrors {
                            ftext(self.lang, "forms-gui-review-alternatives")
                        } else if reviewing_mirrors {
                            ftext(self.lang, "forms-gui-confirm-alternatives")
                        } else {
                            ftext(self.lang, "forms-gui-save-changes")
                        })
                        .disabled(waiting || !self.view.connected)
                        .on_click(cx.listener(|this, _, _, cx| this.save_settings(cx))),
                )
                .child(
                    Button::new("close-settings")
                        .ghost()
                        .label(ftext(self.lang, "forms-gui-back-keep-edit"))
                        .disabled(waiting)
                        .on_click(
                            cx.listener(|this, _, window, cx| this.close_settings(window, cx)),
                        ),
                )
                .child(
                    Button::new("discard-job-settings")
                        .ghost()
                        .label(ftext(self.lang, "forms-gui-discard-local-edit"))
                        .disabled(waiting)
                        .on_click(
                            cx.listener(|this, _, window, cx| {
                                this.discard_job_settings(window, cx)
                            }),
                        ),
                ),
        )
        .into_any_element()
    }

    fn request_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = self
            .selected_job()
            .filter(|job| self.controls_ready() && can_retry(job))
        else {
            return;
        };
        let change = SourceChange::new(job);
        if self.source_job != Some(change.id) {
            self.source_url
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.source_job = Some(change.id);
        self.source_change = Some(change);
        self.confirm_cancel = false;
        self.confirm_retry = None;
        self.local_error = None;
        self.inspector_tab = InspectorTab::Overview;
        self.show_inspector = true;
        self.source_url.read(cx).focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    fn review_source(&mut self, renew: bool, cx: &mut Context<Self>) {
        let Some(change) = &self.source_change else {
            return;
        };
        if change.reviewing || change.pending_after.is_some() {
            return;
        }
        let new_url = self.source_url.read(cx).value().trim().to_owned();
        if new_url.is_empty() || new_url.len() > 16_384 || new_url.chars().any(char::is_control) {
            self.local_error = Some(PresentationError::Message(
                "forms-gui-enter-an-http-https-link-on-one-line-up-to",
            ));
            cx.notify();
            return;
        }
        if let Some(job) = self.catalog_job(Some(change.id)).filter(|job| {
            if renew {
                can_resume(job)
            } else {
                can_retry(job)
            }
        }) {
            let mut reviewed = SourceChange::new(job);
            reviewed.new_url = new_url;
            reviewed.renew = renew;
            reviewed.reviewing = true;
            self.source_change = Some(reviewed);
            self.local_error = None;
        } else {
            self.local_error = Some(PresentationError::Message(
                "forms-gui-the-job-must-be-paused-interrupted-failed-or-cancelled-review",
            ));
        }
        cx.notify();
    }

    fn replace_source(&mut self, cx: &mut Context<Self>) {
        let Some(change) = &self.source_change else {
            return;
        };
        if !self.view.connected || self.pending_control.is_some() {
            return;
        }
        let Some(command) = self
            .catalog_job(Some(change.id))
            .and_then(|job| change.command_for(job))
        else {
            if let Some(change) = &mut self.source_change {
                change.reviewing = false;
            }
            self.local_error = Some(PresentationError::Message(
                "forms-gui-the-job-changed-review-its-state-and-confirm-the-link",
            ));
            cx.notify();
            return;
        };
        let after = self.issued_commands;
        self.local_error = self
            .send_command(command)
            .err()
            .map(PresentationError::Legacy);
        if let Some(change) = &mut self.source_change {
            if self.local_error.is_none() {
                change.pending_after = Some(after);
            } else {
                change.reviewing = false;
            }
        }
        cx.notify();
    }

    fn source_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(change) = &mut self.source_change else {
            return;
        };
        if change.pending_after.is_some() {
            return;
        }
        if change.reviewing {
            change.reviewing = false;
            self.source_url.read(cx).focus_handle(cx).focus(window, cx);
        } else {
            self.source_change = None;
            self.inspector_focus.focus(window, cx);
        }
        self.local_error = None;
        cx.notify();
    }

    fn job_actions(
        &self,
        job: &Job,
        scope: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        div()
            .id(SharedString::from(format!("{scope}-actions")))
            .role(Role::Group)
            .aria_label(dfmt(
                self.lang,
                "downloads-gui-actions-aria",
                &[("name", Arg::Message(&liquid_i18n::display_value(&job.name)))],
            ))
            .flex()
            .flex_wrap()
            .gap_2()
            .when(can_start(job), |this| {
                this.child(
                    Button::new(SharedString::from(format!("{scope}-start")))
                        .icon(Glyph::Play)
                        .primary()
                        .label(liquid_i18n::control_kind(
                            display_locale(self.lang),
                            ControlKind::Start,
                        ))
                        .disabled(!self.controls_ready())
                        .on_click(cx.listener(|this, _, _, cx| this.start(cx))),
                )
            })
            .when(can_pause(job), |this| {
                this.child(
                    Button::new(SharedString::from(format!("{scope}-pause")))
                        .icon(Glyph::Pause)
                        .primary()
                        .label(liquid_i18n::control_kind(
                            display_locale(self.lang),
                            ControlKind::Pause,
                        ))
                        .disabled(!self.controls_ready())
                        .on_click(cx.listener(|this, _, _, cx| this.pause(cx))),
                )
            })
            .when(job.state == JobState::Pausing, |this| {
                this.child(
                    Button::new(SharedString::from(format!("{scope}-pausing")))
                        .label(dtext(self.lang, "downloads-gui-pausing"))
                        .disabled(true),
                )
            })
            .when(can_resume(job), |this| {
                this.child(
                    Button::new(SharedString::from(format!("{scope}-resume")))
                        .icon(Glyph::Play)
                        .primary()
                        .label(liquid_i18n::control_kind(
                            display_locale(self.lang),
                            ControlKind::Resume,
                        ))
                        .disabled(!self.controls_ready())
                        .on_click(cx.listener(|this, _, _, cx| this.resume(cx))),
                )
            })
            .when(can_retry(job), |this| {
                this.child(
                    Button::new(SharedString::from(format!("{scope}-retry")))
                        .icon(Glyph::RotateCw)
                        .label(dtext(self.lang, "downloads-gui-restart"))
                        .disabled(!self.controls_ready())
                        .on_click(
                            cx.listener(|this, _, window, cx| this.request_retry(window, cx)),
                        ),
                )
                .child(
                    Button::new(SharedString::from(format!("{scope}-replace-source")))
                        .icon(Glyph::Link2)
                        .label(dtext(self.lang, "downloads-gui-change-link"))
                        .disabled(!self.controls_ready())
                        .on_click(
                            cx.listener(|this, _, window, cx| this.request_source(window, cx)),
                        ),
                )
            })
            .when(can_edit_policy(job), |this| {
                this.child(
                    Button::new(SharedString::from(format!("{scope}-policy")))
                        .icon(Glyph::SlidersHorizontal)
                        .label(dtext(self.lang, "downloads-gui-options"))
                        .disabled(!self.controls_ready())
                        .on_click(cx.listener(|this, _, window, cx| this.open_policy(window, cx))),
                )
            })
            .when(
                can_edit_mirrors(job)
                    && (job.expected_sha256.is_some() || !job.mirror_origins.is_empty()),
                |this| {
                    this.child(
                        Button::new(SharedString::from(format!("{scope}-mirrors")))
                            .icon(Glyph::Network)
                            .label(dtext(self.lang, "downloads-gui-alternatives"))
                            .disabled(!self.controls_ready())
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_mirrors(window, cx)),
                            ),
                    )
                },
            )
            .when(can_cancel(job), |this| {
                this.child(
                    Button::new(if scope == "inspector" {
                        "cancel-download"
                    } else {
                        "selection-cancel"
                    })
                    .ghost()
                    .icon(Glyph::Close)
                    .text_color(color(ERROR_TEXT))
                    .label(dtext(self.lang, "downloads-gui-cancel-download"))
                    .disabled(!self.controls_ready())
                    .on_click(cx.listener(|this, _, window, cx| this.request_cancel(window, cx))),
                )
            })
    }

    fn source_form(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut form = div().id("replace-source-form").flex().flex_col().gap_3();
        if let Some(change) = &self.source_change {
            let waiting = change.pending_after.is_some();
            let description = source_change_description(change, self.lang);
            form = form
                .role(Role::Group)
                .aria_label(ftext(self.lang, "forms-gui-change-link"))
                .child(detail(
                    "replace-source-origin",
                    Role::Label,
                    ftext(self.lang, "forms-gui-current-origin"),
                    liquid_i18n::display_value(&change.origin),
                    color(TEXT_SECONDARY),
                ))
                .child(
                    div()
                        .id("replace-source-explanation")
                        .role(Role::Label)
                        .aria_value(description.clone())
                        .child(description),
                )
                .when(!change.reviewing, |form| {
                    form.child(
                        field_input(&self.source_url)
                            .id("replacement-url")
                            .aria_label(ftext(self.lang, "forms-gui-new-http-https-link"))
                            .content_type(InputContentType::Url),
                    )
                    .child(
                        Button::new("review-source-change")
                            .primary()
                            .label(ftext(self.lang, "forms-gui-review-restart-with-link"))
                            .disabled(!self.view.connected)
                            .on_click(cx.listener(|this, _, _, cx| this.review_source(false, cx))),
                    )
                    .when(
                        self.catalog_job(Some(change.id)).is_some_and(can_resume),
                        |form| {
                            form.child(
                                Button::new("review-source-renewal")
                                    .label(ftext(
                                        self.lang,
                                        "forms-gui-review-validation-and-resume",
                                    ))
                                    .disabled(!self.view.connected)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.review_source(true, cx)),
                                    ),
                            )
                        },
                    )
                })
                .when(change.reviewing, |form| {
                    form.child(
                        Button::new("confirm-source-change")
                            .danger()
                            .label(ftext(
                                self.lang,
                                if waiting {
                                    "forms-gui-waiting-for-confirmation"
                                } else if change.renew {
                                    "forms-gui-validate-and-resume"
                                } else {
                                    "forms-gui-restart-with-this-link"
                                },
                            ))
                            .disabled(!self.view.connected || waiting)
                            .on_click(cx.listener(|this, _, _, cx| this.replace_source(cx))),
                    )
                })
                .child(
                    Button::new("source-change-back")
                        .ghost()
                        .label(ftext(
                            self.lang,
                            if change.reviewing {
                                "forms-gui-edit-link"
                            } else {
                                "forms-gui-back"
                            },
                        ))
                        .disabled(waiting)
                        .on_click(cx.listener(|this, _, window, cx| this.source_back(window, cx))),
                );
        }
        form
    }

    fn confirmations(&self, job: &Job, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let mut controls = div().flex().flex_col().gap_3();
        if self.confirm_cancel && can_cancel(job) {
            let description = dfmt(
                self.lang,
                "downloads-gui-cancel-description",
                &[("name", Arg::Message(&liquid_i18n::display_value(&job.name)))],
            );
            controls = controls.child(
                div()
                    .id("cancel-confirmation")
                    .role(Role::Group)
                    .aria_label(dtext(self.lang, "downloads-gui-cancel-confirm-label"))
                    .aria_description(description.clone())
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .id("cancel-confirmation-text")
                            .role(Role::Label)
                            .aria_value(description.clone())
                            .child(description),
                    )
                    .child(
                        Button::new("confirm-cancel")
                            .danger()
                            .label(dtext(self.lang, "downloads-gui-cancel-confirm"))
                            .disabled(!self.controls_ready())
                            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx))),
                    )
                    .child(
                        Button::new("keep-download")
                            .ghost()
                            .label(dtext(self.lang, "downloads-gui-back"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_cancel = false;
                                cx.notify();
                            })),
                    ),
            );
        }
        if let Some(confirmation) = &self.confirm_retry {
            let description = dfmt(
                self.lang,
                "downloads-gui-retry-description",
                &[
                    (
                        "name",
                        Arg::Message(&liquid_i18n::display_value(&confirmation.name)),
                    ),
                    (
                        "received",
                        Arg::Message(&exact_bytes(self.lang, confirmation.received)),
                    ),
                    (
                        "durable",
                        Arg::Message(&exact_bytes(self.lang, confirmation.durable_bytes)),
                    ),
                ],
            );
            controls = controls.child(
                div()
                    .id("retry-confirmation")
                    .role(Role::Group)
                    .aria_label(dtext(self.lang, "downloads-gui-restart-confirm-label"))
                    .aria_description(description.clone())
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .id("retry-confirmation-text")
                            .role(Role::Label)
                            .aria_value(description.clone())
                            .child(description),
                    )
                    .child(
                        Button::new("confirm-retry")
                            .danger()
                            .label(dtext(self.lang, "downloads-gui-restart-confirm"))
                            .disabled(!self.controls_ready() || !can_retry(job))
                            .on_click(cx.listener(|this, _, _, cx| this.retry(cx))),
                    )
                    .child(
                        Button::new("keep-current-attempt")
                            .ghost()
                            .label(dtext(self.lang, "downloads-gui-back"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_retry = None;
                                cx.notify();
                            })),
                    ),
            );
        }
        controls
    }

    fn set_language(&mut self, locale: Locale, window: &mut Window, cx: &mut Context<Self>) {
        self.lang = locale;
        self.catalog_search.update(cx, |input, cx| {
            input.set_placeholder(
                dtext(self.lang, "downloads-gui-search-placeholder"),
                window,
                cx,
            )
        });
        for (input, key) in [
            (&self.url, "forms-gui-link-hint"),
            (&self.destination, "forms-gui-full-destination-file-path"),
            (&self.expected_sha256, "forms-gui-64-hexadecimal-characters"),
            (&self.source_url, "forms-gui-new-http-https-link"),
            (
                &self.queue_filename,
                "forms-gui-file-name-within-the-queue-directory",
            ),
        ] {
            input.update(cx, |input, cx| {
                input.set_placeholder(ftext(self.lang, key), window, cx)
            });
        }
        self.tools.set_language(self.lang);
        self.links
            .update(cx, |links, cx| links.set_language(self.lang, window, cx));
        self.queues
            .update(cx, |queues, cx| queues.set_language(self.lang, cx));
        self.configuration
            .update(cx, |view, cx| view.set_language(self.lang, cx));
        self.resources
            .update(cx, |view, cx| view.set_language(self.lang, cx));
        self.library
            .update(cx, |view, cx| view.set_language(self.lang, window, cx));
        self.automations
            .update(cx, |view, cx| view.set_language(self.lang, cx));
        self.profile_control
            .update(cx, |view, cx| view.set_language(self.lang, cx));
        cx.notify();
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let row_height = self.catalog_row_height();
        catalog_row_slots(
            self.pending_control.as_ref(),
            &self.record_detail,
            &self.view.snapshot,
            self.catalog.page(),
            range,
        )
        .into_iter()
        .map(|(id, job)| {
            let selected = self.selected == Some(id);
            let Some(job) = job else {
                let click_target = cx.entity().downgrade();
                let focus_target = cx.entity().downgrade();
                return div()
                    .id(SharedString::from(id.to_string()))
                    .h(row_height)
                    .w_full()
                    .px_5()
                    .when(self.view.snapshot.appearance.compact, |r| r.py_1())
                    .when(!self.view.snapshot.appearance.compact, |r| r.py_3())
                    .border_b_1()
                    .border_color(color(BORDER))
                    .bg(color(if selected { SELECTION } else { BACKGROUND }))
                    .cursor_pointer()
                    .role(Role::ListBoxOption)
                    .aria_selected(selected)
                    .when(selected, |this| this.aria_active_descendant())
                    .aria_label(self.mark_row_label(
                        id,
                        dfmt(
                            self.lang,
                            "downloads-gui-row-retired",
                            &[("id", Arg::Text(&id.to_string()))],
                        ),
                    ))
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        let _ = click_target.update(cx, |this, cx| {
                            this.list_focus.focus(window, cx);
                            this.select(id, true, cx);
                        });
                    })
                    .on_a11y_action(AccessibleAction::Focus, move |_, window, cx| {
                        let _ = focus_target.update(cx, |this, cx| {
                            this.list_focus.focus(window, cx);
                            this.select(id, false, cx);
                        });
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.list_focus.focus(window, cx);
                        this.select(id, true, cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .when_some(self.selection.revision(id), |row, revision| {
                                row.child(self.mark_button(id, revision, cx))
                            })
                            .child(dtext(self.lang, "downloads-gui-retired-record")),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(TEXT_SECONDARY))
                            .child(id.to_string()),
                    )
                    .into_any_element();
            };
            let status = liquid_i18n::job_state(display_locale(self.lang), &job.state);
            let mark = self.mark_button(id, job.revision, cx);
            let narrow = window.viewport_size().width < px(800.) || self.show_inspector;
            let click_target = cx.entity().downgrade();
            let focus_target = cx.entity().downgrade();
            div()
                .id(SharedString::from(id.to_string()))
                .h(row_height)
                .w_full()
                .px_4()
                .border_b_1()
                .border_color(color(DIVIDER))
                .relative()
                .when(selected, |row| {
                    row.child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .w(px(3.))
                            .bg(color(PRIMARY))
                            .when(self.lang.is_rtl(), |bar| bar.right_0())
                            .when(!self.lang.is_rtl(), |bar| bar.left_0()),
                    )
                })
                .bg(color(if selected { PANEL } else { BACKGROUND }))
                .hover(move |style| style.bg(color(if selected { PANEL } else { SIDEBAR })))
                .cursor_pointer()
                .role(Role::ListBoxOption)
                .aria_selected(selected)
                // Keep replacement telemetry out of the focused node's name.
                // Phase changes remain meaningful; byte details live in the inspector.
                .aria_label(self.mark_row_label(id, phase_label(self.lang, &job.name, &status)))
                .when(selected, |this| this.aria_active_descendant())
                .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                    let _ = click_target.update(cx, |this, cx| {
                        this.list_focus.focus(window, cx);
                        this.select(id, true, cx);
                    });
                })
                .on_a11y_action(AccessibleAction::Focus, move |_, window, cx| {
                    let _ = focus_target.update(cx, |this, cx| {
                        this.list_focus.focus(window, cx);
                        this.select(id, false, cx);
                    });
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.list_focus.focus(window, cx);
                    this.select(id, true, cx);
                }))
                .child(self.row_contents(&job, mark, narrow, cx))
                .into_any_element()
        })
        .collect()
    }

    fn catalog_toolbar(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let busy = self.catalog.pending();
        let filter_label = dfmt(
            self.lang,
            "downloads-gui-filter-state",
            &[(
                "state",
                Arg::Message(&download_filter_label(&self.catalog_filter, self.lang)),
            )],
        );
        let choices: Vec<_> = catalog_filters()
            .into_iter()
            .enumerate()
            .map(|(index, filter)| {
                Button::new(SharedString::from(format!("downloads-state-{index}")))
                    .ghost()
                    .small()
                    .label(download_filter_label(&filter, self.lang))
                    .toggled(filter == self.catalog_filter)
                    .disabled(busy || !self.view.connected)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.catalog_filter = filter.clone();
                        this.catalog_filter_open = false;
                        this.apply_catalog_scope(cx);
                        this.list_focus.focus(window, cx);
                    }))
                    .into_any_element()
            })
            .collect();
        let queue_label = self.catalog_queue.map_or_else(
            || dtext(self.lang, "downloads-gui-all-queues"),
            |id| {
                self.view
                    .snapshot
                    .queues
                    .iter()
                    .find(|summary| summary.queue.id == id)
                    .map_or_else(
                        || dtext(self.lang, "downloads-gui-queue-unavailable"),
                        |summary| summary.queue.config.name.clone(),
                    )
            },
        );
        let queue_choices: Vec<_> =
            std::iter::once((None, dtext(self.lang, "downloads-gui-all-queues")))
                .chain(
                    self.view
                        .snapshot
                        .queues
                        .iter()
                        .map(|summary| (Some(summary.queue.id), summary.queue.config.name.clone())),
                )
                .enumerate()
                .map(|(index, (id, name))| {
                    Button::new(SharedString::from(format!("downloads-queue-{index}")))
                        .ghost()
                        .small()
                        .label(name)
                        .toggled(id == self.catalog_queue)
                        .disabled(busy || !self.view.connected)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.catalog_queue = id;
                            this.catalog_queue_open = false;
                            this.apply_catalog_scope(cx);
                            this.list_focus.focus(window, cx);
                        }))
                        .into_any_element()
                })
                .collect();
        div()
            .flex()
            .flex_col()
            .when(!compact, |toolbar| toolbar.gap_2().px_6().pb_4().pt_2())
            .when(compact, |toolbar| toolbar.px_4().py_1())
            .border_b_1()
            .border_color(color(DIVIDER))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                    .items_center()
                    .gap_2()
                    .child(
                        div().flex_1().min_w(px(176.)).child(
                            add_editor::clearable_input_with_action(
                                self.lang,
                                &self.catalog_search,
                                &dtext(self.lang, "downloads-gui-search"),
                                Input::new(&self.catalog_search)
                                    .id("downloads-search")
                                    .accessibility_id("downloads-search")
                                    .aria_label(dtext(
                                        self.lang,
                                        "downloads-gui-search-accessible",
                                    )),
                                false,
                                cx,
                                cx.listener(|this, _, _, cx| this.clear_search(cx)),
                            )
                            .bg(color(PANEL))
                            .when(compact, |g| {
                                g.with_size(gpui_kit::component::Size::Medium).h(px(36.))
                            })
                            .when(!compact, |g| g.h(px(42.)))
                            .addon(
                                trailing_action("search-action", self.lang.is_rtl()).child(
                                    Button::new("downloads-search-apply")
                                        .ghost()
                                        .small()
                                        .cursor_pointer()
                                        .icon(Glyph::Search)
                                        .text_color(color(if self.catalog_dirty(cx) {
                                            PRIMARY
                                        } else {
                                            TEXT_SECONDARY
                                        }))
                                        .tooltip(dtext(self.lang, "downloads-gui-search"))
                                        .accessibility_label(dtext(
                                            self.lang,
                                            "downloads-gui-search",
                                        ))
                                        .disabled(busy || !self.view.connected)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.apply_catalog_query(cx)
                                        })),
                                ),
                            ),
                        ),
                    )
                    .child(
                        Button::new("downloads-state-picker")
                            .ghost()
                            .icon(Glyph::ListFilter)
                            .dropdown_caret(true)
                            .label(filter_label)
                            .h(px(if compact { 34. } else { 42. }))
                            .cursor_pointer()
                            .map(|b| {
                                choice(
                                    b,
                                    self.catalog_filter_open
                                        || self.catalog_filter != JobFilter::All,
                                )
                            })
                            .disabled(busy || !self.view.connected)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.catalog_filter_open = !this.catalog_filter_open;
                                this.catalog_queue_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("downloads-queue-picker")
                            .ghost()
                            .icon(Glyph::Layers)
                            .dropdown_caret(true)
                            .max_w(px(215.))
                            .label(queue_label)
                            .h(px(if compact { 34. } else { 42. }))
                            .cursor_pointer()
                            .map(|b| {
                                choice(b, self.catalog_queue_open || self.catalog_queue.is_some())
                            })
                            .disabled(busy || !self.view.connected)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.catalog_queue_open = !this.catalog_queue_open;
                                this.catalog_filter_open = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("refresh-downloads")
                            .ghost()
                            .icon(Glyph::RefreshCw)
                            .accessibility_label(dtext(self.lang, "downloads-gui-refresh-first"))
                            .tooltip(dtext(self.lang, "downloads-gui-refresh-first"))
                            .disabled(busy || !self.view.connected)
                            .on_click(cx.listener(|this, _, _, cx| this.refresh_catalog(cx))),
                    ),
            )
            .when(self.catalog_filter_open, |toolbar| {
                toolbar.child(
                    div()
                        .id("downloads-state-options")
                        .role(Role::Group)
                        .aria_label(dtext(self.lang, "downloads-gui-filter-by-state"))
                        .max_h(px(144.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_wrap()
                        .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                        .gap_2()
                        .children(choices),
                )
            })
            .when(self.catalog_queue_open, |toolbar| {
                toolbar.child(
                    div()
                        .id("downloads-queue-options")
                        .role(Role::Group)
                        .aria_label(dtext(self.lang, "downloads-gui-filter-by-queue"))
                        .max_h(px(144.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_wrap()
                        .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                        .gap_2()
                        .children(queue_choices),
                )
            })
            .when(
                self.catalog.query().filter != JobFilter::All
                    || self.catalog.query().queue_id.is_some()
                    || !self.catalog.query().search.is_empty()
                    || self.catalog_dirty(cx),
                |toolbar| {
                    toolbar.child(
                        div()
                            .id("downloads-applied-scope")
                            .role(Role::Label)
                            .aria_value(catalog_scope_description(self.catalog.query(), self.lang))
                            .text_size(px(12.))
                            .text_color(color(TEXT_SECONDARY))
                            .whitespace_normal()
                            .child(catalog_scope_description(self.catalog.query(), self.lang)),
                    )
                },
            )
    }

    fn list(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let page = self.catalog.page();
        let count = page.map_or(0, |page| page.entries.len());
        let empty = count == 0;
        let busy = self.catalog.pending();
        let dirty = self.catalog_dirty(cx);
        let stale = self.catalog.stale();
        let query = self.catalog.query();
        let show_toolbar = self.search_requested
            || dirty
            || stale
            || self.catalog_filter_open
            || self.catalog_queue_open
            || !query.search.is_empty()
            || query.queue_id.is_some()
            || query.filter != JobFilter::All
            || (!self.compact_form_open && (!empty || !self.history.rows().is_empty()));
        let recent = !empty
            && !stale
            && !busy
            && self.view.snapshot_current()
            && (!self.history.rows().is_empty() || self.history.unavailable());
        let list = div()
            .id("download-list")
            .accessibility_id("download-list")
            .role(Role::ListBox)
            .aria_label(dtext(self.lang, "downloads-gui-your-downloads"))
            .aria_description(dtext(self.lang, "downloads-gui-list-keyboard"))
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .overflow_hidden()
            .track_focus(&self.list_focus)
            .key_context("LiquidJobList")
            .on_action(cx.listener(|this, _: &PasteDownload, window, cx| {
                if this.list_focus.is_focused(window) {
                    this.open_add(true, window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &NextJob, _, cx| this.move_selection(true, cx)))
            .on_action(cx.listener(|this, _: &PreviousJob, _, cx| this.move_selection(false, cx)))
            .on_action(cx.listener(|this, _: &MarkJob, window, cx| {
                if this.list_focus.is_focused(window)
                    && !catalog_selected_elsewhere(this.catalog.page(), this.selected)
                    && let Some(id) = this.selected
                    && let Some(revision) = this
                        .selection
                        .revision(id)
                        .or_else(|| this.selected_job().map(|job| job.revision))
                {
                    this.toggle_mark(id, revision, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &InspectJob, window, cx| {
                if !this.list_focus.is_focused(window)
                    || this.selected.is_none()
                    || catalog_selected_elsewhere(this.catalog.page(), this.selected)
                {
                    cx.propagate();
                    return;
                }
                this.inspector_tab = InspectorTab::Overview;
                this.show_inspector = true;
                this.request_inspection(cx);
            }))
            .on_action(cx.listener(|this, _: &OlderDownloads, _, cx| {
                this.navigate_catalog(PageDirection::Older, cx);
            }))
            .on_action(cx.listener(|this, _: &NewerDownloads, _, cx| {
                this.navigate_catalog(PageDirection::Newer, cx);
            }))
            .on_action(cx.listener(|this, _: &RefreshDownloads, _, cx| {
                this.refresh_catalog(cx);
            }))
            .border_l_1()
            .border_color(color(BACKGROUND))
            .focus(|style| style.border_color(color(FOCUS_EDGE)))
            .when(
                stale || recent || page.is_some_and(|p| p.newer.is_some() || p.older.is_some()),
                |list| {
                    list.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                            .px_5()
                            .text_color(color(TEXT_SECONDARY))
                            .text_size(px(12.))
                            .when(compact, |header| header.flex_wrap().gap_1().py_1())
                            .when(!compact, |header| header.py_1())
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(dtext(self.lang, "downloads-gui-your-downloads")),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(color(MUTED))
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                                    .when(recent, |label| label.child("HTTP").child("·"))
                                    .child(dfmt(
                                        self.lang,
                                        "downloads-gui-shown",
                                        &[
                                            ("shown", Arg::Text(&count.to_string())),
                                            (
                                                "total",
                                                Arg::Text(
                                                    &page
                                                        .map_or(
                                                            self.view.snapshot.catalog.total,
                                                            |page| page.total,
                                                        )
                                                        .to_string(),
                                                ),
                                            ),
                                        ],
                                    )),
                            )
                            .when(
                                compact
                                    && page.is_some_and(|p| p.newer.is_some() || p.older.is_some()),
                                |header| header.child(self.catalog_pager(true, cx)),
                            ),
                    )
                },
            );
        let mut add_controls = |body: Stateful<Div>| {
            body.when(show_toolbar, |body| {
                body.child(self.catalog_toolbar(compact, cx))
            })
            .child(self.selection_panel(cx))
            .when(busy && !empty, |this| {
                this.child(catalog_notice(
                    "downloads-page-pending",
                    dtext(self.lang, "downloads-gui-catalog-pending"),
                ))
            })
            .when(dirty && !busy, |this| {
                this.child(catalog_notice(
                    "downloads-query-draft",
                    dtext(self.lang, "downloads-gui-catalog-draft"),
                ))
            })
            .when(stale, |this| {
                this.child(catalog_notice(
                    "downloads-page-stale",
                    dtext(self.lang, "downloads-gui-catalog-stale"),
                ))
            })
            .when(self.view.snapshot.catalog.recovering, |this| {
                this.child(
                    div()
                        .id("downloads-recovering")
                        .role(Role::Status)
                        .aria_value(dfmt(
                            self.lang,
                            "downloads-gui-recovering",
                            &[(
                                "pending",
                                Arg::Text(&self.view.snapshot.catalog.recovery_pending.to_string()),
                            )],
                        ))
                        .text_size(px(12.))
                        .text_color(color(WARNING_TEXT))
                        .p_3()
                        .whitespace_normal()
                        .child(dfmt(
                            self.lang,
                            "downloads-gui-recovering",
                            &[(
                                "pending",
                                Arg::Text(&self.view.snapshot.catalog.recovery_pending.to_string()),
                            )],
                        )),
                )
            })
            .when_some(self.catalog.error(), |this, error| {
                this.child(
                    div()
                        .id("downloads-catalog-error")
                        .role(Role::Alert)
                        .aria_label(technical_error_text(error, self.lang))
                        .text_color(color(ERROR_TEXT))
                        .p_3()
                        .whitespace_normal()
                        .child(technical_error_text(error, self.lang)),
                )
            })
            .when(catalog_selected_elsewhere(page, self.selected), |this| {
                this.child(accessible_note(
                    "downloads-selected-outside-page",
                    dtext(self.lang, "downloads-gui-detail-elsewhere"),
                ))
            })
            .when_some(
                self.selected_job().filter(|job| {
                    !self.show_inspector && !self.compact_form_open && has_actions(job)
                }),
                |this, job| {
                    this.child(
                        div()
                            .px_5()
                            .when(compact, |actions| actions.py_1())
                            .when(!compact, |actions| actions.py_3())
                            .border_b_1()
                            .border_color(color(BORDER))
                            .child(self.job_actions(job, "selection", cx)),
                    )
                },
            )
        };
        // Expanded filters and contextual notices can scroll independently of the
        // rows. Reserve one complete row at the chosen density.
        let list = if compact && !empty {
            list.child(
                div()
                    .id("catalog-controls-scroll")
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .child(add_controls(div().id("catalog-controls").flex().flex_col()))
                    .when(recent, |panel| {
                        panel.child(self.protocol_history(true, false, cx))
                    }),
            )
        } else {
            add_controls(list)
        };
        let row_height = self.catalog_row_height();
        list.when(recent && !compact, |this| {
            this.child(self.protocol_history(false, false, cx))
        })
        .when(empty, |this| this.child(self.empty_state(compact, cx)))
        .when(!empty, |this| {
            this.child(
                uniform_list("downloads", count, cx.processor(Self::rows))
                    .track_scroll(&self.scroll)
                    .flex_1()
                    .min_h(if compact { row_height } else { px(0.) }),
            )
        })
        .when(
            !compact && page.is_some_and(|p| p.newer.is_some() || p.older.is_some()),
            |body| body.child(self.catalog_pager(false, cx)),
        )
    }

    fn catalog_pager(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let page = self.catalog.page();
        let busy = self.catalog.pending();
        let stale = self.catalog.stale();
        let dirty = self.catalog_dirty(cx);
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .when(!compact, |pager| pager.p_3())
            .child(
                Button::new("downloads-newer")
                    .ghost()
                    .label(dtext(self.lang, "downloads-gui-newer"))
                    .disabled(
                        busy || dirty
                            || stale
                            || !self.view.connected
                            || page.is_none_or(|page| page.newer.is_none()),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.navigate_catalog(PageDirection::Newer, cx)
                    })),
            )
            .child(
                Button::new("downloads-older")
                    .ghost()
                    .label(dtext(self.lang, "downloads-gui-older"))
                    .disabled(
                        busy || dirty
                            || stale
                            || !self.view.connected
                            || page.is_none_or(|page| page.older.is_none()),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.navigate_catalog(PageDirection::Older, cx)
                    })),
            )
    }

    fn inspector(
        &self,
        narrow: bool,
        expanded: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let mut panel = div()
            .id("inspector")
            .accessibility_id("download-inspector")
            .role(Role::Region)
            .aria_label(dtext(self.lang, "downloads-gui-overview-accessible"))
            .track_focus(&self.inspector_focus)
            .key_context(if self.source_change.is_some() {
                "LiquidSourceEditor"
            } else {
                "LiquidJobInspector"
            })
            .on_action(cx.listener(|this, _: &RefreshInspection, _, cx| {
                this.request_inspection(cx);
            }))
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(color(SIDEBAR))
            .overflow_y_scroll()
            .min_w(px(0.))
            .h_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .id("inspector-heading")
                            .flex_1()
                            .min_w_0()
                            .whitespace_normal()
                            .role(Role::Heading)
                            .aria_level(2)
                            .aria_label(dtext(self.lang, self.inspector_tab.key()))
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(dtext(self.lang, self.inspector_tab.key())),
                    )
                    .child(
                        Button::new("refresh-job-inspection")
                            .ghost()
                            .small()
                            .icon(Glyph::RefreshCw)
                            .tooltip(dtext(self.lang, "downloads-gui-refresh"))
                            .accessibility_label(dtext(self.lang, "downloads-gui-refresh"))
                            .disabled(
                                !self.view.connected
                                    || self.record_detail.pending()
                                    || self.selected.is_some_and(|id| {
                                        !inspection_allowed(self.pending_control.as_ref(), id)
                                    }),
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.request_inspection(cx))),
                    )
                    .child(
                        Button::new("close-inspector")
                            .icon(if narrow {
                                Glyph::ArrowLeft
                            } else {
                                Glyph::Close
                            })
                            .ghost()
                            .small()
                            .label(dtext(
                                self.lang,
                                if narrow {
                                    "downloads-gui-back"
                                } else {
                                    "downloads-gui-close"
                                },
                            ))
                            .disabled(
                                self.source_change
                                    .as_ref()
                                    .is_some_and(|change| change.pending_after.is_some()),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.show_inspector = false;
                                this.confirm_cancel = false;
                                this.confirm_retry = None;
                                this.source_change = None;
                                this.list_focus.focus(window, cx);
                                cx.notify();
                            })),
                    ),
            );
        if self.selected_job().is_none()
            && let Some(id) = self.selected
        {
            panel = panel.child(detail(
                "inspection-id",
                Role::Label,
                dtext(self.lang, "downloads-gui-inspected-id"),
                id.to_string(),
                color(TEXT_SECONDARY),
            ));
        }
        if self.record_detail.pending() {
            panel = panel.child(detail(
                "inspection-pending",
                Role::Status,
                dtext(self.lang, "downloads-gui-lookup-label"),
                dtext(self.lang, "downloads-gui-lookup-pending"),
                color(TEXT_SECONDARY),
            ));
        }
        if let Some(failure) = self.record_detail.failure() {
            let locale = self.lang;
            let message = match &failure.problem {
                Some(problem) => liquid_i18n::library_problem_detail(locale, problem),
                None => liquid_i18n::library_failure(locale, failure),
            };
            panel = panel.child(detail(
                "inspection-error",
                Role::Alert,
                dtext(self.lang, "downloads-gui-inspection-unconfirmed"),
                message,
                color(ERROR_TEXT),
            ));
        }
        if self.selected_job().is_none()
            && !self.record_detail.pending()
            && self.record_detail.error().is_none()
            && self
                .selected
                .and_then(|id| self.record_detail.receipt(id))
                .is_none()
        {
            panel = panel.child(detail(
                "inspection-not-observed",
                Role::Status,
                dtext(self.lang, "downloads-gui-inspect-by-id"),
                dtext(self.lang, "downloads-gui-inspection-not-observed"),
                color(TEXT_SECONDARY),
            ));
        }
        if let Some(receipt) = self.selected.and_then(|id| self.record_detail.receipt(id)) {
            panel = panel.child(detail(
                "inspection-retired",
                Role::Status,
                dtext(self.lang, "downloads-gui-retired-label"),
                retired_detail(receipt, self.lang),
                color(TEXT_SECONDARY),
            ));
        }
        if let Some(job) = self.selected_job() {
            use InspectorTab::*;
            let tab = self.inspector_tab;
            panel = panel
                .child(self.inspector_tabs(expanded, cx))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                        .child(transfer_view::file_tile(&job.name))
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .min_w_0()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .id("job-name")
                                        .role(Role::Heading)
                                        .aria_level(3)
                                        .aria_label(job.name.clone())
                                        .text_size(px(17.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .whitespace_normal()
                                        .child(job.name.clone()),
                                )
                                .child(
                                    div()
                                        .id("job-state")
                                        .accessibility_id("job-state")
                                        .role(Role::Status)
                                        .aria_label(format!(
                                            "{}: {}",
                                            dtext(self.lang, "downloads-gui-status"),
                                            liquid_i18n::job_state(self.lang, &job.state)
                                        ))
                                        .child(transfer_view::state_badge(
                                            &job.state,
                                            liquid_i18n::job_state(self.lang, &job.state),
                                        )),
                                ),
                        ),
                )
                .when_some(
                    self.record_detail.confirmed_revision(job).filter(|_| {
                        tab == Activity
                            && self.view.snapshot_current()
                            && self.pending_control.is_none()
                    }),
                    |panel, revision| {
                        let text = dfmt(
                            self.lang,
                            "downloads-gui-record-inspected",
                            &[("revision", Arg::Text(&revision.to_string()))],
                        );
                        panel.child(
                            div()
                                .id("inspection-confirmed")
                                .accessibility_id("inspection-confirmed")
                                .role(Role::Status)
                                .aria_label(text.clone())
                                .text_size(px(12.))
                                .text_color(color(TEXT_SECONDARY))
                                .child(text),
                        )
                    },
                )
                .when(
                    matches!(tab, Overview | Files) && job.state != JobState::Completed,
                    |panel| panel.child(transfer_view::progress_track(job)),
                )
                .when(
                    matches!(tab, Overview | Files) && job.state == JobState::Completed,
                    |panel| panel.child(self.completed_actions(job, cx)),
                )
                .when(
                    tab == Overview && job.state != JobState::Completed,
                    |panel| {
                        panel
                            .when(self.source_change.is_none(), |panel| {
                                panel
                                    .child(self.job_actions(job, "inspector", cx))
                                    .child(self.confirmations(job, cx))
                            })
                            .when(self.source_change.is_some(), |panel| {
                                panel.child(self.source_form(cx))
                            })
                            .when_some(recovery_hint(job, self.lang), |this, hint| {
                                this.child(
                                    div()
                                        .id("job-recovery-capability")
                                        .role(Role::Label)
                                        .aria_value(hint.clone())
                                        .text_color(color(TEXT_SECONDARY))
                                        .child(hint),
                                )
                            })
                    },
                )
                .when(matches!(tab, Overview | Activity), |panel| {
                    panel
                        .child(detail(
                            "job-received",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-received"),
                            progress_text(job, self.lang),
                            color(TEXT),
                        ))
                        .when(tab == Activity, |panel| {
                            panel.child(detail(
                                "job-durable",
                                Role::Label,
                                dtext(self.lang, "downloads-gui-durable-label"),
                                exact_bytes(self.lang, job.durable_bytes),
                                color(TEXT),
                            ))
                        })
                })
                .when(
                    tab == Activity || (tab == Overview && job.state == JobState::Transferring),
                    |panel| {
                        panel
                            .child(detail(
                                "job-goodput",
                                Role::Label,
                                dtext(self.lang, "downloads-gui-throughput-label"),
                                liquid_i18n::compact_rate(
                                    display_locale(self.lang),
                                    job.metrics.useful_bytes_per_second,
                                ),
                                color(TEXT),
                            ))
                            .child(detail(
                                "job-eta",
                                Role::Label,
                                dtext(self.lang, "downloads-gui-eta-label"),
                                job.metrics
                                    .eta_seconds
                                    .filter(|_| job.state == JobState::Transferring)
                                    .map(|seconds| {
                                        dfmt(
                                            self.lang,
                                            "downloads-gui-eta",
                                            &[(
                                                "duration",
                                                Arg::Message(&liquid_i18n::duration(
                                                    display_locale(self.lang),
                                                    seconds,
                                                )),
                                            )],
                                        )
                                    })
                                    .unwrap_or_else(|| {
                                        dtext(self.lang, "downloads-gui-eta-unavailable")
                                    }),
                                color(TEXT_SECONDARY),
                            ))
                    },
                )
                .when(tab == Sources, |panel| {
                    panel
                        .when(
                            self.source_change.is_none()
                                && can_resume(job)
                                && job.expected_sha256.is_some(),
                            |panel| panel.child(self.provider_renewal(job, cx)),
                        )
                        .child(detail(
                            "job-streams",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-streams-label"),
                            dfmt(
                                self.lang,
                                "downloads-gui-stream-count",
                                &[
                                    ("active", Arg::Number(job.metrics.active_streams)),
                                    ("max", Arg::Number(job.policy.max_streams)),
                                ],
                            ),
                            color(TEXT_SECONDARY),
                        ))
                        .child(detail(
                            "job-stream-reason",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-concurrency-label"),
                            liquid_i18n::segment_reason(
                                display_locale(self.lang),
                                &job.metrics.reason,
                            ),
                            color(TEXT_SECONDARY),
                        ))
                        .child(detail(
                            "job-source",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-origin"),
                            job.source.clone(),
                            color(TEXT_SECONDARY),
                        ))
                        .child(detail(
                            "job-mirrors",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-mirrors-label"),
                            if job.mirror_origins.is_empty() {
                                dtext(self.lang, "downloads-gui-mirrors-empty")
                            } else {
                                job.mirror_origins.join("\n")
                            },
                            color(TEXT_SECONDARY),
                        ))
                })
                .when(tab == Options, |panel| {
                    panel
                        .child(detail(
                            "job-queue",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-queue-priority-label"),
                            dfmt(
                                self.lang,
                                "downloads-gui-queue-priority",
                                &[
                                    (
                                        "queue",
                                        Arg::Message(&liquid_i18n::display_value(
                                            &self
                                                .view
                                                .snapshot
                                                .queues
                                                .iter()
                                                .find(|s| s.queue.id == job.placement.queue_id)
                                                .map(|s| s.queue.config.name.clone())
                                                .unwrap_or_else(|| {
                                                    job.placement.queue_id.to_string()
                                                }),
                                        )),
                                    ),
                                    (
                                        "priority",
                                        Arg::Message(&download_priority_label(
                                            job.placement.priority,
                                            self.lang,
                                        )),
                                    ),
                                ],
                            ),
                            color(TEXT_SECONDARY),
                        ))
                        .child(detail(
                            "job-policy-origin",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-applied-policy"),
                            job.placement
                                .policy_origins
                                .as_ref()
                                .map(|p| download_origins(p, self.lang))
                                .unwrap_or_else(|| {
                                    download_origin(job.placement.policy_origin, self.lang)
                                }),
                            color(TEXT_SECONDARY),
                        ))
                        .child(detail(
                            "job-directory-origin",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-destination-origin"),
                            download_origin(job.placement.directory_origin, self.lang),
                            color(TEXT_SECONDARY),
                        ))
                        .child(
                            Button::new("job-queue-options")
                                .ghost()
                                .small()
                                .label(dtext(self.lang, "downloads-gui-queue-options"))
                                .disabled(!self.controls_ready() || !queues::can_assign(job))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.choose_job_queue(window, cx)
                                })),
                        )
                        .child(
                            Button::new("job-field-options")
                                .ghost()
                                .small()
                                .label(dtext(self.lang, "downloads-gui-field-options"))
                                .disabled(
                                    !self.controls_ready()
                                        || !(can_edit_policy(job) || job.state == JobState::Queued),
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_job_options(window, cx)
                                })),
                        )
                        .child(detail(
                            "job-policy-mode",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-transfer-mode"),
                            liquid_i18n::transfer_mode(display_locale(self.lang), job.policy.mode),
                            color(TEXT_SECONDARY),
                        ))
                        .child(detail(
                            "job-rate-limit",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-payload-cap-label"),
                            job.policy
                                .bytes_per_second
                                .map(|rate| {
                                    dfmt(
                                        self.lang,
                                        "downloads-gui-payload-cap",
                                        &[("rate", Arg::Text(&rate.to_string()))],
                                    )
                                })
                                .unwrap_or_else(|| {
                                    dtext(self.lang, "downloads-gui-payload-unlimited")
                                }),
                            color(TEXT_SECONDARY),
                        ))
                })
                .when(tab == Files, |panel| {
                    panel
                        .child(
                            Button::new("inspect-package-origin")
                                .small()
                                .ghost()
                                .label(liquid_i18n::text(
                                    display_locale(self.lang),
                                    "links-package-inspect-origin",
                                ))
                                .disabled(!self.view.connected)
                                .on_click(cx.listener({
                                    let id = job.id;
                                    move |this, _, _, cx| this.inspect_package_origin(id, cx)
                                })),
                        )
                        .when_some(
                            self.origin_query.filter(|(_, id, _)| *id == job.id),
                            |panel, (req, id, seq)| {
                                let message = self
                                    .view
                                    .last_batch_origin
                                    .as_ref()
                                    .filter(|o| {
                                        o.id == id && o.request_id == req && o.sequence == seq
                                    })
                                    .map(|o| match &o.result {
                                        Ok(d) => liquid_i18n::package_origin(
                                            display_locale(self.lang),
                                            d,
                                        ),
                                        Err(e) => control_failure_text(e, self.lang),
                                    })
                                    .unwrap_or_else(|| {
                                        liquid_i18n::text(
                                            display_locale(self.lang),
                                            if self.view.connected {
                                                "links-package-pending"
                                            } else {
                                                "links-package-detail-stale"
                                            },
                                        )
                                    });
                                panel.child(detail(
                                    "package-origin",
                                    Role::Status,
                                    liquid_i18n::text(
                                        display_locale(self.lang),
                                        "links-package-inspect-origin",
                                    ),
                                    message,
                                    color(TEXT_SECONDARY),
                                ))
                            },
                        )
                })
                .when(matches!(tab, Overview | Files), |panel| {
                    panel.child(detail(
                        "job-destination",
                        Role::Label,
                        dtext(self.lang, "downloads-gui-destination"),
                        crate::path_field::display_path(&job.destination),
                        color(TEXT_SECONDARY),
                    ))
                });
            if tab == Files || (tab == Overview && job.verification != Verification::NotRequested) {
                panel = panel.child(detail(
                    "job-verification",
                    Role::Label,
                    dtext(self.lang, "downloads-gui-verification-label"),
                    liquid_i18n::verification(display_locale(self.lang), &job.verification),
                    color(match job.verification {
                        Verification::NotRequested => MUTED,
                        Verification::Pending => TEXT_SECONDARY,
                        Verification::Matched => SUCCESS_TEXT,
                        Verification::Mismatch => ERROR_TEXT,
                    }),
                ));
                if tab == Files {
                    if let Some(hash) = &job.expected_sha256 {
                        panel = panel.child(detail(
                            "job-expected-sha256",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-expected-sha256"),
                            hash.clone(),
                            color(TEXT_SECONDARY),
                        ));
                    }
                    if let Some(hash) = &job.local_sha256 {
                        panel = panel.child(detail(
                            "job-sha256",
                            Role::Label,
                            dtext(self.lang, "downloads-gui-local-sha256"),
                            hash.clone(),
                            color(TEXT_SECONDARY),
                        ));
                    }
                }
            }
            if matches!(tab, Overview | Activity)
                && let Some(problem) = &job.problem
            {
                let localized = liquid_i18n::problem(display_locale(self.lang), problem);
                let technical = dfmt(
                    self.lang,
                    "downloads-gui-problem-technical",
                    &[
                        (
                            "message",
                            Arg::Text(liquid_i18n::technical_detail(&problem.message)),
                        ),
                        (
                            "action",
                            Arg::Text(liquid_i18n::technical_detail(&problem.action)),
                        ),
                    ],
                );
                panel = panel.child(
                    div()
                        .id("job-problem")
                        .role(Role::Alert)
                        .aria_label(localized.clone())
                        .aria_description(technical.clone())
                        .flex()
                        .flex_col()
                        .gap_2()
                        .when_some(
                            abbreviated_problem_notice(problem, self.lang),
                            |panel, notice| {
                                panel.child(
                                    div()
                                        .id("job-problem-abbreviated")
                                        .role(Role::Alert)
                                        .aria_label(notice.clone())
                                        .text_color(color(WARNING_TEXT))
                                        .whitespace_normal()
                                        .child(notice),
                                )
                            },
                        )
                        .child(div().text_color(color(ERROR_TEXT)).child(localized))
                        .when(tab == Activity, |panel| {
                            panel
                                .child(
                                    div()
                                        .id("job-recovery-action")
                                        .role(Role::Label)
                                        .aria_value(technical.clone())
                                        .text_color(color(TEXT_SECONDARY))
                                        .child(technical),
                                )
                                .child(
                                    div()
                                        .id("job-error-code")
                                        .role(Role::Label)
                                        .aria_value(problem.code.clone())
                                        .text_size(px(12.))
                                        .text_color(color(MUTED))
                                        .child(problem.code.clone()),
                                )
                        }),
                );
            }
            if tab == Activity {
                // Already-redacted, bounded durable events from the shared client.
                // Collapse consecutive checkpoints of the same phase.
                let mut previous = None;
                for record in self
                    .view
                    .events
                    .iter()
                    .rev()
                    .filter_map(|event| event.job())
                    .filter(|entry| entry.id == job.id)
                {
                    let key = (&record.state, record.generation);
                    if previous == Some(key) {
                        continue;
                    }
                    previous = Some(key);
                    panel = panel.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .border_t_1()
                            .border_color(color(BORDER))
                            .pt_2()
                            .text_size(px(13.))
                            .child(
                                div()
                                    .text_color(state_color(&record.state))
                                    .child(liquid_i18n::job_state(self.lang, &record.state)),
                            )
                            .child(
                                div()
                                    .text_color(color(MUTED))
                                    .child(format!("r{}", record.revision)),
                            )
                            .child(progress_text(record, self.lang)),
                    );
                }
            }
            panel = panel.when(tab == Activity, |panel| {
                panel.child(
                    div()
                        .id("job-id")
                        .accessibility_id("job-id")
                        .role(Role::Label)
                        .aria_value(dfmt(
                            self.lang,
                            "downloads-gui-job-id",
                            &[("id", Arg::Text(&job.id.to_string()))],
                        ))
                        .text_size(px(12.))
                        .text_color(color(MUTED))
                        .child(dfmt(
                            self.lang,
                            "downloads-gui-job-id",
                            &[("id", Arg::Text(&job.id.to_string()))],
                        )),
                )
            });
        }
        panel
    }
}

impl Render for Downloads {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layout = Layout::new(window);
        let narrow = window.viewport_size().width < px(980.);
        let inspect = detail_visible(self.show_inspector, self.selected);
        let reviewing_marks = self.navigation.home()
            && self.navigation.section == Section::Downloads
            && self.selection.reviewing();
        let error = if (matches!(
            self.navigation.section,
            Section::Links
                | Section::Queues
                | Section::Settings
                | Section::Library
                | Section::Automations
        ) || self.navigation.showing(Subview::Configuration)
            || self.navigation.showing(Subview::Resources))
            && self.view.connected
        {
            None
        } else {
            self.local_error
                .as_ref()
                .map(|error| error.text(self.lang))
                .or_else(|| {
                    self.view
                        .observation_error()
                        .map(|error| technical_error_text(error, self.lang))
                })
        };
        let phase = if window.is_a11y_active()
            && self.navigation.home()
            && self.navigation.section == Section::Downloads
            && self.view.snapshot_current()
        {
            self.selected_job().map(|job| {
                let state = liquid_i18n::job_state(display_locale(self.lang), &job.state);
                (job.id, phase_label(self.lang, &job.name, &state))
            })
        } else {
            None
        };
        let phase = self.phase_announcement.observe(phase, Instant::now());
        let active = if self.view.snapshot_current() {
            Arg::Number(self.view.snapshot.active_transfers())
        } else {
            Arg::Message("—")
        };
        let profile_status = if self.profile == "default" {
            if self.view.snapshot_current() && self.view.snapshot.active_transfers() > 0 {
                format!(
                    "{} {}",
                    dtext(self.lang, "downloads-gui-active"),
                    self.view.snapshot.active_transfers()
                )
            } else {
                daemon_connection_status(&self.view, self.lang)
            }
        } else {
            dfmt(
                self.lang,
                "downloads-gui-profile-summary",
                &[
                    (
                        "profile",
                        Arg::Text(liquid_i18n::technical_detail(&self.profile)),
                    ),
                    ("active", active),
                ],
            )
        };
        let keyboard_help = if self.navigation.showing(Subview::Configuration) {
            ftext(
                self.lang,
                "forms-gui-tab-moves-between-fields-esc-goes-back-keep-preserves-value",
            )
        } else if self.navigation.showing(Subview::Resources) {
            self.resources.read(cx).help_text()
        } else if self.navigation.showing(Subview::JobSettings) {
            ftext(
                self.lang,
                "forms-gui-tab-moves-between-fields-ctrl-enter-reviews-or-saves-esc",
            )
        } else if self.navigation.showing(Subview::ProfileTools) {
            ftext(self.lang, "forms-gui-tools-shortcuts")
        } else if self.navigation.showing(Subview::BrowserIntegration) {
            ftext(self.lang, "browser-gui-keyboard")
        } else if self.navigation.section == Section::Settings {
            dtext(self.lang, "downloads-gui-keyboard-settings")
        } else if self.navigation.section == Section::Library {
            dtext(self.lang, "downloads-gui-keyboard-library")
        } else if self.navigation.section == Section::Automations {
            dtext(self.lang, "downloads-gui-keyboard-schedule")
        } else if self.navigation.section == Section::Queues {
            dtext(self.lang, "downloads-gui-keyboard-queues")
        } else if self.navigation.section == Section::Links {
            dtext(self.lang, "downloads-gui-keyboard-links")
        } else {
            dtext(self.lang, "downloads-gui-keyboard-help")
        };
        div()
            .size_full()
            .flex()
            .when(self.lang.is_rtl(), |root| root.flex_row_reverse())
            .bg(color(BACKGROUND))
            .text_color(color(TEXT))
            .text_size(px(14.))
            .font_family(cx.theme().font_family.clone())
            .track_focus(&self.root_focus)
            .key_context("LiquidDownloads")
            .on_drop::<ExternalPaths>(
                cx.listener(|this, paths, window, cx| this.drop_link_files(paths, window, cx)),
            )
            .on_drop::<ExternalLinkDrop>(
                cx.listener(|this, offer, window, cx| this.drop_external_links(offer, window, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleClipboard, _, cx| {
                if this.clipboard_visible() {
                    this.toggle_clipboard(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ReviewClipboard, window, cx| {
                if this.clipboard_links() {
                    this.review_clipboard(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &FilterClipboard, _, cx| {
                if this.clipboard_links() && this.clipboard.status().enabled() {
                    this.clipboard.change_filter();
                    cx.notify();
                }
            }))
            .on_action(
                cx.listener(|this, _: &NewDownload, window, cx| this.open_add(false, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ShowCommands, window, cx| this.open_palette(window, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleHelp, _, cx| {
                this.help_open = !this.help_open;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &OpenLinks, window, cx| {
                this.visit_section(Section::Links, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenQueues, window, cx| this.open_queues(window, cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.visit_section(Section::Settings, window, cx)
            }))
            .on_action(cx.listener(|this, _: &OpenLibrary, window, cx| {
                this.visit_section(Section::Library, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SearchDownloads, window, cx| {
                if this.navigation.home()
                    && this.navigation.section == Section::Downloads
                    && this.source_change.is_none()
                {
                    this.show_inspector = false;
                    this.search_requested = true;
                    this.compact_form_open = false;
                    cx.on_next_frame(window, |this, window, cx| {
                        if this.navigation.home()
                            && this.navigation.section == Section::Downloads
                            && this.source_change.is_none()
                            && !this.show_inspector
                        {
                            this.catalog_search
                                .read(cx)
                                .focus_handle(cx)
                                .focus(window, cx);
                        }
                    });
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &BackToList, window, cx| {
                if this.help_open {
                    this.help_open = false;
                    cx.notify();
                    return;
                }
                if this.navigation.home()
                    && this.navigation.section == Section::Downloads
                    && this.selection.reviewing()
                {
                    this.selection.dismiss_review();
                    if !this.selection.reviewing() {
                        this.list_focus.focus(window, cx);
                    }
                    cx.notify();
                    return;
                }
                if this.navigation.home()
                    && this.navigation.section == Section::Downloads
                    && (this.catalog_filter_open || this.catalog_queue_open)
                {
                    this.catalog_filter_open = false;
                    this.catalog_queue_open = false;
                    this.list_focus.focus(window, cx);
                    cx.notify();
                    return;
                }
                if this.navigation.showing(Subview::Configuration) {
                    this.configuration.update(cx, |view, cx| view.back(cx));
                    return;
                }
                if this.navigation.showing(Subview::Resources) {
                    this.resources.update(cx, |view, cx| view.back(cx));
                    return;
                }
                if this.navigation.showing(Subview::JobSettings) {
                    this.close_settings(window, cx);
                    return;
                }
                if this.navigation.showing(Subview::ProfileTools) {
                    this.tool_back(window, cx);
                    return;
                }
                if this.navigation.showing(Subview::BrowserIntegration) {
                    this.back_from_browser_settings(window, cx);
                    return;
                }
                if this.navigation.section == Section::Settings {
                    return;
                }
                if this.navigation.section == Section::Automations {
                    this.automations
                        .update(cx, |view, cx| view.back(window, cx));
                    return;
                }
                if this.navigation.section == Section::Library {
                    this.library.update(cx, |view, cx| view.back(window, cx));
                    return;
                }
                if this.navigation.section == Section::Queues {
                    this.queues.update(cx, |queues, cx| queues.back(window, cx));
                    return;
                }
                if this.navigation.section == Section::Links {
                    this.links.update(cx, |links, cx| links.back(window, cx));
                    return;
                }
                if this.source_change.is_some() {
                    this.source_back(window, cx);
                    return;
                }
                this.show_inspector = false;
                if this.navigation.section == Section::Downloads {
                    this.compact_form_open = false;
                    this.search_requested = false;
                }
                this.confirm_cancel = false;
                this.confirm_retry = None;
                this.list_focus.focus(window, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &PauseJob, _, cx| this.pause(cx)))
            .on_action(cx.listener(|this, _: &StartJob, _, cx| this.start(cx)))
            .on_action(cx.listener(|this, _: &ResumeJob, _, cx| this.resume(cx)))
            .on_action(cx.listener(|this, _: &SaveSettings, _, cx| this.save_settings(cx)))
            .on_action(cx.listener(|this, _: &RetryJob, window, cx| this.request_retry(window, cx)))
            .on_action(
                cx.listener(|this, _: &ReplaceSourceJob, window, cx| {
                    this.request_source(window, cx)
                }),
            )
            .child(self.sidebar(layout, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(self.header(layout, cx))
                    .when_some(self.drop_issue, |panel, issue| {
                        let message = issue.message(self.lang);
                        panel.child(
                            div()
                                .id("external-link-drop-error")
                                .role(Role::Alert)
                                .aria_label(message.clone())
                                .flex()
                                .items_center()
                                .px_5()
                                .py_2()
                                .gap_2()
                                .bg(color(PANEL))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .whitespace_normal()
                                        .text_color(color(ERROR_TEXT))
                                        .child(message),
                                )
                                .child(
                                    Button::new("dismiss-external-link-drop-error")
                                        .ghost()
                                        .small()
                                        .label(dtext(self.lang, "links-gui-drop-dismiss"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.drop_issue = None;
                                            cx.notify();
                                        })),
                                ),
                        )
                    })
                    // Keep the live node mounted while the reader is active, even with
                    // no selection. Reusing a removed node leaves Orca with a defunct object.
                    .when(window.is_a11y_active(), |root| {
                        root.child(
                            div()
                                .id("selected-job-phase")
                                .accessibility_id("selected-job-phase")
                                .absolute()
                                .size(px(1.))
                                .role(Role::Status)
                                .when_some(phase, |node, label| {
                                    node.aria_label(label).a11y_synthetic_children(|builder| {
                                        builder.parent_node().set_live(accesskit::Live::Polite);
                                    })
                                }),
                        )
                    })
                    .when(
                        self.clipboard_visible() && !self.clipboard_in_header(),
                        |panel| panel.child(self.clipboard_bar(cx)),
                    )
                    .when_some(self.pending_control.as_ref(), |this, pending| {
                        let status = control_status_message(pending, self.lang);
                        this.child(
                            div()
                                .id("job-control-status")
                                .role(Role::Group)
                                .aria_label(dtext(self.lang, "downloads-gui-job-operation"))
                                .px_5()
                                .py_3()
                                .bg(color(PANEL))
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .id("job-control-status-text")
                                        .role(Role::Status)
                                        .aria_label(status.clone())
                                        .flex_1()
                                        .min_w(px(0.))
                                        .whitespace_normal()
                                        .text_color(color(TEXT_SECONDARY))
                                        .child(status),
                                )
                                .when(pending.allows_inspection(), |this| {
                                    this.child(
                                        Button::new("inspect-pending-job-control")
                                            .label(dtext(
                                                self.lang,
                                                "downloads-gui-inspect-current",
                                            ))
                                            .disabled(
                                                !self.view.connected
                                                    || self.record_detail.pending(),
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.request_control_inspection(cx)
                                            })),
                                    )
                                }),
                        )
                    })
                    .when_some(
                        self.control_notice
                            .as_ref()
                            .filter(|_| self.notice_at.is_none()),
                        |this, pending| {
                            let notice = control_status_message(pending, self.lang);
                            this.child(
                                div()
                                    .id("job-control-result")
                                    .role(Role::Status)
                                    .aria_label(notice.clone())
                                    .px_5()
                                    .when(window.viewport_size().height <= px(600.), |notice| {
                                        notice.py_1()
                                    })
                                    .when(window.viewport_size().height > px(600.), |notice| {
                                        notice.py_3()
                                    })
                                    .min_w(px(0.))
                                    .whitespace_normal()
                                    .text_color(color(TEXT_SECONDARY))
                                    .child(notice.clone()),
                            )
                        },
                    )
                    .when(
                        self.batch_pending && self.navigation.section != Section::Links,
                        |this| {
                            this.child(accessible_note(
                                "batch-pending-elsewhere",
                                dtext(self.lang, "downloads-gui-pending-links"),
                            ))
                        },
                    )
                    .when(
                        self.resources_pending && !self.navigation.showing(Subview::Resources),
                        |this| {
                            this.child(accessible_note(
                                "resources-pending-elsewhere",
                                dtext(self.lang, "downloads-gui-pending-resources"),
                            ))
                        },
                    )
                    .when(
                        self.configuration_pending
                            && !self.navigation.showing(Subview::Configuration),
                        |this| {
                            this.child(accessible_note(
                                "configuration-pending-elsewhere",
                                dtext(self.lang, "downloads-gui-pending-configuration"),
                            ))
                        },
                    )
                    .when_some(error, |this, error| {
                        this.child(
                            div()
                                .id("client-error")
                                .px_5()
                                .py_3()
                                .bg(color(PANEL))
                                .text_color(color(ERROR_TEXT))
                                .role(Role::Alert)
                                .aria_label(error.clone())
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(div().flex_1().min_w(px(0.)).child(error))
                                .when(!self.view.connected, |this| {
                                    this.child(
                                        Button::new("reconnect")
                                            .label(dtext(self.lang, "downloads-gui-reconnect"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.home_observation.invalidate();
                                                this.worker = refresh::spawn_worker(
                                                    this.profile.clone(),
                                                    &this.command_notice,
                                                );
                                                this.issued_commands = 0;
                                                this.origin_query = None;
                                                this.selection.observe(None, false);
                                                this.batch_pending = false;
                                                this.queue_pending = false;
                                                this.configuration_pending = false;
                                                this.resources_pending = false;
                                                this.automations_pending = false;
                                                this.library_pending = false;
                                                this.view = this.worker.view();
                                                this.links
                                                    .update(cx, |links, cx| links.reconnected(cx));
                                                this.queues.update(cx, |queues, cx| {
                                                    queues.reconnected(cx)
                                                });
                                                this.configuration
                                                    .update(cx, |view, cx| view.reconnected(cx));
                                                this.resources
                                                    .update(cx, |view, cx| view.reconnected(cx));
                                                this.automations
                                                    .update(cx, |view, cx| view.reconnected(cx));
                                                this.profile_control
                                                    .update(cx, |view, cx| view.reconnected(cx));
                                                this.library
                                                    .update(cx, |view, cx| view.reconnected(cx));
                                                this.catalog.failed_send(dtext(
                                                    this.lang,
                                                    "downloads-gui-reconnected-catalog",
                                                ));
                                                if let Some(pending) = &mut this.pending_control {
                                                    pending.connection_replaced(0);
                                                }
                                                if this.record_detail.pending() {
                                                    this.record_detail.failed_send(dtext(
                                                        this.lang,
                                                        "downloads-gui-reconnected-detail",
                                                    ));
                                                }
                                                if let Some(submission) = &mut this.submission {
                                                    // The new worker has a fresh sequence. The
                                                    // original key still identifies an ambiguous
                                                    // durable Add accepted by the old connection.
                                                    submission.pending_after = None;
                                                }
                                                if let Some(change) = &mut this.source_change {
                                                    change.pending_after = None;
                                                    change.reviewing = false;
                                                }
                                                if let Some(editor) = &mut this.settings {
                                                    editor.pending_after = None;
                                                    if let SettingsKind::Mirrors {
                                                        reviewing, ..
                                                    } = &mut editor.kind
                                                    {
                                                        *reviewing = false;
                                                    }
                                                }
                                                this.local_error = None;
                                                cx.notify();
                                            })),
                                    )
                                }),
                        )
                    })
                    .child(
                        div()
                            .id("workspace-content")
                            .role(Role::Region)
                            .aria_label(self.navigation.section.label(self.lang))
                            .track_focus(&self.route_focus[self.navigation.focus_slot()])
                            .when(
                                self.navigation.showing(Subview::BrowserIntegration),
                                |content| {
                                    content
                                        .key_context("LiquidBrowserSettings")
                                        .on_action(cx.listener(
                                            |this, _: &RefreshBrowserStatus, _, cx| {
                                                this.refresh_browser_status(cx)
                                            },
                                        ))
                                        .on_action(cx.listener(
                                            |this, _: &BrowserStatusPageDown, _, cx| {
                                                this.scroll_browser_status(true, cx)
                                            },
                                        ))
                                        .on_action(cx.listener(
                                            |this, _: &BrowserStatusPageUp, _, cx| {
                                                this.scroll_browser_status(false, cx)
                                            },
                                        ))
                                },
                            )
                            .when(self.navigation.showing(Subview::JobSettings), |content| {
                                content.key_context("LiquidSettingsEditor")
                            })
                            .flex()
                            .flex_1()
                            .min_h(px(0.))
                            .min_w(px(0.))
                            .when(self.navigation.showing(Subview::Configuration), |this| {
                                this.child(self.configuration.clone())
                            })
                            .when(self.navigation.showing(Subview::Resources), |this| {
                                this.child(self.resources.clone())
                            })
                            .when(
                                self.navigation.showing(Subview::BrowserIntegration),
                                |this| this.child(self.browser_settings_panel(cx)),
                            )
                            .when(self.navigation.showing(Subview::ProfileTools), |this| {
                                this.child(self.tool_panel(layout, cx))
                            })
                            .when(
                                self.navigation.home() && self.navigation.section == Section::Links,
                                |this| {
                                    this.flex_col()
                                        .child(
                                            div()
                                                .flex()
                                                .gap_2()
                                                .flex_wrap()
                                                .px_6()
                                                .child(self.tool_launcher(Group::Discovery, cx))
                                                .child(self.tool_launcher(Group::Providers, cx)),
                                        )
                                        .child(self.links.clone())
                                },
                            )
                            .when(
                                self.navigation.home()
                                    && self.navigation.section == Section::Queues,
                                |this| this.child(self.queues.clone()),
                            )
                            .when(
                                self.navigation.home()
                                    && self.navigation.section == Section::Settings,
                                |this| this.child(self.settings_home(layout, cx)),
                            )
                            .when(
                                self.navigation.home()
                                    && self.navigation.section == Section::Library,
                                |this| {
                                    this.flex_col()
                                        .child(self.tool_launchers(
                                            &[
                                                Group::Media,
                                                Group::Uploads,
                                                Group::Sharing,
                                                Group::Workflows,
                                                Group::Automation,
                                            ],
                                            cx,
                                        ))
                                        .child(self.library.clone())
                                },
                            )
                            .when(
                                self.navigation.home()
                                    && self.navigation.section == Section::Automations,
                                |this| {
                                    this.flex_col()
                                        .child(self.tool_launchers(
                                            &[Group::Workflows, Group::Automation],
                                            cx,
                                        ))
                                        .child(self.automations.clone())
                                },
                            )
                            .when(self.navigation.showing(Subview::JobSettings), |this| {
                                this.child(self.settings_form(cx))
                            })
                            .when(reviewing_marks, |this| this.child(self.selection_panel(cx)))
                            .when(
                                self.navigation.home()
                                    && self.navigation.section == Section::Downloads
                                    && !reviewing_marks
                                    && !(narrow && inspect),
                                |this| {
                                    this.child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .min_h(px(0.))
                                            .when(self.compact_form_open, |col| {
                                                col.child(self.form(layout.short, cx))
                                            })
                                            .child(
                                                self.list(
                                                    layout.short || self.compact_form_open,
                                                    cx,
                                                ),
                                            ),
                                    )
                                },
                            )
                            .when(
                                self.navigation.home()
                                    && self.navigation.section == Section::Downloads
                                    && !reviewing_marks
                                    && inspect,
                                |this| {
                                    this.child(
                                        div()
                                            .h_full()
                                            .min_w(px(0.))
                                            .when(narrow, |this| this.flex_1())
                                            .when(!narrow, |this| {
                                                this.flex_shrink_0()
                                                    .w(px(372.))
                                                    .border_l_1()
                                                    .border_color(color(BORDER))
                                            })
                                            .child(self.inspector(
                                                narrow,
                                                narrow && !layout.small,
                                                cx,
                                            )),
                                    )
                                },
                            ),
                    )
                    .when(!self.profile_control.read(cx).docked(), |root| {
                        root.child(self.profile_control.clone())
                    })
                    .child(self.footer(profile_status, keyboard_help, layout, cx)),
            )
    }
}

fn display_locale(lang: Language) -> Locale {
    lang
}
fn ftext(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(display_locale(lang), key)
}
fn fformat(lang: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(display_locale(lang), key, args)
}
fn dtext(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(display_locale(lang), key)
}
fn dfmt(lang: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(display_locale(lang), key, args)
}
fn control_failure_text(failure: &ControlFailure, lang: Language) -> String {
    liquid_i18n::control_failure(display_locale(lang), failure)
}
fn technical_error_text(error: &str, lang: Language) -> String {
    control_failure_text(&ControlFailure::local(error, false), lang)
}
fn download_filter_label(filter: &JobFilter, lang: Language) -> String {
    match filter {
        JobFilter::All => dtext(lang, "downloads-gui-filter-all"),
        JobFilter::State(state) => liquid_i18n::job_state(display_locale(lang), state),
    }
}
fn download_priority_label(priority: liquid_protocol::queues::Priority, lang: Language) -> String {
    use liquid_protocol::queues::Priority;
    dtext(
        lang,
        match priority {
            Priority::Low => "downloads-gui-priority-low",
            Priority::Normal => "downloads-gui-priority-normal",
            Priority::High => "downloads-gui-priority-high",
        },
    )
}
fn download_origin(origin: liquid_protocol::queues::OptionOrigin, lang: Language) -> String {
    use liquid_protocol::queues::OptionOrigin;
    match origin {
        OptionOrigin::Explicit => dtext(lang, "downloads-gui-origin-custom"),
        OptionOrigin::Global => dtext(lang, "downloads-gui-origin-global"),
        OptionOrigin::Mixed => dtext(lang, "downloads-gui-origin-mixed"),
        OptionOrigin::GlobalRevision { revision } => dfmt(
            lang,
            "downloads-gui-origin-global-revision",
            &[("revision", Arg::Text(&revision.to_string()))],
        ),
        OptionOrigin::Profile { id, revision } => dfmt(
            lang,
            "downloads-gui-origin-profile",
            &[
                ("id", Arg::Text(&id.to_string())),
                ("revision", Arg::Text(&revision.to_string())),
            ],
        ),
        OptionOrigin::Batch { id, revision } => dfmt(
            lang,
            "downloads-gui-origin-batch",
            &[
                ("id", Arg::Text(&id.to_string())),
                ("revision", Arg::Text(&revision.to_string())),
            ],
        ),
        OptionOrigin::Queue { id, revision } => dfmt(
            lang,
            "downloads-gui-origin-queue",
            &[
                ("id", Arg::Text(&id.to_string())),
                ("revision", Arg::Text(&revision.to_string())),
            ],
        ),
    }
}
fn download_origins(origins: &liquid_protocol::options::PolicyOrigins, lang: Language) -> String {
    let mode = download_origin(origins.mode, lang);
    let streams = download_origin(origins.max_streams, lang);
    let rate = download_origin(origins.bytes_per_second, lang);
    dfmt(
        lang,
        "downloads-gui-policy-origins",
        &[
            ("mode", Arg::Message(&mode)),
            ("streams", Arg::Message(&streams)),
            ("rate", Arg::Message(&rate)),
        ],
    )
}
fn retired_detail(receipt: &RetiredRecord, lang: Language) -> String {
    dfmt(
        lang,
        "downloads-gui-retired-detail",
        &[
            ("id", Arg::Text(&receipt.id.to_string())),
            (
                "previous",
                Arg::Text(&receipt.previous_revision.to_string()),
            ),
            ("revision", Arg::Text(&receipt.revision.to_string())),
            ("sequence", Arg::Text(&receipt.sequence.to_string())),
        ],
    )
}

fn catalog_filters() -> [JobFilter; 12] {
    [
        JobFilter::All,
        JobFilter::State(JobState::Held),
        JobFilter::State(JobState::Queued),
        JobFilter::State(JobState::Transferring),
        JobFilter::State(JobState::Pausing),
        JobFilter::State(JobState::Paused),
        JobFilter::State(JobState::Cancelling),
        JobFilter::State(JobState::Finalizing),
        JobFilter::State(JobState::Completed),
        JobFilter::State(JobState::Cancelled),
        JobFilter::State(JobState::Failed),
        JobFilter::State(JobState::Interrupted),
    ]
}

fn catalog_row_slots(
    pending: Option<&PendingControl>,
    detail: &RecordDetail,
    snapshot: &liquid_protocol::Snapshot,
    page: Option<&JobPage>,
    range: Range<usize>,
) -> Vec<(Uuid, Option<Job>)> {
    range
        .filter_map(|index| {
            let id = page?.entries.get(index)?.job.id;
            Some((
                id,
                select_catalog_job(pending, detail, snapshot, page, Some(id)).cloned(),
            ))
        })
        .collect()
}

fn catalog_query_dirty(
    query: &JobQuery,
    filter: &JobFilter,
    queue: Option<Uuid>,
    search: &str,
) -> bool {
    query.filter != *filter || query.queue_id != queue || query.search != search
}

fn catalog_move_selection(
    page: Option<&JobPage>,
    selected: Option<Uuid>,
    forward: bool,
) -> Option<(usize, Uuid)> {
    let entries = &page?.entries;
    let last = entries.len().checked_sub(1)?;
    let current = selected.and_then(|id| entries.iter().position(|entry| entry.job.id == id));
    let index = match (current, forward) {
        (Some(index), true) => index.saturating_add(1).min(last),
        (Some(index), false) => index.saturating_sub(1),
        (None, _) => 0,
    };
    Some((index, entries[index].job.id))
}

fn catalog_selected_elsewhere(page: Option<&JobPage>, selected: Option<Uuid>) -> bool {
    selected.is_some_and(|id| {
        page.is_some_and(|page| !page.entries.iter().any(|entry| entry.job.id == id))
    })
}

fn receipt_route_allowed(pending: Option<&PendingControl>, id: Uuid) -> bool {
    pending.is_none_or(|pending| pending.intent().id != id || pending.is_finished())
}

fn catalog_scope_description(query: &JobQuery, lang: Language) -> String {
    let filter = download_filter_label(&query.filter, lang);
    let queue = query.queue_id.map(|id| id.to_string());
    match (queue.as_deref(), query.search.is_empty()) {
        (None, true) => dfmt(
            lang,
            "downloads-gui-scope-all",
            &[("filter", Arg::Message(&filter))],
        ),
        (None, false) => dfmt(
            lang,
            "downloads-gui-scope-search",
            &[
                ("filter", Arg::Message(&filter)),
                (
                    "search",
                    Arg::Text(liquid_i18n::technical_detail(&query.search)),
                ),
            ],
        ),
        (Some(queue), true) => dfmt(
            lang,
            "downloads-gui-scope-queue",
            &[
                ("filter", Arg::Message(&filter)),
                ("queue", Arg::Text(queue)),
            ],
        ),
        (Some(queue), false) => dfmt(
            lang,
            "downloads-gui-scope-queue-search",
            &[
                ("filter", Arg::Message(&filter)),
                ("queue", Arg::Text(queue)),
                (
                    "search",
                    Arg::Text(liquid_i18n::technical_detail(&query.search)),
                ),
            ],
        ),
    }
}

fn catalog_empty_copy(status: PageStatus, lang: Language) -> (String, String) {
    let (title, hint) = match status {
        PageStatus::Loading => ("downloads-gui-loading-title", "downloads-gui-loading-help"),
        PageStatus::Unavailable => ("downloads-gui-unread-title", "downloads-gui-unread-help"),
        PageStatus::Current => ("downloads-gui-empty-title", "downloads-gui-empty-help"),
    };
    (dtext(lang, title), dtext(lang, hint))
}

fn detail_visible(show_inspector: bool, selected: Option<Uuid>) -> bool {
    show_inspector && selected.is_some()
}

fn inspection_allowed(pending: Option<&PendingControl>, id: Uuid) -> bool {
    pending.is_none_or(|pending| pending.allows_inspection() && pending.intent().id == id)
}

fn source_control_matches(pending: &PendingControl, change: &SourceChange) -> bool {
    pending.intent().id == change.id
        && pending.intent().expected_revision == Some(change.revision)
        && matches!(
            (pending.intent().kind, change.renew),
            (ControlKind::RenewSource, true) | (ControlKind::ReplaceSource, false)
        )
}

fn settings_control_matches(pending: &PendingControl, editor: &SettingsEditor) -> bool {
    editor
        .job
        .as_ref()
        .is_some_and(|(id, _)| *id == pending.intent().id)
        && pending.intent().expected_revision == Some(editor.revision)
        && matches!(
            (&editor.kind, pending.intent().kind),
            (SettingsKind::Policy(_), ControlKind::SetPolicy)
                | (SettingsKind::Mirrors { .. }, ControlKind::SetMirrors)
        )
}

/// Only an exact settled control can close an editor. Rejections and explicit
/// reconciliation retain the captured revision and all entered values.
fn finish_source_edit(change: &mut SourceChange, pending: &PendingControl) -> Option<bool> {
    if change.pending_after.is_none()
        || !pending.is_finished()
        || !source_control_matches(pending, change)
    {
        return None;
    }
    if matches!(pending.phase(), ControlPhase::Settled) {
        return Some(true);
    }
    change.pending_after = None;
    change.reviewing = false;
    Some(false)
}

fn finish_settings_edit(editor: &mut SettingsEditor, pending: &PendingControl) -> Option<bool> {
    if editor.pending_after.is_none()
        || !pending.is_finished()
        || !settings_control_matches(pending, editor)
    {
        return None;
    }
    if matches!(pending.phase(), ControlPhase::Settled) {
        return Some(true);
    }
    editor.pending_after = None;
    if let SettingsKind::Mirrors { reviewing, .. } = &mut editor.kind {
        *reviewing = false;
    }
    Some(false)
}

fn control_status_message(pending: &PendingControl, lang: Language) -> String {
    let status = match pending.phase() {
        ControlPhase::AwaitingBarrier => dtext(lang, "downloads-gui-control-barrier"),
        ControlPhase::Indeterminate => dtext(lang, "downloads-gui-control-indeterminate"),
        ControlPhase::Reconciled => dtext(lang, "downloads-gui-control-reconciled"),
        phase => liquid_i18n::control_phase(display_locale(lang), phase),
    };
    let kind = liquid_i18n::control_kind(display_locale(lang), pending.intent().kind);
    let id = pending.intent().id.to_string();
    let mut text = dfmt(
        lang,
        "downloads-gui-control-summary",
        &[
            ("kind", Arg::Message(&kind)),
            ("id", Arg::Text(&id)),
            ("status", Arg::Message(&status)),
        ],
    );
    if let Some(job) = pending.job() {
        let state = liquid_i18n::job_state(display_locale(lang), &job.state);
        let revision = job.revision.to_string();
        text = dfmt(
            lang,
            "downloads-gui-control-observed-job",
            &[
                ("summary", Arg::Message(&text)),
                ("state", Arg::Message(&state)),
                ("revision", Arg::Text(&revision)),
            ],
        );
    } else if let Some(receipt) = pending.receipt() {
        let revision = receipt.revision.to_string();
        text = dfmt(
            lang,
            "downloads-gui-control-observed-retired",
            &[
                ("summary", Arg::Message(&text)),
                ("revision", Arg::Text(&revision)),
            ],
        );
    }
    if let Some(failure) = pending.failure() {
        let error = control_failure_text(failure, lang);
        text = dfmt(
            lang,
            "downloads-gui-control-error",
            &[
                ("summary", Arg::Message(&text)),
                ("error", Arg::Message(&error)),
            ],
        );
    }
    text
}

/// A delivered rejection belongs to the matching editor. Ambiguous results and
/// barrier notices remain global; display language never changes ownership.
pub(crate) fn control_result_presentation(
    pending: &PendingControl,
    error_owner: Option<(ControlKind, Uuid)>,
    lang: Language,
) -> Option<(Option<String>, String)> {
    if matches!(pending.phase(), ControlPhase::Rejected)
        && error_owner == Some((pending.intent().kind, pending.intent().id))
    {
        return None;
    }
    Some((
        pending
            .failure()
            .map(|failure| control_failure_text(failure, lang)),
        control_status_message(pending, lang),
    ))
}

fn sync_record_detail(detail: &mut RecordDetail, view: &ClientView) -> bool {
    let mut changed = detail.expire_superseded_read(Instant::now());
    changed |= detail.observe_view(view);
    if let Some(outcome) = &view.last_inspection {
        changed |= detail.apply(outcome);
    }
    for receipt in view
        .last_retirement
        .as_ref()
        .and_then(|outcome| outcome.result.as_ref().ok())
        .into_iter()
        .chain(
            view.last_add
                .as_ref()
                .and_then(|outcome| match outcome.result.as_ref().ok()? {
                    AddAcceptance::Retired(receipt) => Some(receipt),
                    _ => None,
                }),
        )
    {
        changed |= detail.retire(receipt);
    }
    changed
}

fn abbreviated_problem_notice(
    problem: &liquid_protocol::Problem,
    lang: Language,
) -> Option<String> {
    problem
        .abbreviated
        .then_some(dtext(lang, "downloads-gui-diagnostic-abbreviated"))
}

fn detail(
    id: &'static str,
    role: Role,
    label: impl Into<SharedString>,
    value: String,
    foreground: Hsla,
) -> impl IntoElement {
    let label = label.into();
    let node = div().id(id).accessibility_id(id).role(role);
    let text = format!("{label}: {value}");
    // AccessKit Label text lives in value. Its Windows adapter reads value
    // for the UIA name and ignores label; GPUI Text follows this contract.
    let node = if role == Role::Label {
        node.aria_value(text)
    } else {
        node.aria_label(text)
    };
    node.flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_size(px(12.))
                .text_color(color(MUTED))
                .child(label),
        )
        .child(div().text_color(foreground).child(value))
}

fn option_input(
    id: &'static str,
    label: impl Into<SharedString>,
    input: &Entity<InputState>,
    readonly: bool,
) -> AnyElement {
    let label = label.into();
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap_1()
        .min_w(px(0.))
        .child(
            div()
                .id(SharedString::from(format!("{id}-label")))
                .role(Role::Label)
                .aria_value(label.clone())
                .text_size(px(12.))
                .text_color(color(TEXT_SECONDARY))
                .child(label.clone()),
        )
        .child(
            field_input(input)
                .id(id)
                .accessibility_id(id)
                .aria_label(label)
                .readonly(readonly),
        )
        .into_any_element()
}

fn catalog_notice(id: &'static str, text: String) -> impl IntoElement {
    div().px_5().py_1().child(accessible_note(id, text))
}

fn accessible_note(id: &'static str, text: impl Into<SharedString>) -> AnyElement {
    let text: SharedString = text.into();
    div()
        .id(id)
        .w_full()
        .min_w(px(0.))
        .whitespace_normal()
        .role(Role::Label)
        .aria_value(text.clone())
        .text_size(px(12.))
        .text_color(color(TEXT_SECONDARY))
        .child(text)
        .into_any_element()
}

fn can_edit_policy(job: &Job) -> bool {
    matches!(job.state, JobState::Queued | JobState::Held) || can_retry(job)
}

fn can_start(job: &Job) -> bool {
    job.state == JobState::Held
}

fn can_edit_mirrors(job: &Job) -> bool {
    can_start(job) || can_retry(job)
}

fn source_change_description(change: &SourceChange, lang: Language) -> String {
    let consequence = if !change.reviewing {
        ftext(
            lang,
            "forms-gui-restart-starts-from-zero-and-keeps-the-old-partial-file",
        )
    } else if change.renew {
        ftext(
            lang,
            "forms-gui-the-engine-will-check-that-the-link-reaches-the-same",
        )
    } else {
        ftext(
            lang,
            "forms-gui-the-download-will-start-from-zero-with-the-new-link",
        )
    };
    fformat(
        lang,
        "forms-gui-source-change-description",
        &[
            (
                "name",
                Arg::Message(&liquid_i18n::display_value(&change.name)),
            ),
            ("consequence", Arg::Message(&consequence)),
            ("bytes", Arg::Text(&change.durable_bytes.to_string())),
        ],
    )
}

fn can_cancel(job: &Job) -> bool {
    matches!(
        job.state,
        JobState::Held
            | JobState::Queued
            | JobState::Transferring
            | JobState::Paused
            | JobState::Failed
            | JobState::Interrupted
    )
}

fn can_pause(job: &Job) -> bool {
    matches!(job.state, JobState::Queued | JobState::Transferring)
}

fn can_resume(job: &Job) -> bool {
    job.resumable
        && matches!(
            job.state,
            JobState::Paused | JobState::Interrupted | JobState::Failed
        )
}

fn can_retry(job: &Job) -> bool {
    matches!(
        job.state,
        JobState::Paused | JobState::Interrupted | JobState::Failed | JobState::Cancelled
    )
}

fn has_actions(job: &Job) -> bool {
    can_start(job)
        || can_pause(job)
        || can_resume(job)
        || can_retry(job)
        || can_cancel(job)
        || job.state == JobState::Pausing
}

fn recovery_hint(job: &Job, lang: Language) -> Option<String> {
    if job.verification == Verification::Mismatch {
        return Some(dtext(lang, "downloads-gui-recovery-mismatch"));
    }
    match job.state {
        JobState::Held => Some(dtext(lang, "downloads-gui-recovery-held")),
        JobState::Pausing => Some(dtext(lang, "downloads-gui-recovery-pausing")),
        JobState::Paused | JobState::Interrupted | JobState::Failed if job.resumable => {
            Some(dtext(lang, "downloads-gui-recovery-resumable"))
        }
        JobState::Paused | JobState::Interrupted | JobState::Failed => {
            Some(dtext(lang, "downloads-gui-recovery-unavailable"))
        }
        JobState::Cancelled => Some(dtext(lang, "downloads-gui-recovery-cancelled")),
        _ => None,
    }
}

fn state_color(state: &JobState) -> Hsla {
    color(match state {
        JobState::Completed => SUCCESS_TEXT,
        JobState::Failed => ERROR_TEXT,
        JobState::Interrupted | JobState::Cancelling | JobState::Pausing | JobState::Paused => {
            WARNING_TEXT
        }
        JobState::Transferring => PRIMARY,
        _ => TEXT_SECONDARY,
    })
}

fn phase_label(lang: Language, name: &str, state: &str) -> String {
    dfmt(
        lang,
        "downloads-gui-row-summary",
        &[
            ("name", Arg::Message(&liquid_i18n::display_value(name))),
            ("state", Arg::Message(state)),
        ],
    )
}

fn progress_text(job: &Job, lang: Language) -> String {
    let received = liquid_i18n::compact_bytes(display_locale(lang), job.received);
    if job.state == JobState::Completed {
        return received;
    }
    match job.total {
        Some(total) => dfmt(
            lang,
            "downloads-gui-progress",
            &[
                ("received", Arg::Message(&received)),
                (
                    "total",
                    Arg::Message(&liquid_i18n::compact_bytes(display_locale(lang), total)),
                ),
            ],
        ),
        None => dfmt(
            lang,
            "downloads-gui-progress-unknown",
            &[("received", Arg::Message(&received))],
        ),
    }
}

fn daemon_connection_status(view: &ClientView, lang: Language) -> String {
    if view.snapshot_current() {
        dtext(lang, "downloads-gui-connected")
    } else if view.connected {
        dtext(lang, "downloads-gui-connected-stale")
    } else if view.observation_error().is_some() {
        dtext(lang, "downloads-tui-unavailable")
    } else {
        dtext(lang, "downloads-gui-connecting")
    }
}

fn exact_bytes(lang: Language, value: u64) -> String {
    let locale = display_locale(lang);
    let exact = liquid_i18n::exact_bytes(locale, value);
    if value < 1024 {
        exact
    } else {
        dfmt(
            lang,
            "downloads-gui-compact-exact",
            &[
                (
                    "compact",
                    Arg::Message(&liquid_i18n::compact_bytes(locale, value)),
                ),
                ("exact", Arg::Message(&exact)),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fast_phases_converge_on_the_latest_name_without_repeating_progress() {
        let mut live = super::PhaseAnnouncement::default();
        let now = super::Instant::now();
        let later = |ms| now + super::Duration::from_millis(ms);
        let first = super::Uuid::from_u128(1);
        let second = super::Uuid::from_u128(2);
        let phase = |id, name: &str| Some((id, name.to_owned()));
        assert_eq!(
            live.observe(phase(first, "Queued"), now).as_deref(),
            Some("Queued")
        );
        assert_eq!(
            live.observe(phase(first, "Downloading"), later(40))
                .as_deref(),
            Some("Queued")
        );
        assert_eq!(
            live.observe(phase(first, "Failed"), later(70)).as_deref(),
            Some("Queued")
        );
        assert!(!live.due(later(100)));
        assert!(live.due(later(200)));
        assert_eq!(
            live.observe(phase(first, "Failed"), later(200)).as_deref(),
            Some("Failed")
        );
        assert!(!live.due(later(500)));
        live.observe(phase(first, "Failed"), later(500));
        assert_eq!(
            live.observe(phase(first, "Downloading"), later(501))
                .as_deref(),
            Some("Downloading")
        );
        assert_eq!(live.observe(phase(second, "Paused"), later(550)), None);
        assert_eq!(live.observe(None, later(560)), None);
        assert!(!live.due(later(800)));
        assert_eq!(
            live.observe(phase(second, "Completed"), later(800))
                .as_deref(),
            Some("Completed")
        );
    }

    #[cfg(feature = "headless-drop-tests")]
    mod compact_catalog {
        include!("compact_catalog_test.rs");
    }

    use super::{
        AddSubmission, HomeObservation, PresentationError, RetryConfirmation, SourceChange,
        abbreviated_problem_notice, can_cancel, can_edit_mirrors, can_edit_policy, can_pause,
        can_resume, can_retry, can_start, catalog_empty_copy, catalog_filters,
        catalog_move_selection, catalog_query_dirty, catalog_row_slots, catalog_scope_description,
        catalog_selected_elsewhere, control_result_presentation, control_status_message,
        daemon_connection_status, detail_visible, download_origin, finish_settings_edit,
        finish_source_edit, has_actions, inspection_allowed, receipt_route_allowed, recovery_hint,
        release_retired_intention, source_change_description, sync_record_detail,
    };
    use crate::{
        locale::Language,
        options::{SettingsEditor, SettingsKind},
    };
    use liquid_protocol::{
        Command, Job, JobState, Problem, Reply, StartMode, TransferMode, TransferPolicy, Uuid,
        Verification,
        catalog::{JobEntry, JobFilter, JobPage, JobQuery},
        catalog_client::select_catalog_job,
        client::{AddOutcome, ClientView, InspectionOutcome, RetirementOutcome},
        controls::{
            ControlFailure, ControlObservation, ControlOutcome, ControlPhase, PendingControl,
            select_controlled_job,
        },
        inspection::{InspectionRecord, RecordDetail, select_job},
        library::{AddAcceptance, RetiredRecord},
        normalize_sha256,
    };
    use std::path::PathBuf;

    fn home_view(profile_count: usize) -> ClientView {
        use liquid_protocol::{
            options::{
                PolicyOrigins, TransferDefaults, TransferProfile, TransferProfileConfig,
                TransferProfileSummary,
            },
            queues::OptionOrigin,
        };
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.transfer_defaults = TransferDefaults {
            revision: 9_007_199_254_740_993,
            policy: TransferPolicy {
                mode: TransferMode::Manual,
                max_streams: 3,
                bytes_per_second: Some(7654321),
            },
            directory: None,
        };
        view.snapshot.limits_revision = 9_007_199_254_740_994;
        view.snapshot.limits = liquid_protocol::GlobalLimits {
            active_jobs: 3,
            global_streams: 17,
            host_streams: 5,
            volume_writers: 2,
            global_bytes_per_second: Some(7654321),
            host_bytes_per_second: Some(1234567),
        };
        // Synthetic profile summaries exercise the count bound, not a real catalogue.
        view.snapshot.transfer_profiles = (0..profile_count)
            .map(|index| TransferProfileSummary {
                profile: TransferProfile {
                    id: Uuid::new_v4(),
                    revision: 1,
                    config: TransferProfileConfig {
                        name: format!("synthetic-{index}"),
                        overrides: Default::default(),
                    },
                },
                policy: TransferPolicy::default(),
                origins: PolicyOrigins::uniform(OptionOrigin::Global),
                directory: None,
                directory_origin: OptionOrigin::Global,
            })
            .collect();
        view
    }

    #[test]
    fn settings_home_never_treats_defaults_as_observed_and_keeps_last_known_on_reconnect() {
        let mut reading = HomeObservation::default();
        assert!(!reading.observe(&ClientView::default()));
        assert!(reading.last.is_none() && !reading.current);
        for lang in [Language::Es, Language::En] {
            let text = reading.presentation(lang);
            let unavailable = super::ftext(lang, "resources-home-observation-value-unavailable");
            assert_eq!(text.defaults, unavailable);
            assert_eq!(text.profiles, unavailable);
            assert_eq!(text.limits, unavailable);
            assert_eq!(
                text.status,
                super::ftext(lang, "resources-home-observation-unavailable")
            );
        }
        let mut view = home_view(2);
        assert!(reading.observe(&view));
        assert!(reading.current);
        let saved = reading.last.clone();
        assert!(!reading.observe(&view));
        view.snapshot_error = Some("Synthetic failed List; retain prior observation".into());
        view.snapshot.limits_revision = 1;
        view.snapshot.transfer_defaults = Default::default();
        view.snapshot.transfer_profiles.clear();
        assert!(reading.observe(&view));
        assert!(!reading.current);
        assert_eq!(reading.last, saved);
        for lang in [Language::Es, Language::En] {
            assert_eq!(
                reading.presentation(lang).status,
                super::ftext(lang, "resources-home-observation-last-known")
            );
        }
        // Replacing the worker resets its ClientView, but not this bounded cache.
        reading.invalidate();
        assert!(!reading.observe(&ClientView::default()));
        assert_eq!(reading.last, saved);
        let current = home_view(0);
        assert!(reading.observe(&current));
        assert!(reading.current);
        assert_eq!(reading.last.as_ref().unwrap().profiles_count, 0);
        assert_eq!(
            reading.last.as_ref().unwrap().defaults,
            current.snapshot.transfer_defaults
        );
        assert_eq!(
            reading.last.as_ref().unwrap().limits,
            current.snapshot.limits
        );
    }

    #[test]
    fn settings_home_validates_its_bounded_cache_and_preserves_exact_revisions_in_both_languages() {
        let mut reading = HomeObservation::default();
        let mut view = home_view(liquid_protocol::options::MAX_TRANSFER_PROFILES);
        assert!(reading.observe(&view));
        let saved = reading.last.clone();
        for lang in [Language::Es, Language::En] {
            let text = reading.presentation(lang);
            assert_eq!(
                text.status,
                super::ftext(lang, "resources-home-observation-current")
            );
            assert!(text.defaults.contains("9007199254740993"));
            assert!(text.limits.contains("9007199254740994"));
            assert!(
                text.profiles
                    .contains(&liquid_protocol::options::MAX_TRANSFER_PROFILES.to_string())
            );
            for line in [&text.status, &text.defaults, &text.profiles, &text.limits] {
                assert!(!line.contains("[resources-"));
            }
        }
        assert_ne!(
            reading.presentation(Language::Es).status,
            reading.presentation(Language::En).status
        );
        assert_eq!(reading.last, saved);
        view.snapshot.limits.active_jobs = 0;
        assert!(reading.observe(&view));
        assert!(!reading.current);
        assert_eq!(reading.last, saved);
        view = home_view(liquid_protocol::options::MAX_TRANSFER_PROFILES + 1);
        assert!(!reading.observe(&view));
        assert!(!reading.current);
        assert_eq!(reading.last, saved);
        view = home_view(0);
        view.snapshot.transfer_defaults.policy.max_streams = 0;
        assert!(!reading.observe(&view));
        assert_eq!(reading.last, saved);
        reading.invalidate();
        assert_eq!(reading.last, saved);
        assert!(!reading.current);
        assert!(reading.observe(&home_view(1)));
        assert!(reading.current);
        assert_eq!(reading.last.as_ref().unwrap().profiles_count, 1);
    }

    #[test]
    fn abbreviated_public_problem_has_a_translated_notice_without_changing_its_identity_fields() {
        let mut problem = Problem::new(
            "http_failed",
            "Public diagnostic",
            "Review the private record",
        );
        assert!(abbreviated_problem_notice(&problem, Language::En).is_none());
        problem.abbreviated = true;
        assert_eq!(
            abbreviated_problem_notice(&problem, Language::En).as_deref(),
            Some("Public diagnostic abbreviated; private record retained.")
        );
        assert_eq!(
            abbreviated_problem_notice(&problem, Language::Es).as_deref(),
            Some("Diagnóstico público abreviado; el registro privado se conserva.")
        );
        assert_eq!(problem.code, "http_failed");
        assert_eq!(problem.message, "Public diagnostic");
        assert_eq!(problem.action, "Review the private record");
    }

    #[test]
    fn daemon_connection_label_distinguishes_connected_stale_and_current_observations() {
        let mut view = ClientView::default();
        assert_eq!(daemon_connection_status(&view, Language::En), "Connecting…");
        view.error = Some("pipe unavailable".into());
        assert_eq!(daemon_connection_status(&view, Language::En), "Unavailable");
        view.error = None;
        view.connected = true;
        assert_eq!(daemon_connection_status(&view, Language::En), "Connected");
        view.snapshot_error = Some("List failed".into());
        assert_eq!(
            daemon_connection_status(&view, Language::En),
            "Connected · state outdated"
        );
        view.snapshot_error = None;
        view.error = Some("an unrelated owned command error".into());
        assert_eq!(daemon_connection_status(&view, Language::En), "Connected");
        assert!(view.error.is_some());
    }

    #[test]
    fn typed_control_failure_changes_language_without_classifying_diagnostic_words() {
        let problem = Problem::new(
            "revision_conflict",
            "Untranslated diagnostic mentions body_timeout and token=synthetic-only",
            "Keep the editor draft",
        );
        let error = PresentationError::Control(
            liquid_protocol::controls::ControlFailure::from_problem(problem.clone(), false),
        );
        let es = error.text(Language::Es);
        let en = error.text(Language::En);
        assert_ne!(es, en);
        for text in [&es, &en] {
            assert!(text.contains("revision_conflict"));
            assert!(!text.contains("body_timeout") && !text.contains("synthetic-only"));
            assert!(!text.contains("downloads-error-") && !text.contains("downloads-gui-"));
        }
        let PresentationError::Control(retained) = &error else {
            unreachable!()
        };
        assert_eq!(retained.problem.as_ref(), Some(&problem));
        assert!(!retained.indeterminate);
    }

    #[test]
    fn contextual_legacy_errors_are_not_reclassified_or_reassigned_by_language() {
        let local = "Owner's explicit source-editor error: revision_conflict is only text";
        let error = PresentationError::Legacy(local.to_owned());
        assert_eq!(error.text(Language::Es), local);
        assert_eq!(error.text(Language::En), local);
        assert!(matches!(error, PresentationError::Legacy(_)));
    }

    #[test]
    fn policy_origin_revision_stays_exact_above_the_floating_point_integer_range() {
        let id = Uuid::new_v4();
        let revision = 9_007_199_254_740_993_u64;
        let origin = liquid_protocol::queues::OptionOrigin::Profile { id, revision };
        for lang in [Language::Es, Language::En] {
            let rendered = download_origin(origin, lang);
            assert!(rendered.contains(&id.to_string()));
            assert!(rendered.contains(&revision.to_string()));
            assert!(!rendered.contains("downloads-gui-"));
        }
        assert_eq!(
            origin,
            liquid_protocol::queues::OptionOrigin::Profile { id, revision }
        );
    }

    #[test]
    fn downloaded_file_actions_follow_only_the_completed_revision() {
        let mut job = paused_job();
        let matches = |current: Option<&Job>, id, revision| {
            super::transfer_view::same_publication(current, id, revision)
        };
        assert!(!matches(Some(&job), job.id, job.revision));
        job.state = JobState::Completed;
        assert!(matches(Some(&job), job.id, job.revision));
        assert!(!matches(Some(&job), job.id, job.revision + 1));
        assert!(!matches(Some(&job), Uuid::new_v4(), job.revision));
        assert!(!matches(None, job.id, job.revision));
    }

    fn paused_job() -> Job {
        Job {
            placement: Default::default(),
            policy: Default::default(),
            metrics: Default::default(),
            mirror_origins: Vec::new(),
            id: Uuid::new_v4(),
            revision: 4,
            generation: 1,
            name: "fixture.bin".into(),
            source: "http://127.0.0.1".into(),
            destination: PathBuf::from("fixture.bin"),
            state: JobState::Paused,
            received: 512,
            durable_bytes: 256,
            resumable: true,
            total: Some(1024),
            expected_sha256: None,
            local_sha256: None,
            verification: Verification::NotRequested,
            problem: None,
        }
    }

    fn download_page(jobs: Vec<Job>) -> JobPage {
        let count = jobs.len();
        JobPage {
            request_id: Uuid::new_v4(),
            event_cursor: 0,
            query: JobQuery::default(),
            revision: liquid_protocol::catalog::JobRevision {
                membership: 1,
                ..Default::default()
            },
            total: count as u64,
            entries: jobs
                .into_iter()
                .enumerate()
                .map(|(index, job)| JobEntry {
                    job,
                    ordinal: (count - index) as u64,
                    observed_cursor: 0,
                })
                .collect(),
            older: None,
            newer: None,
        }
    }

    // Exercise the same correlation as the worker: a successful page replaces
    // its predecessor only for this request UUID, query and completion sequence.
    fn acknowledge_page(
        catalog: &mut super::CatalogView,
        view: &mut ClientView,
        read: &Command,
        sequence: u64,
        page: JobPage,
    ) {
        let Command::ListJobs { request_id, query } = read else {
            panic!("expected catalog read");
        };
        let page = JobPage {
            request_id: *request_id,
            query: query.clone(),
            ..page
        };
        view.last_jobs = Some(liquid_protocol::client::JobsOutcome {
            completed_command: sequence,
            request_id: *request_id,
            query: query.clone(),
            result: Ok(Box::new(page)),
        });
        catalog.reconcile(view);
    }

    #[test]
    fn search_reset_waits_for_the_matching_page_and_preserves_state_and_queue() {
        let mut catalog = super::CatalogView::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        let filtered = JobQuery {
            search: "東京".into(),
            filter: super::JobFilter::State(JobState::Completed),
            queue_id: Some(Uuid::new_v4()),
            ..Default::default()
        };
        let read = catalog.apply_query(filtered.clone(), 0).unwrap();
        let mut follow = super::CatalogFollow {
            clear_search: true,
            ..Default::default()
        };
        assert!(follow.clear_read(&mut catalog, 0).is_none());
        let mut page = download_page(vec![]);
        page.revision = view.snapshot.catalog.epochs.revision_for(&filtered);
        acknowledge_page(&mut catalog, &mut view, &read, 1, page);
        assert_eq!(catalog.query(), &filtered);
        let command = follow.clear_read(&mut catalog, 1).unwrap();
        let Command::ListJobs { query, .. } = &command else {
            panic!("catalog read")
        };
        assert_eq!(
            query,
            &JobQuery {
                search: String::new(),
                ..filtered.clone()
            }
        );
        assert_eq!(catalog.query(), &filtered);
        let mut page = download_page(vec![]);
        page.revision = view.snapshot.catalog.epochs.revision_for(query);
        acknowledge_page(&mut catalog, &mut view, &command, 2, page);
        assert_eq!(catalog.query(), query);
        assert!(follow.clear_read(&mut catalog, 2).is_none());
    }

    #[test]
    fn accepted_add_reloads_the_empty_first_page_only_on_its_own_page_receipt() {
        let mut catalog = super::CatalogView::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        let first = catalog.initial_request(0).unwrap();
        acknowledge_page(&mut catalog, &mut view, &first, 1, download_page(vec![]));
        let old_request = catalog.page().unwrap().request_id;
        let mut job = paused_job();
        job.state = JobState::Completed;
        let mut follow = super::CatalogFollow {
            accepted: Some(job.id),
            ..Default::default()
        };
        let now = super::Instant::now();
        // The Add ACK is durable before a subsequent Snapshot necessarily
        // reflects the new catalog epoch. The hot job alone never inserts a row.
        view.snapshot.jobs.push(job.clone());
        catalog.reconcile(&view);
        assert!(
            follow
                .next_read(&mut catalog, &view, true, 2, now)
                .is_none()
        );
        let read = follow
            .next_read(&mut catalog, &view, false, 2, now)
            .unwrap();
        assert!(
            follow
                .next_read(&mut catalog, &view, false, 3, now)
                .is_none()
        );
        assert!(
            matches!(&read, Command::ListJobs { request_id, .. }
                         if follow.automatic_page == Some(*request_id)),
            "only the automatic receipt preserves the reader's scroll position"
        );
        acknowledge_page(&mut catalog, &mut view, &first, 3, download_page(vec![]));
        assert!(catalog.pending());
        assert_eq!(catalog.page().unwrap().request_id, old_request);
        assert_eq!(catalog.page().unwrap().total, 0);
        acknowledge_page(
            &mut catalog,
            &mut view,
            &read,
            2,
            download_page(vec![job.clone()]),
        );
        assert!(
            catalog.pending(),
            "a prior completion cannot acknowledge the read"
        );
        acknowledge_page(
            &mut catalog,
            &mut view,
            &read,
            4,
            download_page(vec![job.clone()]),
        );
        let page = catalog.page().unwrap();
        assert_ne!(page.request_id, old_request);
        assert_eq!(page.total, 1);
        assert_eq!(
            (page.entries[0].job.id, &page.entries[0].job.state),
            (job.id, &JobState::Completed)
        );
        assert!(
            follow
                .next_read(
                    &mut catalog,
                    &view,
                    false,
                    4,
                    now + super::Duration::from_secs(30)
                )
                .is_none()
        );
    }

    #[test]
    fn external_membership_changes_coalesce_without_retrying_stale_receipts_or_errors() {
        let mut catalog = super::CatalogView::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        let first = catalog.initial_request(0).unwrap();
        acknowledge_page(&mut catalog, &mut view, &first, 1, download_page(vec![]));
        let mut follow = super::CatalogFollow::default();
        let now = super::Instant::now();
        let later = now + super::Duration::from_secs(5);
        view.snapshot.catalog.epochs.states = 300;
        assert!(
            follow
                .next_read(&mut catalog, &view, false, 1, now)
                .is_none()
        );
        view.snapshot.catalog.epochs.membership = 2;
        view.snapshot_error = Some("no current observation".into());
        assert!(
            follow
                .next_read(&mut catalog, &view, false, 1, now)
                .is_none()
        );
        view.snapshot_error = None;
        let read = follow
            .next_read(&mut catalog, &view, false, 1, now)
            .unwrap();
        acknowledge_page(&mut catalog, &mut view, &read, 2, download_page(vec![]));
        assert!(
            follow
                .next_read(&mut catalog, &view, false, 2, later)
                .is_none(),
            "a response behind the same observed epoch must not poll"
        );
        view.snapshot.catalog.epochs.membership = 3;
        assert!(
            follow
                .next_read(&mut catalog, &view, false, 2, now)
                .is_none()
        );
        view.snapshot.catalog.epochs.membership = 40;
        assert!(
            follow
                .next_read(&mut catalog, &view, false, 2, later)
                .is_some()
        );
        catalog.failed_send("refresh explicitly".into());
        view.snapshot.catalog.epochs.membership = 41;
        assert!(
            follow
                .next_read(
                    &mut catalog,
                    &view,
                    false,
                    3,
                    later + super::Duration::from_secs(5)
                )
                .is_none()
        );
    }

    #[test]
    fn following_the_first_page_preserves_the_applied_scope_and_never_moves_a_history_cursor() {
        use liquid_protocol::catalog::{JobCursor, PageDirection};
        let mut catalog = super::CatalogView::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        let query = JobQuery {
            search: "fixture".into(),
            ..Default::default()
        };
        let read = catalog.apply_query(query.clone(), 0).unwrap();
        let mut first = download_page(vec![paused_job()]);
        first.revision.names = Some(0);
        first.entries[0].ordinal = 2;
        first.total = 2;
        first.older = Some(JobCursor {
            revision: first.revision,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: 2,
            direction: PageDirection::Older,
        });
        acknowledge_page(&mut catalog, &mut view, &read, 1, first.clone());
        let now = super::Instant::now();
        let mut follow = super::CatalogFollow::default();
        view.snapshot.catalog.epochs.membership = 2;
        let refresh = follow
            .next_read(&mut catalog, &view, false, 1, now)
            .unwrap();
        assert!(matches!(&refresh, Command::ListJobs { query: applied, .. } if applied == &query));
        first.revision.membership = 2;
        first.older.as_mut().unwrap().revision = first.revision;
        acknowledge_page(&mut catalog, &mut view, &refresh, 2, first);
        let historical = catalog.navigate(PageDirection::Older, 2).unwrap();
        let mut second = download_page(vec![paused_job()]);
        second.revision.membership = 2;
        second.revision.names = Some(0);
        second.total = 2;
        acknowledge_page(&mut catalog, &mut view, &historical, 3, second);
        view.snapshot.catalog.epochs.membership = 3;
        follow.accepted = Some(Uuid::new_v4());
        let cursor = catalog.query().cursor.clone().unwrap();
        assert!(
            follow
                .next_read(
                    &mut catalog,
                    &view,
                    false,
                    3,
                    now + super::Duration::from_secs(5)
                )
                .is_none()
        );
        assert_eq!(catalog.query().cursor.as_ref(), Some(&cursor));
    }

    #[test]
    fn downloads_selection_uses_only_the_retained_page_and_keeps_external_detail_identity() {
        let jobs: Vec<_> = (0..32)
            .map(|index| {
                let mut job = paused_job();
                job.name = format!("cold-{index}.bin");
                job
            })
            .collect();
        let selected = jobs[23].id;
        let page = download_page(jobs);
        let mut snapshot = liquid_protocol::Snapshot::default();
        let external = paused_job();
        snapshot.jobs.push(external.clone());
        assert_eq!(page.entries.len(), 32);
        assert!(catalog_move_selection(None, Some(selected), true).is_none());
        assert!(
            catalog_move_selection(Some(&download_page(vec![])), Some(external.id), true).is_none()
        );
        assert_eq!(
            catalog_move_selection(Some(&page), Some(selected), true),
            Some((24, page.entries[24].job.id))
        );
        assert_eq!(
            catalog_move_selection(Some(&page), Some(page.entries[31].job.id), true),
            Some((31, page.entries[31].job.id))
        );
        assert_eq!(
            catalog_move_selection(Some(&page), Some(external.id), false),
            Some((0, page.entries[0].job.id))
        );
        assert!(catalog_selected_elsewhere(Some(&page), Some(external.id)));
        assert!(!catalog_selected_elsewhere(Some(&page), Some(selected)));
        assert_eq!(
            catalog_row_slots(
                None,
                &RecordDetail::default(),
                &snapshot,
                Some(&page),
                0..32
            )
            .len(),
            32
        );
        assert!(
            catalog_row_slots(None, &RecordDetail::default(), &snapshot, None, 0..32).is_empty(),
            "hot jobs do not invent a Downloads page"
        );
        let mut detail = RecordDetail::default();
        detail.begin(external.id, 0);
        detail.apply(&InspectionOutcome {
            completed_command: 1,
            id: external.id,
            result: Ok(InspectionRecord::Job(Box::new(external.clone()))),
        });
        snapshot.jobs.clear();
        assert_eq!(
            select_catalog_job(None, &detail, &snapshot, Some(&page), Some(selected))
                .unwrap()
                .id,
            selected
        );
        assert_eq!(
            select_catalog_job(None, &detail, &snapshot, Some(&page), Some(external.id))
                .unwrap()
                .id,
            external.id
        );
        assert!(select_catalog_job(None, &detail, &snapshot, None, Some(selected)).is_none());
        assert_eq!(
            detail.job(external.id).unwrap().id,
            external.id,
            "reading another page must not replace the selected detail"
        );
    }

    #[test]
    fn downloads_query_draft_and_applied_scope_remain_distinct_across_state_and_queue_changes() {
        let applied = JobQuery {
            search: "kept α_%.bin".into(),
            ..Default::default()
        };
        let queue = Uuid::new_v4();
        assert!(!catalog_query_dirty(
            &applied,
            &JobFilter::All,
            None,
            &applied.search
        ));
        assert!(catalog_query_dirty(
            &applied,
            &JobFilter::State(JobState::Paused),
            None,
            &applied.search
        ));
        assert!(catalog_query_dirty(
            &applied,
            &JobFilter::All,
            Some(queue),
            &applied.search
        ));
        assert!(catalog_query_dirty(
            &applied,
            &JobFilter::All,
            None,
            "edited 日本語"
        ));
        let caption = catalog_scope_description(&applied, Language::En);
        assert!(caption.contains("All") && caption.contains("kept α_%.bin"));
        assert!(!caption.contains("edited 日本語") && !caption.contains(&queue.to_string()));
        let scoped = JobQuery {
            filter: JobFilter::State(JobState::Failed),
            queue_id: Some(queue),
            ..applied
        };
        let caption = catalog_scope_description(&scoped, Language::En);
        assert!(
            caption.contains("Failed")
                && caption.contains(&queue.to_string())
                && caption.contains("kept α_%.bin")
        );
    }

    #[test]
    fn cold_page_controls_observe_scoped_barriers_and_receipts_before_hot_or_page_rows() {
        let job = paused_job();
        let page = download_page(vec![job.clone()]);
        let mut detail = RecordDetail::default();
        detail.select_id(job.id);
        let command = Command::Pause {
            id: job.id,
            expected_revision: Some(job.revision),
        };
        let mut pending = PendingControl::new(&command, 0).unwrap();
        let mut pausing = job.clone();
        pausing.revision += 1;
        pausing.state = JobState::Pausing;
        let ack = ControlOutcome::from_reply(&command, 1, Ok(Reply::Job(pausing))).unwrap();
        let mut actual = job.clone();
        actual.revision += 2;
        let mut view = ClientView {
            last_control: Some(ack.clone()),
            ..Default::default()
        };
        view.snapshot.jobs.push(actual.clone());
        assert!(pending.reconcile(&view));
        assert!(detail.observe_control(&pending));
        let observed = select_catalog_job(
            Some(&pending),
            &detail,
            &view.snapshot,
            Some(&page),
            Some(job.id),
        )
        .unwrap();
        assert_eq!(observed.state, JobState::Pausing);
        assert!(!can_resume(observed));
        view.last_control_observation = Some(ControlObservation::from_reply(
            &ack,
            Ok(Reply::Job(actual.clone())),
            false,
        ));
        assert!(pending.reconcile(&view));
        assert!(detail.observe_control(&pending));
        view.snapshot.jobs.clear();
        let observed =
            select_catalog_job(None, &detail, &view.snapshot, Some(&page), Some(job.id)).unwrap();
        assert_eq!(observed.revision, actual.revision);
        assert!(can_resume(observed));
        detail.retire(&RetiredRecord {
            id: actual.id,
            previous_revision: actual.revision,
            revision: actual.revision + 1,
            sequence: 21,
        });
        view.snapshot.jobs.push(actual);
        assert!(
            select_catalog_job(None, &detail, &view.snapshot, Some(&page), Some(job.id)).is_none()
        );
        let slots = catalog_row_slots(None, &detail, &view.snapshot, Some(&page), 0..1);
        assert_eq!(
            slots.len(),
            1,
            "a known receipt keeps its virtual-list slot"
        );
        assert_eq!(slots[0].0, job.id);
        assert!(
            slots[0].1.is_none(),
            "the slot is an explicit receipt placeholder, never a ghost Job"
        );
    }

    #[test]
    fn state_picker_exposes_all_retained_states_and_empty_copy_does_not_infer_zero_from_hot_absence()
     {
        let filters = catalog_filters();
        assert_eq!(filters[0], JobFilter::All);
        let states = [
            JobState::Held,
            JobState::Queued,
            JobState::Transferring,
            JobState::Pausing,
            JobState::Paused,
            JobState::Cancelling,
            JobState::Finalizing,
            JobState::Completed,
            JobState::Cancelled,
            JobState::Failed,
            JobState::Interrupted,
        ];
        for state in states {
            assert_eq!(
                filters
                    .iter()
                    .filter(|filter| **filter == JobFilter::State(state.clone()))
                    .count(),
                1
            );
            assert!(filters[0].matches(&state));
        }
        let mut catalog = super::CatalogView::default();
        let mut view = ClientView::default();
        let title = |catalog: &super::CatalogView, view: &ClientView| {
            let failed = !view.snapshot_current() && view.observation_error().is_some();
            catalog_empty_copy(catalog.page_status(view.connected, failed), Language::En).0
        };
        assert_eq!(title(&catalog, &view), "Loading downloads");
        view.snapshot_error = Some("service unavailable".into());
        assert_eq!(title(&catalog, &view), "Downloads unavailable");
        view.snapshot_error = None;
        view.connected = true;
        let first = catalog.initial_request(0).unwrap();
        assert_eq!(title(&catalog, &view), "Loading downloads");
        acknowledge_page(&mut catalog, &mut view, &first, 1, download_page(vec![]));
        assert_eq!(title(&catalog, &view), "No downloads in these results");
        // An empty previous page says nothing about the new query.
        assert!(catalog.refresh(1).is_some());
        assert_eq!(title(&catalog, &view), "Loading downloads");
        catalog.failed_send("lost response".into());
        assert_eq!(title(&catalog, &view), "Downloads unavailable");
    }

    #[test]
    fn cold_final_events_refresh_the_selected_detail_without_acknowledging_its_command() {
        let job = paused_job();
        let mut detail = RecordDetail::default();
        detail.begin(job.id, 0);
        detail.apply(&InspectionOutcome {
            completed_command: 1,
            id: job.id,
            result: Ok(InspectionRecord::Job(Box::new(job.clone()))),
        });
        let command = Command::Resume {
            id: job.id,
            expected_revision: Some(job.revision),
        };
        let mut pending = PendingControl::new(&command, 1).unwrap();
        let mut completed = job.clone();
        completed.revision = 7;
        completed.state = JobState::Completed;
        completed.received = completed.total.unwrap();
        completed.durable_bytes = completed.received;
        completed.resumable = false;
        let mut foreign = completed.clone();
        foreign.id = Uuid::new_v4();
        let mut view = ClientView {
            connected: true,
            events: vec![
                liquid_protocol::DurableEvent {
                    sequence: 15,
                    change: liquid_protocol::EventChange::Job {
                        job: Box::new(completed.clone()),
                    },
                },
                liquid_protocol::DurableEvent {
                    sequence: 16,
                    change: liquid_protocol::EventChange::Job {
                        job: Box::new(job.clone()),
                    },
                },
                liquid_protocol::DurableEvent {
                    sequence: 17,
                    change: liquid_protocol::EventChange::Job {
                        job: Box::new(foreign),
                    },
                },
            ],
            ..Default::default()
        };
        assert!(sync_record_detail(&mut detail, &view));
        assert!(view.snapshot.jobs.is_empty());
        assert_eq!(detail.job(job.id).unwrap().revision, 7);
        assert_eq!(detail.job(job.id).unwrap().state, JobState::Completed);
        assert!(!pending.reconcile(&view));
        assert_eq!(
            pending.phase(),
            ControlPhase::AwaitingAck,
            "a durable event is current state, not an operation-scoped acknowledgement"
        );
        let receipt = RetiredRecord {
            id: job.id,
            previous_revision: 7,
            revision: 8,
            sequence: 18,
        };
        view.events = vec![
            liquid_protocol::DurableEvent {
                sequence: 18,
                change: liquid_protocol::EventChange::Retired {
                    receipt: receipt.clone(),
                },
            },
            liquid_protocol::DurableEvent {
                sequence: 19,
                change: liquid_protocol::EventChange::Job {
                    job: Box::new(completed),
                },
            },
        ];
        assert!(sync_record_detail(&mut detail, &view));
        assert_eq!(detail.receipt(job.id), Some(&receipt));
        assert!(detail.job(job.id).is_none());
        assert!(!pending.reconcile(&view));
        assert!(
            !receipt_route_allowed(Some(&pending), job.id),
            "routing a Retired event must not discard the original control or unlock its editor"
        );
        assert!(
            receipt_route_allowed(Some(&pending), Uuid::new_v4()),
            "a receipt for another UUID cannot drop this control either"
        );
        pending.connection_replaced(0);
        assert!(!receipt_route_allowed(Some(&pending), job.id));
        view.last_inspection = Some(InspectionOutcome {
            completed_command: 2,
            id: job.id,
            result: Ok(InspectionRecord::Retired(receipt)),
        });
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Reconciled);
        assert!(receipt_route_allowed(Some(&pending), job.id));
    }

    #[test]
    fn rejected_control_has_one_error_owner_only_for_the_matching_operation_and_uuid() {
        let job = paused_job();
        let command = Command::SetJobQueue {
            id: job.id,
            expected_revision: Some(job.revision),
            selection: liquid_protocol::queues::Queue::general().selection(),
            priority: liquid_protocol::queues::Priority::Normal,
            inherit_policy: false,
        };
        let mut control = PendingControl::new(&command, 10).unwrap();
        let view = ClientView {
            connected: true,
            last_control: ControlOutcome::from_reply(
                &command,
                11,
                Ok(Reply::Error(Problem::new(
                    "revision_conflict",
                    "Profile changed",
                    "Refresh the preview",
                ))),
            ),
            ..Default::default()
        };
        assert!(control.reconcile(&view));
        assert_eq!(control.phase(), ControlPhase::Rejected);
        let owner = Some((liquid_protocol::controls::ControlKind::SetJobQueue, job.id));
        assert_eq!(
            control_result_presentation(&control, owner, Language::En),
            None
        );
        for other in [
            None,
            Some((
                liquid_protocol::controls::ControlKind::ApplyJobOptions,
                job.id,
            )),
            Some((
                liquid_protocol::controls::ControlKind::SetJobQueue,
                Uuid::new_v4(),
            )),
        ] {
            let (error, notice) =
                control_result_presentation(&control, other, Language::En).unwrap();
            assert!(error.unwrap().contains("revision_conflict"));
            assert!(notice.contains("Request rejected"));
        }
    }

    #[test]
    fn editor_error_ownership_cannot_silence_indeterminate_or_barrier_status() {
        let mut job = paused_job();
        let command = Command::Pause {
            id: job.id,
            expected_revision: Some(job.revision),
        };
        let owner = Some((liquid_protocol::controls::ControlKind::Pause, job.id));
        let mut control = PendingControl::new(&command, 10).unwrap();
        let mut view = ClientView {
            connected: true,
            last_control: ControlOutcome::from_reply(&command, 11, Err("Transport timeout".into())),
            ..Default::default()
        };
        assert!(control.reconcile(&view));
        let (error, notice) = control_result_presentation(&control, owner, Language::En).unwrap();
        assert!(error.unwrap().contains("Transport timeout"));
        assert!(notice.contains("Indeterminate result"));
        control = PendingControl::new(&command, 11).unwrap();
        job.state = JobState::Pausing;
        job.revision += 1;
        view.last_control = ControlOutcome::from_reply(&command, 12, Ok(Reply::Job(job)));
        assert!(control.reconcile(&view));
        let (error, notice) = control_result_presentation(&control, owner, Language::En).unwrap();
        assert!(error.is_none());
        assert!(notice.contains("write barrier"));
    }

    #[test]
    fn selected_detail_without_residency_keeps_its_identity_through_foreign_ack_and_refresh() {
        let job = paused_job();
        let mut detail = RecordDetail::default();
        detail.begin(job.id, 11);
        let mut view = ClientView {
            connected: true,
            last_inspection: Some(InspectionOutcome {
                completed_command: 12,
                id: job.id,
                result: Ok(InspectionRecord::Job(Box::new(job.clone()))),
            }),
            ..Default::default()
        };
        assert!(detail_visible(true, Some(job.id)));
        assert!(sync_record_detail(&mut detail, &view));
        assert_eq!(
            select_job(&detail, &view.snapshot, Some(job.id))
                .unwrap()
                .revision,
            4
        );
        assert!(view.snapshot.jobs.is_empty());
        let mut control = PendingControl::new(
            &Command::Resume {
                id: job.id,
                expected_revision: Some(job.revision),
            },
            11,
        )
        .unwrap();
        assert!(!control.reconcile(&view));
        assert!(!control.is_finished());
        detail.begin(job.id, 12);
        view.last_inspection.as_mut().unwrap().id = Uuid::new_v4();
        view.last_inspection.as_mut().unwrap().completed_command = 13;
        assert!(!sync_record_detail(&mut detail, &view));
        assert!(detail.pending());
        assert_eq!(detail.job(job.id).unwrap().id, job.id);
        view.last_inspection.as_mut().unwrap().id = job.id;
        view.last_inspection.as_mut().unwrap().completed_command = 12;
        assert!(!sync_record_detail(&mut detail, &view));
        assert!(detail.pending());
        view.last_inspection.as_mut().unwrap().completed_command = 13;
        assert!(sync_record_detail(&mut detail, &view));
        assert!(!detail.pending());
        assert!(
            !detail_visible(false, Some(job.id)),
            "Back hides but does not discard the slot"
        );
        assert_eq!(detail.job(job.id).unwrap().id, job.id);
    }

    #[test]
    fn receipt_outcome_invalidates_selected_detail_before_a_stale_snapshot_can_restore_it() {
        let job = paused_job();
        let mut detail = RecordDetail::default();
        detail.begin(job.id, 0);
        let mut view = ClientView {
            last_inspection: Some(InspectionOutcome {
                completed_command: 1,
                id: job.id,
                result: Ok(InspectionRecord::Job(Box::new(job.clone()))),
            }),
            ..Default::default()
        };
        assert!(sync_record_detail(&mut detail, &view));
        let receipt = RetiredRecord {
            id: job.id,
            previous_revision: 4,
            revision: 5,
            sequence: 33,
        };
        view.last_retirement = Some(RetirementOutcome {
            completed_command: 2,
            id: job.id,
            expected_revision: 4,
            result: Ok(receipt.clone()),
        });
        view.snapshot.jobs.push(job.clone());
        assert!(sync_record_detail(&mut detail, &view));
        assert!(select_job(&detail, &view.snapshot, Some(job.id)).is_none());
        assert_eq!(detail.receipt(job.id), Some(&receipt));
        detail.begin(job.id, 2);
        view.last_inspection.as_mut().unwrap().completed_command = 3;
        sync_record_detail(&mut detail, &view);
        assert!(detail.job(job.id).is_none());
        assert_eq!(detail.receipt(job.id), Some(&receipt));
        assert!(select_job(&detail, &view.snapshot, Some(job.id)).is_none());
    }

    #[test]
    fn superseded_inspect_copy_keeps_the_exact_revision_in_both_languages() {
        let revision = ((1u64 << 53) + 1).to_string();
        for (lang, prefix) in [
            (Language::En, "Record inspected · revision "),
            (Language::Es, "Registro consultado · revisión "),
        ] {
            let text = super::dfmt(
                lang,
                "downloads-gui-record-inspected",
                &[("revision", liquid_i18n::Arg::Text(&revision))],
            );
            assert!(
                text == format!("{prefix}{revision}")
                    || text == format!("{prefix}\u{2068}{revision}\u{2069}")
            );
        }
    }

    #[test]
    fn superseded_inspect_desktop_refresh_keeps_the_completed_record_guarded_until_fresh_read() {
        let old = paused_job();
        let mut done = old.clone();
        done.revision += 2;
        done.state = JobState::Completed;
        let mut detail = RecordDetail::default();
        detail.begin(old.id, 10);
        let mut view = ClientView {
            connected: true,
            last_inspection: Some(InspectionOutcome {
                id: old.id,
                completed_command: 11,
                result: Ok(InspectionRecord::Job(Box::new(old.clone()))),
            }),
            ..Default::default()
        };
        view.snapshot.cursor = 5;
        view.snapshot.jobs.push(done.clone());
        assert!(sync_record_detail(&mut detail, &view));
        assert!(detail.error().is_some());
        assert_eq!(detail.job(old.id).unwrap().state, JobState::Completed);
        assert!(detail.begin_superseded_read(old.id, 11, super::Instant::now()));
        sync_record_detail(&mut detail, &view);
        assert!(
            detail.pending(),
            "controls stay blocked after another poll of the old receipt"
        );
        view.last_inspection = Some(InspectionOutcome {
            id: done.id,
            completed_command: 12,
            result: Ok(InspectionRecord::Job(Box::new(done.clone()))),
        });
        assert!(sync_record_detail(&mut detail, &view));
        assert!(!detail.pending() && detail.error().is_none() && !detail.uncertain());
        assert_eq!(detail.job(old.id).unwrap().revision, done.revision);
    }

    #[test]
    fn snapshot_revision_missing_job_and_unrelated_error_do_not_confirm_a_control() {
        let mut job = paused_job();
        let mut pending = PendingControl::new(
            &Command::Pause {
                id: job.id,
                expected_revision: Some(4),
            },
            10,
        )
        .unwrap();
        let mut view = ClientView {
            connected: true,
            completed_commands: 11,
            ..Default::default()
        };
        assert!(!pending.reconcile(&view));
        view.snapshot.jobs.push(job.clone());
        assert!(!pending.reconcile(&view));
        job.revision = 5;
        view.snapshot.jobs[0] = job;
        view.command_error = Some("An unrelated operation failed".into());
        assert!(!pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::AwaitingAck);
        view.snapshot.jobs.clear();
        assert!(!pending.reconcile(&view));
        assert!(!pending.is_finished());
    }

    #[test]
    fn same_uuid_ack_for_another_operation_parameter_or_revision_cannot_finish_an_editor() {
        let mut job = paused_job();
        let policy = TransferPolicy {
            max_streams: 2,
            ..Default::default()
        };
        let command = Command::SetPolicy {
            id: job.id,
            expected_revision: Some(4),
            policy: policy.clone(),
        };
        let mut pending = PendingControl::new(&command, 10).unwrap();
        job.revision = 5;
        let wrong_commands = [
            Command::Pause {
                id: job.id,
                expected_revision: Some(4),
            },
            Command::SetPolicy {
                id: job.id,
                expected_revision: Some(4),
                policy: TransferPolicy {
                    max_streams: 3,
                    ..Default::default()
                },
            },
            Command::SetPolicy {
                id: job.id,
                expected_revision: Some(3),
                policy: policy.clone(),
            },
        ];
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        for other in wrong_commands {
            view.last_control = ControlOutcome::from_reply(&other, 11, Ok(Reply::Job(job.clone())));
            assert!(!pending.reconcile(&view));
            assert_eq!(pending.phase(), ControlPhase::AwaitingAck);
        }
        job.policy = policy;
        view.last_control = ControlOutcome::from_reply(&command, 11, Ok(Reply::Job(job)));
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Settled);
    }

    #[test]
    fn pausing_ack_waits_for_scoped_barrier_outside_snapshot_before_showing_paused() {
        let mut job = paused_job();
        let command = Command::Pause {
            id: job.id,
            expected_revision: Some(job.revision),
        };
        let mut pending = PendingControl::new(&command, 10).unwrap();
        let mut detail = RecordDetail::default();
        detail.select_id(job.id);
        job.state = JobState::Pausing;
        job.revision = 5;
        let outcome =
            ControlOutcome::from_reply(&command, 11, Ok(Reply::Job(job.clone()))).unwrap();
        let mut view = ClientView {
            connected: true,
            last_control: Some(outcome.clone()),
            ..Default::default()
        };
        assert!(pending.reconcile(&view));
        assert!(detail.observe_control(&pending));
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        assert!(!pending.is_finished());
        assert_eq!(detail.job(job.id).unwrap().state, JobState::Pausing);
        assert_eq!(
            select_controlled_job(Some(&pending), &detail, &view.snapshot, Some(job.id))
                .unwrap()
                .state,
            JobState::Pausing
        );
        assert!(control_status_message(&pending, Language::En).contains("write barrier"));
        assert!(!can_resume(detail.job(job.id).unwrap()));
        job.state = JobState::Paused;
        job.revision = 6;
        job.durable_bytes = job.received;
        view.last_control_observation = Some(ControlObservation::from_reply(
            &outcome,
            Ok(Reply::Job(job.clone())),
            false,
        ));
        assert!(view.snapshot.jobs.is_empty());
        assert!(pending.reconcile(&view));
        assert!(detail.observe_control(&pending));
        assert_eq!(pending.phase(), ControlPhase::Settled);
        assert_eq!(
            select_controlled_job(Some(&pending), &detail, &view.snapshot, Some(job.id))
                .unwrap()
                .state,
            JobState::Paused
        );
        assert_eq!(detail.job(job.id).unwrap().state, JobState::Paused);
        assert_eq!(detail.job(job.id).unwrap().durable_bytes, job.received);
        assert!(can_resume(detail.job(job.id).unwrap()));
        assert!(control_status_message(&pending, Language::En).contains("Confirmed state"));
    }

    #[test]
    fn indeterminate_control_allows_only_same_uuid_refresh_and_reports_current_state() {
        let mut job = paused_job();
        let command = Command::Pause {
            id: job.id,
            expected_revision: Some(4),
        };
        let mut pending = PendingControl::new(&command, 10).unwrap();
        let mut view = ClientView {
            connected: true,
            last_control: ControlOutcome::from_reply(
                &command,
                11,
                Err("Response timed out".into()),
            ),
            ..Default::default()
        };
        assert!(pending.reconcile(&view));
        assert!(pending.is_indeterminate());
        assert!(inspection_allowed(Some(&pending), job.id));
        assert!(!inspection_allowed(Some(&pending), Uuid::new_v4()));
        job.revision = 5;
        view.snapshot.jobs.push(job.clone());
        assert!(!pending.reconcile(&view));
        assert!(!pending.is_finished());
        view.last_inspection = Some(InspectionOutcome {
            completed_command: 12,
            id: job.id,
            result: Ok(InspectionRecord::Job(Box::new(job))),
        });
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Reconciled);
        let message = control_status_message(&pending, Language::En);
        assert!(message.contains("original request remains unconfirmed"));
        assert!(!message.contains("Confirmed state"));
    }

    #[test]
    fn replacing_connection_keeps_original_intention_until_fresh_same_uuid_inspection() {
        let mut job = paused_job();
        let command = Command::Pause {
            id: job.id,
            expected_revision: Some(4),
        };
        let mut pending = PendingControl::new(&command, 10).unwrap();
        pending.connection_replaced(0);
        job.revision = 5;
        let mut view = ClientView {
            connected: true,
            last_control: ControlOutcome::from_reply(&command, 11, Ok(Reply::Job(job.clone()))),
            ..Default::default()
        };
        assert!(!pending.reconcile(&view));
        assert!(pending.is_indeterminate());
        assert!(inspection_allowed(Some(&pending), job.id));
        view.last_inspection = Some(InspectionOutcome {
            completed_command: 1,
            id: Uuid::new_v4(),
            result: Ok(InspectionRecord::Job(Box::new(job.clone()))),
        });
        assert!(!pending.reconcile(&view));
        view.last_inspection.as_mut().unwrap().id = job.id;
        assert!(pending.reconcile(&view));
        assert_eq!(pending.phase(), ControlPhase::Reconciled);
        assert_eq!(pending.intent().expected_revision, Some(4));
        assert_eq!(pending.job().unwrap().revision, 5);
        assert!(
            control_status_message(&pending, Language::En)
                .contains("original request remains unconfirmed")
        );
    }

    #[test]
    fn rejected_source_and_mirror_edits_keep_their_drafts_and_captured_revision() {
        let job = paused_job();
        let mut source = SourceChange::new(&job);
        source.new_url = "https://example.test/replacement?token=fixture-only".into();
        source.reviewing = true;
        let command = source.command_for(&job).unwrap();
        source.pending_after = Some(10);
        let mut pending = PendingControl::new(&command, 10).unwrap();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.last_control = ControlOutcome::from_reply(
            &Command::RenewSource {
                id: job.id,
                new_url: source.new_url.clone(),
                expected_revision: Some(4),
            },
            11,
            Ok(Reply::Job(job.clone())),
        );
        assert!(!pending.reconcile(&view));
        assert_eq!(finish_source_edit(&mut source, &pending), None);
        assert!(source.pending_after.is_some());
        view.last_control = ControlOutcome::from_reply(
            &command,
            12,
            Ok(Reply::Error(Problem::new(
                "revision_conflict",
                "State changed",
                "Inspect current state",
            ))),
        );
        assert!(pending.reconcile(&view));
        assert_eq!(finish_source_edit(&mut source, &pending), Some(false));
        assert_eq!(source.revision, 4);
        assert_eq!(
            source.new_url,
            "https://example.test/replacement?token=fixture-only"
        );
        assert!(!source.reviewing);
        assert!(source.pending_after.is_none());
        assert!(!control_status_message(&pending, Language::En).contains("fixture-only"));

        let mut editor = SettingsEditor {
            job: Some((job.id, job.name)),
            revision: 4,
            pending_after: Some(12),
            kind: SettingsKind::Mirrors {
                inputs: vec![],
                reviewing: true,
            },
        };
        let command = Command::SetMirrors {
            id: job.id,
            urls: vec!["https://example.test/mirror".into()],
            expected_revision: Some(4),
        };
        let mut pending = PendingControl::new(&command, 12).unwrap();
        view.last_control = ControlOutcome::from_reply(
            &command,
            13,
            Ok(Reply::Error(Problem::new(
                "invalid_mirror",
                "Mirror refused",
                "Review sources",
            ))),
        );
        assert!(pending.reconcile(&view));
        assert_eq!(finish_settings_edit(&mut editor, &pending), Some(false));
        assert_eq!(editor.revision, 4);
        assert_eq!(editor.job.as_ref().unwrap().0, job.id);
        assert!(editor.pending_after.is_none());
        assert!(matches!(
            editor.kind,
            SettingsKind::Mirrors {
                reviewing: false,
                ..
            }
        ));
    }

    #[test]
    fn interrupted_and_failed_jobs_offer_cancel_before_retirement() {
        let mut job = paused_job();
        for state in [JobState::Interrupted, JobState::Failed] {
            job.state = state;
            assert!(can_cancel(&job));
        }
        for state in [
            JobState::Completed,
            JobState::Cancelled,
            JobState::Finalizing,
        ] {
            job.state = state;
            assert!(!can_cancel(&job));
        }
    }

    #[test]
    fn pausing_does_not_offer_actions_before_the_write_barrier() {
        let mut job = paused_job();
        assert!(can_resume(&job));
        assert!(can_cancel(&job));
        job.state = JobState::Pausing;
        assert!(!can_pause(&job));
        assert!(!can_resume(&job));
        assert!(!can_retry(&job));
        assert!(!can_cancel(&job));
        job.state = JobState::Paused;
        job.resumable = false;
        assert!(!can_resume(&job));
        assert!(can_retry(&job));
    }

    #[test]
    fn retry_confirmation_cannot_apply_to_another_job_or_revision() {
        let mut job = paused_job();
        let confirmation = RetryConfirmation {
            id: job.id,
            revision: job.revision,
            name: job.name.clone(),
            received: job.received,
            durable_bytes: job.durable_bytes,
        };
        assert!(matches!(
            confirmation.command_for(&job),
            Some(Command::Retry { id, expected_revision: Some(4) }) if id == job.id
        ));
        job.revision += 1;
        assert!(confirmation.command_for(&job).is_none());
        job.revision = confirmation.revision;
        job.id = Uuid::new_v4();
        assert!(confirmation.command_for(&job).is_none());
        job.id = confirmation.id;
        job.state = JobState::Transferring;
        assert!(confirmation.command_for(&job).is_none());
    }

    #[test]
    fn link_commands_require_review_same_identity_revision_and_capability() {
        let mut job = paused_job();
        let mut change = SourceChange::new(&job);
        change.new_url = "https://example.test/renew?token=fixture-only".into();
        assert!(change.command_for(&job).is_none());
        change.reviewing = true;
        assert!(
            matches!(change.command_for(&job), Some(Command::ReplaceSource { id, expected_revision: Some(4), new_url }) if id == job.id && new_url == change.new_url)
        );
        change.renew = true;
        assert!(matches!(
            change.command_for(&job),
            Some(Command::RenewSource { .. })
        ));
        job.resumable = false;
        assert!(change.command_for(&job).is_none());
        change.renew = false;
        assert!(change.command_for(&job).is_some());
        change.pending_after = Some(3);
        assert!(change.command_for(&job).is_none());
        change.pending_after = None;
        job.revision += 1;
        assert!(change.command_for(&job).is_none());
        job.revision = change.revision;
        job.id = Uuid::new_v4();
        assert!(change.command_for(&job).is_none());
    }

    #[test]
    fn link_confirmation_names_consequence_without_repeating_private_url() {
        let mut change = SourceChange::new(&paused_job());
        change.reviewing = true;
        change.new_url = "https://example.test/private?secret=fixture-only".into();
        let restart = source_change_description(&change, Language::En);
        assert!(restart.contains("fixture.bin"));
        assert!(restart.contains("start from zero"));
        assert!(restart.contains("old partial file and SHA-256 reference are kept"));
        assert!(
            restart
                .replace(['\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}'], "")
                .contains("256 B")
        );
        assert!(!restart.contains("private"));
        assert!(!restart.contains("fixture-only"));
        change.renew = true;
        let renewal = source_change_description(&change, Language::En);
        assert!(renewal.contains("same final resource, ETag and size"));
        assert!(!renewal.contains("start from zero"));
    }

    #[test]
    fn ambiguous_add_keeps_its_key_only_for_the_same_reference() {
        let url = "http://127.0.0.1/fixture.bin".to_owned();
        let destination = PathBuf::from("fixture.bin");
        let reference = normalize_sha256(&format!("  {}\n", "A1".repeat(32))).unwrap();
        let first = AddSubmission::for_draft(
            url.clone(),
            destination.clone(),
            Some(reference.clone()),
            TransferPolicy::default(),
            StartMode::Immediate,
            None,
        );
        let repeated = AddSubmission::for_draft(
            url.clone(),
            destination.clone(),
            Some(normalize_sha256(&"a1".repeat(32)).unwrap()),
            TransferPolicy::default(),
            StartMode::Immediate,
            Some(&first),
        );
        assert_eq!(first.idempotency_key, repeated.idempotency_key);
        assert!(matches!(
            repeated.command(),
            Command::Add { expected_sha256: Some(hash), .. } if hash == reference
        ));

        let changed = AddSubmission::for_draft(
            url.clone(),
            destination.clone(),
            Some("b2".repeat(32)),
            TransferPolicy::default(),
            StartMode::Immediate,
            Some(&first),
        );
        assert_ne!(first.idempotency_key, changed.idempotency_key);
        let removed = AddSubmission::for_draft(
            url.clone(),
            destination.clone(),
            None,
            TransferPolicy::default(),
            StartMode::Immediate,
            Some(&first),
        );
        assert_ne!(first.idempotency_key, removed.idempotency_key);
        assert!(matches!(
            removed.command(),
            Command::Add {
                expected_sha256: None,
                ..
            }
        ));

        // Once ACK clears the previous submission, another explicit Add is a
        // new intention even if the complete draft is identical.
        let after_ack = AddSubmission::for_draft(
            url,
            destination,
            Some(reference),
            TransferPolicy::default(),
            StartMode::Immediate,
            None,
        );
        assert_ne!(first.idempotency_key, after_ack.idempotency_key);
    }

    #[test]
    fn mismatch_explains_preservation_without_claiming_publication_or_authenticity() {
        let mut job = paused_job();
        job.state = JobState::Failed;
        job.verification = Verification::Mismatch;
        let hint = recovery_hint(&job, Language::Es).unwrap();
        assert!(hint.contains("temporal se conserva"));
        assert!(hint.contains("no se ha publicado"));
        assert!(!hint.contains("Reanudar"));
    }

    #[test]
    fn changing_transfer_options_creates_a_distinct_add_intention() {
        let first = AddSubmission::for_draft(
            "http://127.0.0.1/file".into(),
            "file.bin".into(),
            None,
            TransferPolicy::default(),
            StartMode::Immediate,
            None,
        );
        let policy = TransferPolicy {
            mode: TransferMode::Manual,
            max_streams: 4,
            bytes_per_second: Some(1024),
        };
        let changed = AddSubmission::for_draft(
            first.url.clone(),
            first.destination.clone(),
            None,
            policy.clone(),
            StartMode::Immediate,
            Some(&first),
        );
        assert_ne!(first.idempotency_key, changed.idempotency_key);
        assert!(matches!(changed.command(), Command::Add { policy: sent, .. } if sent == policy));
    }

    #[test]
    fn held_job_offers_start_and_configuration_without_resume_or_restart() {
        let mut job = paused_job();
        job.state = JobState::Held;
        assert!(can_start(&job));
        assert!(can_cancel(&job));
        assert!(can_edit_policy(&job));
        assert!(can_edit_mirrors(&job));
        assert!(has_actions(&job));
        assert!(!can_pause(&job));
        assert!(!can_resume(&job));
        assert!(!can_retry(&job));
        let hint = recovery_hint(&job, Language::Es).unwrap();
        assert!(hint.contains("No se descargará hasta que elijas Iniciar"));
        let mut source = SourceChange::new(&job);
        source.new_url = "https://example.test/file".into();
        source.reviewing = true;
        assert!(source.command_for(&job).is_none());
        source.renew = true;
        assert!(source.command_for(&job).is_none());
        for state in [
            JobState::Queued,
            JobState::Transferring,
            JobState::Paused,
            JobState::Cancelled,
        ] {
            job.state = state;
            assert!(!can_start(&job));
        }
    }

    #[test]
    fn changing_start_mode_is_a_new_add_intention() {
        let first = AddSubmission::for_draft(
            "https://example.test/file".into(),
            "file.bin".into(),
            None,
            TransferPolicy::default(),
            StartMode::Held,
            None,
        );
        let repeated = AddSubmission::for_draft(
            first.url.clone(),
            first.destination.clone(),
            None,
            first.policy.clone(),
            StartMode::Held,
            Some(&first),
        );
        assert_eq!(first.idempotency_key, repeated.idempotency_key);
        assert!(matches!(
            repeated.command(),
            Command::Add {
                start_mode: StartMode::Held,
                ..
            }
        ));
        let immediate = AddSubmission::for_draft(
            first.url.clone(),
            first.destination.clone(),
            None,
            first.policy.clone(),
            StartMode::Immediate,
            Some(&first),
        );
        assert_ne!(first.idempotency_key, immediate.idempotency_key);
        assert!(matches!(
            immediate.command(),
            Command::Add {
                start_mode: StartMode::Immediate,
                ..
            }
        ));
    }

    #[test]
    fn add_ack_matches_key_and_sequence_even_for_the_same_job_uuid() {
        let mut first = AddSubmission::for_draft(
            "https://example.test/file".into(),
            "file.bin".into(),
            None,
            TransferPolicy::default(),
            StartMode::Held,
            None,
        );
        let id = Uuid::new_v4();
        first.pending_after = Some(3);
        let mut reply = AddOutcome {
            completed_command: 3,
            idempotency_key: first.idempotency_key,
            result: Ok(AddAcceptance::Job(id)),
        };
        assert!(
            first.outcome(&reply).is_none(),
            "polls or older completions do not accept this Add"
        );
        reply.completed_command = 4;
        reply.idempotency_key = Uuid::new_v4();
        assert!(
            first.outcome(&reply).is_none(),
            "another Add cannot complete this intention"
        );
        reply.idempotency_key = first.idempotency_key;
        assert_eq!(first.outcome(&reply), Some(Ok(AddAcceptance::Job(id))));

        // A lost reply is retried with the original key. The daemon can return
        // the same UUID; a sequence/key acceptance still completes the retry.
        reply.result = Err(ControlFailure::transport("IPC timeout"));
        assert_eq!(
            first.outcome(&reply),
            Some(Err(ControlFailure::transport("IPC timeout")))
        );
        first.pending_after = None;
        assert!(first.outcome(&reply).is_none());
        let mut retried = AddSubmission::for_draft(
            first.url.clone(),
            first.destination.clone(),
            None,
            first.policy.clone(),
            StartMode::Held,
            Some(&first),
        );
        assert_eq!(retried.idempotency_key, first.idempotency_key);
        retried.pending_after = Some(4);
        assert!(retried.outcome(&reply).is_none());
        reply.completed_command = 5;
        reply.result = Ok(AddAcceptance::Job(id));
        assert_eq!(retried.outcome(&reply), Some(Ok(AddAcceptance::Job(id))));
        assert_eq!(first.url, retried.url);
        assert_eq!(first.destination, retried.destination);
    }

    // Command deliberately has no blanket PartialEq. Compare every field of
    // these form intentions instead of serializing or relying on redacted Debug.
    fn assert_same_form_command(actual: &Command, expected: &Command) {
        match (actual, expected) {
            (
                Command::Add {
                    start_mode: a_start,
                    policy: a_policy,
                    url: a_url,
                    destination: a_destination,
                    idempotency_key: a_key,
                    expected_sha256: a_sha,
                },
                Command::Add {
                    start_mode: b_start,
                    policy: b_policy,
                    url: b_url,
                    destination: b_destination,
                    idempotency_key: b_key,
                    expected_sha256: b_sha,
                },
            ) => {
                assert_eq!(a_start, b_start);
                assert_eq!(a_policy, b_policy);
                assert_eq!(a_url, b_url);
                assert_eq!(a_destination, b_destination);
                assert_eq!(a_key, b_key);
                assert_eq!(a_sha, b_sha);
            }
            (
                Command::AddToQueue {
                    start_mode: a_start,
                    url: a_url,
                    idempotency_key: a_key,
                    expected_sha256: a_sha,
                    options: a_options,
                },
                Command::AddToQueue {
                    start_mode: b_start,
                    url: b_url,
                    idempotency_key: b_key,
                    expected_sha256: b_sha,
                    options: b_options,
                },
            ) => {
                assert_eq!(a_start, b_start);
                assert_eq!(a_url, b_url);
                assert_eq!(a_key, b_key);
                assert_eq!(a_sha, b_sha);
                assert_eq!(a_options, b_options);
            }
            (
                Command::RenewSource {
                    id: a_id,
                    new_url: a_url,
                    expected_revision: a_revision,
                },
                Command::RenewSource {
                    id: b_id,
                    new_url: b_url,
                    expected_revision: b_revision,
                },
            )
            | (
                Command::ReplaceSource {
                    id: a_id,
                    new_url: a_url,
                    expected_revision: a_revision,
                },
                Command::ReplaceSource {
                    id: b_id,
                    new_url: b_url,
                    expected_revision: b_revision,
                },
            ) => {
                assert_eq!(a_id, b_id);
                assert_eq!(a_url, b_url);
                assert_eq!(a_revision, b_revision);
            }
            _ => panic!("form intention command kind changed"),
        }
    }

    #[test]
    fn typed_add_failure_preserves_problem_and_intention_while_language_changes() {
        let mut submission = AddSubmission::for_draft(
            "https://example.test/file?token=synthetic-only".into(),
            "fixture.bin".into(),
            Some("a1".repeat(32)),
            TransferPolicy::default(),
            StartMode::Held,
            None,
        );
        submission.pending_after = Some(8);
        let before = submission.command();
        let problem = Problem::new(
            "destination_exists",
            "Untranslated opaque diagnostic",
            "Choose another local file",
        );
        let failure = ControlFailure::from_problem(problem.clone(), false);
        let outcome = AddOutcome {
            completed_command: 9,
            idempotency_key: submission.idempotency_key,
            result: Err(failure.clone()),
        };
        let retained = submission.outcome(&outcome).unwrap().unwrap_err();
        assert_eq!(retained, failure);
        let presentation = PresentationError::from(retained);
        assert_ne!(
            presentation.text(Language::Es),
            presentation.text(Language::En)
        );
        for lang in [Language::Es, Language::En] {
            let text = presentation.text(lang);
            assert!(text.contains("destination_exists"));
            assert!(!text.contains("Untranslated opaque diagnostic"));
            assert!(!text.contains("[forms-") && !text.contains("[downloads-"));
        }
        let PresentationError::Control(retained) = presentation else {
            panic!("typed Add failure was flattened")
        };
        assert_eq!(retained.problem.as_ref(), Some(&problem));
        assert!(!retained.indeterminate);
        assert_same_form_command(&submission.command(), &before);
        assert_eq!(submission.pending_after, Some(8));
    }

    #[test]
    fn local_reference_error_renders_in_current_locale_without_diagnostic_parsing() {
        let error = PresentationError::Message(
            "forms-gui-the-sha-256-reference-must-contain-exactly-64-hexadecimal-characters",
        );
        let es = error.text(Language::Es);
        let en = error.text(Language::En);
        assert_ne!(es, en);
        assert!(es.contains("64") && en.contains("64"));
        assert!(es.contains("Corrígela") && en.contains("Correct it"));
        assert!(!es.contains("forms-gui-") && !en.contains("forms-gui-"));
        assert!(matches!(error, PresentationError::Message(_)));
    }

    #[test]
    fn source_confirmation_locales_preserve_exact_revision_url_and_command_kind() {
        let mut job = paused_job();
        job.revision = 9_007_199_254_740_993;
        for renew in [false, true] {
            let mut change = SourceChange::new(&job);
            change.new_url = "https://example.test/new?token=synthetic-only".into();
            change.reviewing = true;
            change.renew = renew;
            let before = change.command_for(&job).unwrap();
            let es = source_change_description(&change, Language::Es);
            let en = source_change_description(&change, Language::En);
            assert_ne!(es, en);
            for text in [&es, &en] {
                assert!(text.contains("256") && text.contains("SHA-256"));
                assert!(!text.contains("synthetic-only") && !text.contains("token="));
                assert!(!text.contains("forms-gui-"));
            }
            let command = change.command_for(&job).unwrap();
            assert!(
                matches!(&command,Command::RenewSource{expected_revision:Some(revision),..} if renew && *revision==job.revision)
                    || matches!(&command,Command::ReplaceSource{expected_revision:Some(revision),..} if !renew && *revision==job.revision)
            );
            assert_same_form_command(&command, &before);
        }
    }

    #[test]
    fn legacy_add_errors_keep_the_complete_intention_until_an_exact_replay_ack() {
        let existing = Uuid::new_v4();
        let unverified = liquid_protocol::Problem::new(
            "legacy_replay_unverifiable",
            "La clave ya está aceptada, pero falta evidencia para comparar este destino",
            &format!("Inspecciona el trabajo {existing}; conserva su clave"),
        );
        for start_mode in [StartMode::Held, StartMode::Immediate] {
            for error in [
                ControlFailure::transport("IPC timeout"),
                ControlFailure::local("Internal error", false),
                ControlFailure::from_problem(unverified.clone(), false),
            ] {
                let mut first = AddSubmission::for_draft(
                    "https://example.test/file?b=%2f&a=1".into(),
                    std::env::temp_dir().join("liquid-legacy-draft.bin"),
                    Some("a1".repeat(32)),
                    TransferPolicy {
                        mode: TransferMode::Manual,
                        max_streams: 3,
                        bytes_per_second: Some(12345),
                    },
                    start_mode,
                    None,
                )
                .with_queue(None, None);
                first.pending_after = Some(8);
                let mut outcome = AddOutcome {
                    completed_command: 9,
                    idempotency_key: first.idempotency_key,
                    result: Err(error.clone()),
                };
                assert_eq!(first.outcome(&outcome), Some(Err(error)));
                // The controller releases only the pending sequence on error.
                // A UUID inside a diagnostic is not an acceptance.
                first.pending_after = None;
                let mut replay = AddSubmission::for_draft(
                    first.url.clone(),
                    first.destination.clone(),
                    first.expected_sha256.clone(),
                    first.policy.clone(),
                    first.start_mode,
                    Some(&first),
                )
                .with_queue(None, Some(&first));
                assert_eq!(replay.idempotency_key, first.idempotency_key);
                assert!(matches!(replay.command(), Command::Add {
                    url, destination, expected_sha256, policy, start_mode: mode, idempotency_key,
                } if url == first.url
                    && destination == first.destination
                    && expected_sha256 == first.expected_sha256
                    && policy == first.policy
                    && mode == first.start_mode
                    && idempotency_key == first.idempotency_key));
                replay.pending_after = Some(9);
                assert!(replay.outcome(&outcome).is_none());
                outcome.completed_command = 10;
                outcome.result = Ok(AddAcceptance::Job(existing));
                assert_eq!(
                    replay.outcome(&outcome),
                    Some(Ok(AddAcceptance::Job(existing)))
                );
            }
        }
    }

    #[test]
    fn retired_add_keeps_key_until_exact_ack_and_explicit_new_intention() {
        let mut submission = Some(AddSubmission::for_draft(
            "https://example.test/file".into(),
            "file.bin".into(),
            None,
            TransferPolicy::default(),
            StartMode::Held,
            None,
        ));
        let key = submission.as_ref().unwrap().idempotency_key;
        submission.as_mut().unwrap().pending_after = Some(10);
        let receipt = liquid_protocol::library::RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 3,
            revision: 4,
            sequence: 9,
        };
        let mut result = AddOutcome {
            completed_command: 10,
            idempotency_key: key,
            result: Ok(AddAcceptance::Retired(receipt.clone())),
        };
        assert!(submission.as_ref().unwrap().outcome(&result).is_none());
        result.completed_command = 11;
        result.idempotency_key = Uuid::new_v4();
        assert!(submission.as_ref().unwrap().outcome(&result).is_none());
        result.idempotency_key = key;
        assert_eq!(
            submission.as_ref().unwrap().outcome(&result),
            Some(Ok(AddAcceptance::Retired(receipt.clone())))
        );
        let mut retained = Some(receipt);
        assert!(!release_retired_intention(&mut submission, &mut retained));
        assert_eq!(submission.as_ref().unwrap().idempotency_key, key);
        submission.as_mut().unwrap().pending_after = None;
        let old = submission.as_ref().unwrap();
        let repeated = AddSubmission::for_draft(
            old.url.clone(),
            old.destination.clone(),
            old.expected_sha256.clone(),
            old.policy.clone(),
            old.start_mode,
            Some(old),
        );
        assert_eq!(repeated.idempotency_key, key);
        assert!(release_retired_intention(&mut submission, &mut retained));
        assert!(submission.is_none() && retained.is_none());
        let new = AddSubmission::for_draft(
            repeated.url,
            repeated.destination,
            repeated.expected_sha256,
            repeated.policy,
            repeated.start_mode,
            None,
        );
        assert_ne!(new.idempotency_key, key);
    }

    #[test]
    fn configured_add_binds_queue_revision_and_inheritance_to_its_retry_key() {
        use liquid_protocol::queues::{Priority, Queue, QueueAddOptions, QueueDestination};
        let options = QueueAddOptions {
            fields: None,
            configuration_stamp: None,
            selection: Queue::general().selection(),
            priority: Priority::High,
            destination: QueueDestination::Inherited {
                name: "fixture.bin".into(),
            },
            policy_override: None,
        };
        let draft = |previous: Option<&AddSubmission>| {
            AddSubmission::for_draft(
                "https://example.test/file".into(),
                PathBuf::from("fixture.bin"),
                None,
                TransferPolicy::default(),
                StartMode::Held,
                previous,
            )
        };
        let first = draft(None).with_queue(Some(options.clone()), None);
        let retry = draft(Some(&first)).with_queue(Some(options.clone()), Some(&first));
        assert_eq!(retry.idempotency_key, first.idempotency_key);
        let Command::AddToQueue {
            start_mode,
            idempotency_key,
            options: sent,
            ..
        } = first.command()
        else {
            panic!("configured Add must use its typed daemon contract")
        };
        assert_eq!(start_mode, StartMode::Held);
        assert_eq!(idempotency_key, first.idempotency_key);
        assert_eq!(sent, options);
        let mut changed = options.clone();
        changed.selection.expected_revision += 1;
        assert_ne!(
            draft(Some(&first))
                .with_queue(Some(changed), Some(&first))
                .idempotency_key,
            first.idempotency_key
        );
        let mut changed = options;
        changed.policy_override = Some(TransferPolicy::default());
        assert_ne!(
            draft(Some(&first))
                .with_queue(Some(changed), Some(&first))
                .idempotency_key,
            first.idempotency_key,
            "equal values with explicit policy are another intention"
        );
        assert_ne!(
            draft(Some(&first))
                .with_queue(None, Some(&first))
                .idempotency_key,
            first.idempotency_key
        );
    }
}
