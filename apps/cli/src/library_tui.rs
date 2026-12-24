//! Fifth terminal section: bounded daemon pages and explicit local actions.
use super::{Field, Theme};
use crate::{Language, safe_text};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use liquid_protocol::{
    Command, Uuid,
    client::{ArtifactOutcome, LibraryOutcome, RetirementOutcome},
    controls::ControlFailure,
    file_actions::FileActionWorker,
    library::{
        ArtifactTarget, FileAction, FileActionMode, FileActionStatus, LibraryEntry, LibraryFilter,
        LibraryPage, LibraryQuery, MAX_LIBRARY_SEARCH_BYTES,
    },
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Paragraph, Wrap},
};

fn tr(language: Language, key: &'static str) -> String {
    super::terminal_translation(language, key)
}
fn message(
    language: Language,
    key: &'static str,
    args: &[(&'static str, liquid_i18n::Arg<'_>)],
) -> String {
    liquid_i18n::format(crate::downloads::locale(language), key, args)
}
fn plain(value: &str, ascii: bool) -> String {
    value
        .chars()
        .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
        .map(|c| crate::tui::terminal_char(c, ascii))
        .collect()
}
fn data(value: &str, ascii: bool) -> String {
    plain(&safe_text(value), ascii)
}
#[derive(Clone, Debug)]
enum PresentationError {
    Local(&'static str),
    Failure(ControlFailure),
    Technical(String),
}
impl PresentationError {
    fn render(&self, language: Language) -> String {
        let locale = crate::downloads::locale(language);
        match self {
            Self::Local(key) => tr(language, key),
            Self::Failure(failure) => failure
                .problem
                .as_ref()
                .map(|problem| liquid_i18n::library_problem_detail(locale, problem))
                .unwrap_or_else(|| liquid_i18n::library_failure(locale, failure)),
            Self::Technical(detail) => message(
                language,
                "library-tui-technical",
                &[(
                    "detail",
                    liquid_i18n::Arg::Text(liquid_i18n::technical_detail(detail)),
                )],
            ),
        }
    }
}
impl From<String> for PresentationError {
    fn from(value: String) -> Self {
        Self::Technical(value)
    }
}
impl From<ControlFailure> for PresentationError {
    fn from(value: ControlFailure) -> Self {
        Self::Failure(value)
    }
}
impl From<liquid_protocol::Problem> for PresentationError {
    fn from(value: liquid_protocol::Problem) -> Self {
        Self::Failure(ControlFailure::from_problem(value, false))
    }
}
#[derive(Clone, Debug)]
enum Notice {
    Key(&'static str),
    Retired { id: Uuid, revision: u64 },
}
impl Notice {
    fn render(&self, language: Language) -> String {
        match self {
            Self::Key(key) => tr(language, key),
            Self::Retired { id, revision } => message(
                language,
                "library-tui-retired-notice",
                &[
                    ("id", liquid_i18n::Arg::Text(&id.to_string())),
                    ("revision", liquid_i18n::Arg::Text(&revision.to_string())),
                ],
            ),
        }
    }
}
#[allow(
    clippy::large_enum_variant,
    reason = "The control plane and single pending operation are bounded; avoid boxing each command"
)]
pub(super) enum Action {
    None,
    Send(Command),
    Back,
    Exit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    List,
    Receipt,
    Inspect,
    Retire,
    Local,
}
#[derive(Clone)]
struct PageMove {
    index: usize,
    selected_id: Option<Uuid>,
}
#[allow(
    clippy::large_enum_variant,
    reason = "One frozen bounded scope owns the command's identity while awaiting its exact acknowledgement"
)]
enum Pending {
    List {
        request_id: Uuid,
        after: u64,
        query: LibraryQuery,
        movement: PageMove,
    },
    Retire {
        entry: LibraryEntry,
        after: u64,
    },
    Target {
        entry: LibraryEntry,
        action: FileAction,
        after: u64,
    },
}
pub(super) struct Screen {
    contextual_receipt: Option<liquid_protocol::library::RetiredRecord>,
    page: Option<LibraryPage>,
    query: LibraryQuery,
    search: Field,
    searching: bool,
    index: usize,
    view: View,
    inspected: Option<LibraryEntry>,
    scroll: u16,
    pending: Option<Pending>,
    target: Option<ArtifactTarget>,
    action: FileAction,
    mode: FileActionMode,
    focus: usize,
    worker: Option<FileActionWorker>,
    local_pending: Option<(Uuid, ArtifactTarget, FileAction, FileActionMode)>,
    error: Option<PresentationError>,
    notice: Option<Notice>,
    diagnostic_scroll: Option<u16>,
    stale: bool,
}

impl Default for Screen {
    fn default() -> Self {
        Self {
            contextual_receipt: None,
            page: None,
            query: LibraryQuery::default(),
            search: Field::default(),
            searching: false,
            index: 0,
            view: View::List,
            inspected: None,
            scroll: 0,
            pending: None,
            target: None,
            action: FileAction::OpenFile,
            mode: FileActionMode::Dispatch,
            focus: 0,
            worker: None,
            local_pending: None,
            error: None,
            notice: None,
            diagnostic_scroll: None,
            stale: false,
        }
    }
}
impl Screen {
    pub fn show_receipt(&mut self, receipt: liquid_protocol::library::RetiredRecord) -> bool {
        if !receipt.matches(receipt.id, receipt.previous_revision)
            || self.local_pending.is_some()
            || matches!(
                self.pending,
                Some(Pending::Retire { .. } | Pending::Target { .. })
            )
        {
            return false;
        }
        let search = receipt.id.to_string();
        self.search = Field {
            cursor: search.len(),
            value: search.clone(),
        };
        self.query = LibraryQuery {
            filter: LibraryFilter::History,
            search,
            ..LibraryQuery::default()
        };
        self.contextual_receipt = Some(receipt);
        self.diagnostic_scroll = None;
        self.page = None;
        self.pending = None;
        self.inspected = None;
        self.target = None;
        self.index = 0;
        self.searching = false;
        self.scroll = 0;
        self.view = View::Receipt;
        self.stale = false;
        self.error = None;
        self.notice = None;
        true
    }
    pub fn can_navigate(&self) -> bool {
        !self.searching
            && self.diagnostic_scroll.is_none()
            && self.pending.is_none()
            && self.local_pending.is_none()
            && matches!(self.view, View::List | View::Receipt | View::Inspect)
    }
    pub fn enter(&mut self, issued: u64) -> Action {
        if self.page.is_none() && self.pending.is_none() {
            self.fetch(
                self.query.clone(),
                PageMove {
                    selected_id: self.selected().map(|entry| entry.job.id),
                    index: self.index,
                },
                issued,
            )
        } else {
            Action::None
        }
    }
    pub(super) fn selected(&self) -> Option<&LibraryEntry> {
        self.page.as_ref()?.entries.get(self.index)
    }
    fn fetch(&mut self, query: LibraryQuery, movement: PageMove, issued: u64) -> Action {
        let request_id = Uuid::new_v4();
        if let Err(error) = query.validate() {
            self.error = Some(error.into());
            return Action::None;
        }
        self.pending = Some(Pending::List {
            request_id,
            after: issued,
            query: query.clone(),
            movement,
        });
        self.error = None;
        Action::Send(Command::ListLibrary { request_id, query })
    }
    fn first(&mut self, issued: u64) -> Action {
        let mut query = self.query.clone();
        query.cursor = None;
        self.fetch(
            query,
            PageMove {
                index: self.index,
                selected_id: self.selected().map(|entry| entry.job.id),
            },
            issued,
        )
    }
    pub fn failed_send(&mut self, error: String) {
        self.pending = None;
        self.error = Some(error.into());
    }
    pub fn reconcile(
        &mut self,
        library: Option<&LibraryOutcome>,
        retirement: Option<&RetirementOutcome>,
        artifact: Option<&ArtifactOutcome>,
    ) {
        match self.pending.as_ref() {
            Some(Pending::List {
                request_id,
                after,
                query,
                movement,
            }) => {
                let Some(outcome) = library else {
                    return;
                };
                if outcome.request_id != *request_id
                    || after.checked_add(1) != Some(outcome.completed_command)
                {
                    return;
                }
                match &outcome.result {
                    Ok(page) if page.matches(*request_id, query) => {
                        self.contextual_receipt = None;
                        self.query = page.query.clone();
                        self.page = Some(page.clone());
                        self.index = movement
                            .selected_id
                            .and_then(|id| page.entries.iter().position(|entry| entry.job.id == id))
                            .unwrap_or(movement.index)
                            .min(page.entries.len().saturating_sub(1));
                        self.stale = false;
                        self.error = None;
                        self.notice = None;
                        if page.retired_record.is_some() {
                            self.view = View::Receipt;
                            self.inspected = None;
                            self.target = None;
                            self.scroll = 0;
                        } else if self.view == View::Receipt {
                            self.view = View::List;
                        }
                    }
                    Ok(_) => {
                        self.error = Some(PresentationError::Local("library-tui-page-mismatch"))
                    }
                    Err(error) => {
                        if error.code() == Some("library_cursor_stale") {
                            self.stale = true;
                        }
                        self.error = Some(error.clone().into());
                    }
                }
                self.pending = None;
            }
            Some(Pending::Retire { entry, after }) => {
                let Some(outcome) = retirement else {
                    return;
                };
                if outcome.id != entry.job.id
                    || outcome.expected_revision != entry.job.revision
                    || after.checked_add(1) != Some(outcome.completed_command)
                {
                    return;
                }
                match &outcome.result {
                    Ok(receipt) if receipt.matches(entry.job.id, entry.job.revision) => {
                        if let Some(page) = &mut self.page {
                            page.entries.retain(|row| row.job.id != receipt.id);
                            page.older = None;
                            page.newer = None;
                            self.index = self.index.min(page.entries.len().saturating_sub(1));
                        }
                        self.view = View::List;
                        self.inspected = None;
                        self.stale = true;
                        self.notice = Some(Notice::Retired {
                            id: receipt.id,
                            revision: receipt.revision,
                        });
                        self.error = None;
                    }
                    Ok(_) => {
                        self.error =
                            Some(PresentationError::Local("library-tui-retirement-mismatch"))
                    }
                    Err(error) => self.error = Some(error.clone().into()),
                }
                self.pending = None;
            }
            Some(Pending::Target {
                entry,
                action,
                after,
            }) => {
                let Some(outcome) = artifact else {
                    return;
                };
                if outcome.id != entry.job.id
                    || outcome.expected_revision != entry.job.revision
                    || after.checked_add(1) != Some(outcome.completed_command)
                {
                    return;
                }
                match &outcome.result {
                    Ok(target)
                        if target.id == entry.job.id && target.revision == entry.job.revision =>
                    {
                        self.target = Some(target.clone());
                        self.action = *action;
                        self.mode = FileActionMode::Dispatch;
                        self.focus = 0;
                        self.view = View::Local;
                        self.error = None;
                    }
                    Ok(_) => {
                        self.error = Some(PresentationError::Local("library-tui-target-mismatch"))
                    }
                    Err(error) => self.error = Some(error.clone().into()),
                }
                self.pending = None;
            }
            None => {}
        }
    }
    pub fn poll_local(&mut self) {
        let Some(worker) = &self.worker else {
            return;
        };
        if let Some(outcome) = worker.take_result() {
            let Some((request, target, action, mode)) = self.local_pending.as_ref() else {
                return;
            };
            if outcome.request_id != *request {
                return;
            }
            self.error = None;
            match outcome.result {
                Ok(result)
                    if result.request_id == *request
                        && result.id == target.id
                        && result.revision == target.revision
                        && result.action == *action
                        && result.mode == *mode
                        && result.status
                            == (if *mode == FileActionMode::Probe {
                                FileActionStatus::Validated
                            } else {
                                FileActionStatus::Submitted
                            })
                        && !result.content_verified =>
                {
                    self.notice = Some(Notice::Key(if *mode == FileActionMode::Probe {
                        "library-tui-probe-result"
                    } else {
                        "library-tui-dispatch-result"
                    }))
                }
                Ok(_) => self.error = Some(PresentationError::Local("library-tui-local-mismatch")),
                Err(error) => self.error = Some(error.into()),
            }
            self.local_pending = None;
        } else if worker
            .elapsed()
            .is_some_and(|elapsed| elapsed >= std::time::Duration::from_secs(10))
        {
            self.notice = Some(Notice::Key("library-tui-local-delayed"));
        }
    }
    fn request_target(&mut self, entry: LibraryEntry, action: FileAction, issued: u64) -> Action {
        if action != FileAction::OpenDirectory && !entry.can_open {
            self.error = Some(PresentationError::Local("library-tui-no-published-file"));
            return Action::None;
        }
        let command = Command::ArtifactTarget {
            id: entry.job.id,
            expected_revision: entry.job.revision,
        };
        self.inspected = Some(entry.clone());
        self.pending = Some(Pending::Target {
            entry,
            action,
            after: issued,
        });
        self.error = None;
        Action::Send(command)
    }
    pub fn handle(&mut self, event: Event, issued: u64) -> Action {
        if matches!(&event,Event::Key(key) if key.kind!=KeyEventKind::Release&&((key.code==KeyCode::Char('c')&&key.modifiers.contains(KeyModifiers::CONTROL))||(!self.searching&&key.code==KeyCode::Char('q')&&!key.modifiers.intersects(KeyModifiers::CONTROL|KeyModifiers::ALT))))
        {
            return Action::Exit;
        }
        if self.pending.is_some() || self.local_pending.is_some() {
            return Action::None;
        }
        if let Some(scroll) = &mut self.diagnostic_scroll {
            if let Event::Key(key) = event
                && key.kind != KeyEventKind::Release
            {
                match key.code {
                    KeyCode::Esc | KeyCode::Enter | KeyCode::Char('v') => {
                        self.diagnostic_scroll = None
                    }
                    KeyCode::Down | KeyCode::PageDown => *scroll = scroll.saturating_add(1),
                    KeyCode::Up | KeyCode::PageUp => *scroll = scroll.saturating_sub(1),
                    _ => {}
                }
            }
            return Action::None;
        }
        if !self.searching
            && self.error.is_some()
            && matches!(&event,Event::Key(key) if key.kind!=KeyEventKind::Release&&key.code==KeyCode::Char('v')&&key.modifiers.is_empty())
        {
            self.diagnostic_scroll = Some(0);
            return Action::None;
        }
        if let Event::Paste(value) = &event {
            if self.searching {
                let value = value.trim_end_matches(['\r', '\n']);
                if self.search.value.len().saturating_add(value.len()) > MAX_LIBRARY_SEARCH_BYTES
                    || value.chars().any(char::is_control)
                    || !self.search.insert(value)
                {
                    self.error = Some(PresentationError::Local("library-tui-search-limit"));
                }
            }
            return Action::None;
        }
        let Event::Key(key) = event else {
            return Action::None;
        };
        if key.kind == KeyEventKind::Release {
            return Action::None;
        }
        if self.searching {
            match key.code {
                KeyCode::Esc => self.searching = false,
                KeyCode::Enter => {
                    self.searching = false;
                    let mut query = self.query.clone();
                    query.search = self.search.value.clone();
                    query.cursor = None;
                    return self.fetch(
                        query,
                        PageMove {
                            index: 0,
                            selected_id: None,
                        },
                        issued,
                    );
                }
                _ => {
                    let old = self.search.clone();
                    self.search.key(key);
                    if self.search.value.len() > MAX_LIBRARY_SEARCH_BYTES
                        || self.search.value.chars().any(char::is_control)
                    {
                        self.search = old;
                        self.error = Some(PresentationError::Local("library-tui-search-limit"));
                    }
                }
            }
            return Action::None;
        }
        match self.view {
            View::Retire => match key.code {
                KeyCode::Esc | KeyCode::Enter => {
                    self.view = View::Inspect;
                    self.error = None;
                }
                KeyCode::Char('x') => {
                    if let Some(entry) = self.inspected.clone() {
                        let command = Command::RetireRecord {
                            id: entry.job.id,
                            expected_revision: entry.job.revision,
                        };
                        self.pending = Some(Pending::Retire {
                            entry,
                            after: issued,
                        });
                        self.error = None;
                        return Action::Send(command);
                    }
                }
                KeyCode::Down | KeyCode::PageDown => self.scroll = self.scroll.saturating_add(1),
                KeyCode::Up | KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(1),
                _ => {}
            },
            View::Local => match key.code {
                KeyCode::Up | KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Down | KeyCode::PageDown => {
                    self.scroll = self.scroll.saturating_add(1).min(1024)
                }
                KeyCode::Esc => {
                    self.view = View::Inspect;
                    self.error = None;
                }
                KeyCode::Tab => self.focus = (self.focus + 1) % 3,
                KeyCode::BackTab => self.focus = (self.focus + 2) % 3,
                KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') | KeyCode::Char('p')
                    if self.focus == 0 =>
                {
                    self.mode = if self.mode == FileActionMode::Dispatch {
                        FileActionMode::Probe
                    } else {
                        FileActionMode::Dispatch
                    }
                }
                KeyCode::Enter if self.focus == 0 => self.focus = 1,
                KeyCode::Enter if self.focus == 2 => {
                    self.view = View::Inspect;
                    self.error = None;
                }
                KeyCode::Enter => {
                    if self.worker.is_none() {
                        match FileActionWorker::spawn() {
                            Ok(worker) => self.worker = Some(worker),
                            Err(error) => {
                                self.error = Some(error.into());
                                return Action::None;
                            }
                        }
                    }
                    if let (Some(worker), Some(target)) = (&self.worker, &self.target) {
                        let request = Uuid::new_v4();
                        match worker.submit(request, target.clone(), self.action, self.mode) {
                            Ok(()) => {
                                self.local_pending =
                                    Some((request, target.clone(), self.action, self.mode));
                                self.error = None;
                                self.notice = None;
                            }
                            Err(error) => self.error = Some(error.into()),
                        }
                    }
                }
                _ => {}
            },
            View::List | View::Receipt | View::Inspect => match key.code {
                KeyCode::Esc if self.view == View::Inspect => {
                    self.view = View::List;
                    self.scroll = 0;
                    self.error = None;
                }
                KeyCode::Esc => return Action::Back,
                KeyCode::Char('q') => return Action::Exit,
                KeyCode::Char('/') if matches!(self.view, View::List | View::Receipt) => {
                    self.searching = true;
                    self.scroll = 0;
                }
                KeyCode::Char('t') if matches!(self.view, View::List | View::Receipt) => {
                    let mut query = self.query.clone();
                    query.filter = if self.query.filter == LibraryFilter::Completed {
                        LibraryFilter::History
                    } else {
                        LibraryFilter::Completed
                    };
                    query.cursor = None;
                    return self.fetch(
                        query,
                        PageMove {
                            index: 0,
                            selected_id: None,
                        },
                        issued,
                    );
                }
                KeyCode::Char('r') => {
                    if self.view != View::Receipt {
                        self.view = View::List;
                    }
                    return self.first(issued);
                }
                KeyCode::Char('n') if self.view == View::List && !self.stale => {
                    if let Some(cursor) = self.page.as_ref().and_then(|page| page.older.clone()) {
                        let mut query = self.query.clone();
                        query.cursor = Some(cursor);
                        return self.fetch(
                            query,
                            PageMove {
                                index: 0,
                                selected_id: None,
                            },
                            issued,
                        );
                    }
                }
                KeyCode::Char('b') if self.view == View::List && !self.stale => {
                    if let Some(cursor) = self.page.as_ref().and_then(|page| page.newer.clone()) {
                        let mut query = self.query.clone();
                        query.cursor = Some(cursor);
                        return self.fetch(
                            query,
                            PageMove {
                                index: 0,
                                selected_id: None,
                            },
                            issued,
                        );
                    }
                }
                KeyCode::Down if self.view == View::List => {
                    self.index = (self.index + 1).min(
                        self.page
                            .as_ref()
                            .map_or(0, |p| p.entries.len().saturating_sub(1)),
                    )
                }
                KeyCode::Up if self.view == View::List => self.index = self.index.saturating_sub(1),
                KeyCode::Down | KeyCode::PageDown => self.scroll = self.scroll.saturating_add(1),
                KeyCode::Up | KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Enter if self.view == View::List => {
                    self.inspected = self.selected().cloned();
                    if self.inspected.is_some() {
                        self.view = View::Inspect;
                        self.scroll = 0;
                    }
                }
                code @ (KeyCode::Char('o')
                | KeyCode::Char('f')
                | KeyCode::Char('d')
                | KeyCode::Char('x'))
                    if self.view != View::Receipt =>
                {
                    let entry = if self.view == View::Inspect {
                        self.inspected.clone()
                    } else {
                        self.selected().cloned()
                    };
                    if let Some(entry) = entry {
                        if code == KeyCode::Char('x') {
                            if entry.can_retire {
                                self.inspected = Some(entry);
                                self.view = View::Retire;
                                self.scroll = 0;
                            } else {
                                self.error =
                                    Some(PresentationError::Local("library-tui-cannot-retire"));
                            }
                        } else {
                            return self.request_target(
                                entry,
                                match code {
                                    KeyCode::Char('o') => FileAction::OpenFile,
                                    KeyCode::Char('f') => FileAction::RevealFile,
                                    _ => FileAction::OpenDirectory,
                                },
                                issued,
                            );
                        }
                    }
                }
                _ => {}
            },
        }
        Action::None
    }
    pub fn help(&self, language: Language) -> String {
        let key = if self.pending.is_some() || self.local_pending.is_some() {
            "library-tui-help-pending"
        } else if self.diagnostic_scroll.is_some() {
            "library-tui-help-diagnostic"
        } else if self.searching {
            "library-tui-help-search"
        } else {
            match self.view {
                View::List => "library-tui-help-list",
                View::Receipt => "library-tui-help-receipt",
                View::Inspect => "library-tui-help-inspect",
                View::Retire => "library-tui-help-retire",
                View::Local => "library-tui-help-local",
            }
        };
        tr(language, key)
    }
    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        language: Language,
        theme: Theme,
        ascii: bool,
    ) {
        let locale = crate::downloads::locale(language);
        let t = |key| plain(&tr(language, key), ascii);
        let line = |value: String| Line::from(plain(&value, ascii));
        if let Some(scroll) = self.diagnostic_scroll {
            let mut text = tr(language, "library-tui-diagnostic-title");
            if let Some(error) = &self.error {
                text.push('\n');
                text.push_str(&error.render(language));
            }
            text.push('\n');
            text.push_str(&tr(language, "library-tui-help-diagnostic"));
            let lines = plain(&text, ascii)
                .lines()
                .map(|value| Line::from(value.to_owned()))
                .collect::<Vec<_>>();
            let max = super::configuration::scroll_limit(&lines, area.width, area.height);
            frame.render_widget(
                Paragraph::new(lines)
                    .wrap(Wrap { trim: true })
                    .scroll((scroll.min(max), 0)),
                area,
            );
            return;
        }
        let [body, status] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(2)]).areas(area);
        let body = if self.searching && self.view == View::Receipt {
            let [search, content] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(body);
            let label = t("library-tui-search-label");
            // This display projection never replaces the raw query buffer or cursor.
            let displayed = Field {
                value: data(&self.search.value, ascii),
                cursor: data(&self.search.value[..self.search.cursor], ascii).len(),
            };
            super::configuration::field_rows(
                frame,
                search,
                std::slice::from_ref(&displayed),
                &[label.as_str()],
                0,
                (theme, ascii, self.pending.is_some()),
            );
            content
        } else {
            body
        };
        let mut lines = Vec::<Line>::new();
        match self.view {
            View::List => {
                lines.push(Line::styled(
                    plain(
                        &message(
                            language,
                            "library-tui-query",
                            &[
                                (
                                    "filter",
                                    liquid_i18n::Arg::Message(&liquid_i18n::library_filter(
                                        locale,
                                        self.query.filter,
                                    )),
                                ),
                                (
                                    "search",
                                    liquid_i18n::Arg::Text(&safe_text(&self.query.search)),
                                ),
                            ],
                        ),
                        ascii,
                    ),
                    theme.accent,
                ));
                if self.searching || self.search.value != self.query.search {
                    lines.push(Line::styled(
                        plain(
                            &message(
                                language,
                                "library-tui-draft-search",
                                &[
                                    (
                                        "search",
                                        liquid_i18n::Arg::Text(&safe_text(&self.search.value)),
                                    ),
                                    (
                                        "cursor",
                                        liquid_i18n::Arg::Text(if self.searching {
                                            "_"
                                        } else {
                                            ""
                                        }),
                                    ),
                                ],
                            ),
                            ascii,
                        ),
                        theme.muted,
                    ));
                }
                if let Some(page) = &self.page {
                    let range = message(
                        language,
                        "library-tui-page-range",
                        &[
                            (
                                "revision",
                                liquid_i18n::Arg::Text(&page.revision.to_string()),
                            ),
                            (
                                "first",
                                liquid_i18n::Arg::Text(
                                    &(if page.entries.is_empty() {
                                        0
                                    } else {
                                        page.offset + 1
                                    })
                                    .to_string(),
                                ),
                            ),
                            (
                                "last",
                                liquid_i18n::Arg::Text(
                                    &(page.offset + page.entries.len() as u64).to_string(),
                                ),
                            ),
                            ("total", liquid_i18n::Arg::Text(&page.total.to_string())),
                            (
                                "stale",
                                liquid_i18n::Arg::Message(&if self.stale {
                                    tr(language, "library-tui-refresh-required")
                                } else {
                                    String::new()
                                }),
                            ),
                        ],
                    );
                    lines.push(Line::styled(plain(&range, ascii), theme.muted));
                    let rows = usize::from(body.height).saturating_sub(lines.len());
                    let first = self.index.saturating_sub(rows.saturating_sub(1));
                    for (index, entry) in page.entries.iter().enumerate().skip(first).take(rows) {
                        lines.push(Line::styled(
                            format!(
                                "{} {} | {}",
                                if index == self.index { ">" } else { " " },
                                plain(&liquid_i18n::job_state(locale, &entry.job.state), ascii),
                                data(&entry.job.name, ascii)
                            ),
                            if index == self.index {
                                theme.selected
                            } else {
                                theme.base
                            },
                        ));
                    }
                    if page.entries.is_empty() {
                        lines.push(line(t("library-tui-no-records")));
                    }
                } else {
                    lines.push(line(t("library-tui-loading")));
                }
            }
            View::Receipt => {
                if !self.searching && self.search.value != self.query.search {
                    lines.push(Line::styled(
                        plain(
                            &message(
                                language,
                                "library-tui-draft-search",
                                &[
                                    (
                                        "search",
                                        liquid_i18n::Arg::Text(&safe_text(&self.search.value)),
                                    ),
                                    ("cursor", liquid_i18n::Arg::Text("")),
                                ],
                            ),
                            ascii,
                        ),
                        theme.muted,
                    ));
                }
                if let Some(receipt) = self.contextual_receipt.as_ref().or_else(|| {
                    self.page
                        .as_ref()
                        .and_then(|page| page.retired_record.as_ref())
                }) {
                    lines.extend([
                        Line::styled(t("library-tui-record-retired"), theme.accent),
                        line(receipt.id.to_string()),
                        line(message(
                            language,
                            "library-tui-receipt-revisions",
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
                        line(message(
                            language,
                            "library-tui-receipt-sequence",
                            &[(
                                "sequence",
                                liquid_i18n::Arg::Text(&receipt.sequence.to_string()),
                            )],
                        )),
                        line(t("library-tui-receipt-identity")),
                        line(t("library-tui-receipt-no-location")),
                        line(t("library-tui-receipt-no-effects")),
                        line(t("library-tui-receipt-other-query")),
                    ]);
                }
            }
            View::Inspect => {
                if let Some(entry) = &self.inspected {
                    let job = &entry.job;
                    lines.extend([
                        line(data(&job.name, ascii)),
                        line(format!("{} r{}", job.id, job.revision)),
                        line(liquid_i18n::job_state(locale, &job.state)),
                        line(data(&job.destination.to_string_lossy(), ascii)),
                        line(message(
                            language,
                            "library-tui-bytes",
                            &[
                                (
                                    "received",
                                    liquid_i18n::Arg::Text(&job.received.to_string()),
                                ),
                                (
                                    "total",
                                    liquid_i18n::Arg::Message(
                                        &job.total
                                            .map(|value| value.to_string())
                                            .unwrap_or_else(|| tr(language, "library-tui-unknown")),
                                    ),
                                ),
                            ],
                        )),
                        line(message(
                            language,
                            "library-tui-history-order",
                            &[
                                (
                                    "ordinal",
                                    liquid_i18n::Arg::Text(&entry.ordinal.to_string()),
                                ),
                                (
                                    "date",
                                    liquid_i18n::Arg::Message(&liquid_i18n::library_recorded_at(
                                        locale,
                                        entry.recorded_at,
                                    )),
                                ),
                            ],
                        )),
                        line(t("library-tui-historical-evidence")),
                        line(t("library-tui-action-identity-check")),
                        line(t("library-tui-no-content-recheck")),
                        line(message(
                            language,
                            "library-tui-local-hash",
                            &[(
                                "hash",
                                liquid_i18n::Arg::Message(
                                    &job.local_sha256
                                        .as_ref()
                                        .map(|value| liquid_i18n::display_value(value))
                                        .unwrap_or_else(|| tr(language, "library-tui-unavailable")),
                                ),
                            )],
                        )),
                        line(message(
                            language,
                            "library-tui-reference-hash",
                            &[(
                                "hash",
                                liquid_i18n::Arg::Message(
                                    &job.expected_sha256
                                        .as_ref()
                                        .map(|value| liquid_i18n::display_value(value))
                                        .unwrap_or_else(|| {
                                            tr(language, "library-tui-not-supplied")
                                        }),
                                ),
                            )],
                        )),
                        line(message(
                            language,
                            "library-tui-verification",
                            &[(
                                "verification",
                                liquid_i18n::Arg::Message(&liquid_i18n::verification(
                                    locale,
                                    &job.verification,
                                )),
                            )],
                        )),
                    ]);
                }
            }
            View::Retire => {
                if let Some(entry) = &self.inspected {
                    lines.extend([
                        Line::styled(t("library-tui-retire-title"), theme.accent),
                        line(data(&entry.job.name, ascii)),
                        line(format!("{} r{}", entry.job.id, entry.job.revision)),
                        line(t("library-tui-retire-file-kept")),
                        line(t("library-tui-retire-keys-kept")),
                        line(t("library-tui-retire-no-erasure")),
                        Line::styled(t("library-tui-retire-confirm"), theme.selected),
                        line(t("library-tui-retire-back")),
                    ]);
                }
            }
            View::Local => {
                if let Some(target) = &self.target {
                    lines.extend([
                        Line::styled(
                            plain(&liquid_i18n::file_action(locale, self.action), ascii),
                            theme.accent,
                        ),
                        line(format!("{} r{}", target.id, target.revision)),
                        line(data(&target.destination.to_string_lossy(), ascii)),
                        line(t("library-tui-local-identity")),
                        line(t("library-tui-local-unverified")),
                    ]);
                }
            }
        }
        if self.view == View::Local {
            let [context, actions] =
                Layout::vertical([Constraint::Min(0), Constraint::Length(3)]).areas(body);
            let scroll = self.scroll.min(super::configuration::scroll_limit(
                &lines,
                context.width,
                context.height,
            ));
            frame.render_widget(
                Paragraph::new(lines)
                    .wrap(Wrap { trim: true })
                    .scroll((scroll, 0)),
                context,
            );
            let mode = plain(
                &message(
                    language,
                    "library-tui-local-mode",
                    &[(
                        "mode",
                        liquid_i18n::Arg::Message(&liquid_i18n::file_action_mode(
                            locale, self.mode,
                        )),
                    )],
                ),
                ascii,
            );
            let submit = t(if self.mode == FileActionMode::Probe {
                "library-tui-probe-submit"
            } else {
                "library-tui-dispatch-submit"
            });
            let back = t("library-tui-local-back");
            super::configuration::field_rows(
                frame,
                actions,
                &[],
                &[mode.as_str(), submit.as_str(), back.as_str()],
                self.focus,
                (theme, ascii, self.local_pending.is_some()),
            );
        } else {
            let scroll = if matches!(self.view, View::Receipt | View::Inspect | View::Retire) {
                self.scroll.min(super::configuration::scroll_limit(
                    &lines,
                    body.width,
                    body.height,
                ))
            } else {
                0
            };
            let paragraph = Paragraph::new(lines).scroll((scroll, 0));
            frame.render_widget(
                if self.view == View::List {
                    paragraph
                } else {
                    paragraph.wrap(Wrap { trim: true })
                },
                body,
            );
        }
        if let Some(error) = &self.error {
            let caption = if self.searching {
                error.render(language)
            } else {
                format!(
                    "{}\n{}",
                    tr(language, "library-tui-diagnostic-open"),
                    error.render(language)
                )
            };
            frame.render_widget(
                Paragraph::new(plain(&caption, ascii))
                    .style(theme.error)
                    .wrap(Wrap { trim: true }),
                status,
            );
        } else if let Some(notice) = &self.notice {
            frame.render_widget(
                Paragraph::new(plain(&notice.render(language), ascii))
                    .style(theme.muted)
                    .wrap(Wrap { trim: true }),
                status,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use liquid_protocol::{
        JobState,
        catalog::PageDirection,
        library::{LibraryCursor, RetiredRecord},
    };
    use ratatui::{Terminal, backend::TestBackend};
    #[test]
    fn contextual_receipt_is_real_without_a_fake_page_and_refresh_keeps_exact_uuid_scope() {
        let receipt = RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 7,
            revision: 8,
            sequence: 21,
        };
        let mut screen = ready();
        assert!(screen.show_receipt(receipt.clone()));
        assert!(screen.page.is_none());
        assert!(screen.selected().is_none());
        assert!(render(&screen, 120, 30, true).contains(&receipt.id.to_string()));
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Char('r')), 4)
        else {
            panic!("refresh receipt")
        };
        assert_eq!(query.search, receipt.id.to_string());
        assert_eq!(query.filter, LibraryFilter::History);
        let page = LibraryPage {
            request_id,
            query: query.clone(),
            revision: 9,
            total: 0,
            entries: vec![],
            offset: 0,
            older: None,
            newer: None,
            retired_record: Some(receipt.clone()),
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                completed_command: 5,
                request_id: Uuid::new_v4(),
                result: Ok(page.clone()),
            }),
            None,
            None,
        );
        assert!(screen.contextual_receipt.is_some());
        assert!(screen.pending.is_some());
        screen.reconcile(
            Some(&LibraryOutcome {
                completed_command: 5,
                request_id,
                result: Ok(page),
            }),
            None,
            None,
        );
        assert!(screen.contextual_receipt.is_none());
        assert_eq!(screen.view, View::Receipt);
        screen.handle(key(KeyCode::Char('/')), 5);
        screen.handle(
            Event::Key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)),
            5,
        );
        screen.handle(Event::Paste("another-name".into()), 5);
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Enter), 5)
        else {
            panic!("new query")
        };
        assert!(render(&screen, 120, 30, true).contains(&receipt.id.to_string()));
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 6,
                result: Ok(LibraryPage {
                    request_id,
                    query,
                    revision: 9,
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
        assert_eq!(screen.view, View::List);
        assert!(!render(&screen, 120, 30, true).contains(&receipt.id.to_string()));
    }
    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }
    fn entry() -> LibraryEntry {
        LibraryEntry {
            job: super::super::tests::job("archivo con coma, 日本語.bin", JobState::Completed),
            ordinal: 3,
            recorded_at: Some(0),
            can_open: true,
            can_retire: true,
        }
    }
    fn ready() -> Screen {
        let mut screen = Screen::default();
        screen.page = Some(LibraryPage {
            request_id: Uuid::new_v4(),
            query: screen.query.clone(),
            revision: 8,
            total: 1,
            entries: vec![entry()],
            offset: 0,
            older: None,
            newer: None,
            retired_record: None,
        });
        screen
    }
    fn render(screen: &Screen, width: u16, height: u16, ascii: bool) -> String {
        render_language(screen, width, height, ascii, Language::En)
    }
    fn render_language(
        screen: &Screen,
        width: u16,
        height: u16,
        ascii: bool,
        language: Language,
    ) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| screen.draw(frame, frame.area(), language, Theme::detect(true), ascii))
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|row| {
                (0..width)
                    .map(|col| buffer[(col, row)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    #[test]
    fn exact_uuid_lookup_renders_a_read_only_receipt_and_preserves_the_search_draft() {
        let mut screen = ready();
        let receipt = RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 4,
            revision: 5,
            sequence: 9,
        };
        let uuid = receipt.id.to_string();
        screen.inspected = screen.selected().cloned();
        screen.handle(key(KeyCode::Char('/')), 1);
        screen.handle(Event::Paste(uuid.clone()), 1);
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Enter), 1)
        else {
            panic!("exact UUID search")
        };
        assert_eq!(query.search, uuid);
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 2,
                result: Ok(LibraryPage {
                    request_id,
                    query,
                    revision: 8,
                    total: 0,
                    entries: vec![],
                    offset: 0,
                    older: None,
                    newer: None,
                    retired_record: Some(receipt),
                }),
            }),
            None,
            None,
        );
        assert_eq!(screen.view, View::Receipt);
        assert!(screen.can_navigate());
        assert!(screen.selected().is_none());
        assert!(screen.inspected.is_none());
        assert!(screen.target.is_none());
        for code in [
            KeyCode::Char('o'),
            KeyCode::Char('f'),
            KeyCode::Char('d'),
            KeyCode::Char('x'),
            KeyCode::Enter,
        ] {
            assert!(matches!(screen.handle(key(code), 2), Action::None));
            assert!(screen.pending.is_none());
            assert!(screen.local_pending.is_none());
            assert_eq!(screen.view, View::Receipt);
        }
        let rendered = render(&screen, 120, 24, false);
        for expected in [
            "Record retired",
            &uuid,
            "Revision r4 -> r5",
            "Receipt sequence: 9",
            "no executable job or file location",
            "starts no download and opens no applications",
        ] {
            assert!(rendered.contains(expected), "missing {expected}");
        }
        assert!(!rendered.contains("No matching records"));
        assert!(!screen.help(Language::En).contains("o Open"));
        let mut reduced = String::new();
        for _ in 0..20 {
            let frame = render(&screen, 40, 10, true);
            assert!(frame.is_ascii());
            reduced.push_str(&frame);
            screen.handle(key(KeyCode::Down), 2);
        }
        let reduced = reduced.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(reduced.contains("Record retired"));
        assert!(reduced.contains("no executable job or file location"));
        assert!(reduced.contains("opens no applications"));
        assert!(render_language(&screen, 40, 14, true, Language::Es).is_ascii());
        screen.handle(key(KeyCode::Char('/')), 2);
        screen.handle(Event::Paste("q,h".into()), 2);
        let editing = render(&screen, 120, 24, false);
        assert!(editing.contains(&format!("Search name or UUID: {uuid}q,h")));
        assert!(editing.contains("Record retired"));
        assert!(editing.contains("Receipt sequence: 9"));
        let reduced_editing = render(&screen, 40, 10, true);
        assert!(reduced_editing.lines().next().unwrap().contains("q,h"));
        screen.handle(key(KeyCode::Esc), 2);
        assert_eq!(screen.search.value, format!("{uuid}q,h"));
        assert!(render(&screen, 120, 24, false).contains(&format!("Draft search: {uuid}q,h")));
        let Action::Send(Command::ListLibrary { query, .. }) =
            screen.handle(key(KeyCode::Char('r')), 2)
        else {
            panic!("refresh receipt lookup")
        };
        assert_eq!(query.search, uuid);
        assert!(query.cursor.is_none());
        assert_eq!(screen.search.value, format!("{uuid}q,h"));
    }
    #[test]
    fn a_receipt_for_another_uuid_cannot_replace_the_current_library_page() {
        let mut screen = ready();
        let current_id = screen.selected().unwrap().job.id;
        screen.handle(key(KeyCode::Char('/')), 1);
        screen.handle(Event::Paste(Uuid::new_v4().to_string()), 1);
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Enter), 1)
        else {
            panic!("lookup")
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 2,
                result: Ok(LibraryPage {
                    request_id,
                    query,
                    revision: 8,
                    total: 0,
                    entries: vec![],
                    offset: 0,
                    older: None,
                    newer: None,
                    retired_record: Some(RetiredRecord {
                        id: Uuid::new_v4(),
                        previous_revision: 4,
                        revision: 5,
                        sequence: 9,
                    }),
                }),
            }),
            None,
            None,
        );
        assert_eq!(screen.view, View::List);
        assert_eq!(screen.selected().unwrap().job.id, current_id);
        assert!(screen.error.is_some());
        assert!(screen.pending.is_none());
    }
    #[test]
    fn pages_require_exact_request_query_and_sequence_and_keep_search_on_conflict() {
        let mut screen = Screen::default();
        let Action::Send(Command::ListLibrary { request_id, query }) = screen.enter(4) else {
            panic!("first page")
        };
        let page = LibraryPage {
            request_id,
            query: query.clone(),
            revision: 8,
            total: 1,
            entries: vec![entry()],
            offset: 0,
            older: None,
            newer: None,
            retired_record: None,
        };
        for (id, sequence) in [(Uuid::new_v4(), 5), (request_id, 4), (request_id, 6)] {
            screen.reconcile(
                Some(&LibraryOutcome {
                    request_id: id,
                    completed_command: sequence,
                    result: Ok(page.clone()),
                }),
                None,
                None,
            );
            assert!(screen.pending.is_some());
        }
        let mut wrong = page.clone();
        wrong.query.search = "foreign".into();
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 5,
                result: Ok(wrong),
            }),
            None,
            None,
        );
        assert!(screen.page.is_none());
        assert!(screen.error.is_some());
        let Action::Send(Command::ListLibrary { request_id, query }) = screen.enter(5) else {
            panic!("retry")
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 6,
                result: Ok(LibraryPage {
                    request_id,
                    query,
                    ..page
                }),
            }),
            None,
            None,
        );
        screen.handle(key(KeyCode::Char('/')), 6);
        screen.handle(Event::Paste("private,h".into()), 6);
        let Action::Send(Command::ListLibrary { request_id, .. }) =
            screen.handle(key(KeyCode::Enter), 6)
        else {
            panic!("search")
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 7,
                result: Err(ControlFailure::transport(
                    "library_cursor_expired: refresh first page",
                )),
            }),
            None,
            None,
        );
        assert_eq!(screen.search.value, "private,h");
        assert!(screen.page.is_some());
        assert!(
            screen
                .error
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("cursor")
        );
    }
    #[test]
    fn pending_rpc_and_local_actions_allow_explicit_client_exit_without_cancelling_the_intention() {
        let ctrl_c = || Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        let mut screen = Screen::default();
        let Action::Send(Command::ListLibrary { request_id, query }) = screen.enter(3) else {
            panic!("request")
        };
        for event in [ctrl_c(), key(KeyCode::Char('q'))] {
            assert!(matches!(screen.handle(event, 3), Action::Exit));
            assert!(
                matches!(&screen.pending,Some(Pending::List{request_id:id,after:3,query:pending,..})if *id==request_id&&*pending==query)
            );
        }
        screen.pending = None;
        let record = entry();
        let target = ArtifactTarget {
            id: record.job.id,
            revision: record.job.revision,
            destination: record.job.destination,
            published: true,
            identity: None,
            length: None,
        };
        let request = Uuid::new_v4();
        screen.view = View::Local;
        screen.local_pending = Some((
            request,
            target.clone(),
            FileAction::OpenFile,
            FileActionMode::Dispatch,
        ));
        for event in [ctrl_c(), key(KeyCode::Char('q'))] {
            assert!(matches!(screen.handle(event, 3), Action::Exit));
            assert!(
                matches!(&screen.local_pending,Some((id,current,FileAction::OpenFile,FileActionMode::Dispatch))if *id==request&&*current==target)
            );
            assert!(screen.worker.is_none());
        }
        screen.local_pending = None;
        screen.searching = true;
        assert!(matches!(
            screen.handle(key(KeyCode::Char('q')), 3),
            Action::None
        ));
        assert_eq!(screen.search.value, "q");
        assert!(matches!(screen.handle(ctrl_c(), 3), Action::Exit));
        assert_eq!(screen.search.value, "q");
    }
    fn page_at(
        request_id: Uuid,
        query: LibraryQuery,
        offset: u64,
        total: u64,
        count: u64,
    ) -> LibraryPage {
        assert!(offset + count <= total);
        let entries: Vec<_> = (0..count)
            .map(|index| {
                let mut row = entry();
                row.ordinal = total - offset - index;
                row.job.id = Uuid::from_u128(u128::from(row.ordinal));
                row.job.name = format!("applied {}", row.ordinal);
                row
            })
            .collect();
        let cursor = |edge_ordinal, direction| LibraryCursor {
            revision: 8,
            query_fingerprint: query.fingerprint(),
            edge_ordinal,
            direction,
        };
        let older = (offset + count < total)
            .then(|| cursor(entries.last().unwrap().ordinal, PageDirection::Older));
        let newer =
            (offset > 0).then(|| cursor(entries.first().unwrap().ordinal, PageDirection::Newer));
        let page = LibraryPage {
            request_id,
            query: query.clone(),
            revision: 8,
            total,
            offset,
            entries,
            older,
            newer,
            retired_record: None,
        };
        assert!(page.matches(request_id, &query));
        page
    }
    #[test]
    fn failed_navigation_keeps_applied_position_and_newer_uses_the_server_edge() {
        let mut screen = ready();
        screen.query.limit = 2;
        let first_page = page_at(Uuid::new_v4(), screen.query.clone(), 0, 3, 2);
        screen.page = Some(first_page.clone());
        screen.index = 1;
        let selected = screen.selected().unwrap().job.id;
        let next = first_page.older.clone().unwrap();
        let Action::Send(Command::ListLibrary { request_id, .. }) =
            screen.handle(key(KeyCode::Char('n')), 4)
        else {
            panic!("older")
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 5,
                result: Err(ControlFailure::transport("connection lost")),
            }),
            None,
            None,
        );
        assert!(screen.query.cursor.is_none());
        assert_eq!(screen.page.as_ref().unwrap().offset, 0);
        assert_eq!(screen.selected().unwrap().job.id, selected);
        assert_eq!(screen.index, 1);
        assert!(matches!(
            screen.handle(key(KeyCode::Char('n')), 5),
            Action::Send(Command::ListLibrary { .. })
        ));
        screen.failed_send("connection lost".into());
        assert!(screen.query.cursor.is_none());
        assert_eq!(screen.selected().unwrap().job.id, selected);
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Char('n')), 5)
        else {
            panic!("retry")
        };
        let mut wrong_query = query.clone();
        wrong_query.filter = LibraryFilter::History;
        let wrong = page_at(
            request_id,
            LibraryQuery {
                cursor: None,
                ..wrong_query
            },
            0,
            3,
            2,
        );
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 6,
                result: Ok(wrong),
            }),
            None,
            None,
        );
        assert_eq!(screen.page.as_ref().unwrap().offset, 0);
        assert_eq!(screen.index, 1);
        assert!(screen.error.is_some());
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Char('n')), 6)
        else {
            panic!("exact older")
        };
        assert_eq!(query.cursor, Some(next));
        let second_page = page_at(request_id, query, 2, 3, 1);
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id: Uuid::new_v4(),
                completed_command: 7,
                result: Ok(second_page.clone()),
            }),
            None,
            None,
        );
        assert!(screen.pending.is_some());
        assert_eq!(screen.page.as_ref().unwrap().offset, 0);
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 7,
                result: Ok(second_page.clone()),
            }),
            None,
            None,
        );
        assert_eq!(screen.page.as_ref().unwrap().offset, 2);
        assert_eq!(screen.index, 0);
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Char('b')), 7)
        else {
            panic!("newer")
        };
        assert_eq!(query.cursor, second_page.newer);
        assert_eq!(
            query.cursor.as_ref().unwrap().direction,
            PageDirection::Newer
        );
        assert_eq!(screen.page.as_ref().unwrap().offset, 2);
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 8,
                result: Ok(page_at(request_id, query, 0, 3, 2)),
            }),
            None,
            None,
        );
        assert_eq!(screen.page.as_ref().unwrap().offset, 0);
        assert_eq!(
            screen.selected().unwrap().job.id,
            first_page.entries[0].job.id
        );
    }
    #[test]
    fn page_navigation_preserves_scope_and_filter_search_restarts_at_first_page() {
        let mut screen = ready();
        screen.query.limit = 1;
        screen.page = Some(page_at(Uuid::new_v4(), screen.query.clone(), 0, 2, 1));
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Char('n')), 0)
        else {
            panic!("older")
        };
        assert!(query.cursor.is_some());
        assert_eq!(screen.page.as_ref().unwrap().offset, 0);
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 1,
                result: Ok(page_at(request_id, query, 1, 2, 1)),
            }),
            None,
            None,
        );
        assert_eq!(screen.page.as_ref().unwrap().offset, 1);
        let Action::Send(Command::ListLibrary { query, .. }) =
            screen.handle(key(KeyCode::Char('t')), 1)
        else {
            panic!("filter")
        };
        assert_eq!(query.filter, LibraryFilter::History);
        assert!(query.cursor.is_none());
        assert_eq!(screen.page.as_ref().unwrap().offset, 1);
        assert_eq!(screen.query.filter, LibraryFilter::Completed);
        assert!(
            matches!(&screen.pending, Some(Pending::List { query, movement, .. }) if query.cursor.is_none() && movement.index == 0)
        );
    }
    #[test]
    fn two_edges_cross_313_positions_and_return_without_a_navigation_history() {
        let mut screen = ready();
        screen.query.limit = 1;
        screen.page = Some(page_at(Uuid::new_v4(), screen.query.clone(), 0, 313, 1));
        let mut issued = 0;
        for (code, offsets) in [
            (KeyCode::Char('n'), (1..313).collect::<Vec<_>>()),
            (KeyCode::Char('b'), (0..312).rev().collect::<Vec<_>>()),
        ] {
            for offset in offsets {
                let previous_offset = screen.page.as_ref().unwrap().offset;
                let Action::Send(Command::ListLibrary { request_id, query }) =
                    screen.handle(key(code), issued)
                else {
                    panic!("edge at {offset}")
                };
                assert_eq!(screen.page.as_ref().unwrap().offset, previous_offset);
                assert!(matches!(screen.pending, Some(Pending::List { .. })));
                issued += 1;
                screen.reconcile(
                    Some(&LibraryOutcome {
                        request_id,
                        completed_command: issued,
                        result: Ok(page_at(request_id, query, offset, 313, 1)),
                    }),
                    None,
                    None,
                );
                let page = screen.page.as_ref().unwrap();
                assert_eq!(page.offset, offset);
                assert_eq!(page.entries.len(), 1);
                assert_eq!(page.entries[0].ordinal, 313 - offset);
                assert!(screen.pending.is_none());
                assert!(screen.inspected.is_none());
                if offset == 312 {
                    assert!(render(&screen, 40, 14, true).contains("313-313 / 313"));
                    assert!(matches!(
                        screen.handle(key(KeyCode::Char('n')), issued),
                        Action::None
                    ));
                }
            }
        }
        assert_eq!(screen.page.as_ref().unwrap().offset, 0);
        assert!(matches!(
            screen.handle(key(KeyCode::Char('b')), issued),
            Action::None
        ));
        assert!(render(&screen, 120, 30, false).contains("1-1 / 313"));
    }
    #[test]
    fn stale_edges_require_refresh_and_keep_position_selection_and_draft() {
        let mut screen = ready();
        screen.query.limit = 1;
        screen.query.cursor = Some(LibraryCursor {
            revision: 8,
            query_fingerprint: screen.query.fingerprint(),
            edge_ordinal: 3,
            direction: PageDirection::Older,
        });
        screen.page = Some(page_at(Uuid::new_v4(), screen.query.clone(), 1, 3, 1));
        screen.search.value = "draft".into();
        let selected = screen.selected().unwrap().job.id;
        let Action::Send(Command::ListLibrary { request_id, .. }) =
            screen.handle(key(KeyCode::Char('b')), 10)
        else {
            panic!("newer")
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 11,
                result: Err(ControlFailure::from_problem(
                    liquid_protocol::Problem::new(
                        "library_cursor_stale",
                        "Cursor stale",
                        "Refresh first page",
                    ),
                    false,
                )),
            }),
            None,
            None,
        );
        assert!(screen.stale);
        assert_eq!(screen.selected().unwrap().job.id, selected);
        assert_eq!(screen.page.as_ref().unwrap().offset, 1);
        assert_eq!(screen.search.value, "draft");
        for code in [KeyCode::Char('n'), KeyCode::Char('b')] {
            assert!(matches!(screen.handle(key(code), 11), Action::None));
        }
        let Action::Send(Command::ListLibrary { query, .. }) =
            screen.handle(key(KeyCode::Char('r')), 11)
        else {
            panic!("refresh")
        };
        assert!(query.cursor.is_none());
        assert_eq!(screen.search.value, "draft");
    }
    #[test]
    fn refresh_preserves_selection_by_uuid_when_rows_move_and_keeps_draft() {
        let mut screen = ready();
        let selected = screen.selected().unwrap().job.id;
        screen.search.value = "unapplied".into();
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Char('r')), 4)
        else {
            panic!("refresh")
        };
        let old = screen.page.as_ref().unwrap().entries[0].clone();
        let mut newer = entry();
        newer.ordinal = old.ordinal + 1;
        let page = LibraryPage {
            request_id,
            query,
            revision: 9,
            total: 2,
            offset: 0,
            entries: vec![newer, old],
            older: None,
            newer: None,
            retired_record: None,
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 5,
                result: Ok(page),
            }),
            None,
            None,
        );
        assert_eq!(screen.index, 1);
        assert_eq!(screen.selected().unwrap().job.id, selected);
        assert_eq!(screen.search.value, "unapplied");
    }
    #[test]
    fn escaped_search_is_a_preserved_draft_and_pages_and_refresh_use_the_applied_query() {
        let mut screen = ready();
        screen.query.search = "applied".into();
        screen.search = super::super::configuration::field("applied".into());
        let next = LibraryCursor {
            revision: 8,
            query_fingerprint: screen.query.fingerprint(),
            edge_ordinal: 3,
            direction: PageDirection::Older,
        };
        let page = screen.page.as_mut().unwrap();
        page.query = screen.query.clone();
        page.older = Some(next.clone());
        page.total = 2;
        screen.handle(key(KeyCode::Char('/')), 0);
        screen.handle(Event::Paste("-draft,q".into()), 0);
        screen.handle(key(KeyCode::Esc), 0);
        assert_eq!(screen.search.value, "applied-draft,q");
        assert_eq!(screen.query.search, "applied");
        let rendered = render(&screen, 120, 26, false);
        assert!(rendered.contains("Completed | applied"));
        assert!(!rendered.contains("Completed | applied-draft"));
        assert!(rendered.contains("Draft search: applied-draft,q"));
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Char('n')), 0)
        else {
            panic!("next applied")
        };
        assert_eq!(query.search, "applied");
        assert_eq!(query.cursor, Some(next));
        let mut second_entry = entry();
        second_entry.ordinal = 2;
        let second = LibraryPage {
            request_id,
            query,
            revision: 8,
            total: 2,
            entries: vec![second_entry],
            offset: 1,
            older: None,
            newer: Some(LibraryCursor {
                revision: 8,
                query_fingerprint: screen.query.fingerprint(),
                edge_ordinal: 2,
                direction: PageDirection::Newer,
            }),
            retired_record: None,
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 1,
                result: Ok(second),
            }),
            None,
            None,
        );
        screen.handle(key(KeyCode::Char('/')), 1);
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Enter), 1)
        else {
            panic!("apply draft")
        };
        assert_eq!(query.search, "applied-draft,q");
        assert!(query.cursor.is_none());
        assert_eq!(screen.query.search, "applied");
        assert_eq!(screen.page.as_ref().unwrap().offset, 1);
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 2,
                result: Err(ControlFailure::transport("query failed")),
            }),
            None,
            None,
        );
        assert_eq!(screen.query.search, "applied");
        assert_eq!(screen.page.as_ref().unwrap().offset, 1);
        assert_eq!(screen.search.value, "applied-draft,q");
        let Action::Send(Command::ListLibrary { query, .. }) =
            screen.handle(key(KeyCode::Char('r')), 2)
        else {
            panic!("refresh applied")
        };
        assert_eq!(query.search, "applied");
        assert!(query.cursor.is_none());
        screen.failed_send("connection unavailable".into());
        assert_eq!(screen.page.as_ref().unwrap().offset, 1);
        screen.handle(key(KeyCode::Char('/')), 2);
        let Action::Send(Command::ListLibrary { request_id, query }) =
            screen.handle(key(KeyCode::Enter), 2)
        else {
            panic!("explicit apply again")
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 3,
                result: Ok(LibraryPage {
                    request_id,
                    query,
                    revision: 9,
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
        assert_eq!(screen.query.search, "applied-draft,q");
        assert_eq!(screen.page.as_ref().unwrap().offset, 0);
        assert!(screen.query.cursor.is_none());
    }
    #[test]
    fn retirement_freezes_scope_preserves_conflict_and_requires_matching_tombstone() {
        let mut screen = ready();
        let original = screen.selected().unwrap().clone();
        screen.handle(key(KeyCode::Char('x')), 4);
        assert_eq!(screen.view, View::Retire);
        let Action::Send(Command::RetireRecord {
            id,
            expected_revision,
        }) = screen.handle(key(KeyCode::Char('x')), 4)
        else {
            panic!("retire")
        };
        assert_eq!(id, original.job.id);
        assert_eq!(expected_revision, original.job.revision);
        assert!(matches!(screen.handle(key(KeyCode::Esc), 4), Action::None));
        let receipt = RetiredRecord {
            id,
            previous_revision: expected_revision,
            revision: expected_revision + 1,
            sequence: 41,
        };
        screen.reconcile(
            None,
            Some(&RetirementOutcome {
                completed_command: 6,
                id,
                expected_revision,
                result: Ok(receipt.clone()),
            }),
            None,
        );
        assert!(screen.pending.is_some());
        screen.reconcile(
            None,
            Some(&RetirementOutcome {
                completed_command: 5,
                id,
                expected_revision,
                result: Err(ControlFailure::transport("revision_conflict")),
            }),
            None,
        );
        assert_eq!(screen.view, View::Retire);
        assert_eq!(screen.inspected.as_ref().unwrap().job.id, id);
        assert!(screen.page.as_ref().unwrap().entries.len() == 1);
        screen.handle(key(KeyCode::Char('x')), 5);
        screen.reconcile(
            None,
            Some(&RetirementOutcome {
                completed_command: 6,
                id,
                expected_revision,
                result: Ok(RetiredRecord {
                    revision: expected_revision + 2,
                    ..receipt.clone()
                }),
            }),
            None,
        );
        assert_eq!(screen.view, View::Retire);
        assert!(
            screen
                .error
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("Unexpected")
        );
        screen.handle(key(KeyCode::Char('x')), 6);
        screen.reconcile(
            None,
            Some(&RetirementOutcome {
                completed_command: 7,
                id,
                expected_revision,
                result: Ok(receipt),
            }),
            None,
        );
        assert_eq!(screen.view, View::List);
        assert!(screen.page.as_ref().unwrap().entries.is_empty());
        assert!(screen.stale);
        assert!(
            screen
                .notice
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("File kept")
        );
    }
    #[test]
    fn open_has_a_separate_target_ack_and_explicit_probe_before_local_execution() {
        let mut screen = ready();
        let selected = screen.selected().unwrap().clone();
        let Action::Send(Command::ArtifactTarget {
            id,
            expected_revision,
        }) = screen.handle(key(KeyCode::Char('o')), 2)
        else {
            panic!("target")
        };
        let target = ArtifactTarget {
            id,
            revision: expected_revision,
            destination: selected.job.destination,
            published: true,
            identity: None,
            length: Some(1),
        };
        screen.reconcile(
            None,
            None,
            Some(&ArtifactOutcome {
                completed_command: 3,
                id: Uuid::new_v4(),
                expected_revision,
                result: Ok(target.clone()),
            }),
        );
        assert!(screen.pending.is_some());
        screen.reconcile(
            None,
            None,
            Some(&ArtifactOutcome {
                completed_command: 3,
                id,
                expected_revision,
                result: Ok(target),
            }),
        );
        assert_eq!(screen.view, View::Local);
        assert_eq!(screen.mode, FileActionMode::Dispatch);
        assert!(screen.worker.is_none());
        screen.handle(key(KeyCode::Char('p')), 3);
        assert_eq!(screen.mode, FileActionMode::Probe);
        assert!(screen.worker.is_none());
        assert_eq!(screen.focus, 0);
        screen.handle(key(KeyCode::Esc), 3);
        assert_eq!(screen.view, View::Inspect);
        assert!(screen.worker.is_none());
    }
    #[test]
    fn real_probe_is_bounded_and_never_dispatches_an_application() {
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let temp =
            Temp(std::env::temp_dir().join(format!("liquid-library-probe-{}", Uuid::new_v4())));
        std::fs::create_dir(&temp.0).unwrap();
        let path = temp.0.join("archivo con espacio, 日本語.txt");
        std::fs::write(&path, b"fixture").unwrap();
        let file = std::fs::File::open(&path).unwrap();
        let mut screen = ready();
        let selected = screen.selected().unwrap().job.clone();
        screen.view = View::Local;
        screen.target = Some(ArtifactTarget {
            id: selected.id,
            revision: selected.revision,
            destination: path,
            published: true,
            identity: Some(liquid_protocol::file_identity::identify(&file).unwrap()),
            length: Some(7),
        });
        screen.mode = FileActionMode::Probe;
        screen.focus = 1;
        screen.handle(key(KeyCode::Enter), 0);
        assert!(screen.local_pending.is_some());
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), 0),
            Action::None
        ));
        assert!(!screen.can_navigate());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while screen.local_pending.is_some() {
            screen.poll_local();
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(screen.error.is_none(), "{:?}", screen.error);
        assert!(
            screen
                .notice
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("without opening")
        );
    }
    #[test]
    fn small_ascii_panes_show_local_submit_and_retirement_scope_with_long_paths_and_errors() {
        let mut screen = ready();
        let selected = screen.selected().unwrap().job.clone();
        screen.view = View::Local;
        screen.target = Some(ArtifactTarget {
            id: selected.id,
            revision: selected.revision,
            destination: std::env::temp_dir()
                .join("long directory component".repeat(8))
                .join("file with comma, 日本語.txt"),
            published: true,
            identity: None,
            length: None,
        });
        screen.error = Some(PresentationError::Technical(
            "revision_conflict; keep scope and refresh before retry".into(),
        ));
        for (width, height, ascii) in [(40, 10, true), (120, 26, false)] {
            for focus in [0, 1, 2] {
                screen.focus = focus;
                let rendered = render(&screen, width, height, ascii);
                assert!(
                    rendered.contains(if focus == 0 {
                        "Mode:"
                    } else if focus == 1 {
                        "Submit to system"
                    } else {
                        "Back; keep record"
                    }),
                    "{width} focus{focus}: {rendered}"
                );
                if ascii {
                    assert!(rendered.is_ascii());
                }
            }
        }
        screen.view = View::Retire;
        screen.inspected = screen.selected().cloned();
        let mut seen = String::new();
        for _ in 0..18 {
            seen.push_str(&render(&screen, 40, 10, true));
            screen.handle(key(KeyCode::Down), 0);
        }
        for text in [
            "downloaded file is kept",
            "batch rows",
            "backups/WAL",
            "x Retire this record",
        ] {
            assert!(seen.contains(text), "missing{text}");
        }
    }
    #[test]
    fn cursor_errors_use_canonical_problem_and_keep_exact_page_and_draft() {
        let mut screen = ready();
        screen.query.limit = 2;
        screen.page = Some(page_at(Uuid::new_v4(), screen.query.clone(), 0, 3, 2));
        screen.index = 1;
        screen.search = super::super::configuration::field("café,ñ,v draft".into());
        let before = serde_json::to_value(screen.page.as_ref().unwrap()).unwrap();
        let selected = screen.selected().unwrap().job.id;
        let Action::Send(Command::ListLibrary { request_id, .. }) =
            screen.handle(key(KeyCode::Char('n')), 10)
        else {
            panic!("older")
        };
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 11,
                result: Err(ControlFailure::transport(
                    "library_cursor_stale is opaque transport detail",
                )),
            }),
            None,
            None,
        );
        assert!(
            !screen.stale,
            "a diagnostic substring is not a canonical code"
        );
        assert_eq!(
            serde_json::to_value(screen.page.as_ref().unwrap()).unwrap(),
            before
        );
        let Action::Send(Command::ListLibrary { request_id, .. }) =
            screen.handle(key(KeyCode::Char('n')), 11)
        else {
            panic!("explicit retry")
        };
        let failure = ControlFailure::from_problem(
            liquid_protocol::Problem::new(
                "library_cursor_stale",
                "opaque unrelated text",
                "Refresh the first page",
            ),
            false,
        );
        for (id, sequence) in [(Uuid::new_v4(), 12), (request_id, 11), (request_id, 13)] {
            screen.reconcile(
                Some(&LibraryOutcome {
                    request_id: id,
                    completed_command: sequence,
                    result: Err(failure.clone()),
                }),
                None,
                None,
            );
            assert!(screen.pending.is_some());
            assert!(!screen.stale);
        }
        screen.reconcile(
            Some(&LibraryOutcome {
                request_id,
                completed_command: 12,
                result: Err(failure.clone()),
            }),
            None,
            None,
        );
        assert!(screen.stale);
        assert!(screen.pending.is_none());
        assert!(
            matches!(&screen.error,Some(PresentationError::Failure(stored))if stored==&failure)
        );
        assert_eq!(screen.selected().unwrap().job.id, selected);
        assert_eq!(screen.search.value, "café,ñ,v draft");
        assert_eq!(
            serde_json::to_value(screen.page.as_ref().unwrap()).unwrap(),
            before
        );
        for language in [Language::Es, Language::En] {
            assert!(
                screen
                    .error
                    .as_ref()
                    .unwrap()
                    .render(language)
                    .contains("library_cursor_stale")
            );
            assert!(matches!(
                screen.handle(key(KeyCode::Char('n')), 12),
                Action::None
            ));
        }
        let Action::Send(Command::ListLibrary { query, .. }) =
            screen.handle(key(KeyCode::Char('r')), 12)
        else {
            panic!("first page explicitly")
        };
        assert!(query.cursor.is_none());
        assert_eq!(query.search, screen.query.search);
        assert_eq!(screen.search.value, "café,ñ,v draft");
    }

    #[test]
    fn library_layout_transitions_preserve_unicode_and_ascii_language_without_isolate_cells() {
        for (language, ascii) in [
            (Language::Es, false),
            (Language::En, true),
            (Language::Es, true),
        ] {
            for (width, height) in [(120, 30), (40, 14)] {
                let mut screen = ready();
                let row = &mut screen.page.as_mut().unwrap().entries[0];
                row.job.name = "captura-café-ñ.bin".into();
                row.job.revision = 513;
                let original = serde_json::to_vec(&row.job).unwrap();
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                for code in [
                    None,
                    Some(KeyCode::Enter),
                    Some(KeyCode::Char('x')),
                    Some(KeyCode::Enter),
                    Some(KeyCode::Char('x')),
                ] {
                    if let Some(code) = code {
                        assert!(matches!(screen.handle(key(code), 1), Action::None));
                    }
                    terminal
                        .draw(|frame| {
                            screen.draw(frame, frame.area(), language, Theme::detect(true), ascii)
                        })
                        .unwrap();
                    let rendered: String = terminal
                        .backend()
                        .buffer()
                        .content
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect();
                    assert!(
                        !rendered
                            .chars()
                            .any(|c| matches!(c, '\u{2066}'..='\u{2069}'))
                    );
                    if ascii {
                        assert!(rendered.is_ascii());
                    }
                    assert!(
                        rendered.contains(if ascii {
                            "captura-caf?-?.bin"
                        } else {
                            "captura-café-ñ.bin"
                        }),
                        "{rendered}"
                    );
                    if screen.view == View::Retire {
                        assert!(
                            rendered.contains(if language.english() {
                                "Retire library record?"
                            } else {
                                "Retirar registro de Biblioteca?"
                            }),
                            "{rendered}"
                        );
                    }
                }
                assert!(screen.pending.is_none());
                screen.handle(key(KeyCode::Enter), 1);
                let entry = screen.inspected.as_ref().unwrap();
                let id = entry.job.id;
                screen.target = Some(ArtifactTarget {
                    id,
                    revision: 513,
                    destination: entry.job.destination.clone(),
                    published: true,
                    identity: None,
                    length: None,
                });
                screen.view = View::Local;
                for code in [
                    None,
                    Some(KeyCode::Char(' ')),
                    Some(KeyCode::Tab),
                    Some(KeyCode::Esc),
                ] {
                    if let Some(code) = code {
                        screen.handle(key(code), 1);
                    }
                    terminal
                        .draw(|frame| {
                            screen.draw(frame, frame.area(), language, Theme::detect(true), ascii)
                        })
                        .unwrap();
                    let rendered: String = terminal
                        .backend()
                        .buffer()
                        .content
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect();
                    assert!(
                        !rendered
                            .chars()
                            .any(|c| matches!(c, '\u{2066}'..='\u{2069}'))
                    );
                    if ascii {
                        assert!(rendered.is_ascii());
                    }
                }
                assert!(screen.worker.is_none());
                assert!(screen.local_pending.is_none());
                assert_eq!(
                    serde_json::to_vec(&screen.selected().unwrap().job).unwrap(),
                    original
                );
                assert!(screen.show_receipt(RetiredRecord {
                    id,
                    previous_revision: 513,
                    revision: 514,
                    sequence: 999
                }));
                screen.handle(key(KeyCode::Char('/')), 1);
                screen.handle(Event::Paste("v,ñ\u{2068}終\u{2069}".into()), 1);
                let raw = screen.search.value.clone();
                let cursor = screen.search.cursor;
                assert!(
                    raw.contains('\u{2068}'),
                    "the Unicode display test retains raw isolation data"
                );
                terminal
                    .draw(|frame| {
                        screen.draw(frame, frame.area(), language, Theme::detect(true), ascii)
                    })
                    .unwrap();
                let rendered: String = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect();
                assert!(
                    !rendered
                        .chars()
                        .any(|c| matches!(c, '\u{2066}'..='\u{2069}'))
                );
                assert_eq!(screen.search.value, raw);
                assert_eq!(screen.search.cursor, cursor);
            }
        }
    }

    #[test]
    fn public_diagnostic_scroll_preserves_full_problem_and_v_is_literal_in_search() {
        let mut screen = ready();
        let id = screen.selected().unwrap().job.id;
        let mut problem = liquid_protocol::Problem::new(
            "library_cursor_stale",
            &"public café message. ".repeat(20),
            &("acción pública. ".repeat(20) + "END-PUBLIC-ACTION"),
        );
        problem.abbreviated = true;
        screen.error = Some(ControlFailure::from_problem(problem.clone(), false).into());
        screen.handle(key(KeyCode::Char('/')), 1);
        screen.handle(key(KeyCode::Char('v')), 1);
        assert_eq!(screen.search.value, "v");
        assert!(screen.diagnostic_scroll.is_none());
        screen.handle(key(KeyCode::Esc), 1);
        let raw = screen.search.value.clone();
        let cursor = screen.search.cursor;
        screen.handle(key(KeyCode::Char('v')), 1);
        assert!(screen.diagnostic_scroll.is_some());
        for language in [Language::Es, Language::En] {
            let value = plain(&screen.error.as_ref().unwrap().render(language), false);
            assert!(value.contains(&problem.message));
            assert!(value.contains(&problem.action));
            assert!(value.contains("library_cursor_stale"));
            assert!(!value.contains("[library-"));
        }
        let mut terminal = Terminal::new(TestBackend::new(40, 14)).unwrap();
        let mut tail = false;
        for _ in 0..50 {
            terminal
                .draw(|frame| {
                    screen.draw(
                        frame,
                        frame.area(),
                        Language::Es,
                        Theme::detect(true),
                        false,
                    )
                })
                .unwrap();
            let rendered: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            tail |= rendered.contains("END-PUBLIC-ACTION");
            assert!(
                !rendered
                    .chars()
                    .any(|c| matches!(c, '\u{2066}'..='\u{2069}'))
            );
            screen.handle(key(KeyCode::Down), 1);
        }
        assert!(tail, "public recovery action is reachable at40x14");
        assert!(matches!(screen.handle(key(KeyCode::Esc), 1), Action::None));
        assert!(screen.diagnostic_scroll.is_none());
        assert_eq!(screen.view, View::List);
        assert_eq!(screen.selected().unwrap().job.id, id);
        assert_eq!(screen.search.value, raw);
        assert_eq!(screen.search.cursor, cursor);
        assert!(screen.pending.is_none());
        assert!(
            matches!(&screen.error,Some(PresentationError::Failure(failure))if failure.problem.as_ref()==Some(&problem))
        );
    }

    #[test]
    fn retirement_large_cas_and_foreign_receipts_remain_exact_through_locale_changes() {
        let mut screen = ready();
        screen.page.as_mut().unwrap().entries[0].job.revision = 9_007_199_254_740_993;
        screen.handle(key(KeyCode::Char('x')), 20);
        let Action::Send(command) = screen.handle(key(KeyCode::Char('x')), 20) else {
            panic!("retire")
        };
        let wire = serde_json::to_vec(&command).unwrap();
        let Command::RetireRecord {
            id,
            expected_revision,
        } = command
        else {
            panic!("retire")
        };
        assert_eq!(expected_revision, 9_007_199_254_740_993);
        let receipt = RetiredRecord {
            id,
            previous_revision: expected_revision,
            revision: expected_revision + 1,
            sequence: 100,
        };
        for (language, ascii) in [
            (Language::Es, false),
            (Language::En, true),
            (Language::Es, true),
        ] {
            let rendered = render_language(&screen, 120, 30, ascii, language);
            assert!(!rendered.contains("[library-"));
            assert!(matches!(
                screen.handle(key(KeyCode::Char('x')), 20),
                Action::None
            ));
            assert!(screen.pending.is_some());
        }
        for (foreign, sequence) in [(Uuid::new_v4(), 21), (id, 20), (id, 22)] {
            screen.reconcile(
                None,
                Some(&RetirementOutcome {
                    id: foreign,
                    expected_revision,
                    completed_command: sequence,
                    result: Ok(receipt.clone()),
                }),
                None,
            );
            assert!(screen.pending.is_some());
            assert_eq!(screen.view, View::Retire);
        }
        let failure = ControlFailure::from_problem(
            liquid_protocol::Problem::new(
                "revision_conflict",
                "Public retirement message",
                "Inspect the same UUID",
            ),
            false,
        );
        screen.reconcile(
            None,
            Some(&RetirementOutcome {
                id,
                expected_revision,
                completed_command: 21,
                result: Err(failure.clone()),
            }),
            None,
        );
        assert!(screen.pending.is_none());
        assert!(
            matches!(&screen.error,Some(PresentationError::Failure(stored))if stored==&failure)
        );
        assert_eq!(
            screen.inspected.as_ref().unwrap().job.revision,
            expected_revision
        );
        let Action::Send(retry) = screen.handle(key(KeyCode::Char('x')), 21) else {
            panic!("explicit same-scope retry")
        };
        assert_eq!(serde_json::to_vec(&retry).unwrap(), wire);
        screen.reconcile(
            None,
            Some(&RetirementOutcome {
                id,
                expected_revision,
                completed_command: 22,
                result: Ok(receipt),
            }),
            None,
        );
        assert_eq!(screen.view, View::List);
        assert!(screen.page.as_ref().unwrap().entries.is_empty());
        assert!(screen.worker.is_none());
        assert!(screen.local_pending.is_none());
    }
}
