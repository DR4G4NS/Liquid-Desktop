use crate::{Language, absolute_output, safe_text};
use crossterm::{
    event::{
        DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind,
        KeyModifiers,
    },
    execute,
};
#[cfg(test)]
use liquid_protocol::catalog::JobFilter;
use liquid_protocol::{
    Command, Job, JobState, Snapshot, StartMode, TransferPolicy, Uuid,
    catalog::{MAX_JOB_SEARCH_BYTES, PageDirection},
    catalog_client::{CatalogView, PageStatus, select_catalog_job},
    client::{AddOutcome, ClientView, ClientWorker, FileImportWorker},
    controls::{ControlFailure, ControlKind, ControlPhase, PendingControl},
    inspection::RecordDetail,
    normalize_sha256,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Cell, Paragraph, Row, Table, TableState, Wrap},
};
use std::{
    io::{self, IsTerminal},
    path::PathBuf,
    time::{Duration, Instant},
};
use unicode_segmentation::UnicodeSegmentation;

const MAX_INPUT_BYTES: usize = 8192;
#[cfg(any(windows, unix))]
const MAX_PASTE_BYTES: usize = liquid_protocol::batch::MAX_BATCH_TEXT_BYTES;

/// A bounded chance to observe an already pending RPC result sooner. This only
/// chooses the UI input wait; it never confirms, retries or cancels a command.
#[derive(Default)]
struct ResponseBurst {
    pending: bool,
    deadline: Option<Instant>,
}

impl ResponseBurst {
    const ORDINARY_WAIT: Duration = Duration::from_millis(250);
    const QUICK_WAIT: Duration = Duration::from_millis(16);
    const BUDGET: Duration = Duration::from_millis(500);

    fn observe(&mut self, issued: u64, completed: u64, connected: bool) {
        if issued == completed {
            self.pending = false;
            self.deadline = None;
        } else if !connected {
            // Keep the pending-period latch: reconnecting or another send in
            // this unresolved backlog cannot repeatedly open new bursts.
            self.pending = true;
            self.deadline = None;
        }
    }

    fn accepted(&mut self, now: Instant, connected: bool) {
        if !self.pending {
            self.pending = true;
            self.deadline = connected.then(|| now + Self::BUDGET);
        }
    }

    fn timeout(&mut self, now: Instant) -> Duration {
        if let Some(remaining) = self
            .deadline
            .and_then(|deadline| deadline.checked_duration_since(now))
            .filter(|remaining| !remaining.is_zero())
        {
            Self::QUICK_WAIT.min(remaining)
        } else {
            self.deadline = None;
            Self::ORDINARY_WAIT
        }
    }
}

/// Keep label separators meaningful on ASCII-only terminals.
pub(crate) fn terminal_char(ch: char, ascii: bool) -> char {
    match ch {
        '·' if ascii => '|',
        non_ascii if ascii && !non_ascii.is_ascii() => '?',
        other => other,
    }
}

/// Windows' in-box ConPTY assigns a second cell to optional vowel marks.
/// A fully vocalized label can then push subsequent rows one column off.
/// Use ordinary unvocalized Arabic for UI copy there. Never apply this to
/// input, paths, job names, protocol values or other user-provided text.
fn terminal_label(lang: Language, mut label: String) -> String {
    if cfg!(windows) && lang == Language::Ar {
        label.retain(|ch| !matches!(ch, '\u{064b}'..='\u{0652}'));
    }
    label
}

fn terminal_translation(lang: Language, key: &'static str) -> String {
    terminal_label(lang, liquid_i18n::text(lang, key))
}

#[path = "schedule_tui.rs"]
mod automations;
#[path = "batch.rs"]
mod batch;
#[path = "browser_tui.rs"]
mod browser_status;
#[path = "catalog_tui.rs"]
mod catalog;
#[path = "chrome_tui.rs"]
mod chrome;
#[path = "commands_tui.rs"]
mod commands;
#[path = "configuration_tui.rs"]
mod configuration;
#[path = "filename_tui.rs"]
mod filename;
#[path = "input_tui.rs"]
mod input;
#[path = "job_options_tui.rs"]
mod job_options;
#[path = "jobs_tui.rs"]
mod jobs;
#[path = "library_tui.rs"]
mod library;
#[path = "selection_tui.rs"]
mod multiselect;
#[path = "packages_tui.rs"]
mod packages;
#[path = "queue_tui.rs"]
mod queues;
#[path = "settings.rs"]
mod settings;
#[path = "settings_hub.rs"]
mod settings_hub;
#[path = "storage_quotas_tui.rs"]
mod storage_quotas;
#[path = "tools_tui.rs"]
mod tools;
#[path = "transfer_history_tui.rs"]
mod transfer_history;

#[cfg(unix)]
#[path = "unix_input.rs"]
mod unix_input;
#[cfg(any(windows, unix))]
#[path = "vt_input.rs"]
mod vt_input;
#[cfg(unix)]
use unix_input::UnixInput as InputSource;

#[cfg(windows)]
#[path = "windows_input.rs"]
mod windows_input;
#[cfg(windows)]
use windows_input::WindowsInput as InputSource;
#[cfg(windows)]
#[path = "windows_paste.rs"]
mod windows_paste;

#[cfg(not(any(windows, unix)))]
struct InputSource;
#[cfg(not(any(windows, unix)))]
impl InputSource {
    fn new() -> io::Result<Self> {
        Ok(Self)
    }
    fn read(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        if crossterm::event::poll(timeout)? {
            crossterm::event::read().map(Some)
        } else {
            Ok(None)
        }
    }
    fn restore(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The cursor is a byte offset at an extended grapheme boundary.
#[derive(Clone, Debug, Default)]
struct Field {
    value: String,
    cursor: usize,
}

impl Field {
    fn boundary_at_or_after(&self, offset: usize) -> usize {
        self.value
            .grapheme_indices(true)
            .map(|(index, _)| index)
            .find(|index| *index >= offset)
            .unwrap_or(self.value.len())
    }

    fn previous_boundary(&self) -> usize {
        self.value
            .grapheme_indices(true)
            .rfind(|(index, _)| *index < self.cursor)
            .map_or(0, |(index, _)| index)
    }

    fn erase(&mut self, start: usize, end: usize) {
        self.value.replace_range(start..end, "");
        // Deletion can join the former neighbors into a new cluster.
        self.cursor = self.boundary_at_or_after(start);
    }

    fn insert(&mut self, text: &str) -> bool {
        if text.chars().any(char::is_control)
            || self.value.len().saturating_add(text.len()) > MAX_INPUT_BYTES
        {
            return false;
        }
        self.value.insert_str(self.cursor, text);
        self.cursor = self.boundary_at_or_after(self.cursor + text.len());
        true
    }
    fn key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.value.clear();
                self.cursor = 0;
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.insert(&c.to_string());
            }
            KeyCode::Left => self.cursor = self.previous_boundary(),
            KeyCode::Right => self.cursor = self.boundary_at_or_after(self.cursor + 1),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.value.len(),
            KeyCode::Backspace => self.erase(self.previous_boundary(), self.cursor),
            KeyCode::Delete => self.erase(self.cursor, self.boundary_at_or_after(self.cursor + 1)),
            _ => {}
        }
    }
}

#[derive(Clone)]
struct AddForm {
    defaults_pending: bool,
    suggested_destination: bool,
    check_required: bool,
    sources_open: bool,
    sources_scroll: u16,
    queue: Option<queues::AddQueue>,
    url: Field,
    destination: Field,
    expected_sha256: Field,
    focus: usize,
    reference_open: bool,
    reference_focus: usize,
    policy: TransferPolicy,
    idempotency_key: Uuid,
    submitted: Option<(String, PathBuf, Option<String>, TransferPolicy, StartMode)>,
}
impl Default for AddForm {
    fn default() -> Self {
        Self {
            defaults_pending: true,
            suggested_destination: false,
            check_required: false,
            sources_open: false,
            sources_scroll: 0,
            queue: None,
            url: Field::default(),
            destination: Field::default(),
            expected_sha256: Field::default(),
            focus: 0,
            reference_open: false,
            reference_focus: 0,
            policy: TransferPolicy::default(),
            idempotency_key: Uuid::new_v4(),
            submitted: None,
        }
    }
}
impl AddForm {
    const PLACEHOLDER: &'static str = "download.bin";

    fn missing_field(&self) -> Option<usize> {
        [&self.url, &self.destination]
            .iter()
            .position(|field| field.value.trim().is_empty())
    }

    fn has_placeholder(&self) -> bool {
        self.suggested_destination
            && self.submitted.is_none()
            && self.destination.value == Self::PLACEHOLDER
            && self.destination.cursor == self.destination.value.len()
    }

    /// Only a fresh queue default is replaceable. A name typed by the user,
    /// including the literal "download.bin", always belongs to their draft.
    fn insert_destination(&mut self, text: &str) -> bool {
        if self.has_placeholder() && !text.is_empty() {
            let mut replacement = Field::default();
            if !replacement.insert(text) {
                return false;
            }
            self.destination = replacement;
        } else if !self.destination.insert(text) {
            return false;
        }
        self.suggested_destination = false;
        true
    }

    fn adopt_defaults(&mut self, snapshot: &Snapshot) {
        if !self.defaults_pending {
            return;
        }
        if self.queue.is_some()
            || !self.url.value.is_empty()
            || !self.destination.value.is_empty()
            || !self.expected_sha256.value.is_empty()
            || self.submitted.is_some()
            || self.policy != TransferPolicy::default()
        {
            self.defaults_pending = false;
            return;
        }
        let Some(summary) = snapshot
            .queues
            .iter()
            .find(|s| s.queue.id == liquid_protocol::queues::GENERAL_QUEUE_ID)
        else {
            return;
        };
        let Some(resolved) = &summary.resolved else {
            return;
        };
        self.policy = resolved.policy.clone();
        let inherit_directory = resolved.directory.is_some();
        if inherit_directory {
            self.destination = configuration::field(Self::PLACEHOLDER.into());
            self.suggested_destination = true;
        }
        self.queue = Some(queues::AddQueue {
            resolved: Some(Box::new(resolved.clone())),
            fields: Default::default(),
            stamp: Some(resolved.stamp.clone()),
            selection: summary.queue.selection(),
            name: summary.queue.config.name.clone(),
            priority: liquid_protocol::queues::Priority::Normal,
            inherit_policy: true,
            inherit_directory,
        });
        self.defaults_pending = false;
    }
}

#[derive(Clone, Copy)]
enum SourceStep {
    Edit,
    Confirm,
    Waiting,
}

#[derive(Clone)]
struct SourceForm {
    return_detail: bool,
    id: Uuid,
    revision: u64,
    name: String,
    origin: String,
    durable: u64,
    can_renew: bool,
    renew: bool,
    url: Field,
    focus: usize,
    step: SourceStep,
}

impl SourceForm {
    fn new(job: &Job) -> Self {
        Self {
            return_detail: false,
            id: job.id,
            revision: job.revision,
            name: job.name.clone(),
            origin: job.source.clone(),
            durable: job.durable_bytes,
            can_renew: can_resume(job),
            renew: false,
            url: Field::default(),
            focus: 0,
            step: SourceStep::Edit,
        }
    }
}

enum Mode {
    Automations,
    Library,
    SettingsHome,
    BrowserSettings,
    TransferSettings,
    ProfileSettings,
    JobOptions(job_options::Screen),
    Queues,
    QueueOptions(queues::Selector),
    CatalogQueue(jobs::QueueFilter),
    Links,
    Downloads,
    Add(AddForm),
    ReplaceSource(SourceForm),
    Settings(settings::Form),
    Detail,
    ConfirmCancel {
        id: Uuid,
        revision: u64,
        name: String,
    },
    ConfirmRetry {
        id: Uuid,
        revision: u64,
        name: String,
        received: u64,
        durable: u64,
    },
    ConfirmExit,
    Help,
}

#[allow(
    clippy::large_enum_variant,
    reason = "Commands are bounded control-plane values; keep them inline without another allocation per command"
)]
enum Effect {
    None,
    ReadBrowserStatus,
    Tool(Command),
    LookupFilename(Command),
    CopyLink(liquid_protocol::providers::SecretToken),
    Send(Command),
    ImportFiles {
        request_id: Uuid,
        paths: Vec<PathBuf>,
    },
    CancelImport {
        request_id: Uuid,
    },
    Exit,
}

#[derive(Clone, Copy)]
struct Theme {
    base: Style,
    accent: Style,
    muted: Style,
    selected: Style,
    error: Style,
    success: Style,
}

impl Theme {
    fn detect(no_color: bool) -> Self {
        Self::for_terminal(
            no_color || std::env::var_os("NO_COLOR").is_some(),
            &std::env::var("TERM").unwrap_or_default(),
            &std::env::var("COLORTERM").unwrap_or_default(),
            std::env::var_os("WT_SESSION").is_some(),
        )
    }
    fn for_terminal(no_color: bool, term: &str, color_term: &str, windows_terminal: bool) -> Self {
        if no_color || term.eq_ignore_ascii_case("dumb") {
            return Self {
                base: Style::default(),
                accent: Style::default().add_modifier(Modifier::BOLD),
                muted: Style::default(),
                selected: Style::default().add_modifier(Modifier::REVERSED),
                error: Style::default().add_modifier(Modifier::BOLD),
                success: Style::default(),
            };
        }
        let true_color =
            color_term.contains("truecolor") || color_term.contains("24bit") || windows_terminal;
        let (background, text, accent, muted, selected, error, success) = if true_color {
            (
                Color::Rgb(0x12, 0x16, 0x20),
                Color::Rgb(0xee, 0xf1, 0xfa),
                Color::Rgb(0x00, 0xf0, 0xff),
                Color::Rgb(0xb8, 0xc6, 0xd4),
                Color::Rgb(0x13, 0x39, 0x41),
                Color::Rgb(0xff, 0x7b, 0x91),
                Color::Rgb(0x78, 0xe8, 0xc3),
            )
        } else if term.contains("256color") {
            (
                Color::Indexed(234),
                Color::Indexed(255),
                Color::Indexed(51),
                Color::Indexed(250),
                Color::Indexed(23),
                Color::Indexed(210),
                Color::Indexed(115),
            )
        } else {
            (
                Color::Reset,
                Color::Reset,
                Color::Cyan,
                Color::Reset,
                Color::Blue,
                Color::Red,
                Color::Green,
            )
        };
        let base = Style::default().bg(background).fg(text);
        Self {
            base,
            accent: base.fg(accent).add_modifier(Modifier::BOLD),
            muted: base.fg(muted),
            selected: base.bg(selected).add_modifier(Modifier::BOLD),
            error: base.fg(error),
            success: base.fg(success),
        }
    }
}

#[cfg(test)]
mod terminal_palette_tests {
    use super::*;
    #[test]
    fn no_color_and_dumb_override_other_hints_and_keep_selection_visible() {
        for (off, term) in [(true, "xterm-256color"), (false, "dumb")] {
            let t = Theme::for_terminal(off, term, "truecolor", true);
            for style in [
                t.base,
                t.accent,
                t.muted,
                t.selected,
                t.error,
                t.success,
                t.panel(),
                t.action(),
                t.track(),
                t.secondary(),
                t.decoration(),
                t.warning(),
                t.progress(&JobState::Completed),
            ] {
                assert_eq!((style.fg, style.bg), (None, None));
            }
            assert!(t.selected.add_modifier.contains(Modifier::REVERSED));
        }
        assert_eq!(
            Theme::for_terminal(false, "xterm-256color", "", false)
                .accent
                .fg,
            Some(Color::Indexed(51))
        );
        assert_eq!(
            Theme::for_terminal(false, "vt100", "", false).accent.fg,
            Some(Color::Cyan)
        );
        assert_eq!(
            Theme::for_terminal(false, "xterm", "truecolor", false)
                .accent
                .fg,
            Some(Color::Rgb(0, 240, 255))
        );
    }
}

struct App {
    profile: String,
    screen_reader: bool,
    overlay: Option<commands::Overlay>,
    help_cursor: usize,
    help_from_detail: bool,
    tools: tools::Panel,
    history: liquid_protocol::transfer_history::TransferHistory,
    clipboard: liquid_protocol::clipboard::ClipboardWatch,
    #[cfg(windows)]
    manual_paste: Option<windows_paste::Pending>,
    control_failure: Option<ControlFailure>,
    automations: automations::Screen,
    automations_return: Option<Box<Mode>>,
    profile_control: crate::profile_control_tui::Screen,
    multi: multiselect::Screen,
    packages: packages::Screen,
    batch_origin: packages::Origin,
    storage_observation: crate::storage_usage::StorageObservation,
    storage_quotas: Option<storage_quotas::Editor>,
    inspection_started: Option<(Uuid, Instant)>,
    catalog: CatalogView,
    catalog_follow: catalog::Follow,
    deferred_inspect: Option<Uuid>,
    detail: RecordDetail,
    detail_return: Option<Box<Mode>>,
    receipt_route: Option<(Uuid, u64)>,
    library: library::Screen,
    library_return: Option<Box<Mode>>,
    retired_add: Option<liquid_protocol::library::RetiredRecord>,
    settings_home: settings_hub::Screen,
    browser_status: browser_status::Screen,
    settings_return: Option<Box<Mode>>,
    resources_return: Option<Box<Mode>>,
    resources_draft: Option<settings::Form>,
    transfer_settings: Option<configuration::Screen>,
    profile_settings: configuration::Screen,
    queues: queues::Screen,
    queue_catalogue_current: bool,
    links: batch::Screen,
    language: Language,
    ascii: bool,
    mode: Mode,
    selection: Option<Uuid>,
    table: TableState,
    search: Field,
    searching: bool,
    detail_scroll: u16,
    draft: Option<AddForm>,
    source_draft: Option<SourceForm>,
    issued_commands: u64,
    error: Option<String>,
    notice: Option<String>,
    pending_control: Option<PendingControl>,
    pending_add: Option<(Uuid, u64)>,
    filename_lookup: Option<filename::Lookup>,
    small: bool,
    theme: Theme,
}

impl App {
    fn new(language: Language, no_color: bool, ascii: bool) -> Self {
        Self {
            profile: String::new(),
            screen_reader: false,
            overlay: None,
            help_cursor: 0,
            help_from_detail: false,
            clipboard: Default::default(),
            #[cfg(windows)]
            manual_paste: None,
            automations: automations::Screen::default(),
            control_failure: None,
            automations_return: None,
            tools: Default::default(),
            history: Default::default(),
            profile_control: crate::profile_control_tui::Screen::default(),
            multi: multiselect::Screen::default(),
            packages: packages::Screen::default(),
            batch_origin: packages::Origin::default(),
            storage_observation: crate::storage_usage::StorageObservation::default(),
            storage_quotas: None,
            inspection_started: None,
            catalog: CatalogView::default(),
            catalog_follow: catalog::Follow::default(),
            deferred_inspect: None,
            detail: RecordDetail::default(),
            detail_return: None,
            receipt_route: None,
            library: library::Screen::default(),
            library_return: None,
            retired_add: None,
            settings_home: settings_hub::Screen::default(),
            browser_status: browser_status::Screen::default(),
            settings_return: None,
            resources_return: None,
            resources_draft: None,
            transfer_settings: None,
            profile_settings: configuration::Screen::profiles_for_settings(),
            queues: queues::Screen::default(),
            queue_catalogue_current: false,
            links: batch::Screen::default(),
            language,
            ascii,
            mode: Mode::Downloads,
            selection: None,
            table: TableState::default(),
            search: Field::default(),
            searching: false,
            detail_scroll: 0,
            draft: None,
            source_draft: None,
            issued_commands: 0,
            error: None,
            notice: None,
            pending_control: None,
            pending_add: None,
            filename_lookup: None,
            small: false,
            theme: Theme::detect(no_color),
        }
    }
    fn locale(&self) -> liquid_i18n::Locale {
        self.language
    }
    fn observe_queue_catalogue(&mut self, snapshot: &Snapshot, current: bool) {
        let current = current && liquid_protocol::queues::configuration_snapshot_valid(snapshot);
        self.queue_catalogue_current = current;
        match &mut self.mode {
            Mode::Queues => {
                self.queues.observe_queues(snapshot, current);
            }
            Mode::QueueOptions(selector) => {
                selector.observe_queues(snapshot, current);
            }
            Mode::Links => {
                self.links.observe_queues(snapshot, current);
            }
            _ => {}
        }
    }
    fn localized(&self, value: &str) -> String {
        value
            .chars()
            .filter(|c| (!c.is_control() || *c == '\n') && !matches!(c, '\u{2066}'..='\u{2069}'))
            .map(|c| crate::tui::terminal_char(c, self.ascii))
            .collect()
    }
    fn tr(&self, key: &'static str) -> String {
        self.localized(&terminal_translation(self.locale(), key))
    }
    fn state_text(&self, state: &JobState) -> String {
        self.localized(&terminal_label(
            self.locale(),
            liquid_i18n::job_state(self.locale(), state),
        ))
    }
    fn msg(&self, key: &'static str, args: &[(&'static str, liquid_i18n::Arg<'_>)]) -> String {
        self.localized(&liquid_i18n::format(self.locale(), key, args))
    }
    fn section(&self, section: liquid_i18n::SectionLabel) -> String {
        self.localized(&liquid_i18n::section(self.locale(), section))
    }
    fn data(&self, value: &str) -> String {
        self.localized(&liquid_i18n::display_value(value))
    }
    fn failure_text(&self, failure: &ControlFailure) -> String {
        let value = if matches!(&self.mode, Mode::Settings(form) if form.is_resources()) {
            liquid_i18n::resource_failure(self.locale(), failure)
        } else {
            liquid_i18n::control_failure(self.locale(), failure)
        };
        self.localized(&value)
    }
    fn clean(&self, value: &str) -> String {
        safe_text(value)
            .chars()
            .filter(|c| !self.ascii || !matches!(c, '\u{2066}'..='\u{2069}'))
            .map(|c| crate::tui::terminal_char(c, self.ascii))
            .collect()
    }
    fn reconcile_add(&mut self, outcome: Option<&AddOutcome>) {
        let (Some((key, after)), Some(outcome)) = (self.pending_add, outcome) else {
            return;
        };
        if outcome.idempotency_key != key || outcome.completed_command <= after {
            return;
        }
        self.pending_add = None;
        self.notice = None;
        match &outcome.result {
            Ok(liquid_protocol::library::AddAcceptance::Job(id)) => {
                self.retired_add = None;
                self.catalog_follow.accepted = Some(*id);
                self.selection = Some(*id);
                self.draft = None;
                self.control_failure = None;
                self.error = None;
                if matches!(&self.mode, Mode::Add(form) if form.idempotency_key == key) {
                    self.mode = Mode::Detail;
                    self.detail_return = None;
                    self.detail_scroll = 0;
                    self.begin_inspection(*id);
                    self.deferred_inspect = Some(*id);
                }
            }
            Ok(liquid_protocol::library::AddAcceptance::Retired(receipt)) => {
                self.retired_add = Some(receipt.clone());
                self.control_failure = None;
                self.error = None;
                self.notice = None;
            }
            Err(error) => {
                // This may be an accepted request whose reply was lost. Keep
                // its exact draft/key/mode so a retry remains idempotent.
                self.control_failure = Some(error.clone());
                self.error = Some(error.message.clone());
            }
        }
    }
    fn sync_selection(&mut self, _snapshot: &Snapshot) {
        let (index, first) = {
            let jobs = self
                .catalog
                .page()
                .map_or(&[][..], |page| page.entries.as_slice());
            let index = self
                .selection
                .and_then(|id| jobs.iter().position(|entry| entry.job.id == id))
                .or_else(|| (self.selection.is_none() && !jobs.is_empty()).then_some(0));
            (index, index.map(|i| jobs[i].job.id))
        };
        if self.selection.is_none() {
            self.selection = first;
        }
        self.table.select(index);
    }
    fn move_selection(&mut self, _snapshot: &Snapshot, delta: isize) {
        let (next, id) = {
            let jobs = self
                .catalog
                .page()
                .map_or(&[][..], |page| page.entries.as_slice());
            if jobs.is_empty() {
                return;
            }
            let current = self
                .selection
                .and_then(|id| jobs.iter().position(|entry| entry.job.id == id));
            let next = current.map_or_else(
                || if delta < 0 { jobs.len() - 1 } else { 0 },
                |current| current.saturating_add_signed(delta).min(jobs.len() - 1),
            );
            (next, jobs[next].job.id)
        };
        self.selection = Some(id);
        self.table.select(Some(next));
    }
    fn automatic_command(&mut self, view: &ClientView) -> Option<Command> {
        if !view.connected {
            return None;
        }
        if let Some(command) = self.packages.next_read(self.issued_commands) {
            return Some(command);
        }
        if let Some(id) = self.deferred_inspect.take() {
            self.begin_inspection(id);
            return Some(Command::Inspect { id });
        }
        if matches!(self.mode, Mode::Detail)
            && !self.small
            && self.overlay.is_none()
            && !self.multi.open
            && !self.profile_control.open
            && !self.packages.open
            && !self.batch_origin.open
            && self.pending_add.is_none()
            && self.pending_control.is_none()
            && view.completed_commands == self.issued_commands
            && view.snapshot_current()
            && !view.snapshot.catalog.recovering
            && let Some(id) = self.selection
        {
            let now = Instant::now();
            let terminal = self
                .selected(&view.snapshot)
                .and_then(|displayed| self.detail.terminal_to_confirm(displayed));
            if self
                .detail
                .begin_superseded_read(id, self.issued_commands, now)
                || terminal.is_some_and(|revision| {
                    self.detail
                        .begin_visible_terminal_read(id, revision, self.issued_commands, now)
                })
            {
                return Some(Command::Inspect { id });
            }
        }
        self.catalog
            .initial_request(self.issued_commands)
            .or_else(|| self.follow_catalog(view, Instant::now()))
    }
    fn selected<'a>(&'a self, snapshot: &'a Snapshot) -> Option<&'a Job> {
        // Keep the HTTP cursor for when the filter clears. A protocol-only
        // result must never expose controls for that hidden HTTP job.
        if self.history_primary(snapshot) {
            return None;
        }
        select_catalog_job(
            self.pending_control.as_ref(),
            &self.detail,
            snapshot,
            self.catalog.page(),
            self.selection,
        )
    }
    fn open_detail(&mut self, id: Uuid, snapshot: &Snapshot) -> Effect {
        if self
            .pending_control
            .as_ref()
            .is_some_and(|pending| pending.intent().id == id && !pending.allows_inspection())
        {
            return Effect::None;
        }
        if !matches!(self.mode, Mode::Detail) {
            self.detail_return = matches!(self.mode, Mode::Links).then(|| Box::new(Mode::Links));
        }
        if self.selection != Some(id) {
            self.receipt_route = None;
        }
        self.selection = Some(id);
        self.mode = Mode::Detail;
        self.detail_scroll = 0;
        self.begin_inspection(id);
        self.detail.observe(snapshot);
        self.control_failure = None;
        self.error = None;
        self.notice = None;
        Effect::Send(Command::Inspect { id })
    }
    fn reconcile_inspection(&mut self, view: &ClientView) {
        self.reconcile_inspection_at(view, Instant::now());
    }
    fn reconcile_inspection_at(&mut self, view: &ClientView, now: Instant) {
        self.detail.expire_superseded_read(now);
        self.detail.observe_view(view);
        if let Some(outcome) = &view.last_inspection {
            self.detail.apply(outcome);
            if let Ok(liquid_protocol::inspection::InspectionRecord::Retired(receipt)) =
                &outcome.result
            {
                self.links.retire_reference(receipt);
            }
        }
        match &mut self.mode {
            Mode::QueueOptions(selector) => {
                selector.reconcile_inspection(view.last_inspection.as_ref(), &view.snapshot)
            }
            Mode::JobOptions(screen) => screen.reconcile_inspection(view.last_inspection.as_ref()),
            _ => {}
        }
        if !self.detail.pending() {
            self.inspection_started = None;
        } else if self
            .inspection_started
            .is_some_and(|(_, started)| started.elapsed() >= Duration::from_secs(30))
        {
            self.inspection_failed("Record read timed out. Keep the draft and inspect this UUID again; no control result was confirmed.".into());
        }
        for receipt in
            view.last_retirement
                .as_ref()
                .and_then(|outcome| outcome.result.as_ref().ok())
                .into_iter()
                .chain(view.last_add.as_ref().and_then(|outcome| {
                    match outcome.result.as_ref().ok()? {
                        liquid_protocol::library::AddAcceptance::Retired(receipt) => Some(receipt),
                        _ => None,
                    }
                }))
        {
            self.detail.retire(receipt);
            self.links.retire_reference(receipt);
        }
        if let Some(receipt) = self
            .selection
            .and_then(|id| self.detail.receipt(id))
            .cloned()
            && matches!(self.mode, Mode::Detail)
            && self
                .pending_control
                .as_ref()
                .is_none_or(|pending| pending.intent().id != receipt.id)
            && self.receipt_route != Some((receipt.id, receipt.revision))
        {
            self.receipt_route = Some((receipt.id, receipt.revision));
            if self.library.show_receipt(receipt) {
                self.library_return = Some(Box::new(Mode::Detail));
                self.mode = Mode::Library;
            }
        }
    }
    fn control_pending(&self, job: &Job) -> bool {
        self.pending_control.is_some()
            || ((self.detail.pending()
                || self.detail.uncertain()
                || self.detail.failure().is_some())
                && self.detail.job(job.id).is_some())
            || (self.detail.pending() && self.selection == Some(job.id))
    }
    fn begin_inspection(&mut self, id: Uuid) {
        self.detail.begin(id, self.issued_commands);
        self.inspection_started = Some((id, Instant::now()));
    }
    /// Read failures belong to their exact editor/detail, never to a mutation
    /// owner or a duplicate global banner.
    fn inspection_failed(&mut self, error: String) -> bool {
        let owned = match &mut self.mode {
            Mode::QueueOptions(selector) => selector.refresh_failed(error.clone()),
            Mode::JobOptions(screen) => screen.refresh_failed(error.clone()),
            _ => false,
        };
        let pending = self.detail.pending();
        self.detail.failed_send(error);
        self.inspection_started = None;
        owned || pending
    }
    fn control_sent(&mut self, command: &Command) {
        self.pending_control = PendingControl::new(command, self.issued_commands);
        if let Some(pending) = &self.pending_control {
            self.detail.select_id(pending.intent().id);
        }
        self.control_failure = None;
        self.error = None;
        self.notice = Some(self.tr("downloads-tui-waiting-for-daemon-confirmation"));
    }
    fn control_notice(&self, pending: &PendingControl) -> String {
        let notice = match pending.phase() {
            ControlPhase::AwaitingAck => self.tr("downloads-tui-waiting-for-daemon-confirmation"),
            ControlPhase::AwaitingBarrier => {
                self.tr("downloads-tui-waiting-for-the-write-barrier-no-final")
            }
            ControlPhase::Indeterminate => {
                self.tr("downloads-tui-result-indeterminate-f5-inspects-the-same-uuid")
            }
            ControlPhase::Reconciled => {
                self.tr("downloads-tui-current-state-inspected-the-original-acceptance-is")
            }
            _ => return String::new(),
        };
        let Some(failure) = pending.failure() else {
            return notice;
        };
        let kind = liquid_i18n::control_kind(self.locale(), pending.intent().kind);
        let phase = liquid_i18n::control_phase(self.locale(), pending.phase());
        let status = self.msg(
            "downloads-tui-control-status",
            &[
                ("kind", liquid_i18n::Arg::Message(&kind)),
                ("phase", liquid_i18n::Arg::Message(&phase)),
                ("notice", liquid_i18n::Arg::Message(&notice)),
            ],
        );
        let detail = self.failure_text(failure);
        self.msg(
            "downloads-tui-control-status-detail",
            &[
                ("status", liquid_i18n::Arg::Message(&status)),
                ("detail", liquid_i18n::Arg::Message(&detail)),
            ],
        )
    }
    fn reconcile_control(&mut self, view: &ClientView) {
        let Some(mut pending) = self.pending_control.take() else {
            return;
        };
        pending.reconcile(view);
        self.detail.observe_control(&pending);
        if let Some(receipt) = pending.receipt() {
            self.links.retire_reference(receipt);
        }
        if !pending.is_finished() {
            self.notice = Some(self.control_notice(&pending));
            self.pending_control = Some(pending);
            return;
        }
        let error = pending.error().map(str::to_owned);
        let reconciled = pending.phase() == ControlPhase::Reconciled;
        self.control_failure = None;
        self.error = error.clone();
        self.control_failure = pending.failure().cloned();
        self.notice = reconciled.then(|| self.control_notice(&pending));
        let id = pending.intent().id;
        match &mut self.mode {
            Mode::ReplaceSource(form)
                if form.id == id
                    && matches!(form.step, SourceStep::Waiting)
                    && pending.intent().kind
                        == if form.renew {
                            ControlKind::RenewSource
                        } else {
                            ControlKind::ReplaceSource
                        } =>
            {
                if error.is_none() && !reconciled {
                    self.selection = Some(id);
                    self.source_draft = None;
                    self.mode = Mode::Detail;
                    self.detail_scroll = 0;
                } else {
                    form.step = SourceStep::Edit;
                    form.focus = 0;
                    if reconciled && let Some(job) = pending.job() {
                        form.revision = job.revision;
                    }
                }
            }
            Mode::Settings(form)
                if matches!(form.target, settings::Target::Job { id: target, .. } if target == id && pending.intent().kind == ControlKind::SetPolicy)
                    || matches!(form.target, settings::Target::Mirrors { id: target, .. } if target == id && pending.intent().kind == ControlKind::SetMirrors) =>
            {
                form.pending_after = None;
                if error.is_none() && !reconciled {
                    self.mode = Mode::Detail;
                } else if reconciled && let Some(job) = pending.job() {
                    match &mut form.target {
                        settings::Target::Job { revision, .. }
                        | settings::Target::Mirrors { revision, .. } => *revision = job.revision,
                        _ => {}
                    }
                }
            }
            Mode::QueueOptions(selector)
                if pending.intent().kind == ControlKind::SetJobQueue
                    && selector.owns_control(id) =>
            {
                // The matching editor owns this error and its refresh lifecycle.
                // A second copy in App would survive a successful new preview.
                self.control_failure = None;
                self.error = None;
                let finished = selector.finish_control(
                    id,
                    pending.failure().cloned(),
                    reconciled,
                    pending.job(),
                );
                if finished {
                    self.mode = Mode::Detail;
                }
            }
            Mode::JobOptions(screen)
                if pending.intent().kind == ControlKind::ApplyJobOptions
                    && screen.owns_control(id) =>
            {
                self.control_failure = None;
                self.error = None;
                screen.finish_control(id, pending.failure().cloned(), reconciled, pending.job());
                if screen.done() {
                    self.mode = Mode::Detail;
                }
            }
            _ => {}
        }
    }
    fn visible_error<'a>(&'a self, server_error: Option<&'a str>) -> Option<&'a str> {
        self.error
            .as_deref()
            .or(self
                .pending_control
                .as_ref()
                .and_then(PendingControl::error))
            .or(if matches!(self.mode, Mode::Detail) {
                self.detail.error()
            } else {
                None
            })
            .or(if matches!(self.mode, Mode::Downloads) {
                self.catalog.error()
            } else {
                None
            })
            .or(server_error)
    }
    fn presented_error(&self, server_error: Option<&str>) -> Option<String> {
        if !matches!(
            self.mode,
            Mode::Downloads
                | Mode::Detail
                | Mode::ConfirmCancel { .. }
                | Mode::ConfirmRetry { .. }
                | Mode::ConfirmExit
                | Mode::Help
                | Mode::Add(_)
                | Mode::ReplaceSource(_)
                | Mode::Settings(_)
        ) {
            return self.visible_error(server_error).map(str::to_owned);
        }
        if let Some(error) = &self.error {
            return Some(
                self.control_failure
                    .as_ref()
                    .map_or_else(|| error.clone(), |failure| self.failure_text(failure)),
            );
        }
        if let Some(failure) = self
            .pending_control
            .as_ref()
            .and_then(PendingControl::failure)
        {
            return Some(self.failure_text(failure));
        }
        if matches!(self.mode, Mode::Detail)
            && let Some(failure) = self.detail.failure()
        {
            return Some(self.localized(&liquid_i18n::library_failure(self.locale(), failure)));
        }
        if server_error.is_none()
            && let Mode::Add(form) = &self.mode
            && form.check_required
            && !form.reference_open
            && !form.sources_open
            && form.missing_field().is_some()
        {
            return Some(self.tr("forms-tui-provide-a-url-and-a-destination-file"));
        }
        self.visible_error(server_error).map(|detail| {
            self.failure_text(&ControlFailure::transport(liquid_i18n::technical_detail(
                detail,
            )))
        })
    }
    fn reconcile_limits(&mut self, outcome: Option<&liquid_protocol::client::LimitsOutcome>) {
        let Mode::Settings(form) = &self.mode else {
            return;
        };
        let settings::Target::Global { revision } = form.target else {
            return;
        };
        let (Some(after), Some(outcome)) = (form.pending_after, outcome) else {
            return;
        };
        if outcome.expected_revision != revision
            || after.checked_add(1) != Some(outcome.completed_command)
        {
            return;
        }
        let expected = match form.values() {
            Ok(settings::Values::Limits(value)) => value,
            _ => return,
        };
        let result = match &outcome.result {
            Ok(applied)
                if revision.checked_add(1) == Some(applied.revision)
                    && applied.limits == expected =>
            {
                Ok(())
            }
            Ok(_) => Err(ControlFailure::local(
                "Unexpected resources acknowledgement; inspect current values and refresh before retrying.",
                true,
            )),
            Err(error) => Err(error.clone()),
        };
        match result {
            Ok(()) => {
                if let Mode::Settings(form) = &mut self.mode
                    && form.quotas_open
                {
                    form.pending_after = None;
                    form.target = settings::Target::Global {
                        revision: revision + 1,
                    };
                    self.control_failure = None;
                    self.error = None;
                    self.notice = Some(self.tr("forms-tui-shared-resources-saved"));
                    return;
                }
                self.resources_draft = None;
                self.mode = *self
                    .resources_return
                    .take()
                    .unwrap_or_else(|| Box::new(Mode::Downloads));
                self.control_failure = None;
                self.error = None;
                self.notice = Some(self.tr("forms-tui-shared-resources-saved"));
            }
            Err(error) => {
                if let Mode::Settings(form) = &mut self.mode {
                    form.pending_after = None;
                }
                self.error = Some(error.message.clone());
                self.control_failure = Some(error);
                self.notice = None;
            }
        }
    }
    fn can_open_tools(&self) -> bool {
        (match self.mode {
            Mode::Downloads | Mode::Detail | Mode::SettingsHome => true,
            Mode::Library => self.library.can_navigate(),
            Mode::Automations => self.automations.can_navigate(),
            Mode::Links => self.links.can_open_settings(),
            _ => false,
        }) && !self.searching
            && self.pending_control.is_none()
            && self.pending_add.is_none()
            && !self.multi.open
            && !self.profile_control.open
            && !self.packages.open
            && !self.batch_origin.open
    }
    fn can_open_settings(&self) -> bool {
        if self.pending_add.is_some()
            || self.pending_control.is_some()
            || self.retired_add.is_some() && matches!(self.mode, Mode::Add(_))
        {
            return false;
        }
        match &self.mode {
            Mode::Automations => self.automations.can_navigate(),
            Mode::Downloads | Mode::Detail => !self.searching,
            Mode::Queues => self.queues.can_open_settings(),
            Mode::Links => self.links.can_open_settings(),
            Mode::Add(form) => !form.reference_open && !form.sources_open && form.focus >= 2,
            Mode::ProfileSettings => self.profile_settings.can_open_settings(),
            Mode::Library => self.library.can_navigate(),
            _ => false,
        }
    }
    fn can_open_library(&self) -> bool {
        self.library_return.is_none()
            && self.settings_return.is_none()
            && self.can_open_settings()
            && !matches!(self.mode, Mode::Library | Mode::ProfileSettings)
    }
    fn can_open_automations(&self) -> bool {
        self.automations_return.is_none()
            && !self.profile_control.open
            && (matches!(self.mode, Mode::SettingsHome) || self.can_open_settings())
            && !matches!(self.mode, Mode::Automations)
    }
    fn open_automations(&mut self) -> Effect {
        if self.automations_return.is_none() {
            let origin = std::mem::replace(&mut self.mode, Mode::Automations);
            self.automations_return = Some(Box::new(origin));
        }
        self.control_failure = None;
        self.error = None;
        self.notice = None;
        match self.automations.enter(self.issued_commands) {
            automations::Action::Send(command) => Effect::Send(*command),
            _ => Effect::None,
        }
    }
    fn library_key(&self) -> char {
        if matches!(self.mode, Mode::Links) {
            'H'
        } else {
            'h'
        }
    }
    fn open_library(&mut self) -> Effect {
        if self.library_return.is_none() {
            let origin = std::mem::replace(&mut self.mode, Mode::Library);
            self.library_return = Some(Box::new(origin));
        }
        self.control_failure = None;
        self.error = None;
        self.notice = None;
        match self.library.enter(self.issued_commands) {
            library::Action::Send(command) => Effect::Send(command),
            _ => Effect::None,
        }
    }
    fn open_settings(&mut self) {
        if self.settings_return.is_none() {
            let previous = std::mem::replace(&mut self.mode, Mode::SettingsHome);
            self.settings_return = Some(Box::new(previous));
        } else {
            self.mode = Mode::SettingsHome;
        }
        self.control_failure = None;
        self.error = None;
        self.notice = None;
    }
    fn origin_label(&self, origin: Option<&Mode>) -> String {
        match origin {
            Some(Mode::Automations) => self.section(liquid_i18n::SectionLabel::Automations),
            Some(Mode::Add(_)) => self.tr("downloads-tui-add-download"),
            Some(Mode::Queues) => self.section(liquid_i18n::SectionLabel::Queues),
            Some(Mode::Links) => self.section(liquid_i18n::SectionLabel::Links),
            Some(Mode::Detail) => self.tr("downloads-tui-details"),
            Some(Mode::SettingsHome) => self.section(liquid_i18n::SectionLabel::Settings),
            Some(Mode::Library) => self.section(liquid_i18n::SectionLabel::Library),
            _ => self.section(liquid_i18n::SectionLabel::Downloads),
        }
    }
    fn open_resources(&mut self, snapshot: &Snapshot) {
        let form = self
            .resources_draft
            .take()
            .unwrap_or_else(|| settings::Form::limits(&snapshot.limits, snapshot.limits_revision));
        let previous = std::mem::replace(&mut self.mode, Mode::Settings(form));
        self.resources_return = Some(Box::new(previous));
        self.control_failure = None;
        self.error = None;
        self.notice = None;
    }
    fn reconcile_configuration(
        &mut self,
        outcome: Option<&liquid_protocol::client::ConfigurationOutcome>,
    ) {
        self.profile_settings.reconcile(outcome);
        if let Some(screen) = &mut self.transfer_settings {
            screen.reconcile(outcome);
            if screen.finished() {
                self.transfer_settings = None;
                if matches!(self.mode, Mode::TransferSettings) {
                    self.mode = Mode::SettingsHome;
                    self.notice = Some(self.tr("forms-tui-defaults-saved-for-future-resolutions"));
                }
            }
        }
    }
    fn actions_text(&self, job: Option<&Job>, recovering: bool, width: u16) -> String {
        if recovering {
            return self
                .tr("downloads-tui-recovering-inspection-is-available-wait-before-changing");
        }
        let Some(job) = job else { return String::new() };
        if self.control_pending(job) {
            return self.tr("downloads-tui-waiting-for-confirmation");
        }
        if job.state == JobState::Pausing {
            return self.tr("downloads-tui-pausing-saving-pending-writes");
        }
        let mut actions = Vec::new();
        if job.state == JobState::Held {
            actions.push(self.tr("downloads-tui-s-start"));
        }
        if can_pause(job) {
            actions.push(self.tr("downloads-tui-p-pause"));
        }
        if can_resume(job) {
            actions.push(self.tr("downloads-tui-r-resume"));
        }
        if can_retry(job) {
            actions.push(self.tr("downloads-tui-r-restart"));
            actions.push(self.tr("downloads-tui-u-change-link"));
        }
        // Keep the list focused on controlling the transfer. The full set of
        // shortcuts remains in Details and the command palette.
        if matches!(self.mode, Mode::Detail) {
            if can_edit_policy(job) {
                actions.push(self.tr("downloads-tui-o-o-policy"));
            }
            if can_reassign(job) {
                actions.push(self.tr("downloads-tui-v-queue"));
            }
            if can_edit_mirrors(job) {
                actions.push(self.tr("downloads-tui-m-mirrors"));
            }
        }
        if can_cancel(job) {
            actions.push(self.tr("downloads-tui-c-cancel"));
        }
        // Wrap between shortcuts so a key stays beside its label.
        let mut text = String::new();
        let mut used = 0;
        for action in actions {
            let length = chrome::columns(&action);
            if used > 0 {
                if used + 2 + length > usize::from(width) {
                    text.push('\n');
                    used = 0;
                } else {
                    text.push_str("  ");
                    used += 2;
                }
            }
            text.push_str(&action);
            used += length;
        }
        text
    }
    fn can_paste_download(&self) -> bool {
        matches!(self.mode, Mode::Downloads)
            && self.can_open_commands()
            && self.draft.is_none()
            && self.retired_add.is_none()
    }
    fn open_add(&mut self, snapshot: &Snapshot) {
        let mut form = self.draft.take().unwrap_or_default();
        if self.queue_catalogue_current {
            form.adopt_defaults(snapshot);
        }
        self.mode = Mode::Add(form);
        self.control_failure = None;
        self.error = None;
        self.notice = None;
    }
    fn handle(&mut self, event: Event, snapshot: &Snapshot) -> Effect {
        if let Some(lookup) = &mut self.filename_lookup {
            lookup.observe(&event);
        }
        #[cfg(windows)]
        if self.paste_key(&event) {
            return Effect::None;
        }
        // The resize notice is the only visible screen. No hidden editor,
        // pending intent or navigation shortcut should receive its input.
        if self.small {
            return match event {
                Event::Key(key)
                    if key.kind == KeyEventKind::Press
                        && (key.code == KeyCode::Char('q') && key.modifiers.is_empty()
                            || key.code == KeyCode::Char('c')
                                && key.modifiers.contains(KeyModifiers::CONTROL)) =>
                {
                    Effect::Exit
                }
                _ => Effect::None,
            };
        }
        if matches!(&event, Event::Key(key)
            if key.kind == KeyEventKind::Press && key.code == KeyCode::F(9) && key.modifiers.is_empty())
            && self.clipboard.status().enabled()
        {
            self.clipboard.stop();
            return Effect::None;
        }
        if self.tools.open {
            let effect = self.tools.handle(
                event,
                if self.ascii {
                    Language::En
                } else {
                    self.language
                },
            );
            if matches!(
                effect,
                Effect::Tool(Command::FileTransfer(_) | Command::Torrent(_))
            ) {
                self.history.clear();
            }
            return effect;
        }
        if let Some(overlay) = self.overlay.take() {
            return self.handle_overlay(overlay, event, snapshot);
        }
        if let Event::Key(key) = &event
            && let KeyCode::Char(shortcut @ ('1' | '2')) = key.code
            && key.kind == KeyEventKind::Press
            && key.modifiers.is_empty()
            && self.history_visible()
        {
            use liquid_protocol::tool_forms::Group;
            let group = if shortcut == '1' {
                Group::Files
            } else {
                Group::Torrents
            };
            let locale = if self.ascii {
                Language::En
            } else {
                self.language
            };
            return self.tools.open_list(group, locale);
        }
        if self.try_picker(&event, snapshot) {
            return Effect::None;
        }
        if matches!(&event, Event::Key(key)
            if key.code == KeyCode::Char('p') && key.modifiers.contains(KeyModifiers::CONTROL))
            && matches!(self.mode, Mode::Downloads | Mode::Detail)
        {
            // A repeated or unavailable palette shortcut is never plain 'p'.
            return Effect::None;
        }
        if matches!(&event,Event::Key(k) if k.kind==KeyEventKind::Press && k.code==KeyCode::F(10) && k.modifiers.is_empty())
            && self.can_open_tools()
        {
            use liquid_protocol::tool_forms::Group;
            let group = match self.mode {
                Mode::Automations => Some(Group::Workflows),
                Mode::Library => Some(Group::Uploads),
                Mode::Links => Some(Group::Discovery),
                _ => None,
            };
            let artifact = matches!(self.mode, Mode::Library)
                .then(|| self.library.selected().cloned())
                .flatten();
            self.tools.enter(group, artifact);
            return Effect::None;
        }
        if let Event::Key(key) = &event
            && key.kind == KeyEventKind::Press
        {
            let links = matches!(self.mode, Mode::Links)
                && !self.packages.open
                && !self.batch_origin.open
                && !self.profile_control.open
                && !self.multi.open;
            let status = self.clipboard.status();
            if key.code == KeyCode::F(9) && key.modifiers.is_empty() && links {
                self.clipboard.start();
                return Effect::None;
            }
            if links && status.enabled() && key.modifiers == KeyModifiers::CONTROL {
                match key.code {
                    KeyCode::Char('t') => {
                        self.clipboard.change_filter();
                        return Effect::None;
                    }
                    KeyCode::Char('y') => {
                        self.clipboard
                            .review(|link| self.links.append_clipboard(link, snapshot));
                        return Effect::None;
                    }
                    _ => (),
                }
            }
        }
        if self.packages.open || self.batch_origin.open {
            if matches!(&event,Event::Key(k) if k.kind!=KeyEventKind::Release && k.code==KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL))
            {
                return Effect::Exit;
            }
            if self.batch_origin.open {
                return self.batch_origin.handle(event, self.issued_commands);
            }
            if self.packages.is_submission()
                && let Event::Key(k) = &event
                && k.kind == KeyEventKind::Press
                && (k.code == KeyCode::Esc
                    || self
                        .links
                        .package_submission()
                        .is_some_and(|(b, m)| self.packages.submit_key(b, m, k)))
            {
                self.packages.close_submission();
                return match self.links.handle(event, snapshot, self.issued_commands) {
                    batch::Action::Send(c) => Effect::Send(c),
                    _ => Effect::None,
                };
            }
            return self.packages.handle(event, self.issued_commands);
        }
        if self.multi.open {
            return match event {
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    if key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL)
                        || key.code == KeyCode::Char('q') && key.modifiers.is_empty()
                    {
                        Effect::Exit
                    } else {
                        self.multi
                            .handle(key, self.issued_commands)
                            .map_or(Effect::None, Effect::Send)
                    }
                }
                _ => Effect::None,
            };
        }
        if let Event::Key(key) = &event
            && key.kind != KeyEventKind::Release
        {
            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                return Effect::Exit;
            }
            if key.kind == KeyEventKind::Press
                && key.code == KeyCode::Char('P')
                && !key
                    .modifiers
                    .intersects(KeyModifiers::ALT | KeyModifiers::CONTROL)
                && matches!(self.mode, Mode::Links)
                && let Some(batch) = self.links.package_batch()
            {
                return self
                    .packages
                    .enter(batch, self.issued_commands)
                    .map_or(Effect::None, Effect::Send);
            }
            if key.code == KeyCode::F(8)
                && key.modifiers.is_empty()
                && matches!(self.mode, Mode::Detail)
                && let Some(id) = self.selection
            {
                return Effect::Send(self.batch_origin.enter(id, self.issued_commands));
            }
            if key.code == KeyCode::F(7) && key.modifiers.is_empty() && self.can_open_automations()
            {
                return self.open_automations();
            }
            if self.profile_control.open {
                if key.code == KeyCode::Char('q') && key.modifiers.is_empty() {
                    return Effect::Exit;
                }
                return self
                    .profile_control
                    .handle(*key, self.issued_commands)
                    .map_or(Effect::None, Effect::Send);
            }
            if key.code == KeyCode::F(6)
                && key.modifiers.is_empty()
                && matches!(self.mode, Mode::Downloads)
                && !self.searching
            {
                self.profile_control.enter();
                return self
                    .profile_control
                    .handle(
                        KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE),
                        self.issued_commands,
                    )
                    .map_or(Effect::None, Effect::Send);
            }
            if self.pending_control.is_some()
                && key.code == KeyCode::Char('q')
                && key.modifiers.is_empty()
                && (matches!(self.mode, Mode::Downloads | Mode::Detail) && !self.searching
                    || matches!(&self.mode, Mode::Settings(form) if form.pending_after.is_some())
                    || matches!(&self.mode, Mode::ReplaceSource(form) if matches!(form.step, SourceStep::Waiting))
                    || matches!(self.mode, Mode::QueueOptions(_) | Mode::JobOptions(_)))
            {
                return Effect::Exit;
            }
            if key.code == KeyCode::F(5)
                && let Some(pending) = &self.pending_control
                && pending.allows_inspection()
            {
                let id = pending.intent().id;
                self.detail.select_id(id);
                self.begin_inspection(id);
                self.selection = Some(id);
                if matches!(self.mode, Mode::Downloads) {
                    self.mode = Mode::Detail;
                }
                return Effect::Send(Command::Inspect { id });
            }
        }
        let preparing_submit = matches!(&event,Event::Key(k) if k.kind==KeyEventKind::Press && matches!(k.code,KeyCode::Char('h'|'i')) && k.modifiers.is_empty())
            && matches!(self.mode, Mode::Links)
            && self.links.package_batch().is_some();
        let effect = self.handle_event(event, snapshot);
        if preparing_submit && let Some((batch, mode)) = self.links.package_submission() {
            self.packages.begin_submission(batch, mode);
        }
        if let Effect::Send(Command::Inspect { id }) = &effect {
            // Editors refresh their captured UUID without changing the screen.
            self.begin_inspection(*id);
        }
        if let Effect::Send(command) = &effect
            && snapshot.catalog.recovering
            && (PendingControl::new(command, self.issued_commands).is_some()
                || matches!(command, Command::Add { .. } | Command::AddToQueue { .. }))
        {
            self.reject_control_send(
                self.tr("downloads-tui-the-profile-is-recovering-keep-the-draft"),
            );
            self.pending_add = None;
            return Effect::None;
        }
        if let Effect::Send(command) = &effect
            && PendingControl::new(command, self.issued_commands).is_some()
        {
            if PendingControl::new(command, self.issued_commands)
                .is_some_and(|pending| self.detail.receipt(pending.intent().id).is_some())
            {
                self.reject_control_send(
                    self.tr("downloads-tui-the-record-is-retired-keep-the-draft"),
                );
                return Effect::None;
            }
            if self.detail.uncertain()
                && PendingControl::new(command, self.issued_commands)
                    .is_some_and(|pending| self.detail.job(pending.intent().id).is_some())
            {
                self.reject_control_send(
                    self.tr("downloads-tui-record-continuity-was-lost-inspect-this-uuid"),
                );
                return Effect::None;
            }
            if let Some(failure) = self.detail.failure()
                && PendingControl::new(command, self.issued_commands)
                    .is_some_and(|pending| self.detail.job(pending.intent().id).is_some())
            {
                self.reject_control_send(failure.message.clone());
                return Effect::None;
            }
            if self.pending_control.is_some() {
                let error = self.tr("downloads-tui-inspect-the-pending-action-s-result-first");
                self.reject_control_send(error);
                return Effect::None;
            }
            self.control_sent(command);
        }
        effect
    }
    fn reject_control_send(&mut self, error: String) {
        match &mut self.mode {
            Mode::ReplaceSource(form) => {
                form.step = SourceStep::Edit;
                form.focus = 0;
            }
            Mode::Settings(form) if !form.is_resources() => form.pending_after = None,
            Mode::QueueOptions(selector) => selector.failed_send(error.clone()),
            Mode::JobOptions(screen) => screen.failed_send(error.clone()),
            _ => {}
        }
        self.control_failure = None;
        self.error = Some(error);
        self.control_failure = self
            .error
            .as_ref()
            .map(|message| ControlFailure::local(message.clone(), false));
    }
    fn handle_event(&mut self, event: Event, snapshot: &Snapshot) -> Effect {
        if matches!(self.mode, Mode::BrowserSettings) {
            return self.browser_status.handle(event, &mut self.mode);
        }
        if matches!(self.mode, Mode::Automations) {
            return match self.automations.handle(
                event,
                self.issued_commands,
                if self.ascii {
                    Language::En
                } else {
                    self.language
                },
            ) {
                automations::Action::None => Effect::None,
                automations::Action::Send(command) => Effect::Send(*command),
                automations::Action::Back => {
                    self.mode = *self
                        .automations_return
                        .take()
                        .unwrap_or_else(|| Box::new(Mode::Downloads));
                    self.control_failure = None;
                    self.error = None;
                    self.notice = None;
                    Effect::None
                }
                automations::Action::Exit => Effect::Exit,
            };
        }
        if let Mode::Settings(form) = &mut self.mode
            && form.is_resources()
        {
            if matches!(&event,Event::Key(key) if key.kind!=KeyEventKind::Release && key.code==KeyCode::F(3))
            {
                if self.storage_quotas.is_none()
                    && let Some(budget) = self.storage_observation.budget()
                {
                    self.storage_quotas =
                        Some(storage_quotas::Editor::new(&budget.quotas, budget.revision));
                }
                form.quotas_open = if form.usage_scroll.take().is_some() {
                    true
                } else {
                    !form.quotas_open
                };
                return Effect::None;
            }
            if form.quotas_open && form.usage_scroll.is_none() {
                if matches!(&event,Event::Key(key) if key.code==KeyCode::Esc) {
                    if let Some(editor) = &mut self.storage_quotas
                        && editor.comparison.is_some()
                    {
                        editor.comparison = None;
                    } else {
                        form.quotas_open = false;
                    }
                    return Effect::None;
                }
                if !matches!(&event,Event::Key(key) if key.code==KeyCode::F(2)) {
                    let current = self
                        .storage_observation
                        .current_budget()
                        .map(|budget| (&budget.quotas, budget.revision));
                    return self
                        .storage_quotas
                        .as_mut()
                        .and_then(|editor| {
                            editor.handle(
                                event,
                                current,
                                self.issued_commands,
                                form.pending_after.is_some(),
                                self.language,
                            )
                        })
                        .map_or(Effect::None, Effect::Send);
                }
            }
        }

        if self.retired_add.is_some()
            && matches!(self.mode, Mode::Add(_))
            && matches!(event, Event::Paste(_))
        {
            return Effect::None;
        }
        if matches!(&event,Event::Key(key) if key.kind!=KeyEventKind::Release&&key.code==KeyCode::Char(self.library_key())&&!key.modifiers.intersects(KeyModifiers::CONTROL|KeyModifiers::ALT))
            && self.can_open_library()
        {
            return self.open_library();
        }
        if matches!(&event,Event::Key(key) if key.kind!=KeyEventKind::Release&&key.code==KeyCode::Char(',')&&key.modifiers.is_empty())
            && self.can_open_settings()
        {
            self.open_settings();
            return Effect::None;
        }
        if let Mode::Add(form) = &mut self.mode {
            if self.queue_catalogue_current {
                form.adopt_defaults(snapshot);
            }
            let editing = matches!(&event, Event::Paste(_))
                || matches!(&event,Event::Key(key) if matches!(key.code,KeyCode::Backspace|KeyCode::Delete)||matches!(key.code,KeyCode::Char(_))&&!key.modifiers.intersects(KeyModifiers::CONTROL|KeyModifiers::ALT));
            if editing && !form.sources_open {
                form.defaults_pending = false;
            }
            if form.sources_open && matches!(&event, Event::Paste(_)) {
                return Effect::None;
            }
        }
        if matches!(self.mode, Mode::Library) {
            return match self.library.handle(event, self.issued_commands) {
                library::Action::None => Effect::None,
                library::Action::Send(command) => Effect::Send(command),
                library::Action::Back => {
                    self.mode = *self
                        .library_return
                        .take()
                        .unwrap_or_else(|| Box::new(Mode::Downloads));
                    Effect::None
                }
                library::Action::Exit => Effect::Exit,
            };
        }
        if let Mode::CatalogQueue(filter) = &mut self.mode {
            return match filter.handle(event) {
                jobs::Action::None => Effect::None,
                jobs::Action::Exit => Effect::Exit,
                jobs::Action::Back => {
                    self.mode = Mode::Downloads;
                    Effect::None
                }
                jobs::Action::Select(queue_id) => {
                    let mut query = self.catalog.query().clone();
                    query.queue_id = queue_id;
                    self.mode = Mode::Downloads;
                    self.catalog
                        .apply_query(query, self.issued_commands)
                        .map_or(Effect::None, Effect::Send)
                }
            };
        }
        if matches!(self.mode, Mode::SettingsHome) {
            return match self.settings_home.handle(event) {
                settings_hub::Action::None => Effect::None,
                settings_hub::Action::TransferDefaults => {
                    if self.transfer_settings.is_none() {
                        self.transfer_settings =
                            Some(configuration::Screen::defaults_for_settings(snapshot));
                    }
                    self.mode = Mode::TransferSettings;
                    Effect::None
                }
                settings_hub::Action::Profiles => {
                    self.mode = Mode::ProfileSettings;
                    Effect::None
                }
                settings_hub::Action::Browser => {
                    self.mode = Mode::BrowserSettings;
                    Effect::ReadBrowserStatus
                }
                settings_hub::Action::Change(change) => self
                    .settings_home
                    .change(change, self.issued_commands)
                    .map_or(Effect::None, Effect::Send),
                settings_hub::Action::Resources => {
                    self.open_resources(snapshot);
                    Effect::None
                }
                settings_hub::Action::Back => {
                    self.mode = *self
                        .settings_return
                        .take()
                        .unwrap_or_else(|| Box::new(Mode::Downloads));
                    self.control_failure = None;
                    self.error = None;
                    self.notice = None;
                    Effect::None
                }
                settings_hub::Action::Exit => Effect::Exit,
            };
        }
        if matches!(self.mode, Mode::TransferSettings | Mode::ProfileSettings) {
            let action = if matches!(self.mode, Mode::TransferSettings) {
                self.transfer_settings
                    .as_mut()
                    .map(|screen| screen.handle(event, snapshot, self.issued_commands))
                    .unwrap_or(configuration::Action::Back)
            } else {
                self.profile_settings
                    .handle(event, snapshot, self.issued_commands)
            };
            return match action {
                configuration::Action::None => Effect::None,
                configuration::Action::Send(command) => Effect::Send(command),
                configuration::Action::Back => {
                    self.mode = Mode::SettingsHome;
                    Effect::None
                }
                configuration::Action::Exit => Effect::Exit,
            };
        }
        if let Mode::JobOptions(screen) = &mut self.mode {
            return match screen.handle(event, snapshot, self.issued_commands) {
                job_options::Action::None => Effect::None,
                job_options::Action::Send(command) => Effect::Send(command),
                job_options::Action::Exit => Effect::Exit,
                job_options::Action::Back => {
                    self.mode = Mode::Detail;
                    Effect::None
                }
            };
        }
        if matches!(self.mode, Mode::Queues) {
            return match self
                .queues
                .handle(event, snapshot, self.issued_commands, self.language)
            {
                queues::Action::None => Effect::None,
                queues::Action::Send(command) => Effect::Send(command),
                queues::Action::Downloads => {
                    self.mode = Mode::Downloads;
                    Effect::None
                }
                queues::Action::Exit => Effect::Exit,
            };
        }
        if let Mode::QueueOptions(selector) = &mut self.mode {
            return match selector.handle(event, snapshot, self.issued_commands) {
                queues::SelectionAction::None => Effect::None,
                queues::SelectionAction::Send(command) => Effect::Send(command),
                queues::SelectionAction::Add(form) => {
                    self.mode = Mode::Add(*form);
                    Effect::None
                }
                queues::SelectionAction::Detail => {
                    self.mode = Mode::Detail;
                    Effect::None
                }
                queues::SelectionAction::Exit => Effect::Exit,
                queues::SelectionAction::Batch { .. } => {
                    unreachable!("Batch selectors belong to Links")
                }
            };
        }
        if matches!(self.mode, Mode::Links) {
            return match self.links.handle(event, snapshot, self.issued_commands) {
                batch::Action::None => Effect::None,
                batch::Action::EditQueueFields(fields) => {
                    self.mode = Mode::Settings(settings::Form::fields(
                        settings::Target::LinksPolicy,
                        &fields,
                    ));
                    self.control_failure = None;
                    self.error = None;
                    Effect::None
                }
                batch::Action::EditQueuePatch(patch) => {
                    self.mode = Mode::Settings(settings::Form::patch(
                        settings::Target::LinksPolicy,
                        &patch,
                    ));
                    self.control_failure = None;
                    self.error = None;
                    Effect::None
                }
                batch::Action::Send(command) => Effect::Send(command),
                batch::Action::ReadFiles { request_id, paths } => {
                    Effect::ImportFiles { request_id, paths }
                }
                batch::Action::CancelRead { request_id } => Effect::CancelImport { request_id },
                batch::Action::Exit => Effect::Exit,
                batch::Action::Downloads => {
                    self.mode = Mode::Downloads;
                    Effect::None
                }
                batch::Action::OpenJob(id) => self.open_detail(id, snapshot),
            };
        }
        if self.pending_add.is_some() && matches!(self.mode, Mode::Add(_)) {
            if matches!(&event, Event::Key(key) if key.kind != KeyEventKind::Release && key.code == KeyCode::Esc)
            {
                if let Mode::Add(form) = &self.mode {
                    self.draft = Some(form.clone());
                }
                self.mode = Mode::Downloads;
            } else if matches!(&event, Event::Key(key) if key.kind != KeyEventKind::Release && key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
            {
                return Effect::Exit;
            }
            return Effect::None;
        }
        if let Event::Paste(value) = &event {
            // Manual URL paste is a shortcut to a fresh draft. It never
            // submits, appends to an existing draft, or touches the clipboard.
            // Multiline input then follows the same review path as Add.
            if self.can_paste_download()
                && value
                    .trim_start()
                    .split_once("://")
                    .is_some_and(|(scheme, _)| {
                        scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
                    })
            {
                self.open_add(snapshot);
            }
            if value.trim_end_matches(['\r', '\n']).contains(['\r', '\n'])
                && matches!(&self.mode, Mode::Add(form) if !form.reference_open && form.focus==0)
            {
                if let Mode::Add(form) = &self.mode {
                    let directory = PathBuf::from(&form.destination.value)
                        .parent()
                        .filter(|path| !path.as_os_str().is_empty())
                        .map(std::path::Path::to_path_buf);
                    let binding = form
                        .queue
                        .as_ref()
                        .map(|queue| queues::BatchQueue::from_add(queue, &form.policy));
                    if !self.links.paste_from_add(value, directory, binding) {
                        self.control_failure = None;
                        self.error =
                            Some(self.links.paste_error(self.language).unwrap_or_else(|| {
                                self.tr("forms-tui-previous-capture-is-kept-review-links")
                            }));
                        return Effect::None;
                    }
                    self.draft = Some(form.clone());
                }
                self.control_failure = None;
                self.error = None;
                self.mode = Mode::Links;
                return Effect::None;
            }
            let accepted = match &mut self.mode {
                Mode::Add(form) if form.reference_open && form.reference_focus == 0 => form
                    .expected_sha256
                    .insert(value.trim_end_matches(['\r', '\n'])),
                Mode::Add(form) if !form.reference_open && form.focus < 2 => {
                    let text = value.trim_end_matches(['\r', '\n']);
                    if form.focus == 0 {
                        form.url.insert(text)
                    } else {
                        form.insert_destination(text)
                    }
                }
                Mode::Downloads if self.searching => {
                    self.search.value.len().saturating_add(value.len()) <= MAX_JOB_SEARCH_BYTES
                        && self.search.insert(value)
                }
                Mode::ReplaceSource(form)
                    if matches!(form.step, SourceStep::Edit) && form.focus == 0 =>
                {
                    form.url.insert(value.trim_end_matches(['\r', '\n']))
                }
                Mode::Settings(form)
                    if form.pending_after.is_none()
                        && self
                            .storage_quotas
                            .as_ref()
                            .is_none_or(|editor| editor.pending_after.is_none())
                        && form.usage_scroll.is_none()
                        && form.focus < form.fields.len() =>
                {
                    form.fields[form.focus].insert(value.trim_end_matches(['\r', '\n']))
                }
                _ => true,
            };
            if !accepted {
                self.control_failure = None;
                self.error = Some(if self.searching {
                    self.tr("forms-tui-search-accepts-at-most256-bytes-without-controls")
                } else {
                    self.tr("forms-tui-paste-one-value-without-line-breaks-8")
                });
            }
            return Effect::None;
        }
        let Event::Key(key) = event else {
            return Effect::None;
        };
        if key.kind == KeyEventKind::Release {
            return Effect::None;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Effect::Exit;
        }
        let storage_detail_count = if matches!(&self.mode, Mode::Settings(form) if form.usage_scroll.is_some())
        {
            self.storage_observation.details(self.language).len()
        } else {
            0
        };
        if let Mode::Settings(form) = &mut self.mode {
            if form.is_resources() {
                if key.code == KeyCode::F(2) {
                    form.usage_scroll = form.usage_scroll.is_none().then_some(0);
                    return Effect::None;
                }
                if let Some(scroll) = &mut form.usage_scroll {
                    let last = storage_detail_count.saturating_sub(1);
                    match key.code {
                        KeyCode::Esc => form.usage_scroll = None,
                        KeyCode::Up => *scroll = scroll.saturating_sub(1),
                        KeyCode::Down => *scroll = (*scroll + 1).min(last),
                        KeyCode::PageUp => *scroll = scroll.saturating_sub(3),
                        KeyCode::PageDown => *scroll = (*scroll + 3).min(last),
                        KeyCode::Home => *scroll = 0,
                        KeyCode::End => *scroll = last,
                        _ => {}
                    }
                    return Effect::None;
                }
            }
            if form.pending_after.is_some()
                || self
                    .storage_quotas
                    .as_ref()
                    .is_some_and(|editor| editor.pending_after.is_some())
            {
                return Effect::None;
            }
            if form.is_resources()
                && let Some(index) = &mut form.comparison_index
            {
                match key.code {
                    KeyCode::Esc => form.comparison_index = None,
                    KeyCode::Up => *index = index.saturating_sub(1),
                    KeyCode::Down => *index = (*index + 1).min(form.fields.len() - 1),
                    KeyCode::PageUp => *index = index.saturating_sub(3),
                    KeyCode::PageDown => *index = (*index + 3).min(form.fields.len() - 1),
                    KeyCode::Home => *index = 0,
                    KeyCode::End => *index = form.fields.len() - 1,
                    _ => {}
                }
                return Effect::None;
            }
            match key.code {
                KeyCode::Esc => {
                    if form.is_resources() {
                        self.resources_draft = Some(form.clone());
                        self.mode = *self
                            .resources_return
                            .take()
                            .unwrap_or_else(|| Box::new(Mode::Downloads));
                        self.control_failure = None;
                        self.error = None;
                        return Effect::None;
                    }
                    self.mode = match &form.target {
                        settings::Target::Add(draft) => Mode::Add(*draft.clone()),
                        settings::Target::LinksPolicy => Mode::Links,
                        settings::Target::Global { .. } => Mode::Downloads,
                        _ => Mode::Detail,
                    };
                    self.control_failure = None;
                    self.error = None;
                }
                KeyCode::Tab => form.focus = (form.focus + 1) % form.controls(),
                KeyCode::BackTab => {
                    form.focus = (form.focus + form.controls() - 1) % form.controls()
                }
                KeyCode::Enter if form.focus < form.fields.len() => form.focus += 1,
                KeyCode::Enter if form.is_resources() && form.focus == form.fields.len() + 1 => {
                    if let settings::Target::Global { revision } = &mut form.target {
                        *revision = snapshot.limits_revision;
                    }
                    self.control_failure = None;
                    self.error = None;
                    self.notice =
                        Some(self.tr("forms-tui-revision-refreshed-all-six-fields-are-kept"));
                }
                KeyCode::Enter if form.is_resources() && form.focus == form.fields.len() + 2 => {
                    *form = settings::Form::limits(&snapshot.limits, snapshot.limits_revision);
                    self.control_failure = None;
                    self.error = None;
                    self.notice =
                        Some(self.tr("forms-tui-edits-discarded-observed-values-are-shown"));
                }
                KeyCode::Enter if form.is_resources() && form.focus == form.fields.len() + 3 => {
                    form.comparison_index = Some(0);
                }
                KeyCode::Enter => {
                    let values = match form.values() {
                        Ok(values) => values,
                        Err(()) => {
                            self.control_failure = None;
                            self.error = Some(if form.is_resources() {
                                self.tr("forms-tui-use-capacities-1-64-and-whole-byte")
                            } else {
                                self.tr("forms-tui-use-valid-mode-capacities1-64-rate0-0")
                            });
                            return Effect::None;
                        }
                    };
                    let command = match (&form.target, values) {
                        (settings::Target::LinksPolicy, settings::Values::Patch(patch)) => {
                            self.links.set_queue_patch(patch, snapshot);
                            self.mode = Mode::Links;
                            self.control_failure = None;
                            self.error = None;
                            return Effect::None;
                        }
                        (settings::Target::LinksPolicy, settings::Values::Fields(fields)) => {
                            self.links.set_queue_fields(fields, snapshot);
                            self.mode = Mode::Links;
                            self.control_failure = None;
                            self.error = None;
                            return Effect::None;
                        }
                        (settings::Target::Add(draft), settings::Values::Fields(fields)) => {
                            let mut draft = *draft.clone();
                            draft.defaults_pending = false;
                            if let Some(queue) = &mut draft.queue {
                                queue.inherit_policy = fields.is_empty();
                                queue.fields = fields;
                                queue.stamp = None;
                            }
                            draft.focus = 2;
                            self.mode = Mode::Add(draft);
                            self.control_failure = None;
                            self.error = None;
                            return Effect::None;
                        }
                        (settings::Target::LinksPolicy, settings::Values::Policy(policy)) => {
                            self.links.set_queue_policy(policy, snapshot);
                            self.mode = Mode::Links;
                            self.control_failure = None;
                            self.error = None;
                            return Effect::None;
                        }
                        (settings::Target::Add(draft), settings::Values::Policy(policy)) => {
                            let mut draft = *draft.clone();
                            draft.defaults_pending = false;
                            draft.policy = policy;
                            if let Some(queue) = &mut draft.queue {
                                queue.inherit_policy = false;
                                queue.fields =
                                    liquid_protocol::options::PolicyOverrides::from_policy(
                                        &draft.policy,
                                    );
                                queue.stamp = None;
                            }
                            draft.focus = 2;
                            self.mode = Mode::Add(draft);
                            self.control_failure = None;
                            self.error = None;
                            return Effect::None;
                        }
                        (
                            settings::Target::Job { id, revision, .. },
                            settings::Values::Policy(policy),
                        ) => Command::SetPolicy {
                            id: *id,
                            policy,
                            expected_revision: Some(*revision),
                        },
                        (
                            settings::Target::Global { revision },
                            settings::Values::Limits(limits),
                        ) => Command::SetLimits {
                            limits,
                            expected_revision: *revision,
                        },
                        (
                            settings::Target::Mirrors { id, revision, .. },
                            settings::Values::Mirrors(urls),
                        ) => Command::SetMirrors {
                            id: *id,
                            urls,
                            expected_revision: Some(*revision),
                        },
                        _ => unreachable!("settings target and fields are constructed together"),
                    };
                    form.pending_after = Some(self.issued_commands);
                    self.control_failure = None;
                    self.error = None;
                    return Effect::Send(command);
                }
                _ => form.edit(key),
            }
            return Effect::None;
        }
        if let Mode::ReplaceSource(form) = &mut self.mode {
            match form.step {
                SourceStep::Waiting => return Effect::None,
                SourceStep::Confirm => {
                    if matches!(key.code, KeyCode::Esc | KeyCode::Enter) {
                        form.step = SourceStep::Edit;
                        form.focus = 0;
                        return Effect::None;
                    }
                    if key.code == KeyCode::Char(if form.renew { 'r' } else { 'R' }) {
                        if !select_catalog_job(
                            self.pending_control.as_ref(),
                            &self.detail,
                            snapshot,
                            self.catalog.page(),
                            Some(form.id),
                        )
                        .is_some_and(|job| {
                            job.revision == form.revision
                                && if form.renew {
                                    can_resume(job)
                                } else {
                                    can_retry(job)
                                }
                        }) {
                            form.step = SourceStep::Edit;
                            form.focus = 0;
                            self.control_failure = None;
                            self.error =
                                Some(self.tr("forms-tui-the-job-changed-review-its-state-and"));
                            return Effect::None;
                        }
                        let command = if form.renew {
                            Command::RenewSource {
                                id: form.id,
                                new_url: form.url.value.trim().to_owned(),
                                expected_revision: Some(form.revision),
                            }
                        } else {
                            Command::ReplaceSource {
                                id: form.id,
                                new_url: form.url.value.trim().to_owned(),
                                expected_revision: Some(form.revision),
                            }
                        };
                        form.step = SourceStep::Waiting;
                        self.control_failure = None;
                        self.error = None;
                        self.notice = Some(self.tr("forms-tui-waiting-for-daemon-confirmation"));
                        return Effect::Send(command);
                    }
                }
                SourceStep::Edit => match key.code {
                    KeyCode::Esc => {
                        let return_detail = form.return_detail;
                        self.source_draft = Some(form.clone());
                        self.mode = if return_detail {
                            Mode::Detail
                        } else {
                            Mode::Downloads
                        };
                        self.control_failure = None;
                        self.error = None;
                    }
                    KeyCode::Tab => {
                        form.focus = (form.focus + 1) % (2 + usize::from(form.can_renew))
                    }
                    KeyCode::BackTab => {
                        form.focus = (form.focus + 1 + usize::from(form.can_renew))
                            % (2 + usize::from(form.can_renew))
                    }
                    KeyCode::Enter if form.focus == 0 => form.focus = 1,
                    KeyCode::Enter => {
                        if form.url.value.trim().is_empty() {
                            self.control_failure = None;
                            self.error = Some(self.tr("forms-tui-enter-the-new-http-https-link"));
                        } else if let Some(job) = select_catalog_job(
                            self.pending_control.as_ref(),
                            &self.detail,
                            snapshot,
                            self.catalog.page(),
                            Some(form.id),
                        )
                        .filter(|job| {
                            if form.focus == 2 {
                                can_resume(job)
                            } else {
                                can_retry(job)
                            }
                        }) {
                            form.renew = form.focus == 2;
                            form.revision = job.revision;
                            form.durable = job.durable_bytes;
                            form.origin = job.source.clone();
                            form.step = SourceStep::Confirm;
                            self.control_failure = None;
                            self.error = None;
                        } else {
                            self.control_failure = None;
                            self.error = Some(
                                self.tr("forms-tui-the-job-must-be-paused-interrupted-failed"),
                            );
                        }
                    }
                    _ if form.focus == 0 => form.url.key(key),
                    _ => {}
                },
            }
            return Effect::None;
        }
        if let Mode::Add(form) = &mut self.mode {
            if self.retired_add.is_some() {
                match key.code {
                    KeyCode::Esc => {
                        self.draft = Some(form.clone());
                        self.mode = Mode::Downloads;
                    }
                    KeyCode::Char('n') => {
                        form.idempotency_key = Uuid::new_v4();
                        form.submitted = None;
                        form.defaults_pending = false;
                        form.focus = 2;
                        self.retired_add = None;
                        self.notice = None;
                        self.control_failure = None;
                        self.error = None;
                    }
                    _ => {}
                }
                return Effect::None;
            }
            if key.code == KeyCode::F(2) && !form.reference_open {
                form.sources_open = !form.sources_open;
                return Effect::None;
            }
            if form.sources_open {
                match key.code {
                    KeyCode::Esc => form.sources_open = false,
                    KeyCode::Down | KeyCode::PageDown => {
                        form.sources_scroll = form.sources_scroll.saturating_add(1)
                    }
                    KeyCode::Up | KeyCode::PageUp => {
                        form.sources_scroll = form.sources_scroll.saturating_sub(1)
                    }
                    _ => {}
                }
                return Effect::None;
            }
            if key.code == KeyCode::Char('g')
                && key.modifiers.contains(KeyModifiers::CONTROL)
                && !form.reference_open
            {
                self.mode = Mode::QueueOptions(queues::Selector::add(
                    form,
                    snapshot,
                    self.queue_catalogue_current,
                ));
                self.control_failure = None;
                self.error = None;
                return Effect::None;
            }
            if form.reference_open {
                match key.code {
                    KeyCode::Esc => {
                        form.reference_open = false;
                        form.focus = 4;
                        self.control_failure = None;
                        self.error = None;
                    }
                    KeyCode::Tab | KeyCode::BackTab => {
                        form.reference_focus = (form.reference_focus + 1) % 2
                    }
                    KeyCode::Enter if form.reference_focus == 0 => form.reference_focus = 1,
                    KeyCode::Enter => match optional_sha256(&form.expected_sha256.value) {
                        Ok(expected) => {
                            form.expected_sha256.value = expected.unwrap_or_default();
                            form.expected_sha256.cursor = form.expected_sha256.value.len();
                            form.reference_open = false;
                            form.focus = 2;
                            self.control_failure = None;
                            self.error = None;
                        }
                        Err(()) => {
                            self.control_failure = None;
                            self.error =
                                Some(self.tr(
                                    "forms-tui-sha-256-needs-64-hexadecimal-characters-correct",
                                ));
                        }
                    },
                    _ if form.reference_focus == 0 => form.expected_sha256.key(key),
                    _ => {}
                }
                return Effect::None;
            }
            if form.focus == 0
                && key.code == KeyCode::Enter
                && key.kind == KeyEventKind::Press
                && key.modifiers.is_empty()
                && let Some(source) =
                    liquid_protocol::browser_capture::public_collection(form.url.value.trim())
            {
                self.tools.review_collection(&source);
                return Effect::None;
            }
            match key.code {
                KeyCode::Esc => {
                    self.draft = Some(form.clone());
                    self.mode = Mode::Downloads;
                    self.control_failure = None;
                    self.error = None;
                }
                KeyCode::Tab => form.focus = (form.focus + 1) % 6,
                KeyCode::BackTab => form.focus = (form.focus + 5) % 6,
                KeyCode::F(3) if key.kind == KeyEventKind::Press && key.modifiers.is_empty() => {
                    match form.filename_suggestion() {
                        Some(filename::Suggestion::Local(name)) => {
                            form.insert_destination(&name);
                        }
                        Some(filename::Suggestion::Remote) if self.filename_lookup.is_none() => {
                            let (lookup, command) = filename::Lookup::new(form);
                            self.filename_lookup = Some(lookup);
                            self.control_failure = None;
                            self.error = None;
                            self.notice = None;
                            return Effect::LookupFilename(command);
                        }
                        _ => {}
                    }
                }
                KeyCode::Enter if form.focus < 2 => form.focus += 1,
                KeyCode::Enter if form.focus == 4 => {
                    form.reference_open = true;
                    form.reference_focus = 0;
                    self.control_failure = None;
                    self.error = None;
                }
                KeyCode::Enter if form.focus == 5 => {
                    let editor = if let Some(queue) = &form.queue {
                        settings::Form::fields(
                            settings::Target::Add(Box::new(form.clone())),
                            &queue.fields,
                        )
                    } else {
                        settings::Form::policy(
                            settings::Target::Add(Box::new(form.clone())),
                            &form.policy,
                        )
                    };
                    self.mode = Mode::Settings(editor);
                    self.control_failure = None;
                    self.error = None;
                }
                KeyCode::Enter => {
                    if form
                        .queue
                        .as_ref()
                        .is_some_and(|queue| queue.stamp.is_none())
                    {
                        self.control_failure = None;
                        self.error = Some(self.tr("forms-tui-use-ctrl-g-to-preview-and-accept"));
                        return Effect::None;
                    }
                    let start_mode = if form.focus == 3 {
                        StartMode::Held
                    } else {
                        StartMode::Immediate
                    };
                    if let Some(index) = form.missing_field() {
                        form.focus = index;
                        form.check_required = true;
                        self.control_failure = None;
                        self.error = None;
                        return Effect::None;
                    }
                    form.check_required = false;
                    let url = form.url.value.trim().to_owned();
                    let destination = form.destination.value.trim();
                    let path = match absolute_output(PathBuf::from(destination)) {
                        Ok(path) => path,
                        Err(error) => {
                            form.focus = 1;
                            self.control_failure = None;
                            self.error = Some(self.msg(
                                "forms-tui-destination-error",
                                &[("detail", liquid_i18n::Arg::Message(&self.tr(error.key())))],
                            ));
                            return Effect::None;
                        }
                    };
                    let expected_sha256 = match optional_sha256(&form.expected_sha256.value) {
                        Ok(expected) => expected,
                        Err(()) => {
                            form.reference_open = true;
                            form.reference_focus = 0;
                            self.control_failure = None;
                            self.error =
                                Some(self.tr(
                                    "forms-tui-sha-256-needs-64-hexadecimal-characters-correct",
                                ));
                            return Effect::None;
                        }
                    };
                    if form.submitted.as_ref().is_some_and(
                        |(
                            previous_url,
                            previous_path,
                            previous_hash,
                            previous_policy,
                            previous_mode,
                        )| {
                            previous_url != &url
                                || previous_path != &path
                                || previous_hash != &expected_sha256
                                || previous_policy != &form.policy
                                || previous_mode != &start_mode
                        },
                    ) {
                        form.idempotency_key = Uuid::new_v4();
                    }
                    form.submitted = Some((
                        url.clone(),
                        path.clone(),
                        expected_sha256.clone(),
                        form.policy.clone(),
                        start_mode,
                    ));
                    let idempotency_key = form.idempotency_key;
                    let policy = form.policy.clone();
                    let command =
                        if let Some(options) = queues::Selector::options(form, path.clone()) {
                            Command::AddToQueue {
                                url,
                                idempotency_key,
                                expected_sha256,
                                start_mode,
                                options,
                            }
                        } else {
                            Command::Add {
                                url,
                                destination: path,
                                idempotency_key,
                                expected_sha256,
                                policy,
                                start_mode,
                            }
                        };
                    self.draft = Some(form.clone());
                    self.pending_add = Some((idempotency_key, self.issued_commands));
                    self.control_failure = None;
                    self.error = None;
                    self.notice =
                        Some(self.tr("forms-tui-sending-to-the-daemon-waiting-for-confirmation"));
                    return Effect::Send(command);
                }
                _ => {
                    if form.focus == 0 {
                        form.url.key(key);
                    } else if form.focus == 1 {
                        if let KeyCode::Char(ch) = key.code
                            && !key
                                .modifiers
                                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                        {
                            form.insert_destination(&ch.to_string());
                            return Effect::None;
                        }
                        if matches!(
                            key.code,
                            KeyCode::Backspace | KeyCode::Delete | KeyCode::Left | KeyCode::Home
                        ) || key.code == KeyCode::Char('u')
                            && key.modifiers.contains(KeyModifiers::CONTROL)
                        {
                            form.suggested_destination = false;
                        }
                        form.destination.key(key);
                    }
                }
            }
            return Effect::None;
        }
        if self.searching {
            match key.code {
                KeyCode::Esc => self.searching = false,
                KeyCode::Enter => {
                    let mut query = self.catalog.query().clone();
                    query.search = self.search.value.clone();
                    if let Some(command) = self.catalog.apply_query(query, self.issued_commands) {
                        self.searching = false;
                        return Effect::Send(command);
                    }
                }
                _ => {
                    let old = self.search.clone();
                    self.search.key(key);
                    if self.search.value.len() > MAX_JOB_SEARCH_BYTES {
                        self.search = old;
                    }
                }
            }
            return Effect::None;
        }
        match &self.mode {
            Mode::ConfirmCancel { id, revision, .. } => {
                if key.code == KeyCode::Char('c') {
                    let (id, revision) = (*id, *revision);
                    let command = Command::Cancel {
                        id,
                        expected_revision: Some(revision),
                    };
                    self.mode = Mode::Downloads;
                    return Effect::Send(command);
                }
                if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('n')) {
                    self.mode = Mode::Downloads;
                }
            }
            Mode::ConfirmRetry { id, revision, .. } => {
                if key.code == KeyCode::Char('R') {
                    let (id, revision) = (*id, *revision);
                    self.mode = Mode::Downloads;
                    return Effect::Send(Command::Retry {
                        id,
                        expected_revision: Some(revision),
                    });
                }
                if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('n')) {
                    self.mode = Mode::Downloads;
                }
            }
            Mode::ConfirmExit => {
                if key.code == KeyCode::Esc {
                    self.settings_home.keep_open();
                    self.mode = Mode::Downloads;
                } else if !self.settings_home.saving() && key.kind == KeyEventKind::Press {
                    if matches!(key.code, KeyCode::Char('q') | KeyCode::Enter) {
                        return Effect::Exit;
                    }
                    if matches!(key.code, KeyCode::Char('m' | 'M'))
                        && !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                    {
                        return self
                            .settings_home
                            .change(settings_hub::Change::RememberAndClose, self.issued_commands)
                            .map_or(Effect::None, Effect::Send);
                    }
                }
            }
            Mode::Help => {
                if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?')) {
                    self.mode = if self.help_from_detail {
                        Mode::Detail
                    } else {
                        Mode::Downloads
                    };
                } else {
                    self.move_help_cursor(key.code);
                }
            }
            Mode::Downloads | Mode::Detail => match key.code {
                KeyCode::Char(' ' | 'M')
                    if matches!(self.mode, Mode::Downloads)
                        && !self.searching
                        && key.kind == KeyEventKind::Press
                        && self.pending_control.is_none()
                        && !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    if key.code == KeyCode::Char('M') {
                        self.multi.open = true;
                    } else if let Some(id) = self
                        .table
                        .selected()
                        .and_then(|i| self.catalog.page()?.entries.get(i))
                        .map(|row| row.job.id)
                        && let Some(revision) = self.multi.captured_revision(id).or_else(|| {
                            self.selected(snapshot)
                                .filter(|job| job.id == id)
                                .map(|job| job.revision)
                        })
                    {
                        self.multi.toggle(id, revision);
                    }
                }
                KeyCode::F(5) if matches!(self.mode, Mode::Downloads) => {
                    self.history.invalidate();
                    return self
                        .catalog
                        .refresh(self.issued_commands)
                        .map_or(Effect::None, Effect::Send);
                }
                KeyCode::Char('[') if matches!(self.mode, Mode::Downloads) => {
                    return self
                        .catalog
                        .navigate(PageDirection::Newer, self.issued_commands)
                        .map_or(Effect::None, Effect::Send);
                }
                KeyCode::Char(']') if matches!(self.mode, Mode::Downloads) => {
                    return self
                        .catalog
                        .navigate(PageDirection::Older, self.issued_commands)
                        .map_or(Effect::None, Effect::Send);
                }
                KeyCode::Char('t') if matches!(self.mode, Mode::Downloads) => {
                    let mut query = self.catalog.query().clone();
                    query.filter = jobs::next_filter(&query.filter);
                    return self
                        .catalog
                        .apply_query(query, self.issued_commands)
                        .map_or(Effect::None, Effect::Send);
                }
                KeyCode::Char('f')
                    if matches!(self.mode, Mode::Downloads) && !self.catalog.pending() =>
                {
                    self.mode = Mode::CatalogQueue(jobs::QueueFilter::new(
                        snapshot,
                        self.catalog.query().queue_id,
                        if self.ascii {
                            Language::En
                        } else {
                            self.language
                        },
                    ));
                }
                KeyCode::F(5) if self.selection.is_some() && matches!(self.mode, Mode::Detail) => {
                    return self.open_detail(self.selection.expect("selected detail"), snapshot);
                }
                KeyCode::Char('O') => {
                    if let Some(job) = self.selected(snapshot)
                        && !self.control_pending(job)
                        && can_edit_options(job)
                    {
                        self.mode = Mode::JobOptions(job_options::Screen::new(job));
                        self.control_failure = None;
                        self.error = None;
                        self.notice = None;
                    }
                }
                KeyCode::Char('a') => self.open_add(snapshot),
                KeyCode::Char('l') => {
                    self.mode = Mode::Links;
                    self.control_failure = None;
                    self.error = None;
                }
                KeyCode::Char('b') => {
                    self.mode = Mode::Queues;
                    self.control_failure = None;
                    self.error = None;
                    self.notice = None;
                }
                KeyCode::Char('v') => {
                    if let Some(job) = self.selected(snapshot)
                        && !self.control_pending(job)
                        && can_reassign(job)
                    {
                        self.mode = Mode::QueueOptions(queues::Selector::job(
                            job,
                            snapshot,
                            self.queue_catalogue_current,
                        ));
                        self.control_failure = None;
                        self.error = None;
                        self.notice = None;
                    }
                }
                KeyCode::Char('/') => {
                    self.mode = Mode::Downloads;
                    self.searching = true;
                }
                KeyCode::Char('?') => {
                    self.help_from_detail = matches!(self.mode, Mode::Detail);
                    self.help_cursor = 0;
                    self.mode = Mode::Help;
                }
                KeyCode::Char('g') => {
                    self.open_resources(snapshot);
                }
                KeyCode::Char('o') | KeyCode::Char('m') => {
                    if let Some(job) = self.selected(snapshot) {
                        if self.control_pending(job) {
                            return Effect::None;
                        }
                        if key.code == KeyCode::Char('o') && can_edit_policy(job) {
                            self.mode = Mode::Settings(settings::Form::policy(
                                settings::Target::Job {
                                    id: job.id,
                                    revision: job.revision,
                                    name: job.name.clone(),
                                },
                                &job.policy,
                            ));
                            self.control_failure = None;
                            self.error = None;
                        } else if key.code == KeyCode::Char('m') && can_edit_mirrors(job) {
                            self.mode = Mode::Settings(settings::Form::mirrors(
                                job.id,
                                job.revision,
                                job.name.clone(),
                            ));
                            self.control_failure = None;
                            self.error = None;
                        } else {
                            self.control_failure = None;
                            self.error =
                                Some(self.tr("downloads-tui-pause-the-job-to-edit-it-mirrors"));
                        }
                    }
                }
                KeyCode::Down | KeyCode::Char('j') if matches!(self.mode, Mode::Detail) => {
                    self.detail_scroll = self.detail_scroll.saturating_add(1);
                }
                KeyCode::Up | KeyCode::Char('k') if matches!(self.mode, Mode::Detail) => {
                    self.detail_scroll = self.detail_scroll.saturating_sub(1);
                }
                KeyCode::PageDown if matches!(self.mode, Mode::Detail) => {
                    self.detail_scroll = self.detail_scroll.saturating_add(10);
                }
                KeyCode::PageUp if matches!(self.mode, Mode::Detail) => {
                    self.detail_scroll = self.detail_scroll.saturating_sub(10);
                }
                KeyCode::Home if matches!(self.mode, Mode::Detail) => self.detail_scroll = 0,
                KeyCode::End if matches!(self.mode, Mode::Detail) => self.detail_scroll = u16::MAX,
                KeyCode::Down | KeyCode::Char('j') => self.move_selection(snapshot, 1),
                KeyCode::Up | KeyCode::Char('k') => self.move_selection(snapshot, -1),
                KeyCode::PageDown => self.move_selection(snapshot, 10),
                KeyCode::PageUp => self.move_selection(snapshot, -10),
                KeyCode::Home => self.move_selection(snapshot, isize::MIN),
                KeyCode::End => self.move_selection(snapshot, isize::MAX),
                KeyCode::Enter if self.selection.is_some() && !self.history_primary(snapshot) => {
                    return self.open_detail(self.selection.expect("selected detail"), snapshot);
                }
                KeyCode::Esc | KeyCode::Backspace | KeyCode::Char('h')
                    if key.code == KeyCode::Esc
                        || matches!(self.mode, Mode::Detail)
                            && key.kind == KeyEventKind::Press
                            && matches!(
                                (key.code, key.modifiers),
                                (KeyCode::Backspace, KeyModifiers::NONE)
                                    | (KeyCode::Char('h'), KeyModifiers::CONTROL)
                            ) =>
                {
                    self.mode = *self
                        .detail_return
                        .take()
                        .unwrap_or_else(|| Box::new(Mode::Downloads));
                    self.control_failure = None;
                    self.error = None;
                }
                KeyCode::Char('c') => {
                    if let Some(job) = self.selected(snapshot) {
                        if !can_cancel(job) || self.control_pending(job) {
                            self.control_failure = None;
                            self.error = Some(
                                self.tr("downloads-tui-cancellation-is-unavailable-in-this-state"),
                            );
                        } else {
                            self.mode = Mode::ConfirmCancel {
                                id: job.id,
                                revision: job.revision,
                                name: job.name.clone(),
                            };
                        }
                    }
                }
                KeyCode::Char('u') => {
                    if let Some(job) = self.selected(snapshot) {
                        if can_retry(job) && !self.control_pending(job) {
                            let mut form = self
                                .source_draft
                                .clone()
                                .filter(|draft| draft.id == job.id)
                                .unwrap_or_else(|| SourceForm::new(job));
                            form.step = SourceStep::Edit;
                            form.return_detail = matches!(self.mode, Mode::Detail);
                            form.focus = 0;
                            form.can_renew = can_resume(job);
                            self.mode = Mode::ReplaceSource(form);
                            self.control_failure = None;
                            self.error = None;
                            self.notice = None;
                        } else {
                            self.control_failure = None;
                            self.error = Some(
                                self.tr("downloads-tui-pause-or-stop-the-job-before-changing"),
                            );
                        }
                    }
                }
                KeyCode::Char('s')
                | KeyCode::Char('p')
                | KeyCode::Char('r')
                | KeyCode::Char('R') => {
                    if let Some(job) = self.selected(snapshot) {
                        if self.control_pending(job) {
                            return Effect::None;
                        }
                        let (id, revision) = (job.id, job.revision);
                        let command = match key.code {
                            KeyCode::Char('s') if job.state == JobState::Held => {
                                Some(Command::Start {
                                    id,
                                    expected_revision: Some(revision),
                                })
                            }
                            KeyCode::Char('p') if can_pause(job) => Some(Command::Pause {
                                id,
                                expected_revision: Some(revision),
                            }),
                            KeyCode::Char('r') if can_resume(job) => Some(Command::Resume {
                                id,
                                expected_revision: Some(revision),
                            }),
                            KeyCode::Char('R') if can_retry(job) => {
                                self.mode = Mode::ConfirmRetry {
                                    id,
                                    revision,
                                    name: job.name.clone(),
                                    received: job.received,
                                    durable: job.durable_bytes,
                                };
                                self.control_failure = None;
                                self.error = None;
                                return Effect::None;
                            }
                            _ => None,
                        };
                        if let Some(command) = command {
                            return Effect::Send(command);
                        }
                        let no_candidate = key.code == KeyCode::Char('r')
                            && !job.resumable
                            && matches!(
                                job.state,
                                JobState::Paused | JobState::Interrupted | JobState::Failed
                            );
                        self.control_failure = None;
                        self.error = Some(if no_candidate {
                            self.tr("downloads-tui-no-candidate-checkpoint-r-can-restart-from")
                        } else {
                            self.tr("downloads-tui-action-unavailable-in-this-state-wait-for")
                        });
                    }
                }
                KeyCode::Char('q') => {
                    if snapshot.appearance.confirm_exit && snapshot.has_running_jobs() {
                        self.settings_home.keep_open();
                        self.mode = Mode::ConfirmExit;
                    } else {
                        return Effect::Exit;
                    }
                }
                _ => {}
            },
            Mode::Automations
            | Mode::Library
            | Mode::CatalogQueue(_)
            | Mode::Queues
            | Mode::SettingsHome
            | Mode::BrowserSettings
            | Mode::TransferSettings
            | Mode::ProfileSettings
            | Mode::JobOptions(_)
            | Mode::QueueOptions(_)
            | Mode::Links
            | Mode::Add(_)
            | Mode::ReplaceSource(_)
            | Mode::Settings(_) => {
                unreachable!()
            }
        }
        Effect::None
    }

    fn draw(
        &mut self,
        frame: &mut Frame,
        snapshot: &Snapshot,
        connected: bool,
        server_error: Option<&str>,
    ) {
        let area = frame.area();
        self.small = area.width < 40 || area.height < 14;
        frame.render_widget(Block::default().style(self.theme.base), area);
        if self.small {
            if self.clipboard.status().enabled() {
                self.clipboard.stop();
            }
            frame.render_widget(
                Paragraph::new(self.tr("downloads-tui-liquid-resize-to-at-least-40x14-q"))
                    .wrap(Wrap { trim: false }),
                area,
            );
            return;
        }
        let area = self.draw_clipboard_status(frame, area);
        if self.tools.open {
            self.tools
                .draw(frame, area, self.language, self.theme, self.ascii);
            return;
        }
        if let Some(overlay) = &self.overlay {
            self.draw_overlay(frame, area, overlay);
            return;
        }
        if matches!(self.mode, Mode::Help) {
            self.draw_help(frame, area);
            return;
        }
        if let Mode::Add(form) = &mut self.mode
            && self.queue_catalogue_current
        {
            form.adopt_defaults(snapshot);
        }
        if self.multi.open {
            self.draw_selection(frame, area);
            return;
        }
        if self.batch_origin.open {
            self.draw_batch_origin(frame, area);
            return;
        }
        if self.packages.open {
            self.draw_packages(frame, area);
            return;
        }
        if self.profile_control.open {
            self.profile_control.draw(
                frame,
                area,
                self.language,
                self.ascii,
                self.theme.base,
                self.theme.accent,
            );
            return;
        }
        let error = self.presented_error(server_error);
        let history = self.history_primary(snapshot);
        let empty = matches!(self.mode, Mode::Downloads)
            && self
                .catalog
                .page()
                .is_some_and(|page| page.entries.is_empty())
            && (self.selection.is_none() || history)
            && self.multi.count() == 0;
        let compact_add = matches!(self.mode, Mode::Add(_)) && area.height < 18;
        #[cfg(windows)]
        let paste_hint = matches!(self.mode, Mode::Add(_))
            .then(|| self.paste_hint())
            .flatten();
        #[cfg(not(windows))]
        let paste_hint: Option<String> = None;
        let can_reuse_message =
            self.notice.is_none() && error.is_none() && self.pending_control.is_none();
        let links = matches!(
            self.mode,
            Mode::Automations
                | Mode::Library
                | Mode::Links
                | Mode::Queues
                | Mode::BrowserSettings
                | Mode::TransferSettings
                | Mode::ProfileSettings
        );
        let [header, body, message, footer] = Layout::vertical([
            Constraint::Length(if compact_add || links { 1 } else { 2 }),
            Constraint::Min(1),
            Constraint::Length(
                if links
                    || matches!(self.mode, Mode::SettingsHome)
                    || (empty || compact_add && paste_hint.is_none()) && can_reuse_message
                {
                    0
                } else if error.is_some() || self.pending_control.is_some() {
                    3
                } else {
                    1
                },
            ),
            Constraint::Length(if self.pending_control.is_some() {
                // Pending controls show two footer lines. Reserving four
                // hides the selected two-line row at 40x14 once the pager
                // and the three-line barrier notice are also visible.
                2
            } else if empty && !self.searching {
                if area.width < 76 { 3 } else { 2 }
            } else if (matches!(self.mode, Mode::Downloads | Mode::Detail) && !self.searching)
                || (matches!(self.mode, Mode::Links) && self.links.package_batch().is_some())
            {
                4
            } else if matches!(self.mode, Mode::Links | Mode::Library) {
                3
            } else if compact_add && !can_reuse_message {
                1
            } else {
                2
            }),
        ])
        .areas(area);
        let title = match self.mode {
            Mode::Automations => self.section(liquid_i18n::SectionLabel::Automations),
            Mode::Library => self.section(liquid_i18n::SectionLabel::Library),
            Mode::CatalogQueue(_) => self.tr("downloads-tui-filter-queues"),
            Mode::SettingsHome => self.section(liquid_i18n::SectionLabel::Settings),
            Mode::BrowserSettings => self.tr("browser-settings-title"),
            Mode::TransferSettings => self.tr("forms-tui-transfer-defaults"),
            Mode::ProfileSettings => self.tr("forms-tui-transfer-profiles"),
            Mode::JobOptions(_) => self.tr("downloads-tui-apply-options"),
            Mode::Queues => self.section(liquid_i18n::SectionLabel::Queues),
            Mode::QueueOptions(_) => self.tr("downloads-tui-queue-and-options"),
            Mode::Links => self.section(liquid_i18n::SectionLabel::Links),
            Mode::Add(ref form) if form.reference_open => self.tr("forms-tui-sha-256-reference"),
            Mode::Add(_) => self.tr("downloads-tui-add-download-2"),
            Mode::ReplaceSource(_) => self.tr("forms-tui-change-link"),
            Mode::Settings(ref form) => self.clean(&form.title(if self.ascii {
                Language::En
            } else {
                self.language
            })),
            Mode::Detail => self.tr("downloads-tui-details"),
            Mode::Help => self.tr("downloads-tui-help"),
            _ => self.section(liquid_i18n::SectionLabel::Downloads),
        };
        let title = self.data(&title);
        self.draw_header(
            frame,
            header,
            &title,
            connected,
            server_error.is_some(),
            snapshot,
        );
        match &self.mode {
            Mode::Automations => self.automations.draw(
                frame,
                body,
                if self.ascii {
                    Language::En
                } else {
                    self.language
                },
                self.theme,
                self.ascii,
            ),
            Mode::Library => self
                .library
                .draw(frame, body, self.language, self.theme, self.ascii),
            Mode::SettingsHome => self.settings_home.draw(
                frame,
                body,
                if self.ascii {
                    Language::En
                } else {
                    self.language
                },
                self.theme,
                self.ascii,
            ),
            Mode::BrowserSettings => {
                let locale = if self.ascii {
                    liquid_i18n::Locale::En
                } else {
                    self.locale()
                };
                self.draw_browser_settings(frame, body, locale);
            }
            Mode::TransferSettings => self
                .transfer_settings
                .as_ref()
                .expect("Transfer settings initialized on entry")
                .draw(frame, body, snapshot, self.language, self.theme, self.ascii),
            Mode::ProfileSettings => self.profile_settings.draw(
                frame,
                body,
                snapshot,
                self.language,
                self.theme,
                self.ascii,
            ),
            Mode::JobOptions(screen) => {
                screen.draw(frame, body, self.language, self.theme, self.ascii)
            }
            Mode::Queues => {
                self.queues
                    .draw(frame, body, snapshot, self.language, self.theme, self.ascii)
            }
            Mode::QueueOptions(selector) => {
                selector.draw(frame, body, self.language, self.theme, self.ascii)
            }
            Mode::Links => self.links.draw(
                frame,
                body,
                snapshot,
                if self.ascii {
                    Language::En
                } else {
                    self.language
                },
                self.theme,
                self.ascii,
            ),
            Mode::Downloads => {
                let status = self.catalog.page_status(connected, server_error.is_some());
                self.draw_downloads(frame, body, snapshot, status)
            }
            Mode::CatalogQueue(filter) => filter.draw(
                frame,
                body,
                if self.ascii {
                    Language::En
                } else {
                    self.language
                },
                self.theme,
                self.ascii,
            ),
            Mode::Add(form) => self.draw_form(frame, body, form),
            Mode::ReplaceSource(form) => self.draw_source(frame, body, form),
            Mode::Settings(form) => self.draw_settings(frame, body, form, snapshot),
            Mode::Detail => {
                self.draw_detail(frame, body, snapshot, connected && server_error.is_none())
            }
            Mode::ConfirmCancel { name, .. } => self.draw_message(
                frame,
                body,
                vec![
                    self.tr("downloads-tui-cancel-this-download"),
                    self.data(name),
                    String::new(),
                    self.tr("downloads-tui-the-transfer-will-stop-the-partial-file"),
                    String::new(),
                    self.tr("downloads-tui-c-confirm-cancellation-esc-back"),
                ],
            ),
            Mode::ConfirmRetry {
                name,
                received,
                durable,
                ..
            } => self.draw_message(
                frame,
                body,
                vec![
                    self.tr("downloads-tui-restart-from-zero"),
                    self.data(name),
                    self.msg(
                        "downloads-tui-retry-bytes",
                        &[
                            ("received", liquid_i18n::Arg::Text(&received.to_string())),
                            ("durable", liquid_i18n::Arg::Text(&durable.to_string())),
                        ],
                    ),
                    self.tr("downloads-tui-the-previous-partial-file-is-kept"),
                    self.tr("downloads-tui-r-confirm-restart-esc-back"),
                ],
            ),
            Mode::ConfirmExit => {
                let mut lines =
                    vec![self.tr("downloads-tui-downloads-will-continue-in-the-daemon")];
                lines.push(self.tr(self.settings_home.status_key().unwrap_or("appearance-hint")));
                if self.settings_home.saving() {
                    lines.push(format!("Esc  {}", self.tr("appearance-stay")));
                } else {
                    lines.push(self.tr("downloads-tui-q-enter-close-client-esc-back"));
                    lines.push(format!("M  {}", self.tr("appearance-close-remember")));
                }
                self.draw_message(frame, body, lines);
            }
            Mode::Help => unreachable!("Help has its own scrollable layout"),
        }
        if self
            .pending_control
            .as_ref()
            .is_some_and(PendingControl::is_indeterminate)
        {
            frame.render_widget(
                Paragraph::new(self.clean(self.notice.as_deref().unwrap_or_default()))
                    .style(self.theme.error)
                    .wrap(Wrap { trim: true }),
                message,
            );
        } else if let Some(error) = self.presented_error(server_error) {
            frame.render_widget(
                Paragraph::new(self.clean(&error))
                    .style(self.theme.error)
                    .wrap(Wrap { trim: true }),
                message,
            );
        } else if let Some(notice) = &self.notice {
            frame.render_widget(
                Paragraph::new(self.clean(notice)).style(self.theme.muted),
                message,
            );
        } else if let Some(hint) = paste_hint {
            frame.render_widget(Paragraph::new(hint).style(self.theme.accent), message);
        } else if matches!(self.mode, Mode::Downloads)
            && !history
            && !self.catalog.pending()
            && self.selection.is_some_and(|id| {
                self.catalog
                    .page()
                    .is_some_and(|page| !page.entries.iter().any(|entry| entry.job.id == id))
            })
        {
            frame.render_widget(
                Paragraph::new(self.tr("downloads-tui-selected-uuid-outside-page-enter-inspects"))
                    .style(self.theme.muted),
                message,
            );
        } else if matches!(self.mode, Mode::Downloads) && !self.searching && !empty {
            let hint = self.tr("downloads-selection-tui-hint");
            let count = self.multi.count();
            frame.render_widget(
                Paragraph::new(if count == 0 {
                    hint
                } else {
                    format!("[{count}] {hint}")
                })
                .style(self.theme.accent),
                message,
            );
        }
        let help = if let Some(pending) = &self.pending_control {
            let status = if pending.allows_inspection() {
                self.tr("downloads-tui-f5-inspect-this-uuid")
            } else {
                self.tr("downloads-tui-awaiting-acknowledgement-durable-barrier")
            };
            // Build trusted layout separators after sanitizing each label.
            // `text` strips control characters from display values, including LF.
            format!(
                "{status}\n{}",
                self.tr("downloads-tui-q-ctrl-c-close-client")
            )
        } else if matches!(self.mode, Mode::Library) {
            self.library.help(self.language)
        } else if matches!(self.mode, Mode::Add(_)) && self.retired_add.is_some() {
            self.tr("downloads-tui-n-prepare-new-download-esc-keep-receipt")
        } else if matches!(self.mode, Mode::Automations) {
            self.automations.help(if self.ascii {
                Language::En
            } else {
                self.language
            })
        } else if matches!(self.mode, Mode::BrowserSettings) {
            self.tr("browser-tui-help")
        } else if matches!(self.mode, Mode::SettingsHome) {
            self.settings_hints(footer.width)
        } else if matches!(self.mode, Mode::TransferSettings) {
            self.transfer_settings
                .as_ref()
                .expect("Transfer settings initialized on entry")
                .help(if self.ascii {
                    Language::En
                } else {
                    self.language
                })
        } else if matches!(self.mode, Mode::ProfileSettings) {
            self.profile_settings.help(if self.ascii {
                Language::En
            } else {
                self.language
            })
        } else if let Mode::JobOptions(screen) = &self.mode {
            screen.help(if self.ascii {
                Language::En
            } else {
                self.language
            })
        } else if matches!(self.mode, Mode::Queues) {
            self.queues.help(if self.ascii {
                Language::En
            } else {
                self.language
            })
        } else if matches!(self.mode, Mode::CatalogQueue(_)) {
            self.tr("forms-tui-arrows-choose-enter-apply-esc-back-q")
        } else if matches!(self.mode, Mode::QueueOptions(_)) {
            self.tr("forms-tui-tab-action-arrows-space-change-enter-apply")
        } else if matches!(self.mode, Mode::Links) {
            self.links.help(
                if self.ascii {
                    Language::En
                } else {
                    self.language
                },
                self.ascii,
            )
        } else if matches!(&self.mode,Mode::Settings(form) if form.is_resources()) {
            if matches!(&self.mode,Mode::Settings(form) if form.usage_scroll.is_some()) {
                self.tr("forms-tui-up-down-page-scroll-f2-esc-back")
            } else if matches!(&self.mode,Mode::Settings(form) if form.quotas_open) {
                self.tr("forms-tui-tab-fields-actions-enter-choose-f2-usage")
            } else if matches!(&self.mode,Mode::Settings(form) if form.comparison_index.is_some()) {
                self.tr("forms-tui-up-down-page-compare-values-f2-usage")
            } else {
                self.msg(
                    "forms-tui-resources-help",
                    &[(
                        "origin",
                        liquid_i18n::Arg::Message(
                            &self.origin_label(self.resources_return.as_deref()),
                        ),
                    )],
                )
            }
        } else if matches!(self.mode, Mode::Settings(_)) {
            self.tr("forms-tui-tab-field-space-mode-enter-next-apply")
        } else if let Mode::ReplaceSource(form) = &self.mode {
            match form.step {
                SourceStep::Edit => self.tr("forms-tui-tab-field-button-enter-review-esc-back"),
                SourceStep::Confirm if form.renew => {
                    self.tr("forms-tui-r-validate-and-resume-esc-enter-edit")
                }
                SourceStep::Confirm => self.tr("forms-tui-r-restart-with-this-link-esc-enter"),
                SourceStep::Waiting => {
                    self.tr("forms-tui-waiting-for-result-ctrl-c-disconnects-the")
                }
            }
        } else if matches!(&self.mode, Mode::Add(form) if form.reference_open) {
            self.tr("forms-tui-tab-field-button-enter-apply-esc-back")
        } else if matches!(self.mode, Mode::Add(_)) && self.pending_add.is_some() {
            self.tr("forms-tui-waiting-esc-list-ctrl-c-quit")
        } else if matches!(self.mode, Mode::Add(_)) {
            self.add_hints(footer)
        } else if self.searching {
            self.tr("downloads-tui-search-type-enter-apply-esc-finish-editing")
        } else if matches!(self.mode, Mode::ConfirmRetry { .. }) {
            self.tr("downloads-tui-r-confirm-restart-esc-enter-back")
        } else if matches!(self.mode, Mode::ConfirmCancel { .. }) {
            self.tr("downloads-tui-c-confirm-cancellation-esc-enter-back")
        } else if matches!(self.mode, Mode::ConfirmExit) && self.settings_home.saving() {
            format!("Esc  {}", self.tr("appearance-stay"))
        } else if matches!(self.mode, Mode::ConfirmExit) {
            self.tr("downloads-tui-q-enter-close-client-esc-back-2")
        } else if matches!(self.mode, Mode::Detail) {
            format!(
                "{}\n{}  {}",
                self.actions_text(
                    self.selected(snapshot),
                    snapshot.catalog.recovering,
                    footer.width
                ),
                self.tr("links-package-tui-origin"),
                self.tr("downloads-tui-f5-refresh-h-library-esc-back-q")
            )
        } else {
            self.dashboard_hints(snapshot, footer)
        };
        self.theme.footer(frame, footer, &help);
    }

    fn draw_clipboard_status(&self, frame: &mut Frame, area: Rect) -> Rect {
        use liquid_protocol::clipboard::WatchStatus;
        let status = self.clipboard.status();
        let links = matches!(self.mode, Mode::Links)
            && !self.tools.open
            && !self.multi.open
            && !self.profile_control.open
            && !self.packages.open
            && !self.batch_origin.open;
        if !links && !status.enabled() && status != WatchStatus::Stopping {
            return area;
        }
        let mut lines = vec![self.tr(match status {
            WatchStatus::Off => "clipboard-tui-start",
            WatchStatus::Unavailable => "clipboard-tui-unavailable",
            WatchStatus::Failed => "clipboard-tui-failed",
            WatchStatus::Permission => "clipboard-tui-permission",
            WatchStatus::Starting => "clipboard-tui-starting",
            WatchStatus::Stopping => "clipboard-stopping",
            WatchStatus::Watching | WatchStatus::Candidate => "clipboard-tui-active",
        })];
        #[cfg(windows)]
        if links && let Some(hint) = self.paste_hint() {
            if chrome::columns(&lines[0]) + chrome::columns(&hint) + 2 <= usize::from(area.width) {
                lines[0] = format!("{hint}  {}", lines[0]);
            } else if self.paste_pending() || area.height >= 16 {
                lines.push(hint);
            }
        }
        if links && matches!(status, WatchStatus::Watching | WatchStatus::Candidate) {
            lines.push(self.tr(if self.clipboard.https_only() {
                "clipboard-tui-https"
            } else {
                "clipboard-tui-http"
            }));
            if status == WatchStatus::Candidate {
                lines.push(self.tr("clipboard-tui-review"));
            }
        }
        let [bar, rest] =
            Layout::vertical([Constraint::Length(lines.len() as u16), Constraint::Min(1)])
                .areas(area);
        frame.render_widget(
            Paragraph::new(lines.join("\n")).style(self.theme.accent),
            bar,
        );
        rest
    }

    fn draw_downloads(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        snapshot: &Snapshot,
        page_status: PageStatus,
    ) {
        let has_search = self.searching || self.search.value != self.catalog.query().search;
        let schedule_blocked = crate::schedule::admission_blocked(&snapshot.schedule);
        let compact_search = has_search && area.height < 10;
        let page = self.catalog.page();
        let unknown = if self.ascii { "-" } else { "—" };
        let queue = self.catalog.query().queue_id.map_or_else(
            || self.tr("downloads-tui-all"),
            |id| {
                snapshot
                    .queues
                    .iter()
                    .find(|entry| entry.queue.id == id)
                    .map_or_else(
                        || self.tr("downloads-tui-unavailable"),
                        |entry| self.data(&entry.queue.config.name),
                    )
            },
        );
        let status = if self.catalog.pending() {
            self.tr("downloads-tui-loading")
        } else if self.catalog.error().is_some() {
            self.tr("downloads-tui-error")
        } else if self.catalog.stale() {
            self.tr("downloads-tui-changed-f5")
        } else {
            String::new()
        };
        let filter = match &self.catalog.query().filter {
            liquid_protocol::catalog::JobFilter::All => self.tr("downloads-tui-filter-all"),
            liquid_protocol::catalog::JobFilter::State(state) => self.state_text(state),
        };
        let scope = self.msg(
            "downloads-tui-catalog-scope",
            &[
                ("filter", liquid_i18n::Arg::Message(&filter)),
                ("queue", liquid_i18n::Arg::Message(&queue)),
                (
                    "count",
                    page.map_or(liquid_i18n::Arg::Message(unknown), |page| {
                        liquid_i18n::Arg::Number(
                            u16::try_from(page.entries.len()).expect("bounded catalog page"),
                        )
                    }),
                ),
                (
                    "total",
                    liquid_i18n::Arg::Text(
                        &page.map_or_else(|| unknown.to_owned(), |page| page.total.to_string()),
                    ),
                ),
                ("status", liquid_i18n::Arg::Message(&status)),
            ],
        );
        let controls = if page.is_some_and(|page| page.newer.is_some() || page.older.is_some()) {
            let newer = if page.is_some_and(|page| page.newer.is_some()) {
                self.tr("downloads-tui-page-newer")
            } else {
                "-".into()
            };
            let older = if page.is_some_and(|page| page.older.is_some()) {
                self.tr("downloads-tui-page-older")
            } else {
                "-".into()
            };
            self.msg(
                "downloads-tui-catalog-controls",
                &[
                    ("newer", liquid_i18n::Arg::Message(&newer)),
                    ("older", liquid_i18n::Arg::Message(&older)),
                ],
            )
        } else {
            format!(
                "t {}   f {}   F5",
                self.tr("downloads-tui-state"),
                self.tr("queues-tui-queue"),
            )
        };
        self.sync_selection(snapshot);
        // Share the scope row only if the full set of pager shortcuts
        // fits alongside it. The selected rate and search have priority.
        let inline_scope = area.width >= 65
            && !has_search
            && self.catalog.query().search.is_empty()
            && (area.width >= 116
                || !snapshot.appearance.compact && area.height >= 8
                || !self
                    .selected(snapshot)
                    .is_some_and(|job| job.state == JobState::Transferring))
            && chrome::columns(&scope) + chrome::columns(&controls) + 9 <= usize::from(area.width);
        let [profile_area, catalog_area, search_area, table_area] = Layout::vertical([
            Constraint::Length(
                if schedule_blocked
                    || snapshot.profile_control.admission_paused
                    || self.profile_control.pending()
                {
                    1
                } else {
                    0
                },
            ),
            Constraint::Length(if inline_scope { 1 } else { 2 }),
            Constraint::Length(if compact_search {
                2
            } else if has_search {
                3
            } else {
                0
            }),
            Constraint::Min(1),
        ])
        .areas(area);
        if schedule_blocked
            || snapshot.profile_control.admission_paused
            || self.profile_control.pending()
        {
            let line = if schedule_blocked {
                self.tr("downloads-tui-schedule-review-disable-f7-blocked")
            } else if !snapshot.profile_control.admission_paused {
                self.tr("downloads-tui-profile-status-pending-f6")
            } else if snapshot.profile_control.pending > 0 {
                self.tr("downloads-tui-profile-pausing-f6-barriers")
            } else {
                self.tr("downloads-tui-profile-paused-f6-queue-waiting")
            };
            frame.render_widget(
                Paragraph::new(line).style(self.theme.warning()),
                profile_area,
            );
        }
        let query = self.catalog.query();
        let scoped = snapshot.catalog.total > 0
            || !query.search.is_empty()
            || query.queue_id.is_some()
            || !matches!(query.filter, liquid_protocol::catalog::JobFilter::All)
            || !status.is_empty();
        if self.history_primary(snapshot) {
            let history_area = if scoped {
                self.draw_scope(
                    frame,
                    catalog_area,
                    format!("HTTP  {scope}"),
                    controls,
                    snapshot,
                    table_area,
                );
                table_area
            } else {
                catalog_area.union(table_area)
            };
            self.draw_history(frame, history_area, snapshot);
            return;
        }
        // The welcome screen has no items to filter. Never hide an active
        // filter, a draft search, a stale page, or an unavailable catalog.
        let welcome = !scoped
            && !has_search
            && page_status == PageStatus::Current
            && self
                .catalog
                .page()
                .is_some_and(|page| page.entries.is_empty());
        let table_area = if welcome {
            catalog_area.union(table_area)
        } else {
            self.draw_scope(frame, catalog_area, scope, controls, snapshot, table_area);
            table_area
        };
        if has_search {
            let label = self.tr(if self.searching && self.search.value.is_empty() {
                "downloads-gui-search"
            } else {
                "downloads-tui-draft-search-enter-applies"
            });
            self.draw_input(
                frame,
                search_area,
                &self.search,
                &label,
                self.searching,
                Some("downloads-gui-search-placeholder"),
            );
        }
        self.draw_catalog_table(frame, table_area, snapshot, schedule_blocked, page_status);
    }
    fn byte_counts(&self, job: &Job) -> String {
        let total = job
            .total
            .map(|n| liquid_i18n::compact_bytes(self.locale(), n))
            .unwrap_or_else(|| self.tr("downloads-tui-size-unknown"));
        self.msg(
            "downloads-tui-byte-counts",
            &[
                (
                    "received",
                    liquid_i18n::Arg::Text(&liquid_i18n::compact_bytes(
                        self.locale(),
                        job.received,
                    )),
                ),
                ("total", liquid_i18n::Arg::Text(&total)),
            ],
        )
    }
    fn draw_message(&self, frame: &mut Frame, area: Rect, lines: Vec<String>) {
        let last = lines.len().saturating_sub(1);
        let lines = lines
            .into_iter()
            .enumerate()
            .map(|(i, line)| {
                if i == 0 {
                    Line::styled(line, self.theme.warning().add_modifier(Modifier::BOLD))
                } else if i == last {
                    self.theme.shortcuts(&line)
                } else {
                    Line::from(line)
                }
            })
            .collect::<Vec<_>>();
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .block(Block::default().padding(ratatui::widgets::Padding::new(1, 1, 1, 0))),
            area,
        );
    }
    fn draw_settings(
        &self,
        frame: &mut Frame,
        area: Rect,
        form: &settings::Form,
        snapshot: &Snapshot,
    ) {
        let lang = if self.ascii {
            Language::En
        } else {
            self.language
        };
        if form.is_resources() && form.quotas_open && form.usage_scroll.is_none() {
            if let Some(editor) = &self.storage_quotas {
                editor.draw(
                    frame,
                    area,
                    self.storage_observation
                        .current_budget()
                        .map(|budget| (&budget.quotas, budget.revision)),
                    lang,
                    (self.theme, self.ascii, form.pending_after.is_some()),
                );
            } else {
                frame.render_widget(
                    Paragraph::new(
                        self.tr("forms-tui-quotas-unavailable-connect-and-refresh-f3-limits"),
                    )
                    .wrap(Wrap { trim: true }),
                    area,
                );
            }
            return;
        }
        let [context, editor] = Layout::vertical([
            Constraint::Length(if form.is_resources() && form.usage_scroll.is_none() {
                2
            } else {
                1
            }),
            Constraint::Min(0),
        ])
        .areas(area);
        let context_text = match &form.target {
            settings::Target::LinksPolicy => {
                self.tr("forms-tui-local-batch-options-ctrl-g-reviews-before")
            }
            settings::Target::Add(_) => {
                self.tr("forms-tui-new-download-auto-measures-a-ceiling-does")
            }
            settings::Target::Job { name, .. } => self.data(name),
            settings::Target::Global { revision } => self.msg(
                "forms-tui-editing-revision",
                &[
                    ("revision", liquid_i18n::Arg::Text(&revision.to_string())),
                    (
                        "observed",
                        liquid_i18n::Arg::Text(&snapshot.limits_revision.to_string()),
                    ),
                ],
            ),
            settings::Target::Mirrors { name, .. } => self.msg(
                "forms-tui-mirror-context",
                &[("name", liquid_i18n::Arg::Message(&self.data(name)))],
            ),
        };
        let mut context_lines = vec![Line::from(context_text)];
        if form.is_resources() && form.usage_scroll.is_none() {
            context_lines.push(Line::from(self.msg(
                "forms-tui-resources-observation",
                &[(
                    "summary",
                    liquid_i18n::Arg::Message(&self.clean(&self.storage_observation.summary(lang))),
                )],
            )));
        }
        frame.render_widget(
            Paragraph::new(context_lines).style(self.theme.muted),
            context,
        );
        if form.is_resources() {
            if let Some(scroll) = form.usage_scroll {
                let lines = self
                    .storage_observation
                    .details(lang)
                    .into_iter()
                    .skip(scroll)
                    .map(|line| Line::from(self.clean(&line)))
                    .collect::<Vec<_>>();
                frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), editor);
                return;
            }
            if let Some(index) = form.comparison_index {
                let [title, values] =
                    Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(editor);
                frame.render_widget(
                    Paragraph::new(self.tr("forms-tui-current-and-edited-limits"))
                        .style(self.theme.accent),
                    title,
                );
                frame.render_widget(
                    Paragraph::new(
                        form.comparison_lines(&snapshot.limits, lang, self.theme, self.ascii)
                            .into_iter()
                            .skip(index * 3)
                            .collect::<Vec<_>>(),
                    )
                    .wrap(Wrap { trim: true }),
                    values,
                );
                return;
            }
            let mut labels = (0..form.fields.len())
                .map(|index| form.label(index, lang))
                .collect::<Vec<_>>();
            labels.extend([
                self.tr("forms-tui-apply"),
                self.tr("forms-tui-refresh-revision-keep-fields"),
                self.tr("forms-tui-discard-edits-reload-observed"),
                self.tr("forms-tui-compare-current-and-edited"),
            ]);
            let labels = labels.iter().map(String::as_str).collect::<Vec<_>>();
            configuration::field_rows(
                frame,
                editor,
                &form.fields,
                &labels,
                form.focus,
                (self.theme, self.ascii, form.pending_after.is_some()),
            );
            return;
        }
        let (field_area, _) = form.draw_summary(frame, editor, self.theme, lang, self.ascii);
        let selected = form.focus.min(form.fields.len() - 1);
        self.draw_field(
            frame,
            field_area,
            &form.fields[selected],
            &form.label(selected, lang),
            form.focus < form.fields.len() && form.pending_after.is_none(),
        );
    }

    fn draw_source(&self, frame: &mut Frame, area: Rect, form: &SourceForm) {
        if matches!(form.step, SourceStep::Edit) {
            let [name, origin, field, review, renew, explanation] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Length(u16::from(form.can_renew)),
                Constraint::Min(0),
            ])
            .areas(area);
            frame.render_widget(Paragraph::new(self.data(&form.name)), name);
            frame.render_widget(
                Paragraph::new(self.msg(
                    "forms-tui-source-origin",
                    &[(
                        "origin",
                        liquid_i18n::Arg::Message(&self.data(&form.origin)),
                    )],
                ))
                .style(self.theme.muted),
                origin,
            );
            self.draw_link_field(
                frame,
                field,
                &form.url,
                &self.tr("forms-tui-new-http-https-link"),
                form.focus == 0,
            );
            frame.render_widget(
                Paragraph::new(self.tr("forms-tui-review-restart-with-link")).style(
                    if form.focus == 1 {
                        self.theme.selected
                    } else {
                        self.theme.accent
                    },
                ),
                review,
            );
            if form.can_renew {
                frame.render_widget(
                    Paragraph::new(self.tr("forms-tui-review-validation-and-resume")).style(
                        if form.focus == 2 {
                            self.theme.selected
                        } else {
                            self.theme.accent
                        },
                    ),
                    renew,
                );
            }
            frame.render_widget(
                Paragraph::new(
                    self.tr("forms-tui-resume-revalidates-restart-keeps-the-old-partial"),
                )
                .wrap(Wrap { trim: true })
                .style(self.theme.muted),
                explanation,
            );
        } else {
            let [description, confirm] =
                Layout::vertical([Constraint::Min(0), Constraint::Length(2)]).areas(area);
            let lines = vec![
                self.data(&form.name),
                if form.renew {
                    self.tr("forms-tui-revalidate-final-resource-then-resume")
                } else {
                    self.tr("forms-tui-starts-from-zero-with-the-new-link")
                },
                self.msg(
                    if form.renew {
                        "forms-tui-source-checkpoint"
                    } else {
                        "forms-tui-source-old-partial"
                    },
                    &[("bytes", liquid_i18n::Arg::Text(&form.durable.to_string()))],
                ),
                self.tr("forms-tui-the-sha-256-reference-is-kept"),
            ];
            frame.render_widget(
                Paragraph::new(lines.into_iter().map(Line::from).collect::<Vec<_>>())
                    .wrap(Wrap { trim: true }),
                description,
            );
            frame.render_widget(
                Paragraph::new(if matches!(form.step, SourceStep::Confirm) {
                    if form.renew {
                        self.tr("forms-tui-r-validate-and-resume")
                    } else {
                        self.tr("forms-tui-r-restart-with-this-link")
                    }
                } else {
                    self.tr("forms-tui-waiting-for-confirmation")
                })
                .style(self.theme.accent),
                confirm,
            );
        }
    }

    fn draw_form(&self, frame: &mut Frame, area: Rect, form: &AddForm) {
        if let Some(receipt) = &self.retired_add {
            frame.render_widget(
                Paragraph::new(vec![
                    Line::styled(
                        self.tr("forms-tui-this-acceptance-was-retired"),
                        self.theme.accent,
                    ),
                    Line::from(receipt.id.to_string()),
                    Line::from(self.msg(
                        "forms-tui-retired-revisions",
                        &[
                            (
                                "previous",
                                liquid_i18n::Arg::Text(&receipt.previous_revision.to_string()),
                            ),
                            (
                                "revision",
                                liquid_i18n::Arg::Text(&receipt.revision.to_string()),
                            ),
                        ],
                    )),
                    Line::from(self.tr("forms-tui-the-key-and-draft-are-kept")),
                    Line::from(self.tr("forms-tui-no-new-job-was-created-or-started")),
                    Line::styled(
                        self.tr("forms-tui-n-prepare-new-download"),
                        self.theme.selected,
                    ),
                    Line::from(self.tr("forms-tui-esc-keep-receipt-and-return")),
                ])
                .wrap(Wrap { trim: true }),
                area,
            );
            return;
        }
        if form.sources_open {
            let stale = form.queue.as_ref().is_some_and(|q| q.stamp.is_none());
            let mut lines = vec![if stale {
                self.tr("forms-tui-last-preview-draft-changed")
            } else {
                self.tr("forms-tui-options-for-this-acceptance")
            }];
            if let Some(value) = form.queue.as_ref().and_then(|q| q.resolved.as_ref()) {
                lines.extend([
                    self.msg(
                        "forms-tui-option-mode",
                        &[(
                            "mode",
                            liquid_i18n::Arg::Message(&liquid_i18n::transfer_mode(
                                self.locale(),
                                value.policy.mode,
                            )),
                        )],
                    ),
                    self.option_origin(value.origins.mode),
                    self.msg(
                        "forms-tui-option-streams",
                        &[(
                            "streams",
                            liquid_i18n::Arg::Number(value.policy.max_streams),
                        )],
                    ),
                    self.option_origin(value.origins.max_streams),
                    self.msg(
                        "forms-tui-option-rate",
                        &[(
                            "rate",
                            liquid_i18n::Arg::Message(&liquid_i18n::bandwidth_cap(
                                self.locale(),
                                value.policy.bytes_per_second,
                            )),
                        )],
                    ),
                    self.option_origin(value.origins.bytes_per_second),
                    self.msg(
                        "forms-tui-option-directory",
                        &[(
                            "directory",
                            liquid_i18n::Arg::Message(
                                &value
                                    .directory
                                    .as_ref()
                                    .map(|p| self.data(&p.to_string_lossy()))
                                    .unwrap_or_else(|| self.tr("forms-tui-no-directory")),
                            ),
                        )],
                    ),
                    self.option_origin(value.directory_origin),
                    self.msg(
                        "forms-tui-global-stamp",
                        &[(
                            "revision",
                            liquid_i18n::Arg::Text(&value.stamp.global_revision.to_string()),
                        )],
                    ),
                    self.msg(
                        "forms-tui-queue-stamp",
                        &[
                            (
                                "id",
                                liquid_i18n::Arg::Text(&value.stamp.queue.queue_id.to_string()),
                            ),
                            (
                                "revision",
                                liquid_i18n::Arg::Text(
                                    &value.stamp.queue.expected_revision.to_string(),
                                ),
                            ),
                        ],
                    ),
                ]);
                if let Some(profile) = &value.stamp.profile {
                    lines.push(self.msg(
                        "forms-tui-profile-stamp",
                        &[
                            ("id", liquid_i18n::Arg::Text(&profile.id.to_string())),
                            (
                                "revision",
                                liquid_i18n::Arg::Text(&profile.revision.to_string()),
                            ),
                        ],
                    ));
                }
                if form.queue.as_ref().is_some_and(|q| q.stamp.is_none()) {
                    lines.push(self.tr("forms-tui-unconfirmed-draft-ctrl-g-previews"));
                }
            } else {
                lines.push(self.tr("forms-tui-explicit-legacy-form-no-recipe"));
                lines.push(self.msg(
                    "forms-tui-policy-summary",
                    &[
                        (
                            "mode",
                            liquid_i18n::Arg::Message(&liquid_i18n::transfer_mode(
                                self.locale(),
                                form.policy.mode,
                            )),
                        ),
                        ("streams", liquid_i18n::Arg::Number(form.policy.max_streams)),
                        (
                            "rate",
                            liquid_i18n::Arg::Message(&liquid_i18n::bandwidth_cap(
                                self.locale(),
                                form.policy.bytes_per_second,
                            )),
                        ),
                    ],
                ));
            }
            lines.push(self.tr("forms-tui-f2-esc-back-up-down-scroll"));
            let lines = lines.into_iter().map(Line::from).collect::<Vec<_>>();
            let max = configuration::scroll_limit(&lines, area.width, area.height);
            frame.render_widget(
                Paragraph::new(lines)
                    .wrap(Wrap { trim: true })
                    .scroll((form.sources_scroll.min(max), 0)),
                area,
            );
            return;
        }
        let area = self.form_area(area);
        if form.reference_open {
            self.draw_reference(frame, area, form);
            return;
        }
        let compact = area.height < 15;
        let editing = self.pending_add.is_none();
        let filename = if editing && area.height >= 9 {
            form.filename_suggestion()
        } else {
            None
        };
        let start_label = self.tr("forms-tui-add-and-start");
        let hold_label = self.tr("forms-tui-save-in-queue");
        let inline = chrome::columns(&start_label) + chrome::columns(&hold_label) + 3
            <= usize::from(area.width);
        let [
            intro,
            url,
            _,
            output,
            filename_area,
            actions,
            _,
            options,
            more,
            description,
        ] = Layout::vertical([
            Constraint::Length(if compact {
                u16::from(area.height >= 10)
            } else {
                2
            }),
            Constraint::Length(if compact { 2 } else { 3 }),
            Constraint::Length(u16::from(!compact)),
            Constraint::Length(if compact { 2 } else { 3 }),
            Constraint::Length(u16::from(!compact || filename.is_some())),
            Constraint::Length(if inline { 1 } else { 2 }),
            Constraint::Length(u16::from(!compact)),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        if let Some(queue) = &form.queue {
            let label = format!("{}  ", self.tr("queues-tui-queue"));
            let width = usize::from(intro.width).saturating_sub(chrome::columns(&label));
            let name = chrome::fit(&self.data(&queue.name), width, self.ascii);
            let free = width.saturating_sub(chrome::columns(&name) + 3);
            let mut heading = vec![
                Span::styled(label, self.theme.muted),
                Span::styled(name, self.theme.secondary()),
            ];
            if free >= 12
                && queue.inherit_directory
                && queue.stamp.is_some()
                && let Some(dir) = queue
                    .resolved
                    .as_ref()
                    .and_then(|value| value.directory.as_deref())
            {
                let dir = input::preview(&self.data(&dir.to_string_lossy()), free, self.ascii);
                heading.push(Span::styled(
                    if self.ascii { " / " } else { " · " },
                    self.theme.muted,
                ));
                heading.push(Span::styled(dir, self.theme.muted));
            }
            frame.render_widget(Line::from(heading), intro);
        }
        let focused = form.focus == 0 && editing;
        let mut label = "URL".to_owned();
        if focused
            && liquid_protocol::browser_capture::public_collection(form.url.value.trim()).is_some()
        {
            let locale = if self.ascii {
                Language::En
            } else {
                self.locale()
            };
            let resolve = liquid_i18n::tool_label(locale, "tools-op-resolve");
            let collection = liquid_i18n::tool_label(locale, "tools-family-collection");
            let separator = if self.ascii { " / " } else { " · " };
            label = format!("URL  Enter {resolve}{separator}{collection}");
            if chrome::columns(&label) + 2 > usize::from(url.width) {
                label = format!("URL  Enter {resolve}");
            }
        }
        // Some public links carry the share token in the path itself.
        let source = form.url.value.trim();
        if !focused
            && liquid_protocol::browser_capture::remote_filename_hint(source)
            && let Some(service) = liquid_protocol::browser_capture::public_service(source)
        {
            self.draw_field(
                frame,
                url,
                &configuration::field(service.into()),
                &label,
                false,
            );
        } else {
            self.draw_link_field(frame, url, &form.url, &label, focused);
        }
        let inherit = form
            .queue
            .as_ref()
            .is_some_and(|queue| queue.inherit_directory);
        self.draw_input(
            frame,
            output,
            &form.destination,
            &self.tr(if inherit {
                "forms-tui-inherited-directory-type-a-name"
            } else {
                "forms-tui-destination-file"
            }),
            form.focus == 1 && editing,
            Some(if inherit {
                "forms-gui-file-name-without-directories"
            } else {
                "forms-gui-full-destination-file-path"
            }),
        );
        if let Some(filename) = filename {
            self.draw_filename_hint(frame, filename_area, &filename);
        }
        let button =
            |text, position| self.form_button(text, position, editing.then_some(form.focus));
        let start = button(start_label, 2);
        let hold = button(hold_label, 3);
        let controls = if inline {
            vec![Line::from(vec![start, Span::raw("   "), hold])]
        } else {
            vec![Line::from(start), Line::from(hold)]
        };
        frame.render_widget(Paragraph::new(controls), actions);
        let reference_label = match optional_sha256(&form.expected_sha256.value) {
            Ok(Some(_)) => self.tr("forms-tui-sha-256-reference-supplied"),
            Ok(None) => self.tr("forms-tui-optional-sha-256"),
            Err(()) => self.tr("forms-tui-sha-256-review-reference"),
        };
        let mut policy_label = self.tr("forms-tui-transfer-policy-ctrl-g-queue");
        // The queue caption is also in the footer. On the narrowest screens,
        // keep its shortcut intact beside the button, without a partial word.
        if chrome::columns(&policy_label) > usize::from(more.width)
            && let Some((button, shortcut)) = policy_label.split_once("] ")
            && let Some(key) = shortcut.split_whitespace().next()
        {
            policy_label = format!("{button}] {key}");
        }
        let side_by_side = chrome::columns(&reference_label) + chrome::columns(&policy_label) + 3
            <= usize::from(options.width);
        let reference = button(reference_label, 4);
        let policy = button(policy_label, 5);
        if side_by_side {
            frame.render_widget(
                Line::from(vec![reference, Span::raw("   "), policy]),
                options,
            );
        } else {
            frame.render_widget(reference, options);
            frame.render_widget(policy, more);
        }
        if form.focus == 3 {
            frame.render_widget(
                Paragraph::new(self.tr("forms-tui-save-in-queue-waits-for-start-it"))
                    .style(self.theme.muted)
                    .wrap(Wrap { trim: true }),
                description,
            );
        }
    }
    fn draw_reference(&self, frame: &mut Frame, area: Rect, form: &AddForm) {
        let [field, apply, explanation] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        self.draw_field(
            frame,
            field,
            &form.expected_sha256,
            &self.tr("forms-tui-reference-sha-256-optional"),
            form.reference_focus == 0,
        );
        frame.render_widget(
            Paragraph::new(self.tr("forms-tui-apply-reference")).style(
                if form.reference_focus == 1 {
                    self.theme.selected
                } else {
                    self.theme.accent
                },
            ),
            apply,
        );
        frame.render_widget(
            Paragraph::new(
                self.tr("forms-tui-64-hexadecimal-characters-empty-local-fingerprint-only"),
            )
            .style(self.theme.muted)
            .wrap(Wrap { trim: true }),
            explanation,
        );
    }
    fn option_origin(&self, origin: liquid_protocol::queues::OptionOrigin) -> String {
        self.localized(&liquid_i18n::option_origin(self.locale(), origin))
    }
    /// Clamp against actual wrapped rows so repeated PageDown or widening
    /// the terminal never loses the selected record below a blank viewport.
    fn detail_page(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        lines: &[String],
        style: impl Fn(usize) -> Style,
    ) {
        let inset = u16::from(area.width > 40);
        let inner = Block::default()
            .padding(ratatui::widgets::Padding::new(
                inset,
                inset,
                u16::from(area.height >= 10),
                0,
            ))
            .inner(area);
        let rows = lines
            .iter()
            .enumerate()
            .flat_map(|(index, line)| {
                let style = style(index);
                multiselect::wrapped(std::slice::from_ref(line), inner.width)
                    .into_iter()
                    .map(move |line| line.style(style))
            })
            .collect::<Vec<_>>();
        let max = rows.len().saturating_sub(usize::from(inner.height));
        self.detail_scroll = usize::from(self.detail_scroll).min(max) as u16;
        frame.render_widget(Paragraph::new(rows).scroll((self.detail_scroll, 0)), inner);
    }
    fn draw_detail(&mut self, frame: &mut Frame, area: Rect, snapshot: &Snapshot, current: bool) {
        use liquid_i18n::Arg;
        if let Some(problem) = self
            .detail
            .failure()
            .and_then(|failure| failure.problem.as_ref())
        {
            let lines = [
                self.selection.map(|id| id.to_string()).unwrap_or_default(),
                self.localized(&liquid_i18n::library_problem_detail(self.locale(), problem)),
                self.tr("library-common-diagnostic-scroll"),
            ];
            let theme = self.theme;
            self.detail_page(frame, area, &lines, |i| {
                if i == 1 { theme.error } else { theme.muted }
            });
            return;
        }

        if let Some(receipt) = self.selection.and_then(|id| self.detail.receipt(id)) {
            self.draw_message(
                frame,
                area,
                vec![
                    self.tr("downloads-tui-record-retired"),
                    self.msg(
                        "downloads-tui-retired-revisions",
                        &[
                            ("id", Arg::Text(&receipt.id.to_string())),
                            (
                                "previous",
                                Arg::Text(&receipt.previous_revision.to_string()),
                            ),
                            ("revision", Arg::Text(&receipt.revision.to_string())),
                        ],
                    ),
                    self.tr("downloads-tui-it-contains-no-executable-job-or-file"),
                    self.tr("downloads-tui-h-library-f5-inspect-receipt-esc-back"),
                ],
            );
            return;
        }
        let Some(job) = self.selected(snapshot) else {
            self.draw_message(
                frame,
                area,
                vec![
                    self.tr(if self.detail.pending() {
                        "downloads-tui-loading-record"
                    } else {
                        "downloads-tui-record-unavailable"
                    }),
                    self.selection.map(|id| id.to_string()).unwrap_or_default(),
                    self.tr("downloads-tui-f5-inspects-the-same-uuid-again-esc"),
                ],
            );
            return;
        };
        let eta = job.metrics.eta_seconds.map_or_else(
            || self.tr("downloads-tui-unknown"),
            |seconds| liquid_i18n::duration(self.locale(), seconds),
        );
        let mut lines = vec![self.data(&job.name), self.state_text(&job.state)];
        // Recovery needs to be visible even on the first screen of a 40x14
        // terminal. Never put a long path or an internal ID ahead of it.
        if let Some(problem) = &job.problem {
            lines.push(self.localized(&liquid_i18n::problem(self.locale(), problem)));
        }
        lines.extend([
            self.msg(
                "downloads-tui-detail-received",
                &[("value", Arg::Message(&self.byte_counts(job)))],
            ),
            self.msg(
                "downloads-tui-detail-destination",
                &[(
                    "value",
                    Arg::Message(&self.data(&job.destination.to_string_lossy())),
                )],
            ),
            self.msg(
                "downloads-tui-detail-source",
                &[("value", Arg::Message(&self.data(&job.source)))],
            ),
        ]);
        if can_retry(job) {
            lines.push(self.localized(&liquid_i18n::resume_description(self.locale(), job)));
        }
        if job.state == JobState::Pausing {
            lines.push(self.tr("downloads-tui-saving-pending-writes-before-confirming-the-pause"));
        }
        lines.push(String::new());
        let technical = lines.len();
        lines.push(self.tr("activity-technical"));
        lines.push(self.tr(if self.detail.pending() {
            "downloads-tui-loading-record-revision"
        } else {
            "downloads-tui-record-observation"
        }));
        if current
            && self.pending_control.is_none()
            && let Some(revision) = self.detail.confirmed_revision(job)
        {
            lines.push(self.msg(
                "downloads-gui-record-inspected",
                &[("revision", Arg::Text(&revision.to_string()))],
            ));
        }
        lines.extend([
            self.msg(
                "downloads-tui-metrics",
                &[
                    (
                        "rate",
                        Arg::Message(&liquid_i18n::compact_rate(
                            self.locale(),
                            job.metrics.useful_bytes_per_second,
                        )),
                    ),
                    ("streams", Arg::Number(job.metrics.active_streams)),
                    ("eta", Arg::Message(&eta)),
                ],
            ),
            self.msg(
                "downloads-tui-job-id",
                &[("id", Arg::Text(&job.id.to_string()))],
            ),
            self.msg(
                "downloads-tui-detail-durable",
                &[(
                    "bytes",
                    Arg::Message(&liquid_i18n::exact_bytes(self.locale(), job.durable_bytes)),
                )],
            ),
            self.msg(
                "downloads-tui-detail-generation",
                &[("generation", Arg::Text(&job.generation.to_string()))],
            ),
        ]);
        // Public diagnostic strings were already bounded/redacted by the
        // daemon. Keep their full view on separate lines, ahead of verbose
        // provenance, so a translated label cannot hide or split the value.
        let diagnostic_start = lines.len();
        if let Some(problem) = &job.problem {
            lines.push(String::new());
            if problem.abbreviated {
                lines.push(
                    self.tr("downloads-tui-public-diagnostic-abbreviated-private-record-retained"),
                );
            }
            lines.push(self.msg(
                "downloads-tui-public-technical-message",
                &[("value", Arg::Message(""))],
            ));
            lines.push(self.clean(&problem.message));
            lines.push(self.msg(
                "downloads-tui-public-technical-action",
                &[("value", Arg::Message(""))],
            ));
            lines.push(self.clean(&problem.action));
        }
        let diagnostics = diagnostic_start..lines.len();
        let priority = self.tr(match job.placement.priority {
            liquid_protocol::queues::Priority::Low => "downloads-tui-priority-low",
            liquid_protocol::queues::Priority::Normal => "downloads-tui-priority-normal",
            liquid_protocol::queues::Priority::High => "downloads-tui-priority-high",
        });
        lines.push(self.msg(
            "downloads-tui-detail-queue",
            &[
                ("id", Arg::Text(&job.placement.queue_id.to_string())),
                ("priority", Arg::Message(&priority)),
            ],
        ));
        lines.push(self.msg(
            "downloads-tui-detail-policy-origin",
            &[(
                "origin",
                Arg::Message(&self.option_origin(job.placement.policy_origin)),
            )],
        ));
        lines.push(self.msg(
            "downloads-tui-detail-directory-origin",
            &[(
                "origin",
                Arg::Message(&self.option_origin(job.placement.directory_origin)),
            )],
        ));
        if let Some(origins) = &job.placement.policy_origins {
            for (key, origin) in [
                ("downloads-tui-origin-mode", origins.mode),
                ("downloads-tui-origin-streams", origins.max_streams),
                ("downloads-tui-origin-rate", origins.bytes_per_second),
            ] {
                lines.push(self.msg(
                    key,
                    &[("origin", Arg::Message(&self.option_origin(origin)))],
                ));
            }
        }
        if let Some(hash) = &job.local_sha256 {
            lines.push(String::new());
            lines.push(self.tr("downloads-tui-calculated-sha-256"));
            lines.push(hash.clone());
        }
        lines.push(self.msg(
            "downloads-tui-detail-verification",
            &[(
                "value",
                Arg::Message(&liquid_i18n::verification(self.locale(), &job.verification)),
            )],
        ));
        if let Some(expected) = &job.expected_sha256 {
            lines.push(self.tr("downloads-tui-supplied-reference-sha-256"));
            lines.push(expected.clone());
            lines.push(self.tr("downloads-tui-a-match-does-not-establish-authenticity"));
        } else {
            lines.push(self.tr("downloads-tui-local-fingerprint-without-reference-comparison"));
        }
        lines.push(self.msg(
            "downloads-tui-detail-transfer-policy",
            &[
                (
                    "mode",
                    Arg::Message(&liquid_i18n::transfer_mode(self.locale(), job.policy.mode)),
                ),
                ("ceiling", Arg::Number(job.policy.max_streams)),
            ],
        ));
        let rate = job.policy.bytes_per_second.map_or_else(
            || self.tr("downloads-tui-rate-unlimited"),
            |rate| liquid_i18n::exact_rate(self.locale(), rate),
        );
        lines.push(self.msg(
            "downloads-tui-detail-rate-cap",
            &[("rate", Arg::Message(&rate))],
        ));
        if !job.metrics.reason.is_empty() {
            lines.push(self.localized(&liquid_i18n::segment_reason(
                self.locale(),
                &job.metrics.reason,
            )));
        }
        if !job.mirror_origins.is_empty() {
            lines.push(self.msg(
                "downloads-tui-detail-mirrors",
                &[(
                    "value",
                    Arg::Message(&self.data(&job.mirror_origins.join(", "))),
                )],
            ));
        }
        lines.push(String::new());
        lines.push(self.actions_text(Some(job), snapshot.catalog.recovering, area.width));
        lines.push(self.tr("downloads-tui-esc-back"));
        let theme = self.theme;
        let status = theme.state(&job.state);
        let failed = job.problem.is_some();
        self.detail_page(frame, area, &lines, |i| match i {
            0 => theme.on_panel(theme.base).add_modifier(Modifier::BOLD),
            1 => status,
            2 if failed => theme.warning(),
            i if i == technical => theme.secondary().add_modifier(Modifier::BOLD),
            i if diagnostics.contains(&i) => theme.warning(),
            i if i + 2 >= lines.len() => theme.accent,
            i if i > technical => theme.muted,
            _ => theme.base,
        });
    }
}

fn optional_sha256(value: &str) -> Result<Option<String>, ()> {
    if value.trim().is_empty() {
        Ok(None)
    } else {
        normalize_sha256(value).map(Some).map_err(|_| ())
    }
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
fn can_edit_policy(job: &Job) -> bool {
    matches!(job.state, JobState::Held | JobState::Queued) || can_retry(job)
}
fn can_edit_options(job: &Job) -> bool {
    can_edit_policy(job) && job.state != JobState::Cancelled
}
fn can_edit_mirrors(job: &Job) -> bool {
    (job.state == JobState::Held || can_retry(job)) && job.expected_sha256.is_some()
}
fn can_reassign(job: &Job) -> bool {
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
#[derive(Default)]
struct TerminalGuard {
    #[cfg(unix)]
    keyboard_pushed: bool,
}

impl TerminalGuard {
    #[cfg(unix)]
    fn push_keyboard_mode(&mut self) -> io::Result<()> {
        use crossterm::event::{KeyboardEnhancementFlags, PushKeyboardEnhancementFlags};
        // Push onto the alternate screen's keyboard stack. Terminals without
        // this protocol ignore the request and keep their legacy VT encoding.
        execute!(
            io::stdout(),
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        )?;
        self.keyboard_pushed = true;
        Ok(())
    }

    #[cfg(unix)]
    fn pop_keyboard_mode(&mut self) -> io::Result<()> {
        if self.keyboard_pushed {
            // A later cleanup must never pop a mode owned by the parent.
            self.keyboard_pushed = false;
            execute!(io::stdout(), crossterm::event::PopKeyboardEnhancementFlags)?;
        }
        Ok(())
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        let _ = self.pop_keyboard_mode();
        let _ = execute!(io::stdout(), DisableBracketedPaste);
        ratatui::restore();
    }
}

pub fn run(
    profile: String,
    language: Language,
    no_color: bool,
    ascii: bool,
    screen_reader: bool,
) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(liquid_i18n::text(
            crate::schedule::locale(language),
            "forms-tui-the-tui-needs-an-interactive-terminal-use",
        )));
    }
    // Install before changing terminal state. The loop restores it from its
    // owning thread, including when an external signal arrives during paste.
    #[cfg(unix)]
    let mut disconnect =
        signal_hook::iterator::Signals::new([libc::SIGINT, libc::SIGTERM, libc::SIGHUP])?;
    let guard = TerminalGuard::default();
    #[cfg(unix)]
    let mut guard = guard;
    // `try_init` may fail after enabling raw mode; guard even partial setup.
    let mut terminal = ratatui::try_init()?;
    let mut input = InputSource::new()?;
    #[cfg(unix)]
    guard.push_keyboard_mode()?;
    execute!(io::stdout(), EnableBracketedPaste)?;
    let worker = ClientWorker::spawn(profile.clone());
    let mut file_loader: Option<FileImportWorker> = None;
    let mut app = App::new(language, no_color, ascii);
    app.profile.clone_from(&profile);
    app.screen_reader = screen_reader;
    let mut painted_mode = app.screen_identity();
    let mut tool_worker = liquid_protocol::tool_worker::ToolWorker::new(profile.clone());
    let mut filename_worker = liquid_protocol::tool_worker::ToolWorker::new(profile.clone());
    let mut response_burst = ResponseBurst::default();
    loop {
        let language = app.language;
        app.browser_status.poll();
        let tool_language = if ascii { Language::En } else { language };
        if let Some(reply) = tool_worker.take_result() {
            app.tools.receive(reply, tool_language);
        }
        if let Some(reply) = filename_worker.take_result() {
            app.finish_filename_lookup(reply);
        }
        app.tools.refresh_receipt(&profile, tool_language);
        if let Some(loader) = file_loader.as_mut()
            && let Some(outcome) = loader.take_result()
        {
            app.links.reconcile_import(&outcome, language);
        }
        let view = worker.view();
        app.automations
            .observe(&view, if ascii { Language::En } else { language });
        app.profile_control.observe(&view);
        app.multi.observe(&view);
        response_burst.observe(app.issued_commands, view.completed_commands, view.connected);
        app.storage_observation.observe(&view);
        if app.settings_home.observe(&view) && matches!(app.mode, Mode::ConfirmExit) {
            break;
        }
        app.catalog.reconcile(&view);
        app.poll_history(&view);
        app.reconcile_inspection(&view);
        app.reconcile_control(&view);
        app.reconcile_limits(view.last_limits.as_ref());
        if let Some(editor) = &mut app.storage_quotas {
            editor.reconcile(view.last_storage_quotas.as_ref());
        }
        app.reconcile_configuration(view.last_configuration.as_ref());
        app.library.reconcile(
            view.last_library.as_ref(),
            view.last_retirement.as_ref(),
            view.last_artifact.as_ref(),
        );
        app.library.poll_local();
        app.reconcile_add(view.last_add.as_ref());
        app.links.reconcile(view.last_batch.as_ref());
        if let Some(batch) = app.packages.observe(&view) {
            app.links.adopt_package_batch(batch);
        }
        app.batch_origin.observe(&view);
        app.links.reconcile_options(view.last_options.as_ref());
        app.queues.reconcile(view.last_queue.as_ref());
        app.queues
            .reconcile_configuration(view.last_configuration.as_ref());
        if let Mode::JobOptions(screen) = &mut app.mode {
            screen.reconcile(view.last_options.as_ref());
            if screen.done() {
                app.mode = Mode::Detail;
                app.error = None;
            }
        }
        if let Mode::QueueOptions(selector) = &mut app.mode {
            selector.reconcile_options(view.last_options.as_ref());
        }
        if let Some(command) = app.automatic_command(&view) {
            let listing = matches!(command, Command::ListJobs { .. });
            let package_read = matches!(
                &command,
                Command::InspectPackages { .. } | Command::InspectBatch { .. }
            );
            match worker.send(command) {
                Ok(()) => {
                    app.issued_commands = app.issued_commands.wrapping_add(1);
                    response_burst.accepted(Instant::now(), view.connected);
                }
                Err(error) if listing => app.catalog.failed_send(error),
                Err(error) if package_read => app.packages.failed_send(error),
                Err(error) => {
                    app.inspection_failed(error);
                }
            }
        }
        app.observe_queue_catalogue(&view.snapshot, view.snapshot_current());
        if matches!(app.mode, Mode::Links) {
            app.links
                .adopt_defaults(&view.snapshot, app.queue_catalogue_current);
        }
        #[cfg(windows)]
        app.poll_paste(Instant::now(), &view.snapshot);
        if screen_reader {
            let mode = app.screen_identity();
            if mode != painted_mode {
                // A visual diff can spell only the changed suffix of a title
                // to a VTE screen reader. Repaint once on a new primary view.
                terminal.clear()?;
                painted_mode = mode;
            }
        }
        terminal.draw(|frame| {
            app.draw(
                frame,
                &view.snapshot,
                view.connected,
                if view.snapshot_current() {
                    None
                } else {
                    view.observation_error()
                },
            )
        })?;
        let input_wait = response_burst
            .timeout(Instant::now())
            .min(view.refresh_interval());
        #[cfg(windows)]
        let input_wait = if app.paste_pending() {
            input_wait.min(ResponseBurst::QUICK_WAIT)
        } else {
            input_wait
        };
        let event = input.read(input_wait);
        #[cfg(unix)]
        if disconnect.pending().next().is_some() {
            break;
        }
        if let Some(event) = event? {
            match app.handle(event, &view.snapshot) {
                Effect::Exit => break,
                Effect::ReadBrowserStatus => app.browser_status.refresh(&profile),
                Effect::CopyLink(link) => {
                    crossterm::execute!(
                        std::io::stdout(),
                        crossterm::clipboard::CopyToClipboard::to_clipboard_from(link.expose())
                    )?;
                }
                Effect::Tool(command) => {
                    if let Err(e) = tool_worker.submit(command) {
                        app.tools.receive(Err(e), language);
                    }
                }
                Effect::LookupFilename(command) => {
                    if let Err(error) = filename_worker.submit_when_ready(command, view.connected) {
                        app.finish_filename_lookup(Err(error));
                    }
                }
                Effect::ImportFiles { request_id, paths } => {
                    if file_loader.is_none() {
                        match FileImportWorker::spawn() {
                            Ok(loader) => file_loader = Some(loader),
                            Err(error) => {
                                app.links.import_failed(request_id, error, language);
                                continue;
                            }
                        }
                    }
                    if let Some(loader) = file_loader.as_mut()
                        && let Err(error) = loader.read(request_id, paths)
                    {
                        app.links.import_failed(request_id, error, language);
                    }
                }
                Effect::CancelImport { request_id } => {
                    if let Some(loader) = file_loader.as_mut() {
                        loader.cancel_request(request_id);
                    }
                }
                Effect::Send(command) => {
                    let package_command = matches!(
                        &command,
                        Command::InspectPackages { .. } | Command::EditPackages { .. }
                    ) || (app.packages.open
                        && matches!(&command, Command::InspectBatch { .. }));
                    let origin_command = matches!(&command, Command::InspectBatchOrigin { .. });
                    let schedule_command = matches!(
                        &command,
                        Command::GetSchedule
                            | Command::PreviewSchedule { .. }
                            | Command::UpdateSchedule { .. }
                    );
                    let schedule_copy = schedule_command.then(|| command.clone());
                    let profile_control = matches!(
                        &command,
                        Command::PauseProfile { .. }
                            | Command::ContinueProfile { .. }
                            | Command::GetProfileControl
                    );
                    let profile_mutation = matches!(
                        &command,
                        Command::PauseProfile { .. } | Command::ContinueProfile { .. }
                    );
                    let appearance_edit = matches!(&command, Command::SetAppearance { .. });
                    let quota_edit = matches!(&command, Command::SetStorageQuotas { .. });
                    let selection = matches!(&command, Command::ControlSelection { .. });
                    let inspecting = matches!(&command, Command::Inspect { .. });
                    let listing = matches!(&command, Command::ListJobs { .. });
                    let controlling = PendingControl::new(&command, app.issued_commands).is_some();
                    let adding =
                        matches!(&command, Command::Add { .. } | Command::AddToQueue { .. });
                    if let Err(error) = worker.send(command) {
                        if appearance_edit {
                            app.settings_home.failed_send();
                            continue;
                        }
                        if package_command {
                            app.packages.failed_send(error.clone());
                        }
                        if origin_command {
                            app.batch_origin.failed_send(error.clone());
                        }
                        if selection {
                            app.multi.failed_send(error.clone());
                        }
                        if let Some(command) = &schedule_copy {
                            app.automations.failed_send(command, error.clone());
                        }
                        if profile_control {
                            app.profile_control
                                .failed_send(error.clone(), profile_mutation);
                        }
                        if listing {
                            app.catalog.failed_send(error.clone());
                        }
                        let refresh_failed = inspecting && app.inspection_failed(error.clone());
                        if matches!(app.mode, Mode::Links) && !package_command {
                            app.links.failed_send(error.clone());
                        }
                        if matches!(app.mode, Mode::Queues) {
                            app.queues.failed_send(error.clone());
                        }
                        if matches!(app.mode, Mode::Library) {
                            app.library.failed_send(error.clone());
                        }
                        if matches!(app.mode, Mode::TransferSettings)
                            && let Some(screen) = &mut app.transfer_settings
                        {
                            screen.failed_send(error.clone());
                        }
                        if matches!(app.mode, Mode::ProfileSettings) {
                            app.profile_settings.failed_send(error.clone());
                        }
                        if !inspecting && let Mode::QueueOptions(selector) = &mut app.mode {
                            selector.failed_send(error.clone());
                        }
                        if !inspecting && let Mode::JobOptions(screen) = &mut app.mode {
                            screen.failed_send(error.clone());
                        }
                        if !listing
                            && !refresh_failed
                            && !quota_edit
                            && !selection
                            && !package_command
                            && !origin_command
                        {
                            app.error = Some(error.clone());
                            if adding {
                                app.control_failure =
                                    Some(ControlFailure::local(error.clone(), false));
                            }
                        }
                        if controlling && let Some(pending) = &mut app.pending_control {
                            pending.failed_send(error.clone());
                        }
                        app.notice = None;
                        if adding {
                            app.pending_add = None;
                        }
                        if controlling && let Mode::ReplaceSource(form) = &mut app.mode {
                            form.step = SourceStep::Edit;
                            form.focus = 0;
                        }
                        if quota_edit && let Some(editor) = &mut app.storage_quotas {
                            editor.failed_send(error.clone());
                        }
                        if let Mode::Settings(form) = &mut app.mode
                            && (controlling || form.is_resources())
                        {
                            form.pending_after = None;
                        }
                    } else {
                        app.issued_commands = app.issued_commands.wrapping_add(1);
                        response_burst.accepted(Instant::now(), view.connected);
                    }
                }
                Effect::None => {}
            }
        }
    }
    if let Some(loader) = file_loader.as_mut() {
        loader.cancel();
    }
    // Disable the terminal protocol before restoring the Windows input transport.
    execute!(io::stdout(), DisableBracketedPaste)?;
    #[cfg(unix)]
    guard.pop_keyboard_mode()?;
    input.restore()?;
    drop(input);
    drop(guard);
    let language = app.language;
    if crossterm::terminal::is_raw_mode_enabled()? {
        return Err(io::Error::other(liquid_i18n::text(
            crate::schedule::locale(language),
            "forms-tui-could-not-restore-normal-terminal-input-mode",
        )));
    }
    eprintln!(
        "{}",
        liquid_i18n::text(
            crate::schedule::locale(language),
            "forms-tui-client-closed-jobs-remain-in-the-daemon"
        )
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connected_view() -> ClientView {
        ClientView {
            connected: true,
            ..Default::default()
        }
    }

    #[test]
    fn ascii_rendering_preserves_field_boundaries_and_unicode_is_unchanged() {
        let label = "8 · ∞ · 13";
        let render = |ascii| {
            label
                .chars()
                .map(|ch| terminal_char(ch, ascii))
                .collect::<String>()
        };
        assert_eq!(render(true), "8 | ? | 13");
        assert_eq!(render(false), label);
    }

    #[test]
    fn download_locales_keep_small_viewports_selection_search_and_contextual_controls() {
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            let mut app = App::new(language, true, ascii);
            let active = job("locale.bin", JobState::Transferring);
            let id = active.id;
            seed_catalog(&mut app, vec![active.clone()]);
            let snapshot = Snapshot {
                jobs: vec![active],
                ..Default::default()
            };
            for (width, height) in [(40, 14), (120, 30)] {
                let rendered = screen(&mut app, &snapshot, width, height);
                assert!(rendered.contains("locale.bin"), "{rendered}");
                assert!(
                    rendered.contains(if ascii { "F6 Profile" } else { "F6 Perfil" }),
                    "{rendered}"
                );
                assert!(
                    rendered.contains(if ascii { "p Pause" } else { "p Pausar" }),
                    "{rendered}"
                );
                assert!(!rendered.contains("[downloads-"));
                if ascii {
                    assert!(rendered.is_ascii());
                    assert!(!rendered.contains('\u{2066}'));
                    assert!(!rendered.contains('\u{2067}'));
                    assert!(!rendered.contains('\u{2068}'));
                    assert!(!rendered.contains('\u{2069}'));
                    // '?' is the real Help shortcut in the footer. Check the
                    // actual Fluent argument boundaries instead of hiding it.
                    assert_eq!(
                        app.msg(
                            "downloads-tui-header-library",
                            &[
                                ("key", liquid_i18n::Arg::Text("h")),
                                ("label", liquid_i18n::Arg::Message("Library"))
                            ]
                        ),
                        "h Library"
                    );
                    assert_eq!(
                        app.msg(
                            "downloads-tui-byte-counts",
                            &[
                                ("received", liquid_i18n::Arg::Text("128 B")),
                                ("total", liquid_i18n::Arg::Text("unknown"))
                            ]
                        ),
                        "128 B / unknown"
                    );
                    if width == 120 {
                        assert!(rendered.contains('?'), "The Help shortcut stays visible");
                    }
                }
                assert_eq!(app.selection, Some(id));
            }
            let original_query = app.catalog.query().clone();
            app.handle(key(KeyCode::Char('/')), &snapshot);
            app.handle(Event::Paste("niño-💧-literal".into()), &snapshot);
            assert_eq!(app.search.value, "niño-💧-literal");
            assert_eq!(
                app.catalog.query(),
                &original_query,
                "editing does not apply or mutate the catalog scope"
            );
            let output = screen(&mut app, &snapshot, 40, 14);
            assert!(
                output.contains(if ascii {
                    "Draft search"
                } else {
                    "Borrador de búsqueda"
                }),
                "{output}"
            );
            app.handle(key(KeyCode::Esc), &snapshot);
            assert!(!app.searching);
            assert_eq!(app.search.value, "niño-💧-literal");
            assert_eq!(app.catalog.query(), &original_query);
            assert_eq!(app.selection, Some(id));
            assert!(matches!(app.handle(key(KeyCode::Char('p')),&snapshot),
                Effect::Send(Command::Pause{id:actual,expected_revision:Some(1)}) if actual==id));
        }
    }
    #[test]
    fn translated_controls_preserve_typed_rejection_and_unknown_intent_without_resending() {
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            let active = job("control.bin", JobState::Transferring);
            let id = active.id;
            let snapshot = Snapshot {
                jobs: vec![active.clone()],
                ..Default::default()
            };
            let command = Command::Pause {
                id,
                expected_revision: Some(active.revision),
            };
            let mut app = App::new(language, true, ascii);
            seed_catalog(&mut app, vec![active.clone()]);
            app.selection = Some(id);
            app.control_sent(&command);
            let sequence = app.issued_commands + 1;
            let other = job("foreign.bin", JobState::Pausing);
            let foreign = Command::Pause {
                id: other.id,
                expected_revision: Some(other.revision),
            };
            app.reconcile_control(&control_view(&foreign, sequence, Reply::Job(other)));
            assert_eq!(
                app.pending_control.as_ref().unwrap().phase(),
                ControlPhase::AwaitingAck
            );
            let view = ClientView {
                connected: true,
                last_control: ControlOutcome::from_reply(
                    &command,
                    sequence,
                    Err("revision_conflict".into()),
                ),
                ..Default::default()
            };
            app.reconcile_control(&view);
            let pending = app.pending_control.as_ref().unwrap();
            assert_eq!(pending.phase(), ControlPhase::Indeterminate);
            assert_eq!(pending.intent().id, id);
            assert_eq!(
                pending.failure().and_then(ControlFailure::code),
                None,
                "transport words cannot select a domain code"
            );
            for (width, height) in [(40, 14), (120, 30)] {
                let output = screen(&mut app, &snapshot, width, height);
                assert!(output.contains("F5"), "{output}");
                assert!(!output.contains("[downloads-"));
            }
            assert!(matches!(
                app.handle(key(KeyCode::Char('p')), &snapshot),
                Effect::None
            ));
            assert!(
                matches!(app.handle(key(KeyCode::F(5)),&snapshot),Effect::Send(Command::Inspect{id:actual}) if actual==id)
            );
            assert_eq!(app.pending_control.as_ref().unwrap().intent().id, id);
            let mut rejected = App::new(language, true, ascii);
            seed_catalog(&mut rejected, vec![active]);
            rejected.selection = Some(id);
            rejected.control_sent(&command);
            rejected.reconcile_control(&control_view(
                &command,
                rejected.issued_commands + 1,
                Reply::Error(liquid_protocol::Problem::new(
                    "revision_conflict",
                    "RAW_BACKEND_MESSAGE",
                    "RAW_BACKEND_ACTION",
                )),
            ));
            let failure = rejected.control_failure.as_ref().unwrap();
            assert_eq!(failure.code(), Some("revision_conflict"));
            assert_eq!(
                failure.problem.as_ref().unwrap().message,
                "RAW_BACKEND_MESSAGE"
            );
            let presented = rejected.presented_error(None).unwrap();
            assert!(!presented.contains("RAW_BACKEND_MESSAGE"));
            assert!(!presented.contains("RAW_BACKEND_ACTION"));
            assert!(!presented.contains("[downloads-"));
            assert!(rejected.pending_control.is_none());
        }
    }
    #[test]
    fn unicode_detail_limits_display_only_and_keeps_exact_metadata_for_contextual_actions() {
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            let name = "niño-文件-💧".repeat(160);
            let mut failed = job(&name, JobState::Failed);
            failed.source = format!("https://example.invalid/{}/[redacted]", "公開".repeat(500));
            failed.destination = PathBuf::from(format!("C:\\LiquidFixture\\{}", &name));
            failed.generation = 9_007_199_254_740_993;
            failed.problem = Some(liquid_protocol::Problem {
                code: "network_timeout".into(),
                message: "public diagnostic prefix".into(),
                action: "public action prefix".into(),
                abbreviated: true,
            });
            let original = failed.clone();
            let id = failed.id;
            let snapshot = Snapshot {
                jobs: vec![failed.clone()],
                ..Default::default()
            };
            let mut app = App::new(language, true, ascii);
            seed_catalog(&mut app, vec![failed]);
            app.selection = Some(id);
            app.mode = Mode::Detail;
            let bounded = app.data(&name);
            assert!(bounded.ends_with("..."));
            assert!(bounded.len() <= 1024);
            assert!(!bounded.contains('\u{2068}'));
            let mut views = String::new();
            for (width, height) in [(40, 14), (120, 30)] {
                for scroll in [0, 10, 20, 30] {
                    app.detail_scroll = scroll;
                    let output = screen(&mut app, &snapshot, width, height);
                    assert!(!output.contains("[downloads-"));
                    views.push_str(&output);
                }
            }
            assert!(views.contains("9007199254740993"), "{views}");
            assert!(views.contains("public diagnostic prefix"));
            assert_eq!(snapshot.jobs[0].name, original.name);
            assert_eq!(snapshot.jobs[0].source, original.source);
            assert_eq!(snapshot.jobs[0].destination, original.destination);
            app.handle(key(KeyCode::Char('u')), &snapshot);
            let Mode::ReplaceSource(form) = &app.mode else {
                panic!("contextual source editor");
            };
            assert_eq!(form.id, id);
            assert_eq!(form.revision, original.revision);
            assert_eq!(form.name, original.name);
            assert_eq!(form.origin, original.source);
        }
    }

    #[test]
    fn automations_navigation_preserves_origin_and_does_not_capture_search_or_form_input() {
        let mut app = App::new(Language::En, true, true);
        let snapshot = Snapshot::default();
        assert!(screen(&mut app, &snapshot, 40, 14).contains("F7 Automations"));
        assert!(matches!(
            app.handle(key(KeyCode::F(7)), &snapshot),
            Effect::Send(Command::GetSchedule)
        ));
        assert!(matches!(app.mode, Mode::Automations));
        for (width, height) in [(40, 14), (120, 30)] {
            let rendered = screen(&mut app, &snapshot, width, height);
            assert!(rendered.contains("Automations"));
            assert!(rendered.contains("Tab Action"));
            assert!(rendered.contains("F5 Status"));
        }
        // The event loop accepts the first command and observes its explicit
        // receipt even while another section is visible. Reopening can then
        // issue a fresh read without duplicating the first in-flight request.
        app.issued_commands = 1;
        app.automations.observe(
            &ClientView {
                connected: true,
                completed_commands: 1,
                schedule: Some(Default::default()),
                last_schedule_read: Some(liquid_protocol::schedule_client::ScheduleReadOutcome {
                    completed_command: 1,
                    result: Ok(Default::default()),
                }),
                ..Default::default()
            },
            Language::En,
        );
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::Downloads));
        app.handle(key(KeyCode::Char('/')), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::F(7)), &snapshot),
            Effect::None
        ));
        assert!(matches!(app.mode, Mode::Downloads));
        app.handle(key(KeyCode::Esc), &snapshot);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        app.handle(
            Event::Paste("http://127.0.0.1/keep-local-draft".into()),
            &snapshot,
        );
        assert!(matches!(
            app.handle(key(KeyCode::F(7)), &snapshot),
            Effect::None
        ));
        assert!(
            matches!(&app.mode, Mode::Add(form) if form.url.value.contains("keep-local-draft"))
        );
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::F(7)), &snapshot),
            Effect::Send(Command::GetSchedule)
        ));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(
            matches!(&app.mode, Mode::Add(form) if form.url.value.contains("keep-local-draft"))
        );
    }

    #[test]
    fn schedule_review_block_is_actionable_and_does_not_claim_manual_profile_paused() {
        use liquid_protocol::{
            FoldPolicy, GapPolicy, MisfirePolicy, ScheduleChange, ScheduleEdgeKind,
            ScheduleRequest, ScheduleResult, ScheduleState, ScheduleTransition, WeeklySchedule,
        };
        let spec = WeeklySchedule {
            days: 1,
            start_minute: 1320,
            end_minute: 360,
            zone: "Etc/UTC".into(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        };
        let change = ScheduleChange::Enable {
            expected_profile_revision: 0,
            preview_stamp: "a".repeat(64),
        };
        let schedule = ScheduleState {
            revision: 1,
            enabled: true,
            spec: Some(spec),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "b".repeat(64),
            watermark: Some(ScheduleTransition {
                at_ms: 0,
                kind: ScheduleEdgeKind::Close,
                local: "1970-01-01T00:00:00".into(),
                offset_seconds: 0,
            }),
            last_result: ScheduleResult::NeedsReview,
            last_request: Some(ScheduleRequest {
                request_id: Uuid::new_v4(),
                expected_revision: 0,
                action: change.action(),
                intent_digest: change.digest(0),
            }),
            ..Default::default()
        };
        schedule.validate_structural().unwrap();
        let snapshot = Snapshot {
            schedule: schedule.clone(),
            ..Default::default()
        };
        let view = ClientView {
            connected: true,
            snapshot: snapshot.clone(),
            schedule: Some(schedule),
            profile_control: Some(snapshot.profile_control.clone()),
            ..Default::default()
        };
        let mut app = App::new(Language::En, true, true);
        let queued = job("waiting.bin", JobState::Queued);
        seed_catalog(&mut app, vec![queued]);
        app.profile_control.observe(&view);
        for (width, height) in [(40, 14), (120, 30)] {
            let output = screen(&mut app, &snapshot, width, height);
            assert!(output.contains("review/disable F7"));
            assert!(output.contains("waiting.bin"));
            assert!(!output.contains("Profile paused"));
            assert!(output.contains("Wait: review"));
        }
        app.handle(key(KeyCode::F(6)), &snapshot);
        let output = screen(&mut app, &snapshot, 40, 14);
        assert!(output.contains("Schedule needs review"));
        assert!(!output.contains("Profile paused"));
        assert_eq!(
            app.catalog.page().unwrap().entries[0].job.state,
            JobState::Queued
        );
    }

    #[test]
    fn profile_panel_is_visible_in_downloads_and_does_not_capture_editor_or_search_input() {
        let mut app = App::new(Language::En, true, true);
        let snapshot = Snapshot::default();
        let rendered = screen(&mut app, &snapshot, 40, 14);
        assert!(rendered.contains("F6 Profile"));
        assert!(matches!(
            app.handle(key(KeyCode::F(6)), &snapshot),
            Effect::Send(Command::GetProfileControl)
        ));
        assert!(app.profile_control.open);
        let panel = screen(&mut app, &snapshot, 40, 14);
        assert!(panel.contains("Profile control"));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(!app.profile_control.open);
        assert!(matches!(app.mode, Mode::Downloads));
        app.handle(key(KeyCode::Char('/')), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::F(6)), &snapshot),
            Effect::None
        ));
        assert!(!app.profile_control.open);
        app.handle(key(KeyCode::Esc), &snapshot);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::F(6)), &snapshot),
            Effect::None
        ));
        assert!(!app.profile_control.open);
        assert!(matches!(app.mode, Mode::Add(_)));
    }

    #[test]
    fn queued_rows_explain_profile_pause_without_relabelling_the_durable_job() {
        let mut app = App::new(Language::En, true, true);
        let queued = job("queued.bin", JobState::Queued);
        seed_catalog(&mut app, vec![queued.clone()]);
        let snapshot = Snapshot {
            profile_control: liquid_protocol::ProfileControl {
                revision: 1,
                epoch: 1,
                admission_paused: true,
                phase: liquid_protocol::ProfileControlPhase::Paused,
                request_id: Some(Uuid::new_v4()),
                action: Some(liquid_protocol::ProfileControlAction::Pause),
                ..Default::default()
            },
            ..Default::default()
        };
        for (width, height) in [(40, 14), (120, 30)] {
            let rendered = screen(&mut app, &snapshot, width, height);
            assert!(rendered.contains("Profile paused"));
            assert!(rendered.contains("queue waiting"));
            assert!(rendered.contains("F6"));
            assert!(
                rendered.contains("queued.bin"),
                "The one-line global notice preserves a visible row at {width}x{height}"
            );
        }
        assert_eq!(
            app.catalog.page().unwrap().entries[0].job.state,
            JobState::Queued
        );
    }
    use liquid_protocol::{
        Reply,
        controls::{ControlObservation, ControlOutcome},
    };
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn response_burst_expires_without_renewal_by_polls_partial_ack_or_more_sends() {
        let start = Instant::now();
        let mut burst = ResponseBurst::default();
        burst.observe(0, 0, true);
        assert_eq!(burst.timeout(start), ResponseBurst::ORDINARY_WAIT);
        burst.accepted(start, true);
        for millis in [0, 40, 160, 320, 480] {
            let at = start + Duration::from_millis(millis);
            // Background progress/polls cannot move command completions.
            burst.observe(3, 0, true);
            assert_eq!(burst.timeout(at), ResponseBurst::QUICK_WAIT);
        }
        burst.observe(3, 1, true); // Partial ACK does not renew the budget.
        burst.accepted(start + Duration::from_millis(490), true);
        assert_eq!(
            burst.timeout(start + Duration::from_millis(499)),
            Duration::from_millis(1)
        );
        assert_eq!(
            burst.timeout(start + ResponseBurst::BUDGET),
            ResponseBurst::ORDINARY_WAIT
        );
        burst.accepted(start + Duration::from_secs(1), true);
        burst.observe(4, 2, true);
        assert_eq!(
            burst.timeout(start + Duration::from_secs(1)),
            ResponseBurst::ORDINARY_WAIT
        );
        burst.observe(4, 4, true);
        burst.accepted(start + Duration::from_secs(2), true);
        assert_eq!(
            burst.timeout(start + Duration::from_secs(2)),
            ResponseBurst::QUICK_WAIT
        );
    }

    #[test]
    fn disconnected_pending_period_cannot_rearm_until_resolved() {
        let start = Instant::now();
        let mut burst = ResponseBurst::default();
        burst.accepted(start, true);
        burst.observe(1, 0, false);
        assert_eq!(burst.timeout(start), ResponseBurst::ORDINARY_WAIT);
        burst.observe(1, 0, true);
        burst.accepted(start + Duration::from_millis(20), true);
        assert_eq!(
            burst.timeout(start + Duration::from_millis(20)),
            ResponseBurst::ORDINARY_WAIT
        );
        // A fatal worker failure can leave the accepted command unconsumed.
        burst.observe(2, 0, false);
        assert_eq!(
            burst.timeout(start + Duration::from_secs(30)),
            ResponseBurst::ORDINARY_WAIT
        );
    }

    #[test]
    fn response_burst_wrap_and_stale_command_error_do_not_confirm_or_block_retry() {
        let start = Instant::now();
        let mut burst = ResponseBurst::default();
        let mut view = ClientView {
            connected: true,
            completed_commands: u64::MAX,
            command_error: Some("previous command rejected".into()),
            ..ClientView::default()
        };
        burst.observe(u64::MAX, view.completed_commands, view.connected);
        // A new accepted command wraps to zero; the old error remains in view.
        burst.accepted(start, view.connected);
        burst.observe(0, view.completed_commands, view.connected);
        assert_eq!(burst.timeout(start), ResponseBurst::QUICK_WAIT);
        assert_eq!(view.completed_commands, u64::MAX);
        assert!(view.command_error.is_some());
        // Even an Err result advances the SDK completion count. No operation's
        // acceptance or write barrier is inferred by this timing policy.
        view.completed_commands = 0;
        view.command_error = Some("current command rejected".into());
        burst.observe(0, view.completed_commands, view.connected);
        assert_eq!(burst.timeout(start), ResponseBurst::ORDINARY_WAIT);
        assert!(view.command_error.is_some());
    }

    fn accept_catalog(
        app: &mut App,
        command: &Command,
        jobs: Vec<(u64, Job)>,
        total: u64,
        sequence: u64,
    ) {
        use liquid_protocol::{
            catalog::{JobCursor, JobEntry, JobPage},
            client::JobsOutcome,
        };
        let Command::ListJobs { request_id, query } = command else {
            panic!("catalog read")
        };
        let revision = liquid_protocol::catalog::CatalogEpochs::default().revision_for(query);
        let entries: Vec<_> = jobs
            .into_iter()
            .map(|(ordinal, job)| JobEntry {
                job,
                ordinal,
                observed_cursor: 0,
            })
            .collect();
        let older = entries
            .last()
            .filter(|entry| entry.ordinal > 1)
            .map(|entry| JobCursor {
                revision,
                query_fingerprint: query.fingerprint(),
                edge_ordinal: entry.ordinal,
                direction: PageDirection::Older,
            });
        let newer = query
            .cursor
            .as_ref()
            .and(entries.first())
            .map(|entry| JobCursor {
                revision,
                query_fingerprint: query.fingerprint(),
                edge_ordinal: entry.ordinal,
                direction: PageDirection::Newer,
            });
        let page = JobPage {
            request_id: *request_id,
            query: query.clone(),
            revision,
            event_cursor: 0,
            total,
            entries,
            older,
            newer,
        };
        assert!(page.matches(*request_id, query));
        assert!(app.catalog.reconcile(&ClientView {
            connected: true,
            last_jobs: Some(JobsOutcome {
                completed_command: sequence,
                request_id: *request_id,
                query: query.clone(),
                result: Ok(Box::new(page))
            }),
            ..Default::default()
        }));
        app.issued_commands = sequence;
    }
    fn seed_catalog(app: &mut App, jobs: Vec<Job>) {
        let command = app.catalog.initial_request(app.issued_commands).unwrap();
        let total = jobs.len() as u64;
        let entries = jobs
            .into_iter()
            .enumerate()
            .map(|(index, job)| (total - index as u64, job))
            .collect();
        let sequence = app.issued_commands + 1;
        accept_catalog(app, &command, entries, total, sequence);
    }

    #[test]
    fn appearance_switches_keep_labels_and_state_visible_at_the_minimum_size() {
        for language in Language::ALL {
            let mut app = App::new(language, true, false);
            let mut view = connected_view();
            view.snapshot.appearance.revision = 7;
            assert!(!app.settings_home.observe(&view));
            app.handle(key(KeyCode::Char(',')), &view.snapshot);
            for _ in 0..3 {
                app.handle(key(KeyCode::Down), &view.snapshot);
            }
            let compact = |s: &str| s.split_whitespace().collect::<String>();
            for (label, state) in [
                ("appearance-compact", "appearance-off"),
                ("appearance-confirm-exit", "appearance-on"),
            ] {
                let rendered = screen_view(&mut app, &view, 40, 14);
                let expected = format!(">[{}]{}", compact(&app.tr(state)), compact(&app.tr(label)));
                assert!(
                    compact(&rendered).contains(&expected),
                    "{language:?}: {rendered}"
                );
                app.handle(key(KeyCode::Down), &view.snapshot);
            }
            app.handle(key(KeyCode::Up), &view.snapshot);
            let Effect::Send(Command::SetAppearance {
                request_id,
                expected_revision: 7,
                compact: false,
                confirm_exit: false,
            }) = app.handle(key(KeyCode::Enter), &view.snapshot)
            else {
                panic!("confirm toggle")
            };
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &view.snapshot),
                Effect::None
            ));
            view.last_appearance = Some(liquid_protocol::client::AppearanceOutcome {
                request_id,
                completed_command: 1,
                result: Ok(liquid_protocol::Appearance {
                    revision: 8,
                    compact: false,
                    confirm_exit: false,
                }),
            });
            assert!(!app.settings_home.observe(&view));
            app.issued_commands = 1;
            app.handle(key(KeyCode::Up), &view.snapshot);
            assert!(matches!(
                app.handle(key(KeyCode::Char(' ')), &view.snapshot),
                Effect::Send(Command::SetAppearance {
                    expected_revision: 8,
                    compact: true,
                    confirm_exit: false,
                    ..
                })
            ));
            app.settings_home.failed_send();
            assert!(!app.settings_home.saving());
            assert_eq!(app.settings_home.status_key(), Some("appearance-failed"));
            app.handle(key(KeyCode::Esc), &view.snapshot);
            assert!(matches!(app.mode, Mode::Downloads));
        }
    }

    #[test]
    fn appearance_compact_catalog_adds_rows_and_keeps_selection_and_progress() {
        for (language, ascii) in [
            (Language::En, true),
            (Language::PtBr, false),
            (Language::Ar, false),
        ] {
            for (width, height) in [(40, 14), (80, 24), (120, 24)] {
                let mut app = App::new(language, true, ascii);
                app.screen_reader = true;
                let mut snapshot = Snapshot::default();
                let jobs: Vec<_> = (0..20)
                    .map(|i| {
                        let mut item = job(&format!("part-{i:02}.bin"), JobState::Transferring);
                        item.total = Some(256);
                        item
                    })
                    .collect();
                let id = jobs[0].id;
                let last = jobs.last().unwrap().id;
                seed_catalog(&mut app, jobs);
                let normal = screen(&mut app, &snapshot, width, height);
                snapshot.appearance.compact = true;
                let compact = screen(&mut app, &snapshot, width, height);
                assert!(
                    compact.matches("part-").count() > normal.matches("part-").count(),
                    "{language:?} {width}: {normal} -> {compact}"
                );
                assert!(
                    compact.contains("part-00.bin") && compact.contains("50%"),
                    "{compact}"
                );
                assert!(
                    compact.contains(&app.state_text(&JobState::Transferring)),
                    "{compact}"
                );
                assert_eq!(app.selection, Some(id));
                app.handle(key(KeyCode::End), &snapshot);
                let end = screen(&mut app, &snapshot, width, height);
                assert!(end.contains("part-19.bin") && end.contains("50%"), "{end}");
                assert_eq!(app.selection, Some(last));
                snapshot.appearance.compact = false;
                assert!(screen(&mut app, &snapshot, width, height).contains("part-19.bin"));
                assert_eq!(app.selection, Some(last));
            }
        }
    }

    #[test]
    fn background_transfers_show_their_groups_and_prompt_even_without_http() {
        let mut app = App::new(Language::En, true, true);
        let mut snapshot = Snapshot::default();
        seed_catalog(&mut app, vec![]);
        snapshot.background.files = 2;
        snapshot.background.torrents = 1;
        let output = screen(&mut app, &snapshot, 80, 24);
        for label in ["Active transfers", "F10", "BitTorrent downloads", "FTP"] {
            assert!(output.contains(label), "{label} in {output}");
        }
        assert!(
            !output.contains(&app.tr("downloads-tui-your-next-download-starts-here")),
            "{output}"
        );
        assert!(matches!(
            app.handle(key(KeyCode::Char('q')), &snapshot),
            Effect::None
        ));
        assert!(matches!(app.mode, Mode::ConfirmExit));
        app.handle(key(KeyCode::Esc), &snapshot);
        snapshot.background = Default::default();
        assert!(matches!(
            app.handle(key(KeyCode::Char('q')), &snapshot),
            Effect::Exit
        ));
    }

    #[test]
    fn appearance_exit_requires_matched_success_and_escape_retracts_the_exit_intent() {
        use liquid_protocol::{Appearance, Problem, client::AppearanceOutcome};
        for (conflict, back) in [(true, false), (false, true), (false, false)] {
            let mut view = connected_view();
            view.snapshot.catalog.active = 1; // No active row in the filtered view.
            view.snapshot.appearance.compact = true;
            let mut app = App::new(Language::En, true, true);
            app.issued_commands = 8;
            assert!(!app.settings_home.observe(&view));
            assert!(matches!(
                app.handle(key(KeyCode::Char('q')), &view.snapshot),
                Effect::None
            ));
            assert!(matches!(app.mode, Mode::ConfirmExit));
            let prompt = screen_view(&mut app, &view, 40, 14);
            assert!(
                prompt.contains("Remember and close") && prompt.contains("Transfers will continue"),
                "{prompt}"
            );
            let Effect::Send(Command::SetAppearance {
                request_id,
                expected_revision: 0,
                compact: true,
                confirm_exit: false,
            }) = app.handle(key(KeyCode::Char('M')), &view.snapshot)
            else {
                panic!("remember exit")
            };
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &view.snapshot),
                Effect::None
            ));
            let saved = Appearance {
                revision: 1,
                compact: true,
                confirm_exit: false,
            };
            view.last_appearance = Some(AppearanceOutcome {
                request_id: Uuid::new_v4(),
                completed_command: 9,
                result: Ok(saved),
            });
            assert!(!app.settings_home.observe(&view));
            assert!(app.settings_home.saving());
            view.last_appearance = Some(AppearanceOutcome {
                request_id,
                completed_command: 8,
                result: Ok(saved),
            });
            assert!(!app.settings_home.observe(&view));
            if back {
                app.handle(key(KeyCode::Esc), &view.snapshot);
                assert!(matches!(app.mode, Mode::Downloads));
            }
            let result = if conflict {
                Err(ControlFailure::from_problem(
                    Problem::new("revision_conflict", "other", "refresh"),
                    false,
                ))
            } else {
                Ok(saved)
            };
            view.last_appearance = Some(AppearanceOutcome {
                request_id,
                completed_command: 9,
                result,
            });
            assert_eq!(app.settings_home.observe(&view), !back && !conflict);
            assert!(
                !app.settings_home.observe(&view),
                "an acknowledgement may exit only once"
            );
            if conflict {
                assert!(screen_view(&mut app, &view, 40, 14).contains("Another client"));
                app.handle(key(KeyCode::Esc), &view.snapshot);
            }
            view.snapshot.appearance = saved;
            app.mode = Mode::Downloads;
            assert!(matches!(
                app.handle(key(KeyCode::Char('q')), &view.snapshot),
                Effect::Exit
            ));
        }
    }

    fn superseded_detail() -> (App, ClientView, Job) {
        use liquid_protocol::{client::InspectionOutcome, inspection::InspectionRecord};
        let mut app = App::new(Language::En, true, true);
        let older = job("transfer.bin", JobState::Held);
        seed_catalog(&mut app, vec![older.clone()]);
        let mut current = older.clone();
        current.revision += 1;
        current.state = JobState::Transferring;
        let mut view = connected_view();
        view.snapshot.jobs.push(current.clone());
        view.snapshot.cursor = 3;
        assert!(matches!(
            app.open_detail(current.id, &view.snapshot),
            Effect::Send(Command::Inspect { .. })
        ));
        app.issued_commands += 1;
        view.completed_commands = app.issued_commands;
        view.last_inspection = Some(InspectionOutcome {
            id: older.id,
            completed_command: app.issued_commands,
            result: Ok(InspectionRecord::Job(Box::new(older))),
        });
        app.reconcile_inspection(&view);
        assert!(app.detail.failure().is_some());
        assert_eq!(
            app.detail.job(current.id).unwrap().state,
            JobState::Transferring
        );
        (app, view, current)
    }

    #[test]
    fn superseded_inspector_requests_only_a_visible_current_uuid_and_never_replays_a_control() {
        use liquid_protocol::inspection::InspectionRecord;
        let (mut app, mut view, current) = superseded_detail();
        assert!(matches!(
            app.handle(key(KeyCode::Char('p')), &view.snapshot),
            Effect::None
        ));
        view.snapshot_error = Some("observation unavailable".into());
        assert!(app.automatic_command(&view).is_none());
        view.snapshot_error = None;
        app.mode = Mode::Downloads;
        assert!(app.automatic_command(&view).is_none());
        app.mode = Mode::Detail;
        assert!(
            matches!(app.automatic_command(&view), Some(Command::Inspect { id }) if id == current.id)
        );
        app.issued_commands += 1;
        assert!(app.automatic_command(&view).is_none());
        app.reconcile_inspection(&view); // previous sequence still in ClientView
        assert!(app.detail.pending());
        assert!(matches!(
            app.handle(key(KeyCode::Char('p')), &view.snapshot),
            Effect::None
        ));
        view.completed_commands = app.issued_commands;
        let outcome = view.last_inspection.as_mut().unwrap();
        outcome.completed_command = view.completed_commands;
        outcome.result = Ok(InspectionRecord::Job(Box::new(current.clone())));
        app.reconcile_inspection(&view);
        assert!(!app.control_pending(&current));
        assert!(app.automatic_command(&view).is_none());
        assert!(
            matches!(app.handle(key(KeyCode::Char('p')), &view.snapshot),
            Effect::Send(Command::Pause { id, expected_revision: Some(2) }) if id == current.id)
        );
    }

    #[test]
    fn superseded_inspector_terminal_transition_shows_only_the_explicit_receipt() {
        use liquid_protocol::{client::InspectionOutcome, inspection::InspectionRecord};
        for (language, ascii, label) in [
            (Language::En, true, "Record inspected | revision"),
            (Language::Es, false, "Registro consultado · revisión"),
        ] {
            let mut app = App::new(language, true, ascii);
            let active = job("transfer.bin", JobState::Transferring);
            let mut view = connected_view();
            view.snapshot.jobs.push(active.clone());
            view.snapshot.cursor = 4;
            seed_catalog(&mut app, vec![active.clone()]);
            app.open_detail(active.id, &view.snapshot);
            let exact = |job: &Job, sequence| InspectionOutcome {
                id: job.id,
                completed_command: sequence,
                result: Ok(InspectionRecord::Job(Box::new(job.clone()))),
            };
            app.issued_commands += 1;
            view.completed_commands = app.issued_commands;
            view.last_inspection = Some(exact(&active, app.issued_commands));
            app.reconcile_inspection(&view);
            assert!(screen(&mut app, &view.snapshot, 80, 24).contains(&format!("{label} 1")));
            view.snapshot.cursor += 1;
            view.snapshot.jobs[0].received += 32;
            app.reconcile_inspection(&view);
            assert!(
                app.automatic_command(&view).is_none(),
                "no Inspect for progress"
            );

            let mut done = active.clone();
            done.state = JobState::Completed;
            done.revision += 1;
            view.snapshot.jobs[0] = done.clone();
            view.snapshot.cursor += 1;
            app.reconcile_inspection(&view);
            assert!(!screen(&mut app, &view.snapshot, 80, 24).contains(label));
            app.mode = Mode::Downloads;
            assert!(
                app.automatic_command(&view).is_none(),
                "no read for a hidden inspector"
            );
            app.mode = Mode::Detail;
            assert!(
                matches!(app.automatic_command(&view), Some(Command::Inspect { id }) if id == active.id)
            );
            app.issued_commands += 1;
            app.reconcile_inspection(&view); // stale sequence must not label the new revision
            assert!(!screen(&mut app, &view.snapshot, 80, 24).contains(label));
            view.completed_commands = app.issued_commands;
            view.last_inspection = Some(exact(&done, app.issued_commands));
            app.reconcile_inspection(&view);
            assert!(screen(&mut app, &view.snapshot, 80, 24).contains(&format!("{label} 2")));
            assert!(
                app.automatic_command(&view).is_none(),
                "no reread of the same receipt"
            );
            view.connected = false;
            assert!(!screen_view(&mut app, &view, 80, 24).contains(label));
        }
    }

    #[test]
    fn superseded_inspector_timeout_ignores_late_reply_until_manual_f5() {
        use liquid_protocol::inspection::InspectionRecord;
        let (mut app, mut view, current) = superseded_detail();
        assert!(matches!(
            app.automatic_command(&view),
            Some(Command::Inspect { .. })
        ));
        app.issued_commands += 1;
        view.completed_commands = app.issued_commands;
        let outcome = view.last_inspection.as_mut().unwrap();
        outcome.completed_command = app.issued_commands;
        outcome.result = Ok(InspectionRecord::Job(Box::new(current.clone())));
        app.reconcile_inspection_at(&view, Instant::now() + Duration::from_secs(11));
        assert!(app.detail.error().unwrap().contains("timed out"));
        assert!(app.automatic_command(&view).is_none());
        assert!(matches!(
            app.handle(key(KeyCode::Char('p')), &view.snapshot),
            Effect::None
        ));
        assert!(matches!(app.handle(key(KeyCode::F(5)), &view.snapshot),
            Effect::Send(Command::Inspect { id }) if id == current.id));
        app.reconcile_inspection(&view);
        assert!(app.detail.pending());
        app.issued_commands += 1;
        view.completed_commands = app.issued_commands;
        view.last_inspection.as_mut().unwrap().completed_command = app.issued_commands;
        app.reconcile_inspection(&view);
        assert!(!app.control_pending(&current));
        assert!(app.pending_control.is_none());
    }

    #[test]
    fn multiselect_marks_survive_new_pages_and_review_uses_original_stamps() {
        use liquid_protocol::selection::{SelectionAction, SelectionTarget};
        let mut app = App::new(Language::En, true, true);
        let mut snapshot = Snapshot::default();
        snapshot.catalog.total = 100;
        let view = ClientView {
            connected: true,
            snapshot: snapshot.clone(),
            ..Default::default()
        };
        app.multi.observe(&view);
        let first = job("one.bin", JobState::Held);
        let command = app.catalog.initial_request(0).unwrap();
        accept_catalog(&mut app, &command, vec![(100, first.clone())], 100, 1);
        let initial = screen(&mut app, &snapshot, 40, 14);
        assert!(
            initial.contains("Space Mark") && initial.contains("M Review"),
            "{initial}"
        );
        app.handle(key(KeyCode::Char(' ')), &snapshot);
        assert!(screen(&mut app, &snapshot, 40, 14).contains("[x] one.bin"));
        let Effect::Send(next) = app.handle(key(KeyCode::Char(']')), &snapshot) else {
            panic!("next catalog page")
        };
        let mut second = job("two.bin", JobState::Paused);
        second.revision = 7;
        accept_catalog(&mut app, &next, vec![(90, second.clone())], 100, 2);
        app.sync_selection(&snapshot);
        app.handle(key(KeyCode::Char(' ')), &snapshot); // no focused row on this page
        app.handle(key(KeyCode::Down), &snapshot);
        app.handle(key(KeyCode::Char(' ')), &snapshot);
        let mut updated = first.clone();
        updated.revision += 1;
        snapshot.jobs.push(updated);
        app.handle(key(KeyCode::Char('M')), &snapshot);
        assert!(app.multi.open);
        app.handle(key(KeyCode::Right), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        let header = screen(&mut app, &snapshot, 40, 14);
        assert!(header.contains("Y Apply"), "{header}");
        app.handle(key(KeyCode::End), &snapshot);
        let tail = screen(&mut app, &snapshot, 40, 14);
        assert!(
            tail.contains(&second.id.to_string()) && tail.contains("revision 7"),
            "{tail}"
        );
        assert!(matches!(
            app.handle(key(KeyCode::F(7)), &snapshot),
            Effect::None
        ));
        let Effect::Send(Command::ControlSelection {
            action, targets, ..
        }) = app.handle(key(KeyCode::Char('y')), &snapshot)
        else {
            panic!("reviewed command")
        };
        assert_eq!(action, SelectionAction::Pause);
        assert_eq!(
            targets,
            vec![
                SelectionTarget {
                    id: first.id,
                    revision: first.revision
                },
                SelectionTarget {
                    id: second.id,
                    revision: 7
                }
            ]
        );
        assert!(matches!(
            app.handle(key(KeyCode::Char('y')), &snapshot),
            Effect::None
        ));
        assert!(matches!(
            app.handle(Event::Paste("y".into()), &snapshot),
            Effect::None
        ));
    }

    #[test]
    fn multiselect_search_keeps_space_and_uppercase_m_as_search_input() {
        let mut app = App::new(Language::En, true, true);
        let snapshot = Snapshot::default();
        app.searching = true;
        app.handle(key(KeyCode::Char('M')), &snapshot);
        app.handle(key(KeyCode::Char(' ')), &snapshot);
        assert_eq!(app.search.value, "M ");
        assert!(!app.multi.open);
    }

    #[test]
    fn multiselect_all_32_rows_and_last_uncertain_diagnostic_are_reachable_without_color() {
        use liquid_protocol::selection::{
            SelectionAck, SelectionOutcome, SelectionReport, SelectionRow,
        };
        for language in [Language::En, Language::Es] {
            let mut app = App::new(language, true, false);
            let mut view = ClientView {
                connected: true,
                ..Default::default()
            };
            app.multi.observe(&view);
            let mut last = Uuid::nil();
            for revision in 1..=32 {
                last = Uuid::new_v4();
                app.multi.toggle(last, revision);
            }
            app.handle(key(KeyCode::Char('M')), &view.snapshot);
            app.handle(key(KeyCode::End), &view.snapshot);
            let tail = screen(&mut app, &view.snapshot, 40, 14);
            assert!(
                tail.contains(&last.to_string()) && tail.contains("32"),
                "{tail}"
            );
            app.handle(key(KeyCode::Enter), &view.snapshot);
            let Effect::Send(command) = app.handle(key(KeyCode::Char('y')), &view.snapshot) else {
                panic!("apply")
            };
            let Command::ControlSelection {
                request_id,
                action,
                ref targets,
            } = command
            else {
                panic!("command")
            };
            let report = SelectionReport {
                request_id,
                action,
                rows: targets
                    .iter()
                    .map(|target| SelectionRow {
                        target: *target,
                        result: if target.id == last {
                            Err(liquid_protocol::Problem::new(
                                "selection_row_uncertain",
                                "Public detail from daemon",
                                "Inspect record 界",
                            ))
                        } else {
                            Ok(SelectionAck {
                                state: JobState::Queued,
                                revision: target.revision + 1,
                            })
                        },
                    })
                    .collect(),
            };
            view.last_selection = SelectionOutcome::from_reply(
                &command,
                1,
                &Ok(liquid_protocol::Reply::Selection(report)),
            );
            app.multi.observe(&view);
            app.handle(key(KeyCode::End), &view.snapshot);
            let bottom = screen(&mut app, &view.snapshot, 40, 14);
            assert!(bottom.contains(&last.to_string()), "{bottom}");
            let normalized = bottom.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                normalized.contains("selection_row_uncertain")
                    && normalized.contains("Public detail from daemon")
                    && normalized.contains("Inspect record"),
                "{bottom}"
            );
            assert!(!bottom.contains("[downloads-"), "{bottom}");
        }
    }
    #[test]
    fn cold_catalog_rows_keep_uuid_across_page_navigation_without_hot_snapshot_membership() {
        let mut app = App::new(Language::En, true, true);
        let mut snapshot = Snapshot::default();
        snapshot.catalog.total = 1000;
        let first = job("cold-first.bin", JobState::Held);
        let first_id = first.id;
        let command = app.catalog.initial_request(0).unwrap();
        accept_catalog(&mut app, &command, vec![(900, first)], 1000, 1);
        let rendered = screen(&mut app, &snapshot, 40, 14);
        assert!(rendered.contains("cold-first.bin"));
        assert!(rendered.contains("t State f Queue"));
        assert!(rendered.contains("F5"));
        assert_eq!(app.selected(&snapshot).unwrap().id, first_id);
        let Effect::Send(command) = app.handle(key(KeyCode::Char(']')), &snapshot) else {
            panic!("older page")
        };
        let next = job("cold-next.bin", JobState::Paused);
        let next_id = next.id;
        accept_catalog(&mut app, &command, vec![(899, next)], 1000, 2);
        app.sync_selection(&snapshot);
        assert_eq!(app.selection, Some(first_id));
        assert_eq!(app.table.selected(), None);
        assert!(screen(&mut app, &snapshot, 120, 30).contains("Selected UUID outside page"));
        assert!(
            matches!(app.handle(key(KeyCode::Enter), &snapshot), Effect::Send(Command::Inspect { id }) if id == first_id)
        );
        app.handle(key(KeyCode::Esc), &snapshot);
        app.handle(key(KeyCode::Down), &snapshot);
        assert_eq!(app.selection, Some(next_id));
        assert!(snapshot.jobs.is_empty());
    }
    #[test]
    fn catalog_search_is_a_bounded_draft_and_failed_scope_does_not_replace_the_page() {
        let mut app = App::new(Language::En, true, true);
        let snapshot = Snapshot::default();
        seed_catalog(&mut app, vec![job("alpha,ñ.bin", JobState::Held)]);
        app.handle(key(KeyCode::Char('/')), &snapshot);
        app.handle(Event::Paste("alpha,ñ".into()), &snapshot);
        app.handle(key(KeyCode::Esc), &snapshot);
        assert_eq!(app.catalog.query().search, "");
        assert_eq!(app.search.value, "alpha,ñ");
        let Effect::Send(command) = app.handle(key(KeyCode::Char('t')), &snapshot) else {
            panic!("state filter")
        };
        assert!(matches!(
            command,
            Command::ListJobs {
                query: liquid_protocol::catalog::JobQuery {
                    filter: JobFilter::State(JobState::Held),
                    ..
                },
                ..
            }
        ));
        app.catalog.failed_send("Read failed".into());
        assert_eq!(app.catalog.query().filter, JobFilter::All);
        assert_eq!(app.catalog.page().unwrap().entries.len(), 1);
        assert_eq!(app.search.value, "alpha,ñ");
        app.handle(key(KeyCode::Char('/')), &snapshot);
        let before = app.search.clone();
        app.handle(Event::Paste("x".repeat(257)), &snapshot);
        assert_eq!(app.search.value, before.value);
        let Effect::Send(command) = app.handle(key(KeyCode::Enter), &snapshot) else {
            panic!("remote search")
        };
        assert!(
            matches!(command, Command::ListJobs { query: liquid_protocol::catalog::JobQuery { search, .. }, .. } if search == "alpha,ñ")
        );
        assert_eq!(app.catalog.query().search, "");
    }
    #[test]
    fn catalog_queue_filter_changes_only_the_query_and_preserves_the_add_intention() {
        let mut app = App::new(Language::En, true, true);
        let snapshot = queue_snapshot();
        seed_catalog(&mut app, vec![job("same.bin", JobState::Held)]);
        let draft = AddForm::default();
        let key_id = draft.idempotency_key;
        app.draft = Some(draft);
        app.handle(key(KeyCode::Char('f')), &snapshot);
        assert!(matches!(app.mode, Mode::CatalogQueue(_)));
        app.handle(key(KeyCode::Down), &snapshot);
        let Effect::Send(command) = app.handle(key(KeyCode::Enter), &snapshot) else {
            panic!("queue query")
        };
        assert!(
            matches!(command, Command::ListJobs { query: liquid_protocol::catalog::JobQuery { queue_id: Some(id), .. }, .. } if id == snapshot.queues[0].queue.id)
        );
        assert_eq!(app.draft.as_ref().unwrap().idempotency_key, key_id);
        assert!(app.catalog.query().queue_id.is_none());
    }
    #[test]
    fn accepted_add_inspects_its_uuid_without_inserting_it_into_the_retained_page() {
        let mut app = App::new(Language::En, true, true);
        seed_catalog(&mut app, vec![job("old.bin", JobState::Held)]);
        let form = AddForm::default();
        let key_id = form.idempotency_key;
        app.mode = Mode::Add(form);
        app.pending_add = Some((key_id, app.issued_commands));
        let id = Uuid::new_v4();
        complete_add(&mut app, key_id, Ok(id));
        assert!(matches!(app.mode, Mode::Detail));
        assert_eq!(app.selection, Some(id));
        assert!(
            app.catalog
                .page()
                .unwrap()
                .entries
                .iter()
                .all(|entry| entry.job.id != id)
        );
        assert!(
            matches!(app.automatic_command(&connected_view()), Some(Command::Inspect { id: selected }) if selected == id)
        );
        assert!(app.automatic_command(&connected_view()).is_none());
        assert!(app.detail.pending());
        let mut view = connected_view();
        view.completed_commands = app.issued_commands;
        app.handle(key(KeyCode::Esc), &view.snapshot);
        let refresh = app
            .automatic_command(&view)
            .expect("refresh after returning");
        assert!(
            matches!(&refresh, Command::ListJobs { query, .. } if query == app.catalog.query())
        );
        assert_eq!(app.catalog.page().unwrap().entries[0].job.name, "old.bin");
        assert!(app.automatic_command(&view).is_none());
        let mut accepted = job("new.bin", JobState::Completed);
        accepted.id = id;
        let after = view.completed_commands + 1;
        accept_catalog(&mut app, &refresh, vec![(1, accepted)], 1, after);
        view.completed_commands = after;
        let output = screen(&mut app, &view.snapshot, 80, 24);
        assert!(
            output.contains("> new.bin") && output.contains("Completed"),
            "{output}"
        );
        assert!(app.automatic_command(&view).is_none());
    }

    #[test]
    fn following_catalog_membership_preserves_search_and_bounds_automatic_reads() {
        let mut app = App::new(Language::En, true, true);
        let mut view = connected_view();
        seed_catalog(&mut app, vec![]);
        view.completed_commands = app.issued_commands;
        view.snapshot.catalog.epochs.membership += 1;
        let now = Instant::now();
        app.handle(key(KeyCode::Char('/')), &view.snapshot);
        app.handle(Event::Paste("draft".into()), &view.snapshot);
        assert!(app.follow_catalog(&view, now).is_none());
        app.handle(key(KeyCode::Esc), &view.snapshot);
        assert!(app.follow_catalog(&view, now).is_none());
        assert_eq!(app.search.value, "draft");
        app.search = Field::default();
        let query = app
            .follow_catalog(&view, now)
            .expect("first membership change");
        assert!(
            app.follow_catalog(&view, now + Duration::from_secs(3))
                .is_none()
        );
        accept_catalog(&mut app, &query, vec![], 0, 2);
        view.completed_commands = 2;
        assert!(
            app.follow_catalog(&view, now + Duration::from_secs(3))
                .is_none()
        );
        view.snapshot.catalog.epochs.membership += 1;
        assert!(
            app.follow_catalog(&view, now + Duration::from_secs(1))
                .is_none()
        );
        assert!(
            app.follow_catalog(&view, now + Duration::from_secs(2))
                .is_some()
        );
        app.catalog.failed_send("Refresh explicitly".into());
        view.snapshot.catalog.epochs.membership += 1;
        assert!(
            app.follow_catalog(&view, now + Duration::from_secs(7))
                .is_none()
        );
    }
    #[test]
    fn retired_event_preserves_pending_control_and_does_not_route_away_or_confirm_the_barrier() {
        let mut actual = job("active.bin", JobState::Transferring);
        actual.revision = 1;
        let id = actual.id;
        let mut app = App::new(Language::En, true, true);
        app.selection = Some(id);
        app.mode = Mode::Detail;
        app.detail.select_id(id);
        let command = Command::Pause {
            id,
            expected_revision: Some(1),
        };
        app.control_sent(&command);
        actual.revision = 2;
        actual.state = JobState::Pausing;
        app.reconcile_control(&control_view(&command, 1, Reply::Job(actual)));
        let receipt = liquid_protocol::library::RetiredRecord {
            id,
            previous_revision: 4,
            revision: 5,
            sequence: 3,
        };
        let view = ClientView {
            events: vec![liquid_protocol::DurableEvent {
                sequence: 3,
                change: liquid_protocol::EventChange::Retired { receipt },
            }],
            ..Default::default()
        };
        app.reconcile_inspection(&view);
        app.reconcile_control(&view);
        assert!(matches!(app.mode, Mode::Detail));
        assert!(app.detail.receipt(id).is_some());
        assert_eq!(
            app.pending_control.as_ref().unwrap().phase(),
            ControlPhase::AwaitingBarrier
        );
        assert!(app.selected(&Snapshot::default()).is_none());
    }
    fn control_view(command: &Command, sequence: u64, reply: Reply) -> ClientView {
        ClientView {
            last_control: ControlOutcome::from_reply(command, sequence, Ok(reply)),
            ..ClientView::default()
        }
    }
    fn rejected_control(command: &Command, sequence: u64) -> ClientView {
        control_view(
            command,
            sequence,
            Reply::Error(liquid_protocol::Problem::new(
                "revision_conflict",
                "The record changed",
                "Review before applying again",
            )),
        )
    }
    #[test]
    fn job_options_refresh_clears_only_the_owned_rejection_and_keeps_the_patch() {
        use liquid_protocol::{
            client::{InspectionOutcome, OptionsOutcome},
            inspection::InspectionRecord,
            options::{
                ConfigurationStamp, OptionsPreview, PolicyOrigins, ProfileSelection,
                ResolvedOptions,
            },
            queues::OptionOrigin,
        };
        let actual = job("recipe-job.bin", JobState::Held);
        let mut snapshot = queue_snapshot();
        snapshot.jobs.push(actual.clone());
        let mut app = App::new(Language::En, true, true);
        app.mode = Mode::Detail;
        app.selection = Some(actual.id);
        app.handle(key(KeyCode::Char('O')), &snapshot);
        assert!(matches!(app.mode, Mode::JobOptions(_)));
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)),
            &snapshot,
        );
        app.handle(Event::Paste("inherit".into()), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        let Effect::Send(Command::PreviewJobOptions {
            request_id,
            patch,
            expected_revision,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("first preview");
        };
        assert_eq!(expected_revision, actual.revision);
        let profile_id = Uuid::new_v4();
        let preview = |request_id, revision, rate| OptionsPreview {
            request_id,
            job_id: Some(actual.id),
            job_revision: Some(actual.revision),
            batch_id: None,
            batch_revision: None,
            destination: Some(actual.destination.clone()),
            resolved: ResolvedOptions {
                policy: TransferPolicy {
                    bytes_per_second: Some(rate),
                    ..actual.policy.clone()
                },
                origins: PolicyOrigins {
                    bytes_per_second: OptionOrigin::Profile {
                        id: profile_id,
                        revision,
                    },
                    ..actual
                        .placement
                        .policy_origins
                        .clone()
                        .unwrap_or_else(|| PolicyOrigins::uniform(OptionOrigin::Explicit))
                },
                directory: actual.destination.parent().map(PathBuf::from),
                directory_origin: actual.placement.directory_origin,
                stamp: ConfigurationStamp {
                    global_revision: 1,
                    queue: snapshot.queues[0].queue.selection(),
                    profile: Some(ProfileSelection {
                        id: profile_id,
                        revision,
                    }),
                },
            },
        };
        app.issued_commands = 1;
        let Mode::JobOptions(editor) = &mut app.mode else {
            panic!("editor");
        };
        editor.reconcile(Some(&OptionsOutcome {
            completed_command: 1,
            request_id,
            result: Ok(preview(request_id, 1, 524288)),
        }));
        let Effect::Send(command @ Command::ApplyJobOptions { .. }) =
            app.handle(key(KeyCode::Char('a')), &snapshot)
        else {
            panic!("apply");
        };
        app.issued_commands = 2;
        app.reconcile_control(&control_view(
            &command,
            2,
            Reply::Error(liquid_protocol::Problem::new(
                "configuration_conflict",
                "The recipe changed",
                "Refresh preview and keep fields",
            )),
        ));
        assert!(app.pending_control.is_none());
        assert!(
            app.error.is_none(),
            "the matching editor owns its rejection"
        );
        assert!(screen(&mut app, &snapshot, 120, 30).contains("configuration_conflict"));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::JobOptions(_)));
        app.handle(key(KeyCode::Tab), &snapshot);
        let cold = Snapshot {
            jobs: Vec::new(),
            ..snapshot.clone()
        };
        assert!(
            matches!(app.handle(key(KeyCode::Enter), &cold), Effect::Send(Command::Inspect { id }) if id == actual.id)
        );
        assert!(app.detail.pending());
        assert!(screen(&mut app, &cold, 120, 30).contains("configuration_conflict"));
        app.reconcile_inspection(&ClientView {
            connected: true,
            snapshot: cold.clone(),
            last_inspection: Some(InspectionOutcome {
                id: actual.id,
                completed_command: 2,
                result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
            }),
            ..Default::default()
        });
        assert!(
            app.detail.pending(),
            "a read at the captured command counter cannot refresh the editor"
        );
        app.issued_commands = 3;
        app.reconcile_inspection(&ClientView {
            connected: true,
            snapshot: cold,
            last_inspection: Some(InspectionOutcome {
                id: actual.id,
                completed_command: 3,
                result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
            }),
            ..Default::default()
        });
        assert!(!app.detail.pending());
        app.handle(key(KeyCode::BackTab), &snapshot);
        let Effect::Send(Command::PreviewJobOptions {
            request_id,
            patch: refreshed_patch,
            expected_revision,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("refreshed preview");
        };
        assert_eq!(
            refreshed_patch, patch,
            "Esc and refresh preserve the selected fields"
        );
        assert_eq!(expected_revision, actual.revision);
        let Mode::JobOptions(editor) = &mut app.mode else {
            panic!("editor");
        };
        app.issued_commands = 4;
        editor.reconcile(Some(&OptionsOutcome {
            completed_command: 4,
            request_id,
            result: Ok(preview(request_id, 2, 1048576)),
        }));
        for (width, height) in [(40, 14), (120, 30)] {
            let rendered = screen(&mut app, &snapshot, width, height);
            assert!(rendered.contains("a Apply preview"));
            assert!(!rendered.contains("configuration_conflict"));
        }
        assert!(screen(&mut app, &snapshot, 120, 30).contains("1048576 B/s"));
        assert!(
            app.pending_control.is_none(),
            "the refreshed preview is still read-only"
        );
        app.error = Some("unrelated_inspection_failure".into());
        app.handle(key(KeyCode::Esc), &snapshot);
        assert_eq!(
            app.error.as_deref(),
            Some("unrelated_inspection_failure"),
            "editing does not clear another scope's error"
        );
    }
    #[test]
    fn queue_selector_refresh_clears_its_scoped_rejection_without_a_stale_app_banner() {
        let mut actual = job("queue-job.bin", JobState::Completed);
        let mut snapshot = queue_snapshot();
        snapshot.jobs.push(actual.clone());
        let mut app = App::new(Language::En, true, true);
        app.observe_queue_catalogue(&snapshot, true);
        assert!(app.queue_catalogue_current);
        app.selection = Some(actual.id);
        app.handle(key(KeyCode::Char('v')), &snapshot);
        for _ in 0..4 {
            app.handle(key(KeyCode::Tab), &snapshot);
        }
        let Effect::Send(command @ Command::SetJobQueue { .. }) =
            app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("queue assignment");
        };
        app.issued_commands = 1;
        app.reconcile_control(&rejected_control(&command, 1));
        assert!(app.pending_control.is_none());
        assert!(
            app.error.is_none(),
            "the matching selector owns its rejection"
        );
        assert!(screen(&mut app, &snapshot, 120, 30).contains("revision_conflict"));
        actual.revision += 1;
        snapshot.jobs[0] = actual.clone();
        app.handle(key(KeyCode::Tab), &snapshot);
        let cold = Snapshot {
            jobs: Vec::new(),
            ..snapshot.clone()
        };
        assert!(
            matches!(app.handle(key(KeyCode::Enter), &cold), Effect::Send(Command::Inspect { id }) if id == actual.id)
        );
        assert!(app.detail.pending());
        assert!(screen(&mut app, &cold, 120, 30).contains("revision_conflict"));
        app.issued_commands = 2;
        app.reconcile_inspection(&ClientView {
            connected: true,
            snapshot: cold,
            last_inspection: Some(liquid_protocol::client::InspectionOutcome {
                id: actual.id,
                completed_command: 2,
                result: Ok(liquid_protocol::inspection::InspectionRecord::Job(
                    Box::new(actual.clone()),
                )),
            }),
            ..Default::default()
        });
        assert!(!app.detail.pending());
        for (width, height) in [(40, 14), (120, 30)] {
            assert!(!screen(&mut app, &snapshot, width, height).contains("revision_conflict"));
        }
        app.handle(key(KeyCode::BackTab), &snapshot);
        let Effect::Send(
            command @ Command::SetJobQueue {
                expected_revision: Some(2),
                ..
            },
        ) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("refreshed assignment");
        };
        actual.revision += 1;
        app.issued_commands = 3;
        app.reconcile_control(&control_view(&command, 3, Reply::Job(actual)));
        assert!(matches!(app.mode, Mode::Detail));
        assert!(app.pending_control.is_none());
        assert!(app.error.is_none());
    }
    #[test]
    fn controls_require_matching_kind_revision_and_payload_even_when_snapshot_advances() {
        let actual = job("held.bin", JobState::Held);
        let snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            jobs: vec![actual.clone()],
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, true);
        app.selection = Some(actual.id);
        let Effect::Send(command) = app.handle(key(KeyCode::Char('s')), &snapshot) else {
            panic!("start");
        };
        let mut accepted = actual.clone();
        accepted.state = JobState::Queued;
        accepted.revision += 1;
        let wrong_revision = Command::Start {
            id: actual.id,
            expected_revision: Some(0),
        };
        let wrong_kind = Command::Resume {
            id: actual.id,
            expected_revision: Some(actual.revision),
        };
        for foreign in [&wrong_kind, &wrong_revision] {
            let mut view = control_view(foreign, 20, Reply::Job(accepted.clone()));
            view.snapshot.jobs.push(accepted.clone());
            view.completed_commands = 20;
            view.command_error = Some("Another command failed".into());
            app.reconcile_control(&view);
            assert_eq!(
                app.pending_control.as_ref().unwrap().phase(),
                ControlPhase::AwaitingAck
            );
        }
        app.reconcile_control(&control_view(&command, 1, Reply::Job(accepted.clone())));
        assert!(app.pending_control.is_none());
        assert_eq!(
            app.detail.job(actual.id).unwrap().revision,
            accepted.revision
        );
    }
    #[test]
    fn indeterminate_control_keeps_uuid_and_f5_reconciles_without_claiming_acceptance() {
        use liquid_protocol::{client::InspectionOutcome, inspection::InspectionRecord};
        let actual = job("held-without-snapshot.bin", JobState::Held);
        let snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            jobs: vec![actual.clone()],
            ..Snapshot::default()
        };
        let empty = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        app.issued_commands = 5;
        app.selection = Some(actual.id);
        let Effect::Send(command) = app.handle(key(KeyCode::Char('s')), &snapshot) else {
            panic!("start");
        };
        let mut view = ClientView {
            last_control: ControlOutcome::from_reply(&command, 6, Err("IPC timeout".into())),
            ..ClientView::default()
        };
        app.issued_commands = 6;
        app.reconcile_control(&view);
        assert!(app.pending_control.as_ref().unwrap().is_indeterminate());
        for size in [(40, 14), (120, 30)] {
            let rendered = screen(&mut app, &empty, size.0, size.1);
            assert!(rendered.contains("F5 Refresh download"));
            assert!(rendered.contains("q / Ctrl+C Quit"));
        }
        assert!(matches!(
            app.handle(key(KeyCode::Char('q')), &empty),
            Effect::Exit
        ));
        assert!(app.pending_control.is_some());
        assert!(matches!(
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
                &empty
            ),
            Effect::Exit
        ));
        assert!(
            matches!(app.handle(key(KeyCode::F(5)), &empty), Effect::Send(Command::Inspect { id }) if id == actual.id)
        );
        assert!(matches!(app.mode, Mode::Detail));
        view.last_inspection = Some(InspectionOutcome {
            completed_command: 7,
            id: Uuid::new_v4(),
            result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
        });
        app.reconcile_inspection(&view);
        app.reconcile_control(&view);
        assert!(app.pending_control.is_some());
        view.last_inspection.as_mut().unwrap().id = actual.id;
        app.reconcile_inspection(&view);
        app.reconcile_control(&view);
        assert!(app.pending_control.is_none());
        assert_eq!(app.selected(&empty).unwrap().state, JobState::Held);
        assert!(
            app.notice
                .as_deref()
                .unwrap()
                .contains("original acceptance is not confirmed")
        );
    }
    #[test]
    fn policy_and_mirror_forms_preserve_drafts_on_foreign_ack_and_scoped_rejection() {
        for mirrors in [false, true] {
            let mut actual = job("policy.bin", JobState::Paused);
            actual.expected_sha256 = Some("ab".repeat(32));
            let snapshot = Snapshot {
                catalog: Default::default(),
                storage: Default::default(),
                metadata_limits: Default::default(),
                storage_budget: Default::default(),
                jobs: vec![actual.clone()],
                ..Snapshot::default()
            };
            let mut app = App::new(Language::En, true, true);
            app.selection = Some(actual.id);
            let mut form = if mirrors {
                settings::Form::mirrors(actual.id, actual.revision, actual.name.clone())
            } else {
                settings::Form::policy(
                    settings::Target::Job {
                        id: actual.id,
                        revision: actual.revision,
                        name: actual.name.clone(),
                    },
                    &actual.policy,
                )
            };
            let value = if mirrors {
                "https://example.test/mirror?secret=fixture"
            } else {
                "manual"
            };
            form.fields[0] = configuration::field(value.into());
            form.focus = form.fields.len();
            app.mode = Mode::Settings(form);
            let Effect::Send(command) = app.handle(key(KeyCode::Enter), &snapshot) else {
                panic!("settings");
            };
            let mut foreign = command.clone();
            match &mut foreign {
                Command::SetPolicy { policy, .. } => policy.max_streams = 2,
                Command::SetMirrors { urls, .. } => urls[0].push_str("other"),
                _ => panic!("settings control"),
            }
            actual.revision += 1;
            app.reconcile_control(&control_view(&foreign, 1, Reply::Job(actual.clone())));
            assert!(
                matches!(&app.mode, Mode::Settings(form) if form.pending_after == Some(0) && form.fields[0].value == value)
            );
            app.reconcile_control(&rejected_control(&command, 1));
            assert!(app.pending_control.is_none());
            assert!(
                matches!(&app.mode, Mode::Settings(form) if form.pending_after.is_none() && form.fields[0].value == value)
            );
            let Mode::Settings(form) = &app.mode else {
                panic!("settings draft");
            };
            assert!(matches!(
                form.target,
                settings::Target::Job { revision: 1, .. }
                    | settings::Target::Mirrors { revision: 1, .. }
            ));
            assert!(matches!(
                app.handle(key(KeyCode::Esc), &snapshot),
                Effect::None
            ));
            assert!(matches!(app.mode, Mode::Detail));
        }
    }
    #[test]
    fn failed_and_interrupted_jobs_can_be_cancelled_with_revision_guard() {
        for state in [JobState::Failed, JobState::Interrupted] {
            let actual = job("stopped.bin", state);
            let snapshot = Snapshot {
                catalog: Default::default(),
                storage: Default::default(),
                metadata_limits: Default::default(),
                storage_budget: Default::default(),
                jobs: vec![actual.clone()],
                ..Snapshot::default()
            };
            let mut app = App::new(Language::En, true, true);
            app.selection = Some(actual.id);
            assert!(screen(&mut app, &snapshot, 120, 30).contains("c Cancel"));
            app.handle(key(KeyCode::Char('c')), &snapshot);
            assert!(
                matches!(app.handle(key(KeyCode::Char('c')), &snapshot), Effect::Send(Command::Cancel { id, expected_revision: Some(1) }) if id == actual.id)
            );
        }
        for state in [
            JobState::Completed,
            JobState::Cancelled,
            JobState::Finalizing,
        ] {
            assert!(!can_cancel(&job("immutable.bin", state)));
        }
    }
    #[test]
    fn cold_editors_own_inspection_failures_and_timeouts_without_mode_changes_or_mutation_ack() {
        use liquid_protocol::{client::InspectionOutcome, inspection::InspectionRecord};
        for options in [false, true] {
            let snapshot = queue_snapshot();
            assert!(snapshot.jobs.is_empty());
            let mut actual = job("cold-editor.bin", JobState::Paused);
            let mut app = App::new(Language::En, true, true);
            app.observe_queue_catalogue(&snapshot, true);
            assert!(app.queue_catalogue_current);
            seed_catalog(&mut app, vec![actual.clone()]);
            app.selection = Some(actual.id);
            app.mode = Mode::Detail;
            app.handle(
                key(KeyCode::Char(if options { 'O' } else { 'v' })),
                &snapshot,
            );
            assert!(
                matches!(app.mode, Mode::JobOptions(_) if options)
                    || matches!(app.mode, Mode::QueueOptions(_) if !options)
            );
            for _ in 0..5 {
                app.handle(key(KeyCode::Tab), &snapshot);
            }
            assert!(
                matches!(app.handle(key(KeyCode::Enter), &snapshot), Effect::Send(Command::Inspect { id }) if id == actual.id)
            );
            assert!(app.detail.pending());
            assert!(app.inspection_failed("Read owned by editor".into()));
            assert!(!app.detail.pending());
            assert!(app.error.is_none());
            if !options {
                assert!(matches!(
                    app.handle(key(KeyCode::Char('v')), &snapshot),
                    Effect::None
                ));
                assert!(matches!(app.mode, Mode::QueueOptions(_)));
            }
            assert!(screen(&mut app, &snapshot, 80, 24).contains("Read owned by editor"));
            if !options {
                assert!(matches!(
                    app.handle(key(KeyCode::Esc), &snapshot),
                    Effect::None
                ));
                assert!(matches!(app.mode, Mode::QueueOptions(_)));
            }
            assert!(
                matches!(app.handle(key(KeyCode::Enter), &snapshot), Effect::Send(Command::Inspect { id }) if id == actual.id)
            );
            app.inspection_started.as_mut().unwrap().1 = Instant::now() - Duration::from_secs(31);
            app.reconcile_inspection(&ClientView {
                connected: true,
                snapshot: snapshot.clone(),
                ..Default::default()
            });
            assert!(!app.detail.pending());
            assert!(app.pending_control.is_none());
            assert!(app.error.is_none());
            if !options {
                assert!(matches!(
                    app.handle(key(KeyCode::Char('v')), &snapshot),
                    Effect::None
                ));
                assert!(matches!(app.mode, Mode::QueueOptions(_)));
            }
            assert!(screen(&mut app, &snapshot, 80, 24).contains("timed out"));
            if !options {
                assert!(matches!(
                    app.handle(key(KeyCode::Esc), &snapshot),
                    Effect::None
                ));
                assert!(matches!(app.mode, Mode::QueueOptions(_)));
            }
            assert!(
                matches!(app.handle(key(KeyCode::Enter), &snapshot), Effect::Send(Command::Inspect { id }) if id == actual.id)
            );
            let after = app.issued_commands;
            actual.revision += 1;
            for (id, sequence) in [(Uuid::new_v4(), after + 1), (actual.id, after)] {
                app.reconcile_inspection(&ClientView {
                    connected: true,
                    snapshot: snapshot.clone(),
                    last_inspection: Some(InspectionOutcome {
                        id,
                        completed_command: sequence,
                        result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
                    }),
                    ..Default::default()
                });
                assert!(app.detail.pending());
            }
            app.issued_commands += 1;
            app.reconcile_inspection(&ClientView {
                connected: true,
                snapshot: snapshot.clone(),
                last_inspection: Some(InspectionOutcome {
                    id: actual.id,
                    completed_command: app.issued_commands,
                    result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
                }),
                ..Default::default()
            });
            assert!(!app.detail.pending());
            assert_eq!(app.detail.job(actual.id).unwrap().revision, actual.revision);
            assert!(
                matches!(app.mode, Mode::JobOptions(_) if options)
                    || matches!(app.mode, Mode::QueueOptions(_) if !options)
            );
            assert!(
                screen(&mut app, &snapshot, 80, 24)
                    .contains(&format!("{} r{}", actual.id, actual.revision))
            );
            app.reconcile_inspection(&ClientView {
                connected: true,
                snapshot: snapshot.clone(),
                event_reset_epoch: 1,
                ..Default::default()
            });
            assert!(app.detail.uncertain());
            assert!(app.control_pending(&actual));
            assert!(!app.control_pending(&job("unrelated.bin", JobState::Held)));
        }
    }
    #[test]
    fn source_back_preserves_exact_downloads_or_detail_origin_and_same_uuid_draft() {
        let actual = job("source-origin.bin", JobState::Paused);
        let empty = Snapshot::default();
        for detail_origin in [false, true] {
            let mut app = App::new(Language::En, true, true);
            seed_catalog(&mut app, vec![actual.clone()]);
            app.selection = Some(actual.id);
            if detail_origin {
                app.mode = Mode::Detail;
            }
            app.handle(key(KeyCode::Char('u')), &empty);
            app.handle(Event::Paste("https://example.test/retained".into()), &empty);
            app.handle(key(KeyCode::Esc), &empty);
            assert!(if detail_origin {
                matches!(app.mode, Mode::Detail)
            } else {
                matches!(app.mode, Mode::Downloads)
            });
            assert_eq!(app.selection, Some(actual.id));
            app.handle(key(KeyCode::Char('u')), &empty);
            assert!(
                matches!(&app.mode, Mode::ReplaceSource(form) if form.id == actual.id && form.url.value == "https://example.test/retained" && form.return_detail == detail_origin)
            );
            app.handle(key(KeyCode::Esc), &empty);
            assert!(if detail_origin {
                matches!(app.mode, Mode::Detail)
            } else {
                matches!(app.mode, Mode::Downloads)
            });
        }
    }
    #[test]
    fn source_form_inspects_same_uuid_and_keeps_draft_when_acceptance_is_unknown() {
        use liquid_protocol::{client::InspectionOutcome, inspection::InspectionRecord};
        let mut actual = job("stored-source.bin", JobState::Paused);
        let empty = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        app.detail.select_id(actual.id);
        app.detail.observe(&Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            jobs: vec![actual.clone()],
            ..Snapshot::default()
        });
        app.selection = Some(actual.id);
        let mut form = SourceForm::new(&actual);
        form.url.insert("https://example.test/resource?key=");
        app.mode = Mode::ReplaceSource(form);
        assert!(matches!(
            app.handle(key(KeyCode::Char('q')), &empty),
            Effect::None
        ));
        app.handle(key(KeyCode::Tab), &empty);
        app.handle(key(KeyCode::Enter), &empty);
        let Effect::Send(command) = app.handle(key(KeyCode::Char('R')), &empty) else {
            panic!("source from point inspection");
        };
        let mut view = ClientView {
            last_control: ControlOutcome::from_reply(&command, 1, Err("Reply lost".into())),
            ..ClientView::default()
        };
        app.issued_commands = 1;
        app.reconcile_control(&view);
        for (width, height) in [(40, 14), (120, 30)] {
            assert!(screen(&mut app, &empty, width, height).contains("F5 Refresh download"));
        }
        assert!(
            matches!(app.handle(key(KeyCode::F(5)), &empty), Effect::Send(Command::Inspect { id }) if id == actual.id)
        );
        assert!(
            matches!(&app.mode, Mode::ReplaceSource(form) if matches!(form.step, SourceStep::Waiting) && form.url.value.ends_with("=q"))
        );
        actual.revision += 1;
        view.last_inspection = Some(InspectionOutcome {
            completed_command: 2,
            id: actual.id,
            result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
        });
        app.reconcile_inspection(&view);
        app.reconcile_control(&view);
        assert!(app.pending_control.is_none());
        assert!(
            matches!(&app.mode, Mode::ReplaceSource(form) if matches!(form.step, SourceStep::Edit) && form.revision == actual.revision && form.url.value.ends_with("=q"))
        );
        assert!(
            app.notice
                .as_deref()
                .unwrap()
                .contains("original acceptance is not confirmed")
        );
        app.handle(key(KeyCode::Esc), &empty);
        assert!(app.source_draft.as_ref().unwrap().url.value.ends_with("=q"));
    }
    #[test]
    fn inspected_detail_survives_absent_snapshot_and_foreign_ack_without_confirming_control() {
        use liquid_protocol::{client::InspectionOutcome, inspection::InspectionRecord};
        let empty = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        app.mode = Mode::Links;
        let draft = AddForm::default();
        let draft_key = draft.idempotency_key;
        app.draft = Some(draft);
        let mut actual = job("stored-only-record.bin", JobState::Paused);
        actual.revision = 7;
        assert!(
            matches!(app.open_detail(actual.id, &empty), Effect::Send(Command::Inspect { id }) if id == actual.id)
        );
        assert!(app.detail.pending());
        assert!(screen(&mut app, &empty, 40, 14).contains("Loading record"));
        let mut view = ClientView {
            last_inspection: Some(InspectionOutcome {
                completed_command: 1,
                id: Uuid::new_v4(),
                result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
            }),
            ..Default::default()
        };
        app.reconcile_inspection(&view);
        assert!(app.detail.pending());
        assert!(app.selected(&empty).is_none());
        view.last_inspection = Some(InspectionOutcome {
            completed_command: 1,
            id: actual.id,
            result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
        });
        app.reconcile_inspection(&view);
        assert_eq!(app.selected(&empty).unwrap().revision, 7);
        assert!(screen(&mut app, &empty, 120, 30).contains("stored-only-record.bin"));
        let command = Command::Cancel {
            id: actual.id,
            expected_revision: Some(actual.revision),
        };
        app.control_sent(&command);
        app.reconcile_control(&ClientView::default());
        assert_eq!(
            app.pending_control
                .as_ref()
                .unwrap()
                .intent()
                .expected_revision,
            Some(7)
        );
        let mut older = actual.clone();
        older.revision = 6;
        app.reconcile_control(&ClientView {
            snapshot: Snapshot {
                catalog: Default::default(),
                storage: Default::default(),
                metadata_limits: Default::default(),
                storage_budget: Default::default(),
                jobs: vec![older],
                ..Snapshot::default()
            },
            completed_commands: 100,
            command_error: Some("Unrelated request failed".into()),
            ..ClientView::default()
        });
        assert_eq!(
            app.pending_control.as_ref().unwrap().phase(),
            ControlPhase::AwaitingAck
        );
        app.pending_control = None;
        app.issued_commands = 1;
        assert!(
            matches!(app.handle(key(KeyCode::F(5)), &empty), Effect::Send(Command::Inspect { id }) if id == actual.id)
        );
        view.last_inspection = Some(InspectionOutcome {
            completed_command: 2,
            id: actual.id,
            result: Err(ControlFailure::transport(
                "IPC unavailable; F5 to retry this UUID",
            )),
        });
        app.reconcile_inspection(&view);
        assert!(!app.detail.pending());
        assert_eq!(app.selected(&empty).unwrap().revision, 7);
        assert_eq!(
            app.detail.error(),
            Some("IPC unavailable; F5 to retry this UUID")
        );
        assert!(screen(&mut app, &empty, 120, 30).contains("IPC unavailable"));
        assert!(screen(&mut app, &empty, 40, 14).contains("IPC unavailable"));
        app.handle(key(KeyCode::Esc), &empty);
        assert!(matches!(app.mode, Mode::Links));
        assert_eq!(app.draft.as_ref().unwrap().idempotency_key, draft_key);
        let other = job("other-slot.bin", JobState::Held);
        app.open_detail(other.id, &empty);
        assert!(app.detail.job(actual.id).is_none());
        assert!(app.selected(&empty).is_none());
    }

    #[test]
    fn typed_retired_inspection_routes_once_to_read_only_library_and_preserves_detail_origin() {
        use liquid_protocol::{
            client::InspectionOutcome, inspection::InspectionRecord, library::RetiredRecord,
        };
        let actual = job("former-record.bin", JobState::Completed);
        let stale = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            jobs: vec![actual.clone()],
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, true);
        app.open_detail(actual.id, &stale);
        let receipt = RetiredRecord {
            id: actual.id,
            previous_revision: actual.revision,
            revision: actual.revision + 1,
            sequence: 31,
        };
        let view = ClientView {
            snapshot: stale.clone(),
            last_inspection: Some(InspectionOutcome {
                completed_command: 1,
                id: actual.id,
                result: Ok(InspectionRecord::Retired(receipt.clone())),
            }),
            ..ClientView::default()
        };
        app.reconcile_inspection(&view);
        assert!(matches!(app.mode, Mode::Library));
        assert!(app.selected(&stale).is_none());
        assert!(screen(&mut app, &stale, 120, 30).contains(&actual.id.to_string()));
        for code in [
            KeyCode::Char('o'),
            KeyCode::Char('f'),
            KeyCode::Char('d'),
            KeyCode::Char('x'),
            KeyCode::Enter,
        ] {
            assert!(matches!(app.handle(key(code), &stale), Effect::None));
        }
        app.handle(key(KeyCode::Esc), &stale);
        assert!(matches!(app.mode, Mode::Detail));
        app.reconcile_inspection(&view);
        assert!(matches!(app.mode, Mode::Detail));
        assert!(app.selected(&stale).is_none());
        assert!(screen(&mut app, &stale, 40, 14).contains("Record retired"));
        assert!(matches!(
            app.handle(key(KeyCode::Char('c')), &stale),
            Effect::None
        ));
        assert!(!matches!(app.mode, Mode::ConfirmCancel { .. }));
    }
    #[test]
    fn library_navigation_keeps_add_draft_and_settings_origin_without_recursive_modes() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        app.handle(key(KeyCode::Char('h')), &snapshot);
        assert!(matches!(&app.mode,Mode::Add(form)if form.url.value=="h"));
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Char('h')), &snapshot);
        assert!(matches!(&app.mode,Mode::Add(form)if form.destination.value=="h"));
        app.handle(key(KeyCode::Tab), &snapshot);
        let Mode::Add(form) = &app.mode else {
            panic!("add")
        };
        let original = (
            form.idempotency_key,
            form.url.value.clone(),
            form.destination.value.clone(),
            form.focus,
        );
        let Effect::Send(Command::ListLibrary { request_id, query }) =
            app.handle(key(KeyCode::Char('h')), &snapshot)
        else {
            panic!("library")
        };
        assert!(matches!(app.mode, Mode::Library));
        assert!(app.library_return.is_some());
        app.library.reconcile(
            Some(&liquid_protocol::client::LibraryOutcome {
                completed_command: 1,
                request_id,
                result: Ok(liquid_protocol::library::LibraryPage {
                    request_id,
                    query,
                    revision: 1,
                    total: 0,
                    entries: vec![],
                    offset: 0,
                    older: None,
                    newer: None,
                    retired_record: None,
                }),
            }),
            None,
            None,
        );
        assert!(screen(&mut app, &snapshot, 40, 14).contains("Library"));
        app.handle(key(KeyCode::Char(',')), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        assert!(!app.can_open_library());
        app.handle(key(KeyCode::Char('h')), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::Library));
        app.handle(key(KeyCode::Esc), &snapshot);
        let Mode::Add(form) = &app.mode else {
            panic!("restored add")
        };
        assert_eq!(
            (
                form.idempotency_key,
                form.url.value.clone(),
                form.destination.value.clone(),
                form.focus
            ),
            original
        );
        assert!(app.library_return.is_none());
        assert!(app.settings_return.is_none());
    }
    #[test]
    fn retired_add_acceptance_keeps_the_old_intention_until_explicit_prepare_new() {
        use liquid_protocol::library::{AddAcceptance, RetiredRecord};
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        let Mode::Add(form) = &mut app.mode else {
            panic!("add")
        };
        form.url = configuration::field("https://example.test/original".into());
        form.destination = configuration::field("original.bin".into());
        form.focus = 3;
        let old_key = form.idempotency_key;
        let Effect::Send(Command::Add {
            start_mode: StartMode::Held,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("held")
        };
        let receipt = RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 8,
            revision: 9,
            sequence: 32,
        };
        app.reconcile_add(Some(&AddOutcome {
            completed_command: 1,
            idempotency_key: old_key,
            result: Ok(AddAcceptance::Retired(receipt.clone())),
        }));
        assert!(app.selection.is_none());
        assert_eq!(app.retired_add, Some(receipt.clone()));
        assert!(app.pending_add.is_none());
        for event in [
            key(KeyCode::Enter),
            key(KeyCode::Char('s')),
            Event::Paste("new data\nhttps://example.test/second".into()),
        ] {
            assert!(matches!(app.handle(event, &snapshot), Effect::None));
        }
        assert!(
            matches!(&app.mode,Mode::Add(form)if form.idempotency_key==old_key&&form.url.value=="https://example.test/original"&&form.submitted.is_some())
        );
        let rendered = screen(&mut app, &snapshot, 40, 14);
        assert!(rendered.contains("acceptance was retired"));
        assert!(rendered.contains("n Prepare new download"));
        app.handle(key(KeyCode::Esc), &snapshot);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        assert_eq!(app.retired_add, Some(receipt));
        assert!(matches!(&app.mode,Mode::Add(form)if form.idempotency_key==old_key));
        assert!(matches!(
            app.handle(key(KeyCode::Char('n')), &snapshot),
            Effect::None
        ));
        assert!(app.retired_add.is_none());
        assert!(
            matches!(&app.mode,Mode::Add(form)if form.idempotency_key!=old_key&&form.submitted.is_none()&&form.url.value=="https://example.test/original"&&form.focus==2)
        );
        assert!(app.pending_add.is_none());
        assert!(app.selection.is_none());
    }
    #[test]
    fn browser_settings_reads_locally_and_returns_to_its_row_in_a_compact_terminal() {
        let snapshot = defaults_snapshot(true);
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char(',')), &snapshot);
        app.handle(key(KeyCode::End), &snapshot);
        assert!(screen(&mut app, &snapshot, 40, 14).contains("> Browser integration"));
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::ReadBrowserStatus
        ));
        let rendered = screen(&mut app, &snapshot, 40, 14);
        assert!(
            rendered.is_ascii() && rendered.contains("F5 Refresh") && rendered.contains("Esc Back")
        );
        assert!(matches!(
            app.handle(key(KeyCode::F(5)), &snapshot),
            Effect::ReadBrowserStatus
        ));
        assert!(screen(&mut app, &snapshot, 19, 8).contains("40"));
        assert!(matches!(
            app.handle(key(KeyCode::F(5)), &snapshot),
            Effect::None
        ));
        assert!(screen(&mut app, &snapshot, 80, 24).contains("Browser integration"));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        assert!(screen(&mut app, &snapshot, 40, 14).contains("> Browser integration"));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::Downloads));
    }
    #[test]
    fn settings_hub_returns_to_the_exact_add_draft_after_transfer_and_resources() {
        let mut snapshot = defaults_snapshot(true);
        let selected = job("selected.bin", JobState::Held);
        snapshot.jobs.push(selected.clone());
        let mut app = App::new(Language::En, true, true);
        app.selection = Some(selected.id);
        app.search = configuration::field("kept filter".into());
        app.detail_scroll = 9;
        app.handle(key(KeyCode::Char('a')), &snapshot);
        let Mode::Add(form) = &mut app.mode else {
            panic!("add")
        };
        form.url = configuration::field("https://example.test/a,b".into());
        form.destination = configuration::field("kept,name.bin".into());
        form.expected_sha256 = configuration::field("ab".repeat(32));
        form.focus = 3;
        let original = (
            form.url.value.clone(),
            form.destination.value.clone(),
            form.expected_sha256.value.clone(),
            form.queue.clone(),
            form.policy.clone(),
            form.idempotency_key,
        );
        app.handle(key(KeyCode::Char(',')), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        assert!(screen(&mut app, &snapshot, 40, 14).contains("Transfer defaults"));
        app.handle(key(KeyCode::Enter), &snapshot);
        assert!(matches!(app.mode, Mode::TransferSettings));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        app.handle(key(KeyCode::Down), &snapshot);
        app.handle(key(KeyCode::Down), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        let Mode::Settings(form) = &mut app.mode else {
            panic!("resources")
        };
        form.fields[0] = configuration::field("2".into());
        form.focus = 7;
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        app.handle(key(KeyCode::Enter), &snapshot);
        let Mode::Settings(form) = &app.mode else {
            panic!("resource draft")
        };
        assert_eq!(form.fields[0].value, "2");
        assert_eq!(form.focus, 7);
        app.handle(key(KeyCode::Esc), &snapshot);
        app.handle(key(KeyCode::Esc), &snapshot);
        let Mode::Add(form) = &app.mode else {
            panic!("add restored")
        };
        assert_eq!(
            (
                form.url.value.clone(),
                form.destination.value.clone(),
                form.expected_sha256.value.clone(),
                form.queue.clone(),
                form.policy.clone(),
                form.idempotency_key
            ),
            original
        );
        assert_eq!(form.focus, 3);
        assert_eq!(app.selection, Some(selected.id));
        assert_eq!(app.search.value, "kept filter");
        assert_eq!(app.detail_scroll, 9);
        assert!(app.settings_return.is_none());
        assert_eq!(app.issued_commands, 0);
    }
    #[test]
    fn commas_remain_literal_in_add_and_search_and_do_not_nest_the_hub() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        app.handle(key(KeyCode::Char(',')), &snapshot);
        assert!(matches!(&app.mode,Mode::Add(form) if form.url.value==","));
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Char(',')), &snapshot);
        assert!(matches!(&app.mode,Mode::Add(form) if form.destination.value==","));
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Char(',')), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        app.handle(key(KeyCode::Char(',')), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        assert!(matches!(app.settings_return.as_deref(),Some(Mode::Add(form)) if form.focus==2));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(
            matches!(&app.mode,Mode::Add(form) if form.focus==2&&form.url.value==","&&form.destination.value==",")
        );
        app.mode = Mode::Downloads;
        app.searching = true;
        app.search = configuration::field("needle".into());
        app.handle(key(KeyCode::Char(',')), &snapshot);
        assert!(matches!(app.mode, Mode::Downloads));
        assert_eq!(app.search.value, "needle,");
    }
    #[test]
    fn storage_usage_is_scrollable_at_both_sizes_without_editing_limits_or_comparison() {
        use liquid_protocol::storage::StorageUsage;
        let snapshot = Snapshot {
            storage: StorageUsage {
                revision: 7,
                job_json_bytes: 101,
                metadata_bytes: 202,
                ledger_bytes: 303,
                event_bytes: 404,
                job_anchors: 11,
                accepted_requests: 12,
                retired_jobs: 2,
                ledger_blocks: 13,
                ledger_generations: 3,
                events: 4,
            },
            ..queue_snapshot()
        };
        assert!(
            snapshot.jobs.is_empty(),
            "the accounting covers records outside the hot Snapshot"
        );
        for (width, height) in [(40, 14), (120, 30)] {
            let mut app = App::new(Language::En, true, true);
            app.open_settings();
            app.handle(key(KeyCode::Down), &snapshot);
            app.handle(key(KeyCode::Down), &snapshot);
            app.handle(key(KeyCode::Enter), &snapshot);
            let edited = ["2", "6", "3", "2", "8192", "4096"];
            let Mode::Settings(form) = &mut app.mode else {
                panic!("resource editor")
            };
            for (field, value) in form.fields.iter_mut().zip(edited) {
                *field = configuration::field(value.into());
            }
            for index in 0..6 {
                let Mode::Settings(form) = &mut app.mode else {
                    panic!("limits")
                };
                form.focus = index;
                let label = form.label(index, Language::En);
                let rendered = screen(&mut app, &snapshot, width, height);
                assert!(
                    rendered.contains(&label),
                    "field{index} remains reachable at{width}x{height}"
                );
            }
            let Mode::Settings(form) = &mut app.mode else {
                panic!("limits")
            };
            form.focus = 9;
            app.handle(key(KeyCode::Enter), &snapshot);
            app.handle(key(KeyCode::Down), &snapshot);
            app.handle(key(KeyCode::Down), &snapshot);
            app.handle(key(KeyCode::F(2)), &snapshot);
            let mut frames = String::new();
            for _ in 0..app.storage_observation.details(Language::En).len() + 2 {
                frames.push_str(&screen(&mut app, &snapshot, width, height));
                app.handle(key(KeyCode::Down), &snapshot);
            }
            for value in [
                "1010 B",
                "Job JSON: 101 B",
                "Other metadata: 202 B",
                "Ledger: 303 B",
                "Events: 404 B",
                "Retained jobs: 9 / 16384",
                "Anchors: 11 / 32768",
                "Accepted requests: 12 / 32768",
                "Retired jobs: 2",
                "Ledger blocks: 13",
                "Ledger generations: 3",
                "Event count: 4",
                "DB/WAL",
                "RSS",
                "enforced per pool",
                "Individual metadata limits",
                "HTTP URL: 8192 B",
                "Strong ETag: 8192 B",
                "Job JSON: 524288 B",
                "Execution base JSON: 393216 B",
                "Legacy private record: 8404992 B",
                "Transition growth: 16384 B",
                "Private page: 8404992 B",
                "Public Job DTO: 16384 B",
                "Diagnostic text: 512 B",
                "Diagnostic code: 64 B",
                "Metric reason: 256 B",
            ] {
                assert!(frames.contains(value), "{value} at{width}x{height}");
            }
            assert!(frames.is_ascii());
            app.handle(key(KeyCode::End), &snapshot);
            assert!(screen(&mut app, &snapshot, width, height).contains("Liquid does not delete"));
            app.handle(key(KeyCode::Home), &snapshot);
            assert!(screen(&mut app, &snapshot, width, height).contains("Current observation"));
            app.handle(Event::Paste("9999".into()), &snapshot);
            app.handle(key(KeyCode::Char('8')), &snapshot);
            app.handle(key(KeyCode::Esc), &snapshot);
            let Mode::Settings(form) = &app.mode else {
                panic!("same editor")
            };
            assert_eq!(form.focus, 9);
            assert_eq!(form.comparison_index, Some(2));
            assert_eq!(
                form.fields
                    .iter()
                    .map(|f| f.value.as_str())
                    .collect::<Vec<_>>(),
                edited
            );
            assert!(form.usage_scroll.is_none());
            app.handle(key(KeyCode::Esc), &snapshot);
            app.handle(key(KeyCode::Esc), &snapshot);
            assert!(matches!(app.mode, Mode::SettingsHome));
            app.handle(key(KeyCode::Enter), &snapshot);
            let Mode::Settings(form) = &app.mode else {
                panic!("restored draft")
            };
            assert_eq!(form.focus, 9);
            assert_eq!(
                form.fields
                    .iter()
                    .map(|f| f.value.as_str())
                    .collect::<Vec<_>>(),
                edited
            );
            assert_eq!(app.issued_commands, 0, "read pane sends no product command");
        }
    }

    #[test]
    fn quota_pane_keeps_both_drafts_and_reaches_four_fields_at_both_terminal_sizes() {
        for (width, height) in [(40, 14), (120, 30)] {
            let snapshot = queue_snapshot();
            let mut app = App::new(Language::En, true, true);
            screen(&mut app, &snapshot, width, height);
            app.open_resources(&snapshot);
            let Mode::Settings(form) = &mut app.mode else {
                panic!()
            };
            form.fields[0] = configuration::field("12".into());
            form.focus = 8;
            form.comparison_index = Some(2);
            app.handle(key(KeyCode::F(3)), &snapshot);
            for (index, label) in ["Job JSON (B)", "Metadata (B)", "Ledger (B)", "Events (B)"]
                .into_iter()
                .enumerate()
            {
                app.storage_quotas.as_mut().unwrap().focus = index;
                assert!(screen(&mut app, &snapshot, width, height).contains(label));
            }
            let editor = app.storage_quotas.as_mut().unwrap();
            editor.fields[0] = configuration::field("65536".into());
            editor.focus = 4;
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &snapshot),
                Effect::Send(Command::SetStorageQuotas {
                    expected_revision: 0,
                    ..
                })
            ));
            app.handle(key(KeyCode::F(3)), &snapshot);
            let Mode::Settings(form) = &app.mode else {
                panic!()
            };
            assert_eq!(form.fields[0].value, "12");
            assert_eq!(form.focus, 8);
            assert_eq!(form.comparison_index, Some(2));
            assert_eq!(form.pending_after, None);
            assert!(matches!(
                app.handle(key(KeyCode::Esc), &snapshot),
                Effect::None
            ));
            assert!(
                matches!(app.mode, Mode::Settings(_)),
                "another pending policy retains the resource owner"
            );
            app.handle(key(KeyCode::F(3)), &snapshot);
            app.handle(key(KeyCode::F(2)), &snapshot);
            assert!(matches!(&app.mode,Mode::Settings(form) if form.usage_scroll.is_some()));
            assert_eq!(app.storage_quotas.as_ref().unwrap().pending_after, Some(0));
            assert_eq!(
                app.storage_quotas.as_ref().unwrap().fields[0].value,
                "65536"
            );
        }
    }
    #[test]
    fn inspected_abbreviated_diagnostic_is_visible_and_does_not_change_job_identity_or_path() {
        use liquid_protocol::{client::InspectionOutcome, inspection::InspectionRecord};
        for (width, height) in [(40, 14), (120, 30)] {
            for abbreviated in [false, true] {
                let mut actual = job("retained-private-record.bin", JobState::Failed);
                actual.destination =
                    PathBuf::from("C:/retained/private/directory/unaltered-output.bin");
                let mut problem = liquid_protocol::Problem::new(
                    "http_failed",
                    "Public diagnostic message",
                    "Review the stored job before retrying",
                );
                problem.abbreviated = abbreviated;
                actual.problem = Some(problem);
                let mut app = App::new(Language::En, true, true);
                assert!(
                    matches!(app.open_detail(actual.id, &Snapshot::default()), Effect::Send(Command::Inspect { id }) if id == actual.id)
                );
                let view = ClientView {
                    connected: true,
                    last_inspection: Some(InspectionOutcome {
                        completed_command: 1,
                        id: actual.id,
                        result: Ok(InspectionRecord::Job(Box::new(actual.clone()))),
                    }),
                    ..Default::default()
                };
                app.reconcile_inspection(&view);
                let mut frames = String::new();
                for _ in 0..30 {
                    frames.push_str(&screen_view(&mut app, &view, width, height));
                    app.handle(key(KeyCode::Down), &view.snapshot);
                }
                assert!(frames.contains("Public diagnostic message"));
                assert!(frames.contains("Review the stored job before retrying"));
                assert_eq!(
                    frames.contains("Public diagnostic abbreviated"),
                    abbreviated
                );
                if abbreviated {
                    assert!(frames.contains("record retained."));
                }
                let retained = app.selected(&view.snapshot).unwrap();
                assert_eq!(retained.id, actual.id);
                assert_eq!(retained.name, actual.name);
                assert_eq!(retained.destination, actual.destination);
                assert_eq!(retained.problem, actual.problem);
            }
        }
    }
    #[test]
    fn storage_observation_distinguishes_initial_na_zero_invalid_and_last_known_offline() {
        use liquid_protocol::storage::StorageUsage;
        let mut view = ClientView::default();
        let mut app = App::new(Language::En, true, true);
        app.open_resources(&view.snapshot);
        app.handle(key(KeyCode::F(2)), &view.snapshot);
        let absent = screen_view(&mut app, &view, 80, 24);
        assert!(absent.contains("No observation"));
        assert!(absent.contains("Observed logical use: N/A"));
        assert!(!absent.contains("Job JSON: 0 B"));
        view.connected = true;
        let empty = screen_view(&mut app, &view, 80, 24);
        assert!(empty.contains("Current observation"));
        assert!(empty.contains("Observed logical use: 0 B"));
        view.snapshot.storage = StorageUsage {
            revision: 9,
            job_json_bytes: 123,
            job_anchors: 2,
            accepted_requests: 2,
            ..Default::default()
        };
        assert!(screen_view(&mut app, &view, 80, 24).contains("Observed logical use: 123 B"));
        view.connected = false;
        let offline = screen_view(&mut app, &view, 80, 24);
        assert!(offline.contains("Last observation; refresh"));
        assert!(offline.contains("Observed logical use: 123 B"));
        view.connected = true;
        view.snapshot.storage.job_json_bytes = u64::MAX;
        view.snapshot_error = Some("Invalid counters".into());
        let invalid = screen_view(&mut app, &view, 80, 24);
        assert!(invalid.contains("Invalid counters"));
        assert!(
            invalid.contains("Observed logical use: 123 B"),
            "a rejected poll retains the last valid observation"
        );
        assert!(!invalid.contains("Job JSON: 0 B"));
        let mut never = App::new(Language::En, true, true);
        never.open_resources(&view.snapshot);
        never.handle(key(KeyCode::F(2)), &view.snapshot);
        assert!(screen_view(&mut never, &view, 80, 24).contains("Observed logical use: N/A"));
    }
    #[test]
    fn storage_resources_retains_s1_on_connected_poll_error_until_s2_without_losing_editor_scope() {
        use liquid_protocol::{
            client::{AppliedLimits, LimitsOutcome},
            storage::StorageUsage,
        };
        for (width, height) in [(40, 14), (120, 30)] {
            for pending in [false, true] {
                let mut view = ClientView {
                    connected: true,
                    snapshot: Snapshot {
                        storage: StorageUsage {
                            revision: 1,
                            job_json_bytes: 101,
                            ..Default::default()
                        },
                        limits_revision: 3,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut app = App::new(Language::En, true, true);
                app.mode = Mode::Detail;
                app.open_resources(&view.snapshot);
                let edited = ["2", "6", "3", "2", "8192", "4096"];
                let Mode::Settings(form) = &mut app.mode else {
                    panic!("resources")
                };
                for (field, value) in form.fields.iter_mut().zip(edited) {
                    *field = configuration::field(value.into());
                }
                form.focus = if pending { 6 } else { 9 };
                app.issued_commands = 5;
                let requested = if pending {
                    let Effect::Send(Command::SetLimits {
                        limits,
                        expected_revision: 3,
                    }) = app.handle(key(KeyCode::Enter), &view.snapshot)
                    else {
                        panic!("apply")
                    };
                    app.issued_commands = 6;
                    Some(limits)
                } else {
                    app.handle(key(KeyCode::Enter), &view.snapshot);
                    app.handle(key(KeyCode::Down), &view.snapshot);
                    app.handle(key(KeyCode::Down), &view.snapshot);
                    None
                };
                app.handle(key(KeyCode::F(2)), &view.snapshot);
                let s1 = screen_view(&mut app, &view, width, height);
                assert!(s1.contains("Current observation"));
                assert!(s1.contains("Observed logical use: 101 B"));
                view.snapshot_error = Some("storage_poll_failed".into());
                let failed = screen_view(&mut app, &view, width, height);
                assert!(view.connected);
                assert!(failed.contains("Last observation; refresh"));
                assert!(failed.contains("Observed logical use: 101 B"));
                assert!(failed.contains("storage_poll_failed"));
                assert!(!failed.contains("Current observation"));
                let Mode::Settings(form) = &app.mode else {
                    panic!("same editor")
                };
                assert_eq!(
                    form.fields
                        .iter()
                        .map(|field| field.value.as_str())
                        .collect::<Vec<_>>(),
                    edited
                );
                assert_eq!(form.focus, if pending { 6 } else { 9 });
                assert_eq!(form.comparison_index, if pending { None } else { Some(2) });
                assert_eq!(form.pending_after, pending.then_some(5));
                assert!(form.usage_scroll.is_some());
                app.error = Some("editor_conflict".into());
                assert!(screen_view(&mut app, &view, width, height).contains("editor_conflict"));
                view.snapshot.storage = StorageUsage {
                    revision: 2,
                    job_json_bytes: 909,
                    metadata_bytes: 606,
                    ..Default::default()
                };
                view.snapshot_error = None;
                view.error = Some("unrelated_legacy_error".into());
                let s2_editor = screen_view(&mut app, &view, width, height);
                assert!(s2_editor.contains("editor_conflict"));
                assert_eq!(app.error.as_deref(), Some("editor_conflict"));
                app.error = None;
                let s2 = screen_view(&mut app, &view, width, height);
                assert!(s2.contains("Current observation"));
                assert!(s2.contains("Observed logical use: 1515 B"));
                assert!(!s2.contains("storage_poll_failed"));
                assert!(
                    !s2.contains("unrelated_legacy_error"),
                    "a current snapshot does not relabel another error as a failed observation"
                );
                let Mode::Settings(form) = &app.mode else {
                    panic!("same editor")
                };
                assert_eq!(
                    form.fields
                        .iter()
                        .map(|field| field.value.as_str())
                        .collect::<Vec<_>>(),
                    edited
                );
                assert_eq!(form.focus, if pending { 6 } else { 9 });
                assert_eq!(form.comparison_index, if pending { None } else { Some(2) });
                assert_eq!(form.pending_after, pending.then_some(5));
                if let Some(limits) = requested {
                    app.reconcile_limits(Some(&LimitsOutcome {
                        completed_command: 6,
                        expected_revision: 3,
                        result: Ok(AppliedLimits {
                            limits,
                            revision: 4,
                        }),
                    }));
                    assert!(
                        matches!(app.mode, Mode::Detail),
                        "only the exact limits ACK finishes its original owner while usage remains open"
                    );
                } else {
                    app.handle(key(KeyCode::Esc), &view.snapshot);
                    assert!(
                        matches!(&app.mode, Mode::Settings(form) if form.comparison_index == Some(2) && form.usage_scroll.is_none() && form.focus == 9)
                    );
                }
            }
        }
    }
    #[test]
    fn storage_pane_keeps_exact_limits_ack_owner_and_draft_until_matching_result() {
        use liquid_protocol::client::{AppliedLimits, LimitsOutcome};
        let snapshot = Snapshot {
            limits_revision: 3,
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, true);
        app.mode = Mode::Detail;
        app.open_resources(&snapshot);
        let Mode::Settings(form) = &mut app.mode else {
            panic!("limits")
        };
        form.fields[0] = configuration::field("2".into());
        form.focus = 6;
        let Effect::Send(Command::SetLimits {
            limits,
            expected_revision: 3,
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("apply")
        };
        app.issued_commands = 1;
        app.handle(key(KeyCode::F(2)), &snapshot);
        for (sequence, revision) in [(0, 3), (1, 2)] {
            app.reconcile_limits(Some(&LimitsOutcome {
                completed_command: sequence,
                expected_revision: revision,
                result: Ok(AppliedLimits {
                    limits: limits.clone(),
                    revision: 4,
                }),
            }));
            assert!(
                matches!(&app.mode, Mode::Settings(form) if form.pending_after == Some(0) && form.usage_scroll.is_some() && form.focus == 6)
            );
        }
        app.reconcile_limits(Some(&LimitsOutcome {
            completed_command: 1,
            expected_revision: 3,
            result: Err(ControlFailure::local("revision_conflict", false)),
        }));
        assert!(
            matches!(&app.mode, Mode::Settings(form) if form.pending_after.is_none() && form.usage_scroll.is_some() && form.fields[0].value == "2")
        );
        app.handle(key(KeyCode::Esc), &snapshot);
        assert_eq!(app.error.as_deref(), Some("revision_conflict"));
        let Effect::Send(Command::SetLimits {
            limits: repeated,
            expected_revision: 3,
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("repeat explicit apply")
        };
        assert_eq!(limits, repeated);
        app.handle(key(KeyCode::F(2)), &snapshot);
        app.reconcile_limits(Some(&LimitsOutcome {
            completed_command: 2,
            expected_revision: 3,
            result: Ok(AppliedLimits {
                limits,
                revision: 4,
            }),
        }));
        assert!(
            matches!(app.mode, Mode::Detail),
            "matching ACK is processed while the read pane is open"
        );
        assert!(app.resources_draft.is_none());
        assert!(app.resources_return.is_none());
    }
    #[test]
    fn resources_require_exact_typed_ack_and_refresh_preserves_all_six_fields() {
        use liquid_protocol::client::{AppliedLimits, LimitsOutcome};
        let mut snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            limits_revision: 3,
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, true);
        app.issued_commands = 5;
        app.mode = Mode::Detail;
        app.open_resources(&snapshot);
        let values = ["2", "6", "3", "2", "8192", "4096"];
        let Mode::Settings(form) = &mut app.mode else {
            panic!("resources")
        };
        for (field, value) in form.fields.iter_mut().zip(values) {
            *field = configuration::field(value.into());
        }
        form.focus = 6;
        let Effect::Send(Command::SetLimits {
            limits: requested,
            expected_revision: 3,
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("limits")
        };
        snapshot.limits_revision = 4;
        snapshot.limits.active_jobs = 7;
        app.reconcile_control(&ClientView {
            completed_commands: 50,
            command_error: Some("foreign command error".into()),
            ..ClientView::default()
        });
        screen(&mut app, &snapshot, 40, 14);
        assert!(matches!(&app.mode,Mode::Settings(form) if form.pending_after==Some(5)));
        for (sequence, revision) in [(5, 3), (7, 3), (6, 4)] {
            app.reconcile_limits(Some(&LimitsOutcome {
                completed_command: sequence,
                expected_revision: revision,
                result: Ok(AppliedLimits {
                    limits: requested.clone(),
                    revision: 4,
                }),
            }));
            assert!(matches!(&app.mode,Mode::Settings(form) if form.pending_after==Some(5)));
        }
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(&app.mode,Mode::Settings(form) if form.pending_after.is_some()));
        assert!(matches!(
            app.handle(
                Event::Key(crossterm::event::KeyEvent::new(
                    KeyCode::Char('c'),
                    KeyModifiers::CONTROL
                )),
                &snapshot
            ),
            Effect::Exit
        ));
        app.reconcile_limits(Some(&LimitsOutcome {
            completed_command: 6,
            expected_revision: 3,
            result: Err(ControlFailure::local("revision_conflict", false)),
        }));
        let Mode::Settings(form) = &mut app.mode else {
            panic!("draft")
        };
        assert!(form.pending_after.is_none());
        assert_eq!(
            form.fields
                .iter()
                .map(|f| f.value.as_str())
                .collect::<Vec<_>>(),
            values
        );
        form.focus = 7;
        assert!(screen(&mut app, &snapshot, 40, 14).contains("Editing r3; Observed r4"));
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        let Mode::Settings(form) = &mut app.mode else {
            panic!("refreshed")
        };
        assert!(matches!(
            form.target,
            settings::Target::Global { revision: 4 }
        ));
        assert_eq!(form.focus, 7);
        assert_eq!(
            form.fields
                .iter()
                .map(|f| f.value.as_str())
                .collect::<Vec<_>>(),
            values
        );
        form.focus = 6;
        app.issued_commands = 6;
        let Effect::Send(Command::SetLimits {
            limits,
            expected_revision: 4,
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("retry")
        };
        assert_eq!(limits, requested);
        app.reconcile_limits(Some(&LimitsOutcome {
            completed_command: 7,
            expected_revision: 4,
            result: Ok(AppliedLimits {
                limits: requested,
                revision: 5,
            }),
        }));
        assert!(matches!(app.mode, Mode::Detail));
        assert!(app.resources_return.is_none());
    }

    #[test]
    fn resource_rejection_changes_language_without_losing_problem_revision_or_six_fields() {
        let snapshot = Snapshot {
            limits_revision: 7,
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, false);
        let mut form = settings::Form::limits(&snapshot.limits, 7);
        form.fields[0].value = "2".into();
        form.pending_after = Some(5);
        let settings::Values::Limits(expected) = form.values().unwrap() else {
            panic!("limits")
        };
        let command = Command::SetLimits {
            limits: expected.clone(),
            expected_revision: 7,
        };
        let original = serde_json::to_string(&command).unwrap();
        app.mode = Mode::Settings(form);
        let mut problem = liquid_protocol::Problem::new(
            "revision_conflict",
            "raw English diagnostic",
            "raw recovery action",
        );
        problem.abbreviated = true;
        let failure = ControlFailure::from_problem(problem.clone(), false);
        app.reconcile_limits(Some(&liquid_protocol::client::LimitsOutcome {
            completed_command: 6,
            expected_revision: 7,
            result: Err(failure.clone()),
        }));
        assert_eq!(
            app.control_failure.as_ref().unwrap().problem.as_ref(),
            Some(&problem)
        );
        for (language, fragment) in [
            (Language::En, "Another client changed resources"),
            (Language::Es, "Otro cliente cambió los recursos"),
        ] {
            app.language = language;
            assert!(app.presented_error(None).unwrap().contains(fragment));
            let Mode::Settings(form) = &app.mode else {
                panic!("draft kept")
            };
            assert_eq!(form.pending_after, None);
            assert!(matches!(
                form.target,
                settings::Target::Global { revision: 7 }
            ));
            let settings::Values::Limits(values) = form.values().unwrap() else {
                panic!("limits")
            };
            assert_eq!(values, expected);
            assert_eq!(
                serde_json::to_string(&Command::SetLimits {
                    limits: values,
                    expected_revision: 7
                })
                .unwrap(),
                original
            );
        }
        assert_eq!(app.control_failure, Some(failure));
    }
    #[test]
    fn resources_reject_wrong_values_and_discard_only_reloads_the_observed_snapshot() {
        use liquid_protocol::client::{AppliedLimits, LimitsOutcome};
        let mut snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            limits_revision: 2,
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char(',')), &snapshot);
        app.handle(key(KeyCode::Down), &snapshot);
        app.handle(key(KeyCode::Down), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        let Mode::Settings(form) = &mut app.mode else {
            panic!("resources")
        };
        form.fields[0] = configuration::field("12".into());
        form.focus = 6;
        let Effect::Send(Command::SetLimits {
            limits: requested, ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("apply")
        };
        let mut foreign = requested;
        foreign.active_jobs = 13;
        app.reconcile_limits(Some(&LimitsOutcome {
            completed_command: 1,
            expected_revision: 2,
            result: Ok(AppliedLimits {
                limits: foreign,
                revision: 3,
            }),
        }));
        assert!(
            matches!(&app.mode,Mode::Settings(form) if form.pending_after.is_none()&&form.fields[0].value=="12")
        );
        assert!(app.error.is_some());
        app.issued_commands = 1;
        let Effect::Send(Command::SetLimits { limits, .. }) =
            app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("revision guard")
        };
        app.reconcile_limits(Some(&LimitsOutcome {
            completed_command: 2,
            expected_revision: 2,
            result: Ok(AppliedLimits {
                limits,
                revision: 4,
            }),
        }));
        assert!(
            matches!(&app.mode,Mode::Settings(form) if form.pending_after.is_none()&&form.fields[0].value=="12")
        );
        snapshot.limits_revision = 8;
        snapshot.limits.active_jobs = 5;
        let Mode::Settings(form) = &mut app.mode else {
            panic!("discard")
        };
        form.focus = 8;
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        let Mode::Settings(form) = &app.mode else {
            panic!("observed")
        };
        assert_eq!(form.focus, 0);
        assert_eq!(form.fields[0].value, "5");
        assert!(matches!(
            form.target,
            settings::Target::Global { revision: 8 }
        ));
        assert!(app.resources_return.is_some());
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::SettingsHome));
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::Downloads));
    }
    #[test]
    fn resources_compare_every_current_value_without_replacing_the_six_edited_fields() {
        let mut snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            limits_revision: 4,
            limits: liquid_protocol::GlobalLimits {
                active_jobs: 7,
                global_streams: 8,
                host_streams: 5,
                volume_writers: 3,
                global_bytes_per_second: Some(16384),
                host_bytes_per_second: Some(8192),
            },
            ..Snapshot::default()
        };
        for (width, height, ascii) in [(40, 14, true), (120, 30, false)] {
            let mut app = App::new(Language::En, true, ascii);
            app.open_resources(&snapshot);
            let edited = ["2", "6", "3", "2", "8192", "4096"];
            let current = ["7", "8", "5", "3", "16384", "8192"];
            let Mode::Settings(form) = &mut app.mode else {
                panic!("resources")
            };
            for (field, value) in form.fields.iter_mut().zip(edited) {
                *field = configuration::field(value.into());
            }
            form.target = settings::Target::Global { revision: 3 };
            form.focus = 9;
            let conflict = "revision_conflict: refresh the observed revision while keeping all six edited values";
            app.error = Some(conflict.into());
            let conflicted = screen(&mut app, &snapshot, width, height);
            assert!(conflicted.contains("revision_conflict"));
            assert!(conflicted.contains("> [ Compare current and edited ]"));
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &snapshot),
                Effect::None
            ));
            assert_eq!(app.error.as_deref(), Some(conflict));
            for (index, (observed, local)) in current.into_iter().zip(edited).enumerate() {
                let rendered = screen(&mut app, &snapshot, width, height);
                assert!(rendered.contains("Current and edited limits"));
                assert!(rendered.contains(&format!("Current: {observed}")));
                assert!(rendered.contains(&format!("Edited: {local}")));
                assert!(rendered.contains("Editing r3; Observed r4"));
                if ascii {
                    assert!(rendered.is_ascii());
                }
                assert!(
                    matches!(&app.mode,Mode::Settings(form) if form.comparison_index==Some(index))
                );
                assert!(matches!(
                    app.handle(key(KeyCode::Down), &snapshot),
                    Effect::None
                ));
            }
            app.handle(key(KeyCode::Home), &snapshot);
            snapshot.limits.active_jobs = 9;
            assert!(screen(&mut app, &snapshot, width, height).contains("Current: 9"));
            snapshot.limits.active_jobs = 7;
            assert!(matches!(
                app.handle(key(KeyCode::Esc), &snapshot),
                Effect::None
            ));
            assert_eq!(app.error.as_deref(), Some(conflict));
            let Mode::Settings(form) = &app.mode else {
                panic!("editor retained")
            };
            assert_eq!(form.focus, 9);
            assert!(form.comparison_index.is_none());
            assert_eq!(
                form.fields
                    .iter()
                    .map(|field| field.value.as_str())
                    .collect::<Vec<_>>(),
                edited
            );
            assert!(matches!(
                form.target,
                settings::Target::Global { revision: 3 }
            ));
            assert_eq!(app.issued_commands, 0);
        }
    }

    fn queue_snapshot() -> Snapshot {
        let queue = liquid_protocol::queues::Queue::general();
        Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: vec![liquid_protocol::queues::QueueSummary {
                resolved: None,
                queue,
                effective_policy: TransferPolicy {
                    mode: liquid_protocol::TransferMode::Sequential,
                    max_streams: 1,
                    bytes_per_second: None,
                },
                policy_origin: liquid_protocol::queues::OptionOrigin::Global,
                active: 0,
                waiting: 0,
                held: 0,
            }],
            ..Snapshot::default()
        }
    }
    pub(super) fn defaults_snapshot(directory: bool) -> Snapshot {
        let mut state = queue_snapshot();
        state.transfer_defaults.revision = 4;
        let summary = &mut state.queues[0];
        let policy = TransferPolicy {
            mode: liquid_protocol::TransferMode::Manual,
            max_streams: 2,
            bytes_per_second: Some(4096),
        };
        summary.effective_policy = policy.clone();
        summary.resolved = Some(liquid_protocol::options::ResolvedOptions {
            policy,
            origins: liquid_protocol::options::PolicyOrigins::uniform(
                liquid_protocol::queues::OptionOrigin::GlobalRevision { revision: 4 },
            ),
            directory: directory.then(std::env::temp_dir),
            directory_origin: liquid_protocol::queues::OptionOrigin::GlobalRevision { revision: 4 },
            stamp: liquid_protocol::options::ConfigurationStamp {
                global_revision: 4,
                queue: summary.queue.selection(),
                profile: None,
            },
        });
        state
    }
    #[test]
    fn normal_add_adopts_daemon_general_defaults_policy_directory_sources_and_stamp() {
        let state = defaults_snapshot(true);
        let mut app = App::new(Language::En, true, true);
        app.observe_queue_catalogue(&state, true);
        assert!(app.queue_catalogue_current);
        app.handle(key(KeyCode::Char('a')), &state);
        let Mode::Add(form) = &mut app.mode else {
            panic!("add")
        };
        let queue = form.queue.as_ref().unwrap();
        assert_eq!(
            queue.selection.queue_id,
            liquid_protocol::queues::GENERAL_QUEUE_ID
        );
        assert!(queue.inherit_policy && queue.inherit_directory);
        assert!(queue.fields.is_empty());
        assert_eq!(queue.stamp.as_ref().unwrap().global_revision, 4);
        assert_eq!(form.destination.value, "download.bin");
        assert_eq!(form.policy.max_streams, 2);
        assert_eq!(form.policy.bytes_per_second, Some(4096));
        app.handle(key(KeyCode::F(2)), &state);
        let rendered = screen(&mut app, &state, 40, 14);
        assert!(rendered.contains("Manual"));
        assert!(rendered.contains("Global r4"));
        app.handle(key(KeyCode::Esc), &state);
        let Mode::Add(form) = &mut app.mode else {
            panic!("add")
        };
        form.url = configuration::field("https://example.test/a".into());
        form.focus = 3;
        let Effect::Send(Command::AddToQueue {
            options,
            start_mode,
            ..
        }) = app.handle(key(KeyCode::Enter), &state)
        else {
            panic!("default queue add")
        };
        assert_eq!(start_mode, StartMode::Held);
        assert!(options.fields.unwrap().is_empty());
        assert_eq!(options.configuration_stamp.unwrap().global_revision, 4);
        assert!(
            matches!(options.destination,liquid_protocol::queues::QueueDestination::Inherited{name}if name=="download.bin")
        );
    }
    #[test]
    fn add_queue_baseline_requires_current_valid_observation_and_ascii_keeps_requested_language() {
        let state = defaults_snapshot(true);
        let mut app = App::new(Language::Es, true, true);
        assert_eq!(app.locale(), liquid_i18n::Locale::Es);
        assert_eq!(app.localized("\u{2068}café\u{2069}"), "caf?");
        app.observe_queue_catalogue(&state, false);
        app.handle(key(KeyCode::Char('a')), &state);
        screen(&mut app, &state, 40, 14);
        let Mode::Add(form) = &app.mode else {
            panic!("local add draft")
        };
        assert!(form.queue.is_none() && form.defaults_pending);
        let key = form.idempotency_key;
        app.observe_queue_catalogue(&state, true);
        screen(&mut app, &state, 40, 14);
        let Mode::Add(form) = &app.mode else {
            panic!("observed add draft")
        };
        let binding = form.queue.as_ref().unwrap().clone();
        assert_eq!(form.idempotency_key, key);
        assert_eq!(binding.stamp.as_ref().unwrap().global_revision, 4);
        let mut invalid = state.clone();
        invalid.queues.clear();
        app.observe_queue_catalogue(&invalid, true);
        assert!(!app.queue_catalogue_current);
        screen(&mut app, &invalid, 40, 14);
        let Mode::Add(form) = &app.mode else {
            panic!("retained add draft")
        };
        assert_eq!(form.idempotency_key, key);
        assert_eq!(form.queue.as_ref().unwrap().stamp, binding.stamp);
        assert_eq!(form.queue.as_ref().unwrap().selection, binding.selection);
    }
    #[test]
    fn late_defaults_initialize_only_clean_drafts_and_never_reinterpret_dirty_or_legacy() {
        let empty = Snapshot::default();
        let state = defaults_snapshot(true);
        let mut clean = App::new(Language::En, true, true);
        clean.handle(key(KeyCode::Char('a')), &empty);
        clean.observe_queue_catalogue(&state, true);
        assert!(clean.queue_catalogue_current);
        screen(&mut clean, &state, 40, 14);
        let Mode::Add(form) = &clean.mode else {
            panic!("add")
        };
        assert!(form.queue.is_some());
        let mut dirty = App::new(Language::En, true, true);
        dirty.handle(key(KeyCode::Char('a')), &empty);
        dirty.handle(key(KeyCode::Char('h')), &empty);
        dirty.observe_queue_catalogue(&state, true);
        assert!(dirty.queue_catalogue_current);
        screen(&mut dirty, &state, 40, 14);
        let Mode::Add(form) = &dirty.mode else {
            panic!("draft")
        };
        assert_eq!(form.url.value, "h");
        assert!(form.queue.is_none());
        assert_eq!(form.policy, TransferPolicy::default());
        let legacy_state = queue_snapshot();
        let form = AddForm::default();
        assert!(liquid_protocol::queues::configuration_snapshot_valid(
            &legacy_state
        ));
        let mut selector = queues::Selector::add(&form, &legacy_state, true);
        for _ in 0..6 {
            selector.handle(key(KeyCode::Tab), &legacy_state, 0);
        }
        let queues::SelectionAction::Add(mut legacy) =
            selector.handle(key(KeyCode::Enter), &legacy_state, 0)
        else {
            panic!("explicit legacy")
        };
        legacy.adopt_defaults(&state);
        assert!(legacy.queue.is_none());
        assert!(!legacy.defaults_pending);
    }
    #[test]
    fn default_add_keeps_old_stamp_and_edited_name_when_catalog_changes() {
        let state = defaults_snapshot(true);
        let mut form = AddForm::default();
        form.adopt_defaults(&state);
        form.destination = configuration::field("chosen.bin".into());
        let mut changed = state.clone();
        changed.transfer_defaults.revision = 5;
        let value = changed.queues[0].resolved.as_mut().unwrap();
        value.stamp.global_revision = 5;
        value.policy.max_streams = 8;
        value.directory = None;
        form.adopt_defaults(&changed);
        assert_eq!(form.destination.value, "chosen.bin");
        assert_eq!(form.policy.max_streams, 2);
        assert_eq!(
            form.queue
                .as_ref()
                .unwrap()
                .stamp
                .as_ref()
                .unwrap()
                .global_revision,
            4
        );
        let mut explicit = AddForm::default();
        explicit.adopt_defaults(&defaults_snapshot(false));
        assert!(explicit.queue.is_some());
        assert!(!explicit.queue.as_ref().unwrap().inherit_directory);
        assert!(explicit.destination.value.is_empty());
    }
    #[test]
    fn queue_section_and_add_selection_prepare_before_sending_the_same_held_intention() {
        let snapshot = queue_snapshot();
        let mut app = App::new(Language::En, true, true);
        app.observe_queue_catalogue(&snapshot, true);
        assert!(app.queue_catalogue_current);
        app.handle(key(KeyCode::Char('b')), &snapshot);
        assert!(matches!(app.mode, Mode::Queues));
        app.observe_queue_catalogue(&snapshot, true);
        assert!(screen(&mut app, &snapshot, 40, 14).contains("Queues"));
        app.handle(key(KeyCode::Esc), &snapshot);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        let Mode::Add(form) = &mut app.mode else {
            panic!("add")
        };
        form.url = Field {
            value: "http://127.0.0.1/asset".into(),
            cursor: 22,
        };
        form.destination = Field {
            value: "asset.bin".into(),
            cursor: 9,
        };
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::CONTROL)),
            &snapshot,
        );
        assert!(matches!(app.mode, Mode::QueueOptions(_)));
        assert!(app.pending_add.is_none());
        for _ in 0..3 {
            app.handle(key(KeyCode::Tab), &snapshot);
        }
        app.handle(key(KeyCode::Char(' ')), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        let Effect::Send(preview) = app.handle(key(KeyCode::Enter), &snapshot) else {
            panic!("preview only")
        };
        let Mode::QueueOptions(selector) = &mut app.mode else {
            panic!("selector waiting")
        };
        selector.reconcile_options(Some(&queues::test_preview(&preview, &snapshot, 1)));
        app.handle(key(KeyCode::Enter), &snapshot);
        let Mode::Add(form) = &mut app.mode else {
            panic!("return to add")
        };
        assert!(form.queue.as_ref().unwrap().inherit_directory);
        form.focus = 3;
        let expected_key = form.idempotency_key;
        let Effect::Send(Command::AddToQueue {
            start_mode,
            idempotency_key,
            options,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("queue add")
        };
        assert_eq!(start_mode, StartMode::Held);
        assert_eq!(idempotency_key, expected_key);
        assert!(options.policy_override.is_none());
        assert!(
            matches!(options.destination,liquid_protocol::queues::QueueDestination::Inherited{name}if name=="asset.bin")
        );
        assert_eq!(app.pending_add, Some((expected_key, 0)));
    }
    #[test]
    fn multiline_add_transfers_queue_and_custom_policy_to_reviewable_batch_without_a_single_add() {
        let snapshot = queue_snapshot();
        let mut app = App::new(Language::En, true, true);
        let selected = snapshot.queues[0].queue.selection();
        let form = AddForm {
            queue: Some(queues::AddQueue {
                resolved: None,
                fields: liquid_protocol::options::PolicyOverrides::from_policy(&TransferPolicy {
                    mode: liquid_protocol::TransferMode::Manual,
                    max_streams: 3,
                    bytes_per_second: None,
                }),
                stamp: Some(liquid_protocol::options::ConfigurationStamp {
                    global_revision: 1,
                    queue: selected,
                    profile: None,
                }),
                selection: selected,
                name: "General".into(),
                priority: liquid_protocol::queues::Priority::High,
                inherit_policy: false,
                inherit_directory: true,
            }),
            policy: TransferPolicy {
                mode: liquid_protocol::TransferMode::Manual,
                max_streams: 3,
                bytes_per_second: None,
            },
            destination: Field {
                value: "single.bin".into(),
                cursor: 10,
            },
            ..AddForm::default()
        };
        app.mode = Mode::Add(form);
        assert!(matches!(
            app.handle(
                Event::Paste("https://example.test/a\nhttps://example.test/b".into()),
                &snapshot
            ),
            Effect::None
        ));
        assert!(matches!(app.mode, Mode::Links));
        assert!(app.pending_add.is_none());
        for _ in 0..3 {
            app.handle(key(KeyCode::Tab), &snapshot);
        }
        let Effect::Send(Command::CreateBatchToQueue {
            directory,
            options,
            text,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("queued batch review")
        };
        assert_eq!(text.lines().count(), 2);
        assert!(matches!(
            directory,
            liquid_protocol::batch::BatchDirectory::Inherited
        ));
        assert_eq!(options.selection, selected);
        assert_eq!(options.priority, liquid_protocol::queues::Priority::High);
        let fields = options.fields.unwrap();
        assert!(options.policy_override.is_none());
        assert_eq!(
            fields.mode,
            liquid_protocol::options::Override::Set(liquid_protocol::TransferMode::Manual)
        );
        assert_eq!(
            fields.max_streams,
            liquid_protocol::options::Override::Set(3)
        );
    }
    #[test]
    fn completed_job_queue_selector_changes_only_membership_with_policy_kept() {
        let mut snapshot = queue_snapshot();
        let completed = job("completed.bin", JobState::Completed);
        let original_destination = completed.destination.clone();
        snapshot.jobs.push(completed.clone());
        let mut app = App::new(Language::En, true, true);
        app.observe_queue_catalogue(&snapshot, true);
        assert!(app.queue_catalogue_current);
        app.selection = Some(completed.id);
        app.handle(key(KeyCode::Char('v')), &snapshot);
        assert!(matches!(app.mode, Mode::QueueOptions(_)));
        for _ in 0..2 {
            app.handle(key(KeyCode::Tab), &snapshot);
        }
        app.handle(key(KeyCode::Char(' ')), &snapshot);
        for _ in 0..2 {
            app.handle(key(KeyCode::Tab), &snapshot);
        }
        let Effect::Send(Command::SetJobQueue {
            id,
            expected_revision,
            inherit_policy,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("metadata assignment")
        };
        assert_eq!(id, completed.id);
        assert_eq!(expected_revision, Some(completed.revision));
        assert!(!inherit_policy);
        assert_eq!(snapshot.jobs[0].destination, original_destination);
    }

    #[test]
    fn detail_backspace_returns_to_the_origin_and_keeps_text_editing_local() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, false, true);
        for code in [
            KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
        ] {
            app.mode = Mode::Detail;
            app.detail_return = Some(Box::new(Mode::Help));
            assert!(matches!(
                app.handle(Event::Key(code), &snapshot),
                Effect::None
            ));
            assert!(matches!(app.mode, Mode::Help));
            assert!(app.detail_return.is_none());
        }
        app.mode = Mode::Detail;
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::ALT)),
            &snapshot,
        );
        app.handle(Event::Paste("\u{7f}".into()), &snapshot);
        assert!(matches!(app.mode, Mode::Detail));
        app.mode = Mode::Downloads;
        app.handle(key(KeyCode::Char('/')), &snapshot);
        app.handle(key(KeyCode::Char('x')), &snapshot);
        app.handle(key(KeyCode::Backspace), &snapshot);
        assert!(app.searching && app.search.value.is_empty());
    }
    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }
    pub(super) fn job(name: &str, state: JobState) -> Job {
        Job {
            placement: Default::default(),
            policy: TransferPolicy::default(),
            metrics: Default::default(),
            mirror_origins: Vec::new(),
            expected_sha256: None,
            verification: liquid_protocol::Verification::NotRequested,
            durable_bytes: 0,
            resumable: false,
            id: Uuid::new_v4(),
            revision: 1,
            generation: 1,
            name: name.into(),
            source: "http://127.0.0.1".into(),
            destination: PathBuf::from("fixture.bin"),
            state,
            received: 128,
            total: None,
            local_sha256: None,
            problem: None,
        }
    }
    fn screen(app: &mut App, snapshot: &Snapshot, width: u16, height: u16) -> String {
        screen_view(
            app,
            &ClientView {
                connected: true,
                snapshot: snapshot.clone(),
                ..Default::default()
            },
            width,
            height,
        )
    }
    fn screen_view(app: &mut App, view: &ClientView, width: u16, height: u16) -> String {
        app.storage_observation.observe(view);
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                app.draw(
                    frame,
                    &view.snapshot,
                    view.connected,
                    if view.snapshot_current() {
                        None
                    } else {
                        view.observation_error()
                    },
                )
            })
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }
    #[test]
    fn loading_and_unavailable_catalogs_are_not_empty_download_lists() {
        let mut app = App::new(Language::En, true, false);
        app.profile = "test".into();
        let mut view = ClientView::default();
        for (width, height) in [(40, 14), (100, 28)] {
            let loading = screen_view(&mut app, &view, width, height);
            assert!(loading.contains("Loading downloads"), "{loading}");
            assert!(!loading.contains("0/0"));
            assert!(!loading.contains("Active: 0"));
        }
        let mut plain = App::new(Language::En, true, true);
        let loading = screen_view(&mut plain, &view, 100, 28);
        assert!(loading.contains("-/-"), "{loading}");
        view.snapshot_error = Some("service unavailable".into());
        let failed = screen_view(&mut app, &view, 100, 28);
        assert!(failed.contains("Downloads unavailable"), "{failed}");
        assert!(failed.contains("F5"));
        assert!(!failed.contains("Connecting..."));
        view.connected = true;
        let stale = screen_view(&mut app, &view, 100, 28);
        assert!(!stale.contains("Active: 0"));
        assert!(stale.contains("state outdated"));
    }

    fn complete_add(app: &mut App, key: Uuid, result: Result<Uuid, String>) {
        let (_, after) = app.pending_add.expect("no Add waiting for a result");
        app.issued_commands = after + 1;
        app.reconcile_add(Some(&AddOutcome {
            completed_command: app.issued_commands,
            idempotency_key: key,
            result: result
                .map(liquid_protocol::library::AddAcceptance::Job)
                .map_err(ControlFailure::transport),
        }));
    }

    #[test]
    fn localized_add_and_reference_keep_unicode_drafts_and_identical_machine_commands() {
        let snapshot = Snapshot::default();
        let nonce = Uuid::new_v4();
        let url = "https://example.test/niño/文件?key=qcpR";
        let destination = std::env::temp_dir().join("liquid-niño-文件-reference.bin");
        let destination_text = destination.to_string_lossy().into_owned();
        let hash = "AB".repeat(32);
        let mut commands = Vec::new();
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            let mut app = App::new(language, true, ascii);
            let mut form = AddForm {
                defaults_pending: false,
                idempotency_key: nonce,
                ..Default::default()
            };
            assert!(form.url.insert(url));
            assert!(form.destination.insert(&destination_text));
            app.mode = Mode::Add(form);
            for (width, height) in [(40, 14), (120, 30)] {
                let rendered = screen(&mut app, &snapshot, width, height);
                assert!(rendered.contains(&app.tr("forms-tui-destination-file")));
                assert!(rendered.contains(&app.tr("forms-tui-add-and-start")));
                assert!(rendered.contains(&app.tr("forms-tui-save-in-queue")));
                assert!(!rendered.contains("forms-tui-"));
                if ascii {
                    assert!(rendered.is_ascii());
                } else {
                    assert!(rendered.contains("Añadir e iniciar"));
                }
            }
            let Mode::Add(form) = &mut app.mode else {
                panic!("form retained after resize")
            };
            assert_eq!(form.url.value, url);
            assert_eq!(form.destination.value, destination_text);
            form.focus = 4;
            app.handle(key(KeyCode::Enter), &snapshot);
            for (width, height) in [(40, 14), (120, 30)] {
                let rendered = screen(&mut app, &snapshot, width, height);
                assert!(rendered.contains(&app.tr("forms-tui-apply-reference")));
                assert!(!rendered.contains("forms-tui-"));
                if ascii {
                    assert!(rendered.is_ascii());
                }
            }
            app.handle(Event::Paste(hash.clone()), &snapshot);
            app.handle(key(KeyCode::Tab), &snapshot);
            app.handle(key(KeyCode::Enter), &snapshot);
            let Mode::Add(form) = &app.mode else {
                panic!("reference returns to the same draft")
            };
            assert_eq!(form.url.value, url);
            assert_eq!(form.destination.value, destination_text);
            assert_eq!(form.expected_sha256.value, hash.to_ascii_lowercase());
            assert_eq!(form.idempotency_key, nonce);
            assert_eq!(form.focus, 2);
            app.handle(key(KeyCode::Tab), &snapshot);
            let Effect::Send(command) = app.handle(key(KeyCode::Enter), &snapshot) else {
                panic!("explicit Held submit")
            };
            assert!(
                matches!(&command, Command::Add { url: actual_url, destination: actual_destination,
                idempotency_key, expected_sha256: Some(actual_hash), start_mode: StartMode::Held, .. }
                if actual_url == url && actual_destination == &destination && idempotency_key == &nonce
                    && actual_hash == &hash.to_ascii_lowercase())
            );
            commands.push(serde_json::to_value(command).unwrap());
        }
        assert_eq!(
            commands[0], commands[1],
            "locale must not enter the control plane"
        );
    }

    #[test]
    fn localized_add_preserves_typed_failure_nonce_and_draft_without_snapshot_ack_or_auto_retry() {
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            let mut app = App::new(language, true, ascii);
            let mut form = AddForm {
                defaults_pending: false,
                focus: 3,
                ..Default::default()
            };
            form.url
                .insert("https://example.test/fixture?secret=original");
            form.destination.insert("typed-add.bin");
            let nonce = form.idempotency_key;
            let original_url = form.url.value.clone();
            let original_destination = form.destination.value.clone();
            app.mode = Mode::Add(form);
            app.issued_commands = 5;
            let snapshot = Snapshot::default();
            let Effect::Send(command) = app.handle(key(KeyCode::Enter), &snapshot) else {
                panic!("explicit Held intent")
            };
            let problem =
                liquid_protocol::Problem::new("invalid_state", "PUBLIC_REJECTION", "PUBLIC_ACTION");
            for (completed_command, idempotency_key) in [(5, nonce), (6, Uuid::new_v4())] {
                app.reconcile_add(Some(&AddOutcome {
                    completed_command,
                    idempotency_key,
                    result: Err(ControlFailure::from_problem(problem.clone(), false)),
                }));
                assert!(app.pending_add.is_some());
                assert!(app.control_failure.is_none());
            }
            let failure = ControlFailure::from_problem(problem.clone(), true);
            app.reconcile_add(Some(&AddOutcome {
                completed_command: 6,
                idempotency_key: nonce,
                result: Err(failure.clone()),
            }));
            assert_eq!(app.control_failure.as_ref().unwrap().problem, Some(problem));
            assert!(app.control_failure.as_ref().unwrap().indeterminate);
            assert_eq!(app.presented_error(None), Some(app.failure_text(&failure)));
            assert!(!app.presented_error(None).unwrap().contains("[downloads-"));
            let appeared = Snapshot {
                jobs: vec![job("typed-add.bin", JobState::Held)],
                ..Default::default()
            };
            app.reconcile_add(None);
            for (width, height) in [(40, 14), (120, 30)] {
                let rendered = screen(&mut app, &appeared, width, height);
                assert!(!rendered.contains("forms-tui-"));
            }
            assert!(
                matches!(&app.mode, Mode::Add(form) if form.idempotency_key == nonce
                && form.url.value == original_url && form.destination.value == original_destination
                && form.submitted.is_some())
            );
            assert!(
                app.selection.is_none(),
                "a matching-looking row is not an Add receipt"
            );
            assert!(!matches!(
                app.automatic_command(&connected_view()),
                Some(Command::Add { .. } | Command::AddToQueue { .. })
            ));
            let Effect::Send(retry) = app.handle(key(KeyCode::Enter), &appeared) else {
                panic!("only explicit retry may resend the exact intent")
            };
            assert_eq!(
                serde_json::to_value(command).unwrap(),
                serde_json::to_value(retry).unwrap()
            );
        }
    }

    #[test]
    fn localized_source_confirmations_keep_back_draft_and_exact_renew_or_replace_contract() {
        let mut actual = job("niño-文件-source.bin", JobState::Paused);
        actual.resumable = true;
        actual.received = 8192;
        actual.durable_bytes = 4096;
        actual.expected_sha256 = Some("ab".repeat(32));
        let snapshot = Snapshot {
            jobs: vec![actual.clone()],
            ..Default::default()
        };
        let url = "https://example.test/niño/文件?secret=qcpR";
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            for renew in [false, true] {
                let mut app = App::new(language, true, ascii);
                app.selection = Some(actual.id);
                let mut form = SourceForm::new(&actual);
                form.url.insert(url);
                form.focus = if renew { 2 } else { 1 };
                app.mode = Mode::ReplaceSource(form);
                app.handle(key(KeyCode::Enter), &snapshot);
                for (width, height) in [(40, 14), (120, 30)] {
                    let rendered = screen(&mut app, &snapshot, width, height);
                    let key = if renew {
                        "forms-tui-r-validate-and-resume"
                    } else {
                        "forms-tui-r-restart-with-this-link"
                    };
                    assert!(rendered.contains(&app.tr(key)), "{rendered}");
                    assert!(rendered.contains("4096"));
                    assert!(!rendered.contains("forms-tui-"));
                    if ascii {
                        assert!(rendered.is_ascii());
                    }
                }
                app.handle(key(KeyCode::Esc), &snapshot);
                let Mode::ReplaceSource(form) = &mut app.mode else {
                    panic!("back preserves source draft")
                };
                assert!(matches!(form.step, SourceStep::Edit));
                assert_eq!(form.id, actual.id);
                assert_eq!(form.revision, actual.revision);
                assert_eq!(form.url.value, url);
                assert_eq!(form.name, actual.name);
                assert_eq!(form.origin, actual.source);
                assert_eq!(form.durable, actual.durable_bytes);
                form.focus = if renew { 2 } else { 1 };
                app.handle(key(KeyCode::Enter), &snapshot);
                let Effect::Send(command) =
                    app.handle(key(KeyCode::Char(if renew { 'r' } else { 'R' })), &snapshot)
                else {
                    panic!("explicit contextual confirmation")
                };
                match command {
                    Command::RenewSource {
                        id,
                        new_url,
                        expected_revision,
                    } if renew => {
                        assert_eq!(
                            (id, new_url, expected_revision),
                            (actual.id, url.into(), Some(actual.revision))
                        );
                    }
                    Command::ReplaceSource {
                        id,
                        new_url,
                        expected_revision,
                    } if !renew => {
                        assert_eq!(
                            (id, new_url, expected_revision),
                            (actual.id, url.into(), Some(actual.revision))
                        );
                    }
                    _ => panic!("locale changed source operation"),
                }
                assert!(
                    matches!(&app.mode, Mode::ReplaceSource(form) if matches!(form.step, SourceStep::Waiting))
                );
                assert_eq!(snapshot.jobs[0].expected_sha256, actual.expected_sha256);
            }
        }
    }
    fn finish_accepted_inspection(app: &mut App, job: Job) {
        let after = app.issued_commands;
        assert!(matches!(app.mode, Mode::Detail));
        assert!(
            matches!(app.automatic_command(&connected_view()), Some(Command::Inspect { id }) if id == job.id)
        );
        assert!(app.detail.pending());
        let mut view = ClientView {
            connected: true,
            last_inspection: Some(liquid_protocol::client::InspectionOutcome {
                completed_command: after,
                id: job.id,
                result: Ok(liquid_protocol::inspection::InspectionRecord::Job(
                    Box::new(job.clone()),
                )),
            }),
            ..Default::default()
        };
        app.reconcile_inspection(&view);
        assert!(
            app.detail.pending(),
            "an earlier Inspect response cannot finish the newly emitted read"
        );
        app.issued_commands = after + 1;
        view.last_inspection.as_mut().unwrap().completed_command = app.issued_commands;
        app.reconcile_inspection(&view);
        assert!(!app.detail.pending());
        assert_eq!(app.detail.job(job.id).unwrap().id, job.id);
    }

    #[test]
    fn save_in_queue_is_visible_with_errors_and_start_is_contextual() {
        let empty = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char('a')), &empty);
        for (width, height) in [(80, 24), (40, 14)] {
            for error in [
                None,
                Some("invalid destination; correct the field".to_owned()),
            ] {
                app.error = error;
                let rendered = screen(&mut app, &empty, width, height);
                for label in [
                    "URL",
                    "Destination file",
                    "Add and start",
                    "Save in queue",
                    "Verify file",
                    "More options",
                ] {
                    assert!(rendered.contains(label), "{width}x{height} lost {label}");
                }
            }
        }
        let Mode::Add(form) = &mut app.mode else {
            panic!("add")
        };
        form.url.insert("http://127.0.0.1/held");
        form.destination.insert("held.bin");
        form.focus = 2;
        app.handle(key(KeyCode::Tab), &empty);
        let Effect::Send(Command::Add {
            start_mode,
            idempotency_key,
            ..
        }) = app.handle(key(KeyCode::Enter), &empty)
        else {
            panic!("held Add")
        };
        assert_eq!(start_mode, StartMode::Held);
        let id = Uuid::new_v4();
        complete_add(&mut app, idempotency_key, Ok(id));
        let mut held = job("held.bin", JobState::Held);
        held.id = id;
        held.generation = 0;
        held.received = 0;
        finish_accepted_inspection(&mut app, held.clone());
        let snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            jobs: vec![held.clone()],
            ..Snapshot::default()
        };
        let rendered = screen(&mut app, &snapshot, 40, 14);
        assert!(rendered.contains("Saved in queue"));
        assert!(rendered.contains("s Start"));
        assert!(rendered.contains("c Cancel"));
        for unavailable in ["p Pause", "r Resume", "R Restart", "u Change link"] {
            assert!(!rendered.contains(unavailable));
        }
        assert!(can_edit_policy(&held));
        assert!(!can_pause(&held));
        assert!(!can_resume(&held));
        assert!(!can_retry(&held));
        assert!(!snapshot.has_running_jobs());
        let mut cancelling = App::new(Language::En, true, true);
        cancelling.selection = Some(id);
        cancelling.handle(key(KeyCode::Char('c')), &snapshot);
        assert!(
            matches!(cancelling.handle(key(KeyCode::Char('c')), &snapshot), Effect::Send(Command::Cancel { id: actual, expected_revision: Some(1) }) if actual == id)
        );
        assert!(matches!(
            app.handle(key(KeyCode::Char('p')), &snapshot),
            Effect::None
        ));
        assert!(
            matches!(app.handle(key(KeyCode::Char('s')), &snapshot), Effect::Send(Command::Start { id: actual, expected_revision: Some(1) }) if actual == id)
        );
        held.expected_sha256 = Some("ab".repeat(32));
        assert!(can_edit_mirrors(&held));
    }

    #[test]
    fn add_result_correlates_key_and_sequence_even_when_uuid_repeats() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        let id = Uuid::new_v4();
        app.selection = Some(id);
        let mut form = AddForm::default();
        form.url.insert("https://example.test/file");
        form.destination.insert("held.bin");
        form.focus = 3;
        let pending_key = form.idempotency_key;
        app.mode = Mode::Add(form);
        app.issued_commands = 5;
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::Send(Command::Add {
                start_mode: StartMode::Held,
                ..
            })
        ));
        for (completed_command, idempotency_key) in [(5, pending_key), (6, Uuid::new_v4())] {
            app.reconcile_add(Some(&AddOutcome {
                completed_command,
                idempotency_key,
                result: Ok(liquid_protocol::library::AddAcceptance::Job(id)),
            }));
            assert!(app.pending_add.is_some());
            assert!(matches!(app.mode, Mode::Add(_)));
        }
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::Downloads));
        app.handle(key(KeyCode::Char('a')), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        complete_add(
            &mut app,
            pending_key,
            Err("connection ended before reply".into()),
        );
        let Mode::Add(form) = &app.mode else {
            panic!("draft lost")
        };
        assert_eq!(form.idempotency_key, pending_key);
        assert_eq!(form.focus, 3);
        assert!(
            matches!(app.handle(key(KeyCode::Enter), &snapshot), Effect::Send(Command::Add { idempotency_key, start_mode: StartMode::Held, .. }) if idempotency_key == pending_key)
        );
        complete_add(&mut app, pending_key, Ok(id));
        assert!(
            matches!(app.mode, Mode::Detail),
            "ACK of the same UUID closes Add and inspects that exact identity"
        );
        assert!(app.draft.is_none());
        assert_eq!(app.selection, Some(id));
        let query = app.catalog.query().clone();
        let page_ids = app.catalog.page().map(|page| {
            page.entries
                .iter()
                .map(|entry| entry.job.id)
                .collect::<Vec<_>>()
        });
        let mut accepted = job("held.bin", JobState::Held);
        accepted.id = id;
        finish_accepted_inspection(&mut app, accepted);
        assert_eq!(app.catalog.query(), &query);
        assert_eq!(
            app.catalog.page().map(|page| page
                .entries
                .iter()
                .map(|entry| entry.job.id)
                .collect::<Vec<_>>()),
            page_ids
        );
    }
    #[test]
    fn explicit_legacy_add_keeps_the_same_held_intention_on_unverifiable_replay() {
        let snapshot = defaults_snapshot(true);
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::CONTROL)),
            &snapshot,
        );
        for _ in 0..6 {
            app.handle(key(KeyCode::Tab), &snapshot);
        }
        app.handle(key(KeyCode::Enter), &snapshot);
        let Mode::Add(form) = &mut app.mode else {
            panic!("explicit legacy form")
        };
        assert!(form.queue.is_none());
        assert!(!form.defaults_pending);
        form.url = configuration::field("https://example.test/file?part=original".into());
        form.destination = configuration::field(
            std::env::temp_dir()
                .join("legacy-kept.bin")
                .to_string_lossy()
                .into_owned(),
        );
        form.focus = 3;
        let key_id = form.idempotency_key;
        let Effect::Send(original) = app.handle(key(KeyCode::Enter), &snapshot) else {
            panic!("legacy add")
        };
        assert!(
            matches!(original,Command::Add{start_mode:StartMode::Held,idempotency_key,..}if idempotency_key==key_id)
        );
        let existing = Uuid::new_v4();
        let problem = liquid_protocol::Problem::new(
            "legacy_replay_unverifiable",
            "The original legacy request could not be proved",
            &format!("Inspect {existing}; keep this key and do not start another request"),
        );
        app.reconcile_add(Some(&AddOutcome {
            completed_command: 1,
            idempotency_key: key_id,
            result: Err(ControlFailure::from_problem(problem, true)),
        }));
        let Mode::Add(form) = &app.mode else {
            panic!("draft retained")
        };
        assert_eq!(form.idempotency_key, key_id);
        assert!(form.queue.is_none());
        assert_eq!(form.focus, 3);
        assert!(form.submitted.is_some());
        assert!(app.error.as_ref().unwrap().contains(&existing.to_string()));
        assert!(app.pending_add.is_none());
        assert!(app.selection.is_none());
        app.handle(key(KeyCode::Esc), &snapshot);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        let Effect::Send(retry) = app.handle(key(KeyCode::Enter), &snapshot) else {
            panic!("same-key held retry")
        };
        assert_eq!(
            serde_json::to_value(retry).unwrap(),
            serde_json::to_value(original).unwrap()
        );
        assert_eq!(app.pending_add, Some((key_id, 0)));
    }

    #[test]
    fn changing_add_action_after_ambiguous_result_creates_new_intention() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        let mut form = AddForm::default();
        form.url.insert("https://example.test/file");
        form.destination.insert("held.bin");
        form.focus = 3;
        app.mode = Mode::Add(form);
        let Effect::Send(Command::Add {
            idempotency_key: held_key,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("held")
        };
        complete_add(&mut app, held_key, Err("reply lost".into()));
        app.handle(key(KeyCode::BackTab), &snapshot);
        let Effect::Send(Command::Add {
            idempotency_key: immediate_key,
            start_mode,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("immediate")
        };
        assert_eq!(start_mode, StartMode::Immediate);
        assert_ne!(held_key, immediate_key);
    }
    #[test]
    fn arabic_terminal_copy_does_not_rewrite_user_graphemes() {
        let app = App::new(Language::Ar, false, false);
        let label = app.state_text(&JobState::Transferring);
        assert_eq!(label.contains('\u{064d}'), !cfg!(windows));
        let filename = "ملفٍ.txt";
        assert_eq!(app.data(filename), filename);
        let mut field = Field::default();
        assert!(field.insert(filename));
        assert_eq!(field.value, filename);
    }

    #[test]
    fn each_locale_draws_the_download_header_and_keeps_the_file_name() {
        let mut snapshot = ClientView::default().snapshot;
        snapshot.jobs.push(job("mix-é.bin", JobState::Transferring));
        for (lang, heading) in Language::ALL.into_iter().zip([
            "Descargas",
            "Downloads",
            "Downloads",
            "Téléchargements",
            "Downloads",
            "Download",
            "ダウンロード",
            "다운로드",
            "下载",
            "التنزيلات",
        ]) {
            let mut app = App::new(lang, false, false);
            seed_catalog(&mut app, snapshot.jobs.clone());
            let rendered = screen(&mut app, &snapshot, 120, 28);
            // TestBackend reserves the following cell for each wide glyph.
            assert!(
                rendered.replace(' ', "").contains(heading),
                "{}: {rendered}",
                lang.tag()
            );
            assert!(rendered.contains("mix-é.bin"), "{}: {rendered}", lang.tag());
            assert!(matches!(
                app.handle(key(KeyCode::Char('a')), &snapshot),
                Effect::None
            ));
            assert!(matches!(app.mode, Mode::Add(_)));
            let form = screen(&mut app, &snapshot, 80, 24);
            assert!(
                form.replace(' ', "").contains(
                    &liquid_i18n::text(lang, "downloads-tui-add-download").replace(' ', "")
                ),
                "{}: {form}",
                lang.tag()
            );
        }
    }

    #[test]
    fn mixed_script_field_edits_move_over_complete_graphemes_and_preserve_bytes() {
        let press = |field: &mut Field, code| field.key(KeyEvent::new(code, KeyModifiers::NONE));
        let mut field = Field::default();
        assert!(field.insert("ملف-日本-e\u{301}👩🏽‍💻.bin"));
        for _ in 0..4 {
            press(&mut field, KeyCode::Left);
        }
        press(&mut field, KeyCode::Left);
        press(&mut field, KeyCode::Backspace);
        assert!(field.insert("و"));
        press(&mut field, KeyCode::Delete);
        assert_eq!(field.value, "ملف-日本-و.bin");
        press(&mut field, KeyCode::Home);
        for _ in 0..3 {
            press(&mut field, KeyCode::Right);
        }
        assert_eq!(&field.value[..field.cursor], "ملف");

        // Removing a separator between regional indicators forms one flag.
        let mut joined = Field::default();
        assert!(joined.insert("🇧-🇷"));
        press(&mut joined, KeyCode::Home);
        press(&mut joined, KeyCode::Right);
        press(&mut joined, KeyCode::Delete);
        assert_eq!(joined.value, "🇧🇷");
        assert_eq!(joined.cursor, joined.value.len());
        press(&mut joined, KeyCode::Backspace);
        assert!(joined.value.is_empty());
    }

    #[test]
    fn detail_end_and_resize_clamp_to_the_record_and_keep_exact_spacing() {
        let current = job("two  spaces.bin", JobState::Completed);
        let mut app = App::new(Language::En, true, true);
        app.selection = Some(current.id);
        app.mode = Mode::Detail;
        let snapshot = Snapshot {
            jobs: vec![current],
            ..Default::default()
        };
        assert!(screen(&mut app, &snapshot, 40, 14).contains("two  spaces.bin"));
        for (width, height) in [(40, 14), (80, 24), (120, 60)] {
            app.handle(key(KeyCode::End), &snapshot);
            let end = screen(&mut app, &snapshot, width, height);
            assert!(end.contains(&app.tr("downloads-tui-esc-back")), "{end}");
            let last = app.detail_scroll;
            app.handle(key(KeyCode::PageDown), &snapshot);
            assert_eq!(screen(&mut app, &snapshot, width, height), end);
            assert_eq!(app.detail_scroll, last);
            app.handle(key(KeyCode::Up), &snapshot);
            assert_eq!(app.detail_scroll, last.saturating_sub(1));
        }
        assert_eq!(app.detail_scroll, 0);
    }

    #[test]
    fn comfortable_downloads_pair_the_source_and_live_metrics_without_showing_the_link() {
        let mut active = job("plan.zip", JobState::Transferring);
        active.source = "https://www.dropbox.com/s/abc/plan.zip?key=private".to_owned();
        active.total = Some(256);
        active.metrics.useful_bytes_per_second = 4096;
        active.metrics.eta_seconds = Some(2);
        let mut snapshot = Snapshot {
            jobs: vec![active],
            ..Default::default()
        };
        let mut app = App::new(Language::En, false, false);
        app.theme = Theme::for_terminal(false, "xterm", "truecolor", false);
        seed_catalog(&mut app, snapshot.jobs.clone());
        for width in [65, 80, 100, 116, 144] {
            let output = screen(&mut app, &snapshot, width, 24);
            assert!(!output.contains("private"));
            assert!(output.contains("> plan.zip") && output.contains("50%"));
            assert!(
                output.contains("Dropbox") && output.contains("KiB/s"),
                "{output}"
            );
            assert_eq!(output.matches("~2 s").count(), 1, "{output}");
        }
        snapshot.appearance.compact = true;
        let output = screen(&mut app, &snapshot, 80, 24);
        assert!(!output.contains("Dropbox") && !output.contains("private"));
        assert!(
            output.contains("50%") && output.contains("~2 s"),
            "{output}"
        );
    }

    #[test]
    fn collection_shortcut_opens_review_without_submitting_or_replacing_the_add_draft() {
        let state = Snapshot::default();
        let mut app = App::new(Language::En, false, false);
        app.handle(key(KeyCode::Char('a')), &state);
        let source = "https://archive.org/details/xfetch";
        app.handle(Event::Paste(source.into()), &state);
        let Mode::Add(form) = &mut app.mode else {
            panic!()
        };
        form.destination.insert("saved.zip");
        let nonce = form.idempotency_key;
        assert!(screen(&mut app, &state, 40, 14).contains("Enter Resolve link · Collection"));
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &state),
            Effect::None
        ));
        assert!(matches!(app.tools.active_page(), Some(tools::Page::Fields)));
        let review = screen(&mut app, &state, 80, 24);
        assert!(
            review.contains("Collection") && review.contains(source),
            "{review}"
        );
        assert!(
            review.contains(&format!(
                "> {}: {source}",
                liquid_i18n::tool_label(Language::En, "tools-field-url")
            )),
            "{review}"
        );
        assert!(matches!(
            app.handle(key(KeyCode::Esc), &state),
            Effect::None
        ));
        assert!(!app.tools.open && app.pending_add.is_none());
        assert!(
            matches!(&app.mode, Mode::Add(form) if form.url.value == source
            && form.destination.value == "saved.zip" && form.focus == 0
            && form.idempotency_key == nonce && form.submitted.is_none())
        );
    }

    #[test]
    fn colored_add_keeps_hints_near_the_fields_and_returns_to_the_missing_value() {
        let state = Snapshot::default();
        let mut app = App::new(Language::Es, false, false);
        app.theme = Theme::for_terminal(false, "xterm", "truecolor", false);
        app.handle(key(KeyCode::Char('a')), &state);
        let empty = screen(&mut app, &state, 80, 24);
        assert!(empty.contains(&app.tr("forms-gui-link-hint")));
        assert!(matches!(&app.mode, Mode::Add(form) if form.url.value.is_empty()));
        for _ in 0..3 {
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &state),
                Effect::None
            ));
        }
        assert!(matches!(&app.mode, Mode::Add(form) if form.focus == 0));
        app.handle(
            Event::Paste("https://example.test/plan.zip?token=secret".into()),
            &state,
        );
        for _ in 0..3 {
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &state),
                Effect::None
            ));
        }
        assert!(matches!(&app.mode, Mode::Add(form) if form.focus == 1));
        let review = screen(&mut app, &state, 80, 24);
        assert!(!review.contains("secret"), "{review}");
        assert_eq!(review.matches("F3  Nombre  plan.zip").count(), 1);
        let field = review.find("> Guardar como").unwrap();
        let prompt = review.find("F3  Nombre  plan.zip").unwrap();
        let action = review.find("Añadir e iniciar").unwrap();
        assert!(field < prompt && prompt < action);
        app.handle(key(KeyCode::F(3)), &state);
        app.handle(key(KeyCode::Tab), &state);
        let ready = screen(&mut app, &state, 40, 14);
        assert!(ready.contains("› Añadir e iniciar") && ready.contains("Guardar en cola"));
        assert!(!ready.contains(&app.tr("forms-tui-provide-a-url-and-a-destination-file")));
        assert!(app.pending_add.is_none());
    }

    #[test]
    fn responsive_catalog_projects_real_payload_and_selected_metadata() {
        let mut active = job("transfer.bin", JobState::Transferring);
        active.received = 524_288;
        active.total = Some(1_048_576);
        active.durable_bytes = 0;
        active.metrics.useful_bytes_per_second = 262_144;
        active.metrics.eta_seconds = Some(2);
        let mut app = App::new(Language::En, true, true);
        app.profile = "work".into();
        let mut snapshot = Snapshot {
            jobs: vec![active],
            ..Default::default()
        };
        snapshot.catalog.active = 1;
        snapshot.catalog.total = 1;
        seed_catalog(&mut app, snapshot.jobs.clone());
        for (width, height) in [(40, 14), (60, 16), (80, 24), (120, 30)] {
            let output = screen(&mut app, &snapshot, width, height);
            assert!(output.contains("> transfer.bin"), "{output}");
            assert!(output.contains("Downloading"), "{output}");
            assert!(output.contains("50%"), "{output}");
            assert!(!output.contains("Completed"));
            assert!(output.is_ascii());
            if width >= 80 {
                assert!(
                    output.contains("work") && output.contains("1 active"),
                    "{output}"
                );
                assert!(output.contains("KiB/s"), "{output}");
                assert!(output.contains("~2 s"), "{output}");
            }
        }
        app.screen_reader = true;
        let output = screen(&mut app, &snapshot, 120, 30);
        assert!(output.contains("50%"));
        assert!(!output.contains("###"));
        assert_eq!(snapshot.jobs[0].durable_bytes, 0);
        for total in [Some(0), None] {
            let mut unknown = job("unknown.bin", JobState::Transferring);
            unknown.total = total;
            unknown.received = 0;
            snapshot.jobs = vec![unknown];
            let mut app = App::new(Language::En, false, false);
            seed_catalog(&mut app, snapshot.jobs.clone());
            let output = screen(&mut app, &snapshot, 80, 24);
            assert!(!output.contains("0%"), "{output}");
            assert!(!output.contains("~0 s"));
        }
    }

    #[test]
    fn compact_localized_hints_keep_navigation_and_complete_add_controls() {
        for lang in Language::ALL {
            let mut app = App::new(lang, true, false);
            let snapshot = Snapshot::default();
            let width = 40;
            let catalog = Rect::new(0, 0, width, 4);
            let form = Rect::new(0, 0, width, 2);
            let settings = app.settings_hints(width);
            let add = app.add_hints(form);
            assert!(
                settings.contains("Esc") && settings.contains('q'),
                "{lang:?} {settings}"
            );
            assert!(add.contains("Tab") && add.contains("F2"), "{lang:?} {add}");
            for hints in [settings, add] {
                assert!(
                    hints.lines().all(|line| chrome::columns(line) <= 40),
                    "{lang:?} {hints}"
                );
            }
            for state in [
                JobState::Completed,
                JobState::Transferring,
                JobState::Held,
                JobState::Paused,
            ] {
                let mut item = job("sample.bin", state);
                item.resumable = true;
                item.durable_bytes = 1024;
                item.received = 1024;
                let snapshot = Snapshot {
                    jobs: vec![item],
                    ..Default::default()
                };
                let mut app = App::new(lang, true, false);
                seed_catalog(&mut app, snapshot.jobs.clone());
                app.selection = Some(snapshot.jobs[0].id);
                let hints = app.dashboard_hints(&snapshot, catalog);
                assert!(
                    multiselect::wrapped(std::slice::from_ref(&hints), width).len() <= 4,
                    "{lang:?} {hints}"
                );
                let frame = screen(&mut app, &snapshot, width, 14);
                assert!(
                    frame.contains("sample.bin") && frame.contains('?') && frame.contains('q'),
                    "{lang:?} {frame}"
                );
            }
            app.handle(key(KeyCode::Char('a')), &snapshot);
            let frame = screen(&mut app, &snapshot, width, 14);
            assert!(frame.contains("F2"), "{lang:?} {frame}");
            if lang == Language::De {
                // screen() flattens all rows. Padding after the shortcut
                // distinguishes it from a clipped copy of the queue caption.
                assert!(frame.contains("] Strg+G  "), "{frame}");
                assert!(frame.contains("Strg+G Warteschlange"), "{frame}");
            }
        }
    }

    #[test]
    fn palette_can_locate_tool_by_protocol_name_without_invoking_it() {
        let snapshot = Snapshot::default();
        for lang in Language::ALL {
            let mut app = App::new(lang, true, false);
            app.handle(key(KeyCode::Char(':')), &snapshot);
            app.handle(Event::Paste("media formats".into()), &snapshot);
            let frame = screen(&mut app, &snapshot, 40, 14);
            assert!(frame.contains("liquid media formats"), "{lang:?} {frame}");
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &snapshot),
                Effect::None
            ));
            assert!(app.tools.open);
            assert!(app.overlay.is_none());
            let operations = screen(&mut app, &snapshot, 120, 30);
            let name = liquid_i18n::tool_label(lang, "tools-op-formats");
            assert!(
                operations
                    .replace(' ', "")
                    .contains(&format!(">{name}").replace(' ', "")),
                "{operations}"
            );
            assert_eq!(app.issued_commands, 0);
            assert!(app.pending_control.is_none());
        }
    }

    #[test]
    fn palette_guards_observed_revision_and_never_treats_paste_as_a_command() {
        let active = job("paused-via-palette.bin", JobState::Transferring);
        let mut snapshot = Snapshot {
            jobs: vec![active.clone()],
            ..Default::default()
        };
        let mut app = App::new(Language::En, true, true);
        seed_catalog(&mut app, snapshot.jobs.clone());
        let _ = screen(&mut app, &snapshot, 80, 24);
        let open = || Event::Key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL));
        assert!(matches!(app.handle(open(), &snapshot), Effect::None));
        app.handle(Event::Paste("pause\nq\nc".into()), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        assert!(app.overlay.is_some());
        app.handle(Event::Paste("pause".into()), &snapshot);
        snapshot.jobs[0].revision += 1;
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        assert!(app.overlay.is_none());
        assert!(app.pending_control.is_none());
        assert!(app.error.is_some());
        app.handle(key(KeyCode::Char(':')), &snapshot);
        app.handle(Event::Paste("pause".into()), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::Send(Command::Pause { id, expected_revision:Some(2) }) if id == active.id
        ));
        assert!(app.pending_control.is_some());
    }

    #[test]
    fn language_and_help_preserve_navigation_and_literal_editing_at_minimum_size() {
        let mut app = App::new(Language::En, true, false);
        let snapshot = Snapshot::default();
        app.handle(key(KeyCode::F(4)), &snapshot);
        app.handle(key(KeyCode::End), &snapshot);
        let frame = screen(&mut app, &snapshot, 40, 14);
        assert!(frame.contains("> العربية"), "{frame}");
        let _ = screen(&mut app, &snapshot, 20, 6);
        app.handle(key(KeyCode::Enter), &snapshot);
        assert_eq!(app.language, Language::En);
        let _ = screen(&mut app, &snapshot, 40, 14);
        app.handle(key(KeyCode::Home), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        assert_eq!(app.language, Language::Es);
        assert!(screen(&mut app, &snapshot, 40, 14).contains("Liquid / Descargas"));
        app.mode = Mode::Detail;
        app.detail_scroll = 4;
        app.handle(key(KeyCode::Char('?')), &snapshot);
        app.handle(key(KeyCode::End), &snapshot);
        let help = screen(&mut app, &snapshot, 40, 14);
        assert!(help.contains("Ctrl+C"), "{help}");
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, Mode::Detail));
        assert_eq!(app.detail_scroll, 4);
        app.handle(key(KeyCode::Char('/')), &snapshot);
        app.handle(key(KeyCode::Char(':')), &snapshot);
        app.handle(key(KeyCode::F(4)), &snapshot);
        assert!(app.overlay.is_none());
        assert_eq!(app.search.value, ":");
        app.handle(key(KeyCode::Esc), &snapshot);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        app.handle(key(KeyCode::Char(':')), &snapshot);
        assert!(matches!(&app.mode, Mode::Add(form) if form.url.value == ":"));
        assert!(app.overlay.is_none());
    }

    #[test]
    fn normal_and_small_terminals_keep_actions_visible() {
        let snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![job("fixture.bin", JobState::Transferring)],
        };
        let mut app = App::new(Language::En, true, true);
        seed_catalog(&mut app, snapshot.jobs.clone());
        let rendered = screen(&mut app, &snapshot, 80, 24);
        assert!(rendered.contains("fixture.bin"));
        assert!(rendered.contains("unknown"));
        assert!(rendered.contains("c Cancel"));
        let reduced = screen(&mut app, &snapshot, 20, 6);
        assert!(reduced.contains("Resize"));
        assert!(matches!(
            app.handle(key(KeyCode::Char('a')), &snapshot),
            Effect::None
        ));
        assert!(matches!(app.mode, Mode::Downloads));
    }
    #[test]
    fn undersized_terminal_blocks_hidden_quota_edits_and_apply_until_resize() {
        use liquid_protocol::storage::StorageQuotas;
        let mut snapshot = Snapshot::default();
        snapshot.storage_budget.revision = 7;
        let wanted = StorageQuotas {
            job_json_bytes: 131072,
            ..snapshot.storage_budget.quotas.clone()
        };
        let ctrl = |c| Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
        let assert_draft = |app: &App, focus, pending| {
            assert!(matches!(&app.mode, Mode::Settings(form) if form.quotas_open));
            let editor = app.storage_quotas.as_ref().unwrap();
            assert_eq!(editor.values().unwrap(), wanted);
            assert_eq!(editor.fields[0].cursor, "131072".len());
            assert_eq!(editor.focus, focus);
            assert_eq!(editor.revision, 7);
            assert_eq!(editor.pending_after, pending);
        };
        for (width, height) in [(39, 13), (39, 14), (40, 13)] {
            let mut app = App::new(Language::En, true, true);
            app.open_resources(&snapshot);
            assert!(!screen(&mut app, &snapshot, 40, 14).contains("Resize"));
            app.handle(key(KeyCode::F(3)), &snapshot);
            app.handle(ctrl('u'), &snapshot);
            app.handle(Event::Paste("131072".into()), &snapshot);
            assert_draft(&app, 0, None);

            assert!(screen(&mut app, &snapshot, width, height).contains("Resize"));
            for input in [
                Event::Paste("999".into()),
                ctrl('u'),
                key(KeyCode::Tab),
                key(KeyCode::F(3)),
                key(KeyCode::Esc),
            ] {
                assert!(matches!(app.handle(input, &snapshot), Effect::None));
            }
            assert_draft(&app, 0, None);
            // Closing here disconnects only this TUI; it is never a daemon command.
            for close in [key(KeyCode::Char('q')), ctrl('c')] {
                assert!(matches!(app.handle(close, &snapshot), Effect::Exit));
            }
            assert_draft(&app, 0, None);

            screen(&mut app, &snapshot, 40, 14);
            for _ in 0..4 {
                app.handle(key(KeyCode::Tab), &snapshot);
            }
            assert_draft(&app, 4, None); // Apply is focused.
            screen(&mut app, &snapshot, width, height);
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &snapshot),
                Effect::None
            ));
            assert_draft(&app, 4, None);
            screen(&mut app, &snapshot, 40, 14);
            assert!(matches!(app.handle(key(KeyCode::Enter), &snapshot),
                Effect::Send(Command::SetStorageQuotas { quotas, expected_revision: 7 }) if quotas == wanted));
            let pending = Some(app.issued_commands);
            assert_draft(&app, 4, pending);
            screen(&mut app, &snapshot, width, height);
            assert!(matches!(
                app.handle(key(KeyCode::F(3)), &snapshot),
                Effect::None
            ));
            assert_draft(&app, 4, pending);
            screen(&mut app, &snapshot, 40, 14);
            assert!(matches!(
                app.handle(key(KeyCode::Enter), &snapshot),
                Effect::None
            ));
            assert_draft(&app, 4, pending);
        }
    }
    #[test]
    fn form_treats_shortcuts_as_text_and_requires_submit_focus() {
        let mut app = App::new(Language::En, true, false);
        let snapshot = Snapshot::default();
        app.handle(key(KeyCode::Char('a')), &snapshot);
        app.handle(key(KeyCode::Char('q')), &snapshot);
        app.handle(key(KeyCode::Char('c')), &snapshot);
        app.handle(key(KeyCode::Char('p')), &snapshot);
        app.handle(key(KeyCode::Char('r')), &snapshot);
        app.handle(key(KeyCode::Char('R')), &snapshot);
        let Mode::Add(form) = &app.mode else {
            panic!("form closed by a shortcut");
        };
        assert_eq!(form.url.value, "qcprR");
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        let Mode::Add(form) = &app.mode else {
            panic!("form submitted prematurely");
        };
        assert_eq!(form.focus, 1);
    }
    #[test]
    fn suggested_filename_is_explicit_basename_only_and_never_overwrites_input() {
        let snapshot = Snapshot::default();
        for prefix in ["", "chosen/"] {
            let mut app = App::new(Language::En, true, false);
            let url = "https://example.test/path/my%20file.bin?key=private";
            app.handle(Event::Paste(url.into()), &snapshot);
            app.handle(key(KeyCode::Tab), &snapshot);
            if !prefix.is_empty() {
                app.handle(Event::Paste(prefix.into()), &snapshot);
            }
            let before = screen(&mut app, &snapshot, 40, 14);
            assert!(before.contains("F3  Name  my file.bin"), "{before}");
            assert!(matches!(&app.mode, Mode::Add(form) if form.destination.value == prefix));
            for _ in 0..2 {
                assert!(matches!(
                    app.handle(key(KeyCode::F(3)), &snapshot),
                    Effect::None
                ));
            }
            let Mode::Add(form) = &app.mode else {
                panic!("Add draft lost")
            };
            assert_eq!(form.destination.value, format!("{prefix}my file.bin"));
            assert_eq!(form.destination.cursor, form.destination.value.len());
            assert!(form.filename_suggestion().is_none());
            assert!(form.submitted.is_none());
            assert_eq!(form.url.value, url);
        }
    }

    #[test]
    fn empty_downloads_offer_paste_without_placeholder_filters_or_desktop_copy() {
        for language in [Language::Es, Language::En] {
            let mut app = App::new(language, true, false);
            let state = Snapshot::default();
            seed_catalog(&mut app, Vec::new());
            for (width, height) in [(40, 14), (80, 24)] {
                let welcome = screen(&mut app, &state, width, height);
                assert!(welcome.contains(&app.tr("downloads-tui-your-next-download-starts-here")));
                assert!(welcome.contains(&app.tr("downloads-tui-add-download")));
                assert!(!welcome.contains("0/0"));
                assert!(
                    !welcome.contains(&app.tr("downloads-tui-the-same-queue-is-available-on-the"))
                );
            }
            app.handle(key(KeyCode::Char('/')), &state);
            let search = screen(&mut app, &state, 40, 14);
            assert!(
                search.contains(&app.tr("downloads-tui-no-rows-in-this-scope")),
                "{search}"
            );
            assert!(search.contains("F5"));
        }
    }

    #[test]
    fn shared_link_can_replace_only_the_queue_placeholder_and_never_submits_on_paste() {
        let snapshot = defaults_snapshot(true);
        let url =
            "https://www.mediafire.com/file/abcdef/Manual%20de%20viaje.pdf/file?token=PRIVATE";
        let mut app = App::new(Language::Es, true, false);
        app.observe_queue_catalogue(&snapshot, true);
        assert!(matches!(
            app.handle(Event::Paste(url.into()), &snapshot),
            Effect::None
        ));
        app.handle(key(KeyCode::Tab), &snapshot);
        let review = screen(&mut app, &snapshot, 40, 14);
        assert!(!review.contains("PRIVATE"), "{review}");
        assert!(
            review.contains("F3  Nombre  Manual de viaje.pdf"),
            "{review}"
        );
        assert!(!review.contains("SHA-256"));
        assert!(review.contains("Verificar archivo") && review.contains("Más opciones"));
        assert!(matches!(
            app.handle(key(KeyCode::F(3)), &snapshot),
            Effect::None
        ));
        assert!(app.pending_add.is_none());
        app.handle(key(KeyCode::Tab), &snapshot);
        let Effect::Send(Command::AddToQueue {
            url: sent, options, ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("explicit submit")
        };
        assert_eq!(sent, url);
        assert!(
            matches!(options.destination, liquid_protocol::queues::QueueDestination::Inherited { name } if name == "Manual de viaje.pdf")
        );

        for replacement in [
            Event::Paste("download.bin".to_owned()),
            key(KeyCode::Char('x')),
        ] {
            let mut app = App::new(Language::En, true, true);
            app.observe_queue_catalogue(&snapshot, true);
            app.handle(Event::Paste(url.into()), &snapshot);
            app.handle(key(KeyCode::Tab), &snapshot);
            let expected = if matches!(replacement, Event::Paste(_)) {
                "download.bin"
            } else {
                "x"
            };
            app.handle(replacement, &snapshot);
            app.handle(key(KeyCode::F(3)), &snapshot);
            assert!(
                matches!(&app.mode, Mode::Add(form) if form.destination.value == expected && form.filename_suggestion().is_none())
            );
            assert!(app.pending_add.is_none());
        }
    }

    #[test]
    fn leaving_the_link_masks_mega_key_without_changing_the_draft_or_command() {
        let state = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        let url = "https://mega.nz/file/12345678#privateKEY";
        app.handle(Event::Paste(url.into()), &state);
        assert!(screen(&mut app, &state, 80, 24).contains("privateKEY"));
        app.handle(key(KeyCode::Tab), &state);
        let review = screen(&mut app, &state, 80, 24);
        assert!(!review.contains("privateKEY") && review.contains("F3 Name"));
        assert!(app.filename_lookup.is_none());
        app.handle(Event::Paste("manual.pdf".into()), &state);
        app.handle(key(KeyCode::Tab), &state);
        assert!(
            matches!(app.handle(key(KeyCode::Enter), &state), Effect::Send(Command::Add { url: sent, .. }) if sent == url)
        );
    }

    #[test]
    fn mega_filename_is_explicit_and_only_the_original_link_can_be_submitted() {
        use liquid_protocol::providers::{ProviderFamily, ProviderRequest};
        let state = defaults_snapshot(true);
        let mut app = App::new(Language::Es, true, false);
        app.observe_queue_catalogue(&state, true);
        let url = "https://mega.nz/file/12345678#privateKEY";
        app.handle(Event::Paste(url.into()), &state);
        assert!(matches!(
            app.handle(key(KeyCode::F(3)), &state),
            Effect::None
        ));
        app.handle(key(KeyCode::Tab), &state);
        let prompt = screen(&mut app, &state, 40, 14);
        assert!(prompt.contains("F3 Nombre") && !prompt.contains("privateKEY"));
        let Effect::LookupFilename(Command::Provider(ProviderRequest::Resolve { source })) =
            app.handle(key(KeyCode::F(3)), &state)
        else {
            panic!("expected an explicit name lookup")
        };
        assert!(source.family == ProviderFamily::Direct && source.account.is_none());
        assert_eq!(source.url, url);
        assert!(matches!(
            app.handle(key(KeyCode::F(3)), &state),
            Effect::None
        ));
        assert!(screen(&mut app, &state, 40, 14).contains("Buscando nombre"));
        app.finish_filename_lookup(Ok(filename_resolution(&["Viaje.pdf"])));
        assert!(app.filename_lookup.is_none() && app.pending_add.is_none());
        assert!(screen(&mut app, &state, 40, 14).contains("Viaje.pdf"));
        app.handle(key(KeyCode::Tab), &state);
        let Effect::Send(Command::AddToQueue {
            url: sent, options, ..
        }) = app.handle(key(KeyCode::Enter), &state)
        else {
            panic!("expected confirmation to submit")
        };
        assert_eq!(sent, url);
        assert!(
            matches!(options.destination, liquid_protocol::queues::QueueDestination::Inherited { name } if name == "Viaje.pdf")
        );
    }

    #[test]
    fn remote_filename_needs_f3_and_discards_replies_after_manual_edits() {
        use liquid_protocol::providers::{ProviderFamily, ProviderRequest};
        let state = Snapshot::default();
        for url in [
            "https://1drv.ms/x/c/id/secretPath?e=secretKey",
            "https://tenant.sharepoint.com/:b:/s/site/secretPath?e=secretKey",
            "https://1fichier.com/?secretKey",
        ] {
            for manual in [false, true] {
                let mut app = App::new(Language::En, true, true);
                for event in [Event::Paste(url.into()), key(KeyCode::Tab)] {
                    assert!(matches!(app.handle(event, &state), Effect::None));
                }
                assert!(app.filename_lookup.is_none());
                let before = screen(&mut app, &state, 80, 24);
                assert!(before.contains("F3 Name") && !before.contains("secret"));
                let Effect::LookupFilename(Command::Provider(ProviderRequest::Resolve { source })) =
                    app.handle(key(KeyCode::F(3)), &state)
                else {
                    panic!("expected a name lookup")
                };
                assert!(source.family == ProviderFamily::Direct && source.account.is_none());
                assert_eq!(source.url, url);
                if manual {
                    app.handle(Event::Paste("chosen.pdf".into()), &state);
                }
                app.finish_filename_lookup(Ok(filename_resolution(&["remote.pdf"])));
                let name = if manual { "chosen.pdf" } else { "remote.pdf" };
                assert!(matches!(&app.mode, Mode::Add(form)
                    if form.url.value == url && form.destination.value == name));
                assert!(matches!(
                    app.handle(key(KeyCode::F(3)), &state),
                    Effect::None
                ));
                assert!(app.filename_lookup.is_none() && app.pending_add.is_none());
                let after = screen(&mut app, &state, 40, 14);
                assert!(!after.contains("secret") && !after.contains("signed"));
            }
        }
    }

    fn filename_resolution(names: &[&str]) -> liquid_protocol::Reply {
        use liquid_protocol::providers::{ProviderBackend, ProviderReply, ResolvedItem};
        liquid_protocol::Reply::Provider(ProviderReply::Resolution {
            items: names
                .iter()
                .map(|name| ResolvedItem {
                    id: "fixture".into(),
                    name: (*name).into(),
                    url: "https://fixture.invalid/file?secret=signed".into(),
                    sha256: None,
                    bytes: None,
                    backend: ProviderBackend::NativeHttp,
                    expires_unix: None,
                })
                .collect(),
        })
    }

    #[test]
    fn late_or_unsafe_mega_names_never_edit_the_destination() {
        let state = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        let url = "https://mega.nz/file/12345678#privateKEY";
        app.handle(Event::Paste(url.into()), &state);
        app.handle(key(KeyCode::Tab), &state);
        let request = |app: &mut App| {
            assert!(matches!(
                app.handle(key(KeyCode::F(3)), &state),
                Effect::LookupFilename(_)
            ));
        };
        for response in [
            Ok(filename_resolution(&["../file"])),
            Ok(filename_resolution(&["one.pdf", "two.pdf"])),
            Err(url.into()),
        ] {
            request(&mut app);
            app.finish_filename_lookup(response);
            assert!(app.error.is_some());
            let visible = screen(&mut app, &state, 80, 24);
            assert!(!visible.contains("privateKEY") && !visible.contains("signed"));
            assert!(matches!(&app.mode, Mode::Add(form) if form.destination.value.is_empty()));
        }
        request(&mut app);
        app.handle(key(KeyCode::Esc), &state);
        app.handle(key(KeyCode::Char('a')), &state);
        app.finish_filename_lookup(Ok(filename_resolution(&["old.pdf"])));
        assert!(matches!(&app.mode, Mode::Add(form) if form.destination.value.is_empty()));
        request(&mut app);
        app.handle(Event::Paste("manual.pdf".into()), &state);
        app.finish_filename_lookup(Ok(filename_resolution(&["old.pdf"])));
        assert!(matches!(&app.mode, Mode::Add(form) if form.destination.value == "manual.pdf"));
        assert!(app.pending_add.is_none());
    }

    #[test]
    fn dashboard_paste_opens_review_without_executing_or_replacing_drafts() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, false);
        let url = "https://example.test/文件?literal=qcp";
        let paste = |app: &mut App, text: &str| {
            assert!(matches!(
                app.handle(Event::Paste(text.into()), &snapshot),
                Effect::None
            ));
            assert!(app.pending_add.is_none());
            assert_eq!(app.issued_commands, 0);
        };
        paste(&mut app, "q\nc\na");
        assert!(matches!(app.mode, Mode::Downloads));
        paste(&mut app, url);
        assert!(matches!(&app.mode, Mode::Add(form) if form.url.value == url && form.focus == 0));
        app.handle(key(KeyCode::Esc), &snapshot);
        let draft = app.draft.as_ref().unwrap().idempotency_key;
        paste(&mut app, "https://example.test/another");
        assert!(matches!(app.mode, Mode::Downloads));
        let kept = app.draft.as_ref().unwrap();
        assert_eq!(kept.idempotency_key, draft);
        assert_eq!(kept.url.value, url);
        seed_catalog(&mut app, Vec::new());
        let welcome = screen(&mut app, &snapshot, 80, 24);
        assert!(!welcome.contains(&app.tr("downloads-tui-press-a-to-enter-a-url-and")));
        assert!(welcome.contains(&app.tr("downloads-tui-add-download")));
        let mut app = App::new(Language::En, true, false);
        paste(&mut app, &format!("{url}\nq\nc"));
        assert!(matches!(app.mode, Mode::Links));
    }

    #[test]
    fn multiline_paste_never_runs_commands_or_adds_a_job() {
        let mut app = App::new(Language::En, true, false);
        let snapshot = Snapshot::default();
        app.handle(key(KeyCode::Char('a')), &snapshot);
        assert!(matches!(
            app.handle(
                Event::Paste("https://example.test/file\nq\nc".into()),
                &snapshot
            ),
            Effect::None
        ));
        assert!(
            matches!(app.mode, Mode::Links),
            "multiline input must open review, never submit Add"
        );
        assert!(app.draft.as_ref().unwrap().url.value.is_empty());
        assert!(app.error.is_none());
    }
    #[test]
    fn unicode_editing_preserves_valid_boundaries() {
        let mut field = Field::default();
        assert!(field.insert("aé界z"));
        field.key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
        field.key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
        assert_eq!(field.value, "aéz");
        field.key(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
        field.key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
        assert_eq!(field.value, "éz");
    }
    #[test]
    fn add_retry_preserves_identity_until_acknowledged_or_changed() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, false);
        let mut form = AddForm::default();
        form.url.insert("https://example.test/file");
        form.destination.insert("fixture.bin");
        form.focus = 2;
        app.mode = Mode::Add(form);
        let submit = |app: &mut App| {
            let Effect::Send(Command::Add {
                idempotency_key, ..
            }) = app.handle(key(KeyCode::Enter), &snapshot)
            else {
                panic!("expected Add");
            };
            idempotency_key
        };
        let first = submit(&mut app);
        assert!(
            matches!(app.handle(key(KeyCode::Enter), &snapshot), Effect::None),
            "one Add in flight"
        );
        complete_add(&mut app, first, Err("reply lost".into()));
        assert_eq!(submit(&mut app), first, "unknown response is a retry");
        let first_id = Uuid::new_v4();
        complete_add(&mut app, first, Ok(first_id));
        assert!(matches!(app.mode, Mode::Detail));
        assert_eq!(app.selection, Some(first_id));
        let mut accepted = job("fixture.bin", JobState::Queued);
        accepted.id = first_id;
        finish_accepted_inspection(&mut app, accepted);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        let Mode::Add(form) = &mut app.mode else {
            panic!("new form")
        };
        form.url.insert("https://example.test/file");
        form.destination.insert("fixture.bin");
        form.focus = 2;
        let second = submit(&mut app);
        assert_ne!(second, first, "ACK starts a new intent");
        complete_add(&mut app, second, Err("reply lost".into()));
        let Mode::Add(form) = &mut app.mode else {
            panic!("expected form");
        };
        form.destination.insert(".changed");
        let changed = submit(&mut app);
        assert_ne!(changed, second, "changed destination is a new intent");
        let changed_id = Uuid::new_v4();
        complete_add(&mut app, changed, Ok(changed_id));
        let mut changed_job = job("fixture.bin.changed", JobState::Queued);
        changed_job.id = changed_id;
        finish_accepted_inspection(&mut app, changed_job);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        let Mode::Add(form) = &app.mode else {
            panic!("expected form");
        };
        assert!(form.submitted.is_none());
        assert!(form.url.value.is_empty());
        assert_ne!(form.idempotency_key, second);
    }
    #[test]
    fn cancel_uses_stable_identity_and_observed_revision() {
        let selected = job("same-name.bin", JobState::Transferring);
        let mut snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![selected.clone(), job("same-name.bin", JobState::Queued)],
        };
        let mut app = App::new(Language::En, true, false);
        app.selection = Some(selected.id);
        snapshot.jobs.reverse();
        app.sync_selection(&snapshot);
        app.handle(key(KeyCode::Char('c')), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        app.handle(key(KeyCode::Char('c')), &snapshot);
        let Effect::Send(Command::Cancel {
            id,
            expected_revision,
        }) = app.handle(key(KeyCode::Char('c')), &snapshot)
        else {
            panic!("no cancel");
        };
        assert_eq!(id, selected.id);
        assert_eq!(expected_revision, Some(1));
    }
    #[test]
    fn form_and_details_render_at_eighty_by_twenty_four() {
        let snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![job("archivo.bin", JobState::Completed)],
        };
        let mut app = App::new(Language::En, true, true);
        app.mode = Mode::Add(AddForm::default());
        let form = screen(&mut app, &snapshot, 80, 24);
        assert!(form.contains("Destination file"));
        assert!(form.contains("Add and start"));
        app.mode = Mode::Detail;
        app.selection = Some(snapshot.jobs[0].id);
        assert!(screen(&mut app, &snapshot, 80, 24).contains("Completed"));
    }
    #[test]
    fn pause_waits_for_daemon_barrier_before_resume_is_available() {
        let mut snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![job("pause.bin", JobState::Transferring)],
        };
        let mut app = App::new(Language::En, true, true);
        seed_catalog(&mut app, snapshot.jobs.clone());
        screen(&mut app, &snapshot, 80, 24);
        let id = snapshot.jobs[0].id;
        let Effect::Send(command @ Command::Pause { .. }) =
            app.handle(key(KeyCode::Char('p')), &snapshot)
        else {
            panic!("pause");
        };
        assert!(
            matches!(command, Command::Pause { id: actual, expected_revision: Some(1) } if actual == id)
        );
        assert!(matches!(
            app.handle(key(KeyCode::Char('p')), &snapshot),
            Effect::None
        ));
        snapshot.jobs[0].state = JobState::Pausing;
        snapshot.jobs[0].revision = 2;
        snapshot.cursor = 2;
        let pause_sequence = app.issued_commands + 1;
        app.issued_commands = pause_sequence;
        let mut view = control_view(
            &command,
            pause_sequence,
            Reply::Job(snapshot.jobs[0].clone()),
        );
        view.snapshot = snapshot.clone();
        app.catalog.reconcile(&view);
        app.reconcile_inspection(&view);
        app.reconcile_control(&view);
        assert_eq!(
            app.pending_control.as_ref().unwrap().phase(),
            ControlPhase::AwaitingBarrier
        );
        for (width, height) in [(40, 14), (80, 24), (120, 30)] {
            let pending = screen(&mut app, &snapshot, width, height);
            assert!(pending.contains("Saving download progress"));
            assert!(pending.contains("Pausing"));
            assert!(!pending.contains("Paused"));
            assert!(!pending.contains("r Resume"));
        }
        assert!(matches!(
            app.handle(key(KeyCode::Char('r')), &snapshot),
            Effect::None
        ));
        snapshot.jobs[0].state = JobState::Paused;
        snapshot.jobs[0].revision = 3;
        snapshot.cursor = 3;
        snapshot.jobs[0].resumable = true;
        snapshot.jobs[0].durable_bytes = 128;
        app.error = None;
        // Even an advanced resident snapshot cannot prove the pause barrier.
        view.snapshot = snapshot.clone();
        app.catalog.reconcile(&view);
        app.reconcile_inspection(&view);
        app.reconcile_control(&view);
        assert!(app.pending_control.is_some());
        let resident_ahead = screen(&mut app, &snapshot, 80, 24);
        assert!(!resident_ahead.contains("r Resume"));
        assert!(!resident_ahead.contains("Paused"));
        assert_eq!(app.selected(&snapshot).unwrap().state, JobState::Pausing);
        let outcome = view.last_control.as_ref().unwrap();
        view.last_control_observation = Some(ControlObservation::from_reply(
            outcome,
            Ok(Reply::Job(snapshot.jobs[0].clone())),
            false,
        ));
        view.snapshot = Snapshot::default();
        app.catalog.reconcile(&view);
        app.reconcile_inspection(&view);
        app.reconcile_control(&view);
        assert!(app.pending_control.is_none());
        let cold_paused = Snapshot {
            jobs: Vec::new(),
            ..snapshot.clone()
        };
        let paused = screen(&mut app, &cold_paused, 80, 24);
        assert!(paused.contains("r Resume"));
        assert!(paused.contains("R Restart"));
        assert!(
            matches!(app.handle(key(KeyCode::Char('r')), &snapshot), Effect::Send(Command::Resume { id: actual, expected_revision: Some(3) }) if actual == id)
        );
    }
    #[test]
    fn restart_requires_named_confirmation_and_keeps_captured_identity() {
        let selected = job("old-partial.bin", JobState::Failed);
        let mut snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![selected.clone(), job("other.bin", JobState::Paused)],
        };
        let mut app = App::new(Language::En, true, true);
        seed_catalog(&mut app, snapshot.jobs.clone());
        screen(&mut app, &snapshot, 80, 24);
        assert!(matches!(
            app.handle(key(KeyCode::Char('r')), &snapshot),
            Effect::None
        ));
        assert!(
            app.error
                .as_deref()
                .unwrap()
                .contains("This download cannot resume. Press R to restart.")
        );
        app.handle(key(KeyCode::Char('R')), &snapshot);
        let confirmation = screen(&mut app, &snapshot, 40, 14);
        assert!(confirmation.contains("old-partial.bin"));
        assert!(confirmation.contains("previous partial file is kept"));
        assert!(confirmation.contains("R Confirm restart"));
        assert!(!confirmation.contains("r Resume"));
        assert!(!confirmation.contains("c Cancel"));
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        app.handle(key(KeyCode::Char('R')), &snapshot);
        snapshot.jobs.reverse();
        app.selection = Some(snapshot.jobs[0].id);
        let Effect::Send(Command::Retry {
            id,
            expected_revision,
        }) = app.handle(key(KeyCode::Char('R')), &snapshot)
        else {
            panic!("restart not sent");
        };
        assert_eq!(id, selected.id);
        assert_eq!(expected_revision, Some(selected.revision));
    }
    #[test]
    fn paused_details_distinguish_durable_bytes_and_candidate_capability() {
        let mut paused = job("paused.bin", JobState::Paused);
        paused.resumable = true;
        paused.received = 4096;
        paused.durable_bytes = 2048;
        let snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![paused],
        };
        let mut app = App::new(Language::En, true, true);
        seed_catalog(&mut app, snapshot.jobs.clone());
        let compact = screen(&mut app, &snapshot, 40, 14);
        assert!(compact.contains("r Resume"));
        assert!(compact.contains("R Restart"));
        assert!(compact.contains("c Cancel"));
        app.mode = Mode::Detail;
        let detail = screen(&mut app, &snapshot, 80, 24);
        assert!(detail.contains("Durable bytes: 2048 B"));
        assert!(detail.contains("Resume candidate"));
        assert!(matches!(
            app.handle(key(KeyCode::Char('q')), &snapshot),
            Effect::Exit
        ));
        app.mode = Mode::Downloads;
        app.handle(key(KeyCode::Char('c')), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::Char('c')), &snapshot),
            Effect::Send(Command::Cancel { .. })
        ));
    }
    #[test]
    fn reference_editor_keeps_form_and_shortcuts_literal_until_valid() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char('a')), &snapshot);
        let Mode::Add(form) = &mut app.mode else {
            panic!("expected form");
        };
        form.url.insert("https://example.test/file");
        form.destination.insert("reference.bin");
        form.focus = 4;
        let main = screen(&mut app, &snapshot, 40, 14);
        assert!(main.contains("Verify file"));
        assert!(main.contains("Add and start"));
        app.handle(key(KeyCode::Enter), &snapshot);
        let editor = screen(&mut app, &snapshot, 40, 14);
        assert!(editor.contains("Reference SHA-256"));
        assert!(editor.contains("Apply reference"));
        app.handle(Event::Paste("qcprR".into()), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        assert!(app.error.as_deref().unwrap().contains("64 hexadecimal"));
        let Mode::Add(form) = &mut app.mode else {
            panic!("reference error discarded form");
        };
        assert!(form.reference_open);
        assert_eq!(form.expected_sha256.value, "qcprR");
        assert_eq!(form.destination.value, "reference.bin");
        form.reference_focus = 0;
        form.expected_sha256 = Field::default();
        let hash = "AB".repeat(32);
        app.handle(Event::Paste(format!(" {hash} ")), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        let Effect::Send(Command::Add {
            expected_sha256, ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("valid form not sent");
        };
        assert_eq!(expected_sha256, Some(hash.to_lowercase()));
    }
    #[test]
    fn reference_changes_create_new_intention_but_normalized_retries_do_not() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        let mut form = AddForm::default();
        form.url.insert("https://example.test/file");
        form.destination.insert("reference.bin");
        form.expected_sha256.insert(&"AB".repeat(32));
        form.focus = 2;
        app.mode = Mode::Add(form);
        let submit = |app: &mut App| {
            let Effect::Send(Command::Add {
                idempotency_key, ..
            }) = app.handle(key(KeyCode::Enter), &snapshot)
            else {
                panic!("expected Add");
            };
            idempotency_key
        };
        let first = submit(&mut app);
        complete_add(&mut app, first, Err("reply lost".into()));
        let Mode::Add(form) = &mut app.mode else {
            panic!("expected form");
        };
        form.expected_sha256.value = "ab".repeat(32);
        assert_eq!(submit(&mut app), first);
        complete_add(&mut app, first, Err("reply lost again".into()));
        let Mode::Add(form) = &mut app.mode else {
            panic!("expected form");
        };
        form.expected_sha256.value = "cd".repeat(32);
        assert_ne!(submit(&mut app), first);
    }
    #[test]
    fn checksum_details_separate_reference_calculated_value_and_status() {
        let mut matched = job("verified.bin", JobState::Completed);
        matched.expected_sha256 = Some("a".repeat(64));
        matched.local_sha256 = Some("a".repeat(64));
        matched.verification = liquid_protocol::Verification::Matched;
        let snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![matched],
        };
        let mut app = App::new(Language::En, true, true);
        app.selection = Some(snapshot.jobs[0].id);
        app.mode = Mode::Detail;
        app.detail_scroll = 8;
        let detail = screen(&mut app, &snapshot, 80, 24);
        assert!(detail.contains("Calculated SHA-256"));
        assert!(detail.contains("Supplied reference SHA-256"));
        assert!(detail.contains("does not establish authenticity"));
        assert!(!detail.contains("no external verification"));
    }
    #[test]
    fn source_editor_requires_confirmation_and_preserves_draft_until_real_ack() {
        let snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![job("source.bin", JobState::Paused)],
        };
        let mut app = App::new(Language::En, true, true);
        app.selection = Some(snapshot.jobs[0].id);
        app.issued_commands = 5;
        app.handle(key(KeyCode::Char('u')), &snapshot);
        let editor = screen(&mut app, &snapshot, 40, 14);
        assert!(editor.contains("Review restart with link"));
        assert!(editor.contains("Current origin"));
        assert!(!editor.contains("Review validation and resume"));
        app.handle(Event::Paste("bad:qcpurR".into()), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        let confirmation = screen(&mut app, &snapshot, 40, 14);
        assert!(confirmation.contains("source.bin"));
        assert!(confirmation.contains("Restart with this link"));
        assert!(confirmation.contains("old partial file kept"));
        app.handle(key(KeyCode::Enter), &snapshot);
        assert!(
            matches!(&app.mode, Mode::ReplaceSource(form) if matches!(form.step, SourceStep::Edit))
        );
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        let Effect::Send(Command::ReplaceSource {
            id,
            new_url,
            expected_revision,
        }) = app.handle(key(KeyCode::Char('R')), &snapshot)
        else {
            panic!("no source command")
        };
        assert_eq!(id, snapshot.jobs[0].id);
        assert_eq!(new_url, "bad:qcpurR");
        assert_eq!(expected_revision, Some(snapshot.jobs[0].revision));
        let command = Command::ReplaceSource {
            id,
            new_url,
            expected_revision,
        };
        app.issued_commands += 1;
        app.reconcile_control(&ClientView {
            completed_commands: 100,
            command_error: Some("old error".into()),
            ..ClientView::default()
        });
        let mut foreign = command.clone();
        if let Command::ReplaceSource { new_url, .. } = &mut foreign {
            *new_url = "https://example.test/foreign?secret=other".into();
        }
        let mut accepted = snapshot.jobs[0].clone();
        accepted.state = JobState::Queued;
        accepted.revision += 1;
        app.reconcile_control(&control_view(&foreign, 6, Reply::Job(accepted.clone())));
        assert!(
            matches!(&app.mode, Mode::ReplaceSource(form) if matches!(form.step, SourceStep::Waiting))
        );
        assert!(matches!(
            app.handle(key(KeyCode::Char('R')), &snapshot),
            Effect::None
        ));
        app.reconcile_control(&rejected_control(&command, 6));
        assert!(
            matches!(&app.mode, Mode::ReplaceSource(form) if matches!(form.step, SourceStep::Edit) && form.url.value == "bad:qcpurR")
        );
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        let Effect::Send(command) = app.handle(key(KeyCode::Char('R')), &snapshot) else {
            panic!("retry source");
        };
        app.issued_commands += 1;
        app.reconcile_control(&rejected_control(&command, 7));
        assert!(
            matches!(&app.mode, Mode::ReplaceSource(form) if matches!(form.step, SourceStep::Edit))
        );
        let Mode::ReplaceSource(form) = &mut app.mode else {
            panic!("lost source form")
        };
        form.url = Field::default();
        form.url.insert("https://example.test/replacement");
        form.focus = 1;
        app.handle(key(KeyCode::Enter), &snapshot);
        let Effect::Send(command) = app.handle(key(KeyCode::Char('R')), &snapshot) else {
            panic!("replacement");
        };
        app.issued_commands += 1;
        app.reconcile_control(&control_view(&command, 8, Reply::Job(accepted)));
        assert!(matches!(app.mode, Mode::Detail));
        assert_eq!(app.selection, Some(id));
    }
    #[test]
    fn source_confirmation_rejects_changed_revision_without_discarding_url() {
        let mut snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![
                job("target.bin", JobState::Paused),
                job("other.bin", JobState::Failed),
            ],
        };
        let mut app = App::new(Language::En, true, true);
        let target = snapshot.jobs[0].id;
        app.selection = Some(target);
        app.handle(key(KeyCode::Char('u')), &snapshot);
        app.handle(Event::Paste("https://example.test/new".into()), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        snapshot.jobs[0].revision += 1;
        assert!(matches!(
            app.handle(key(KeyCode::Char('R')), &snapshot),
            Effect::None
        ));
        assert!(app.error.as_deref().unwrap().contains("job changed"));
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        app.selection = Some(snapshot.jobs[1].id);
        snapshot.jobs.reverse();
        assert!(
            matches!(app.handle(key(KeyCode::Char('R')), &snapshot), Effect::Send(Command::ReplaceSource { id, expected_revision: Some(2), .. }) if id == target)
        );
    }
    #[test]
    fn add_policy_editor_preserves_draft_and_changes_idempotency_identity() {
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, true);
        let mut draft = AddForm::default();
        draft.url.insert("https://example.test/file");
        draft.destination.insert("policy.bin");
        draft.expected_sha256.insert(&"ab".repeat(32));
        draft.focus = 2;
        app.mode = Mode::Add(draft);
        let Effect::Send(Command::Add {
            idempotency_key: first,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("add")
        };
        complete_add(&mut app, first, Err("reply lost".into()));
        let Mode::Add(draft) = &mut app.mode else {
            panic!("draft")
        };
        draft.focus = 5;
        app.handle(key(KeyCode::Enter), &snapshot);
        assert!(screen(&mut app, &snapshot, 40, 14).contains("[ Apply ]"));
        let Mode::Settings(form) = &mut app.mode else {
            panic!("settings")
        };
        form.fields[0] = Field {
            value: "manual".into(),
            cursor: 6,
        };
        form.fields[1] = Field {
            value: "64".into(),
            cursor: 2,
        };
        form.fields[2] = Field {
            value: "1024".into(),
            cursor: 4,
        };
        form.focus = form.fields.len();
        app.handle(key(KeyCode::Enter), &snapshot);
        let Effect::Send(Command::Add {
            idempotency_key: second,
            policy,
            expected_sha256,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("configured add")
        };
        assert_ne!(first, second);
        assert_eq!(policy.mode, liquid_protocol::TransferMode::Manual);
        assert_eq!(policy.max_streams, 64);
        assert_eq!(policy.bytes_per_second, Some(1024));
        assert_eq!(expected_sha256, Some("ab".repeat(32)));
    }
    #[test]
    fn global_settings_validate_without_losing_input_and_guard_the_revision() {
        let snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            limits_revision: 9,
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, true);
        app.handle(key(KeyCode::Char('g')), &snapshot);
        let Mode::Settings(form) = &mut app.mode else {
            panic!("global settings")
        };
        form.fields[0] = Field {
            value: "65".into(),
            cursor: 2,
        };
        form.focus = form.fields.len();
        assert!(matches!(
            app.handle(key(KeyCode::Enter), &snapshot),
            Effect::None
        ));
        assert!(screen(&mut app, &snapshot, 40, 14).contains("[ Apply ]"));
        let Mode::Settings(form) = &mut app.mode else {
            panic!("lost form")
        };
        assert_eq!(form.fields[0].value, "65");
        form.fields[0] = Field {
            value: "32".into(),
            cursor: 2,
        };
        form.fields[1] = Field {
            value: "32".into(),
            cursor: 2,
        };
        form.fields[3] = Field {
            value: "50".into(),
            cursor: 2,
        };
        let Effect::Send(Command::SetLimits {
            limits,
            expected_revision,
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("limits")
        };
        assert_eq!(expected_revision, 9);
        assert_eq!(limits.active_jobs, 32);
        assert_eq!(limits.global_streams, 32);
        assert_eq!(limits.volume_writers, 50);
        assert_eq!(limits.global_bytes_per_second, None);
        app.reconcile_limits(Some(&liquid_protocol::client::LimitsOutcome {
            completed_command: 1,
            expected_revision: 9,
            result: Err(ControlFailure::local("revision_conflict", false)),
        }));
        assert!(
            matches!(&app.mode, Mode::Settings(form) if form.pending_after.is_none() && form.fields[0].value == "32")
        );
    }
    #[test]
    fn global_settings_keep_every_field_and_apply_reachable_in_compact_terminals() {
        let snapshot = Snapshot::default();
        for (width, height) in [(80, 24), (40, 14)] {
            let mut app = App::new(Language::En, true, true);
            app.handle(key(KeyCode::Char('g')), &snapshot);
            for label in [
                "Active jobs",
                "Global streams",
                "Streams per host",
                "Writers per volume",
                "Global bytes/s",
                "Host bytes/s",
            ] {
                let rendered = screen(&mut app, &snapshot, width, height);
                assert!(
                    rendered.contains(&format!("> {label}")),
                    "{width}x{height}: {label}"
                );
                assert!(rendered.contains("[ Apply ]"));
                app.handle(key(KeyCode::Tab), &snapshot);
            }
            let Effect::Send(Command::SetLimits { limits, .. }) =
                app.handle(key(KeyCode::Enter), &snapshot)
            else {
                panic!("Apply must be reachable after all six fields")
            };
            assert_eq!(limits, liquid_protocol::GlobalLimits::default());
            assert_eq!(limits.active_jobs, 4);
        }
    }
    #[test]
    fn mirrors_are_contextual_bounded_and_require_a_supplied_reference() {
        let mut paused = job("mirrors.bin", JobState::Paused);
        let mut snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            jobs: vec![paused.clone()],
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, true);
        app.selection = Some(paused.id);
        app.handle(key(KeyCode::Char('m')), &snapshot);
        assert!(matches!(app.mode, Mode::Downloads));
        paused.expected_sha256 = Some("ab".repeat(32));
        snapshot.jobs[0] = paused;
        app.handle(key(KeyCode::Char('m')), &snapshot);
        app.handle(
            Event::Paste("https://example.test/q?token=fixture".into()),
            &snapshot,
        );
        assert!(screen(&mut app, &snapshot, 40, 14).contains("Apply list; empty clears"));
        let Mode::Settings(form) = &mut app.mode else {
            panic!("mirrors")
        };
        assert_eq!(form.fields.len(), 4);
        form.focus = 4;
        let Effect::Send(Command::SetMirrors {
            id,
            urls,
            expected_revision,
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("mirror command")
        };
        assert_eq!(id, snapshot.jobs[0].id);
        assert_eq!(expected_revision, Some(snapshot.jobs[0].revision));
        assert_eq!(urls, vec!["https://example.test/q?token=fixture"]);
    }
    #[test]
    fn renewed_source_is_a_separate_candidate_only_action() {
        let mut paused = job("renew.bin", JobState::Paused);
        paused.resumable = true;
        let snapshot = Snapshot {
            appearance: Default::default(),
            background: Default::default(),
            profile_control: Default::default(),
            schedule: Default::default(),
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            queues: Vec::new(),
            batches: Vec::new(),
            limits: Default::default(),
            limits_revision: 0,
            cursor: 1,
            jobs: vec![paused],
        };
        let mut app = App::new(Language::En, true, true);
        app.selection = Some(snapshot.jobs[0].id);
        app.handle(key(KeyCode::Char('u')), &snapshot);
        let editor = screen(&mut app, &snapshot, 40, 14);
        assert!(editor.contains("Review validation and resume"));
        app.handle(
            Event::Paste("https://example.test/renewed".into()),
            &snapshot,
        );
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        app.handle(key(KeyCode::Enter), &snapshot);
        let confirmation = screen(&mut app, &snapshot, 40, 14);
        assert!(confirmation.contains("Validate and resume"));
        assert!(confirmation.contains("Revalidate final resource"));
        assert!(matches!(
            app.handle(key(KeyCode::Char('R')), &snapshot),
            Effect::None
        ));
        assert!(
            matches!(app.handle(key(KeyCode::Char('r')), &snapshot), Effect::Send(Command::RenewSource { id, expected_revision: Some(1), .. }) if id == snapshot.jobs[0].id)
        );
    }

    #[test]
    fn local_file_import_keeps_download_controls_and_wire_sequence_independent() {
        let active = job("active.bin", JobState::Transferring);
        let id = active.id;
        let snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            transfer_defaults: Default::default(),
            transfer_profiles: vec![],
            jobs: vec![active],
            ..Snapshot::default()
        };
        let mut app = App::new(Language::En, true, true);
        app.issued_commands = 11;
        app.selection = Some(id);
        app.handle(key(KeyCode::Char('l')), &snapshot);
        app.handle(key(KeyCode::Char('f')), &snapshot);
        app.handle(Event::Paste("fixture-list.txt".into()), &snapshot);
        app.handle(key(KeyCode::Tab), &snapshot);
        let Effect::ImportFiles { request_id, paths } = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("local import effect")
        };
        assert_eq!(paths, vec![PathBuf::from("fixture-list.txt")]);
        assert_eq!(app.issued_commands, 11);
        assert!(matches!(
            app.handle(key(KeyCode::Char('d')), &snapshot),
            Effect::None
        ));
        assert!(matches!(app.mode, Mode::Downloads));
        assert!(
            matches!(app.handle(key(KeyCode::Char('p')), &snapshot), Effect::Send(Command::Pause { id: actual, expected_revision: Some(1) }) if actual == id)
        );
        app.links.reconcile_import(
            &liquid_protocol::client::FileImportOutcome {
                request_id,
                result: Ok(liquid_protocol::batch_input::ImportedLinks {
                    text: "https://example.test/imported?sig=%2F&b=1".into(),
                    files: 1,
                }),
            },
            Language::En,
        );
        assert!(
            matches!(app.mode, Mode::Downloads),
            "a local result does not steal navigation"
        );
        assert_eq!(
            app.issued_commands, 11,
            "only successful IPC sends advance the wire sequence"
        );
        app.handle(key(KeyCode::Char('l')), &snapshot);
        let rendered = screen(&mut app, &snapshot, 40, 14);
        assert!(rendered.contains("Create review"));
        assert!(rendered.contains("Import files"));
    }
    #[test]
    fn inspection_public_recovery_is_scrollable_without_job_at_both_sizes_and_keeps_scope() {
        use liquid_protocol::{Problem, client::InspectionOutcome};
        let id = Uuid::new_v4();
        let message = "m".repeat(512);
        let action = format!("{}FINAL_PUBLIC_ACTION", "a".repeat(493));
        assert_eq!(action.len(), 512);
        let mut problem = Problem::new("record_not_found", &message, &action);
        problem.abbreviated = true;
        let failure = ControlFailure::from_problem(problem, false);
        for (language, ascii) in [
            (Language::Es, false),
            (Language::En, true),
            (Language::Es, true),
        ] {
            for (width, height) in [(40, 14), (120, 30)] {
                let state = Snapshot::default();
                let mut app = App::new(language, true, ascii);
                assert!(
                    matches!(app.open_detail(id,&state),Effect::Send(Command::Inspect{id:actual}) if actual==id)
                );
                app.detail.apply(&InspectionOutcome {
                    id,
                    completed_command: 1,
                    result: Err(failure.clone()),
                });
                let mut visible = String::new();
                for _ in 0..100 {
                    visible.push_str(&screen(&mut app, &state, width, height));
                    assert!(matches!(
                        app.handle(key(KeyCode::Down), &state),
                        Effect::None
                    ));
                }
                // The512-byte token wraps across rows. Ignore layout whitespace
                // only when finding its ASCII tail; inspect raw cells below too.
                let reflowed: String = visible.split_whitespace().collect();
                assert!(
                    visible.contains("record_not_found")
                        && reflowed.contains("FINAL_PUBLIC_ACTION"),
                    "locale={language:?} ascii={ascii} {width}x{height}: complete recovery tail must remain reachable"
                );
                assert!(
                    !visible.contains('\u{fffd}')
                        && !visible
                            .chars()
                            .any(|c| matches!(c, '\u{2066}'..='\u{2069}'))
                );
                assert_eq!(app.selection, Some(id));
                assert_eq!(app.detail.failure(), Some(&failure));
                assert!(app.selected(&state).is_none());
            }
        }
    }
}
