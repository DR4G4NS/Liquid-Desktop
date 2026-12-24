//! Real paginated history. The daemon owns the catalog and retirement;
//! one shared client worker owns explicit local artifact actions.
use crate::{
    app::transfer_view::{file_tile, state_badge},
    locale::Language,
    theme::*,
};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    Command, Problem, Uuid,
    catalog::PageDirection,
    client::{ArtifactOutcome, ClientView, LibraryOutcome, RetirementOutcome},
    controls::ControlFailure,
    file_actions::{FileActionOutcome, FileActionWorker},
    library::{
        ArtifactTarget, FileAction, FileActionMode, FileActionResult, FileActionStatus,
        LibraryCursor, LibraryEntry, LibraryFilter, LibraryPage, LibraryQuery, RetiredRecord,
    },
};
use std::{ops::Range, time::Duration};

fn locale(lang: Language) -> Locale {
    lang
}
fn ltext(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(lang), key)
}
fn lformat(lang: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(locale(lang), key, args)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LibraryError {
    Local(&'static str),
    Failure(ControlFailure),
    Technical(String),
}
impl LibraryError {
    fn present(&self, lang: Language) -> String {
        match self {
            Self::Local(key) => ltext(lang, key),
            Self::Failure(failure) => match &failure.problem {
                Some(problem) => liquid_i18n::library_problem_detail(locale(lang), problem),
                None => liquid_i18n::library_failure(locale(lang), failure),
            },
            Self::Technical(message) => {
                liquid_i18n::library_failure(locale(lang), &ControlFailure::local(message, false))
            }
        }
    }
}
impl From<Problem> for LibraryError {
    fn from(problem: Problem) -> Self {
        Self::Failure(ControlFailure::from_problem(problem, false))
    }
}
#[derive(Clone)]
enum Notice {
    Local(&'static str),
    FileResult(FileActionResult),
}
impl Notice {
    fn present(&self, lang: Language) -> String {
        match self {
            Self::Local(key) => ltext(lang, key),
            Self::FileResult(result) => file_result_message(result, lang),
        }
    }
}

// Only a correlated Library reply replaces this bounded page. Failed reads and
// worker replacement retain its original query/position; a Snapshot is no ACK.
fn retain_page_result(
    page: &mut Option<LibraryPage>,
    stale: &mut bool,
    result: Result<LibraryPage, LibraryError>,
) -> Result<(), LibraryError> {
    match result {
        Ok(current) => {
            *page = Some(current);
            *stale = false;
            Ok(())
        }
        Err(error) => {
            *stale = page.is_some();
            Err(error)
        }
    }
}

fn catalog_unavailable(page: Option<&LibraryPage>, stale: &mut bool) {
    *stale |= page.is_some();
}

fn selection_index(current: Option<usize>, length: usize, forward: bool) -> Option<usize> {
    let last = length.checked_sub(1)?;
    Some(match (current, forward) {
        (Some(index), true) => index.saturating_add(1).min(last),
        (Some(index), false) => index.saturating_sub(1).min(last),
        (None, _) => 0,
    })
}

fn page_selection(
    page: &LibraryPage,
    current: Option<Uuid>,
) -> (Option<Uuid>, Option<RetiredRecord>) {
    if let Some(receipt) = &page.retired_record {
        return (None, Some(receipt.clone()));
    }
    (
        current
            .filter(|id| page.entries.iter().any(|entry| entry.job.id == *id))
            .or_else(|| page.entries.first().map(|entry| entry.job.id)),
        None,
    )
}

fn navigation_query(
    page: Option<&LibraryPage>,
    direction: PageDirection,
    blocked: bool,
) -> Option<LibraryQuery> {
    if blocked {
        return None;
    }
    let page = page?;
    if page.retired_record.is_some() {
        return None;
    }
    let cursor: &LibraryCursor = match direction {
        PageDirection::Older => page.older.as_ref(),
        PageDirection::Newer => page.newer.as_ref(),
    }?;
    Some(LibraryQuery {
        cursor: Some(cursor.clone()),
        ..page.query.clone()
    })
}

fn page_position(page: &LibraryPage, lang: Language) -> String {
    let total = page.total.to_string();
    let revision = page.revision.to_string();
    if page.entries.is_empty() {
        lformat(
            lang,
            "library-gui-page-empty",
            &[
                ("total", Arg::Text(&total)),
                ("revision", Arg::Text(&revision)),
            ],
        )
    } else {
        let first = page.offset.saturating_add(1).to_string();
        let last = page
            .offset
            .saturating_add(page.entries.len() as u64)
            .to_string();
        lformat(
            lang,
            "library-gui-page-range",
            &[
                ("first", Arg::Text(&first)),
                ("last", Arg::Text(&last)),
                ("total", Arg::Text(&total)),
                ("revision", Arg::Text(&revision)),
            ],
        )
    }
}

fn row_title(entry: &LibraryEntry, lang: Language) -> String {
    let name = liquid_i18n::display_value(&entry.job.name);
    let state = liquid_i18n::job_state(locale(lang), &entry.job.state);
    let size = entry
        .job
        .total
        .map(|n| liquid_i18n::compact_bytes(locale(lang), n))
        .unwrap_or_else(|| ltext(lang, "library-gui-unknown-size"));
    lformat(
        lang,
        "library-gui-row-title",
        &[
            ("name", Arg::Message(&name)),
            ("state", Arg::Message(&state)),
            ("size", Arg::Message(&size)),
        ],
    )
}

fn record_identity(
    name: &str,
    id: Uuid,
    revision: u64,
    lang: Language,
    retirement: bool,
) -> String {
    let name = liquid_i18n::display_value(name);
    let id = id.to_string();
    let revision = revision.to_string();
    let key = if retirement {
        "library-gui-retirement-identity"
    } else {
        "library-gui-record-identity"
    };
    lformat(
        lang,
        key,
        &[
            ("name", Arg::Message(&name)),
            ("id", Arg::Text(&id)),
            ("revision", Arg::Text(&revision)),
        ],
    )
}

fn history_order(entry: &LibraryEntry, lang: Language) -> String {
    let order = entry.ordinal.to_string();
    let date = liquid_i18n::library_recorded_at(locale(lang), entry.recorded_at);
    lformat(
        lang,
        "library-gui-history-order",
        &[("order", Arg::Text(&order)), ("date", Arg::Message(&date))],
    )
}

fn receipt_query(receipt: &RetiredRecord) -> LibraryQuery {
    LibraryQuery {
        filter: LibraryFilter::History,
        search: receipt.id.to_string(),
        ..Default::default()
    }
}

fn open_query(
    page: Option<&LibraryPage>,
    pending: bool,
    filter: LibraryFilter,
    search: &str,
) -> Option<LibraryQuery> {
    (page.is_none() && !pending).then(|| LibraryQuery {
        filter,
        search: search.to_owned(),
        ..Default::default()
    })
}

fn selected_entry<'a>(
    page: Option<&'a LibraryPage>,
    selected: Option<Uuid>,
    receipt: Option<&RetiredRecord>,
) -> Option<&'a LibraryEntry> {
    if receipt.is_some() {
        return None;
    }
    let id = selected?;
    page?.entries.iter().find(|entry| entry.job.id == id)
}

actions!(
    liquid_library,
    [
        NextLibraryEntry,
        PreviousLibraryEntry,
        InspectLibraryEntry,
        SearchLibrary,
        ConfirmRetirement
    ]
);
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", NextLibraryEntry, Some("LiquidLibraryList")),
        KeyBinding::new("up", PreviousLibraryEntry, Some("LiquidLibraryList")),
        KeyBinding::new("enter", InspectLibraryEntry, Some("LiquidLibraryList")),
        KeyBinding::new("ctrl-f", SearchLibrary, Some("LiquidLibrary")),
        KeyBinding::new(
            "ctrl-enter",
            ConfirmRetirement,
            Some("LiquidLibraryRetirement"),
        ),
    ]);
}
#[derive(Clone)]
pub enum LibraryEvent {
    Send(Box<Command>),
}

#[derive(Clone)]
struct LocalIntent {
    request: Uuid,
    id: Uuid,
    revision: u64,
    action: FileAction,
    mode: FileActionMode,
}
impl LocalIntent {
    fn outcome(
        &self,
        outcome: &FileActionOutcome,
    ) -> Option<Result<FileActionResult, LibraryError>> {
        (outcome.request_id == self.request).then(|| {
            outcome
                .result
                .as_ref()
                .map_err(|problem| LibraryError::from(problem.clone()))
                .and_then(|result| {
                    if result.request_id == self.request
                        && result.id == self.id
                        && result.revision == self.revision
                        && result.action == self.action
                        && result.mode == self.mode
                        && !result.content_verified
                        && result.identity_checked == (self.action != FileAction::OpenDirectory)
                        && matches!(
                            (self.mode, result.status),
                            (FileActionMode::Probe, FileActionStatus::Validated)
                                | (FileActionMode::Dispatch, FileActionStatus::Submitted)
                        )
                    {
                        Ok(result.clone())
                    } else {
                        Err(LibraryError::Local("library-gui-file-scope"))
                    }
                })
        })
    }
}
#[derive(Clone)]
enum PendingKind {
    List { request: Uuid, query: LibraryQuery },
    Retire { id: Uuid, revision: u64 },
    Artifact(LocalIntent),
}
#[derive(Clone)]
struct Pending {
    kind: PendingKind,
    after: Option<u64>,
}
impl Pending {
    fn later(&self, sequence: u64) -> bool {
        self.after.is_some_and(|after| sequence > after)
    }
    fn page(&self, outcome: &LibraryOutcome) -> Option<Result<LibraryPage, LibraryError>> {
        let PendingKind::List { request, query } = &self.kind else {
            return None;
        };
        (outcome.request_id == *request && self.later(outcome.completed_command)).then(|| {
            outcome
                .result
                .clone()
                .map_err(LibraryError::Failure)
                .and_then(|page| {
                    if page.matches(*request, query) {
                        Ok(page)
                    } else {
                        Err(LibraryError::Local("library-gui-page-scope"))
                    }
                })
        })
    }
    fn retirement(
        &self,
        outcome: &RetirementOutcome,
    ) -> Option<Result<RetiredRecord, LibraryError>> {
        let PendingKind::Retire { id, revision } = &self.kind else {
            return None;
        };
        (outcome.id == *id
            && outcome.expected_revision == *revision
            && self.later(outcome.completed_command))
        .then(|| {
            outcome
                .result
                .clone()
                .map_err(LibraryError::Failure)
                .and_then(|receipt| {
                    if receipt.matches(*id, *revision) {
                        Ok(receipt)
                    } else {
                        Err(LibraryError::Local("library-gui-retirement-scope-error"))
                    }
                })
        })
    }
    fn artifact(&self, outcome: &ArtifactOutcome) -> Option<Result<ArtifactTarget, LibraryError>> {
        let PendingKind::Artifact(intent) = &self.kind else {
            return None;
        };
        (outcome.id == intent.id
            && outcome.expected_revision == intent.revision
            && self.later(outcome.completed_command))
        .then(|| {
            outcome
                .result
                .clone()
                .map_err(LibraryError::Failure)
                .and_then(|target| {
                    if target.id == intent.id && target.revision == intent.revision {
                        Ok(target)
                    } else {
                        Err(LibraryError::Local("library-gui-artifact-scope"))
                    }
                })
        })
    }
}
#[derive(Clone)]
struct Retirement {
    id: Uuid,
    revision: u64,
    name: String,
}
impl Retirement {
    fn for_entry(entry: &LibraryEntry) -> Option<Self> {
        entry.can_retire.then(|| Self {
            id: entry.job.id,
            revision: entry.job.revision,
            name: entry.job.name.clone(),
        })
    }
}

pub struct LibraryView {
    lang: Language,
    connected: bool,
    filter: LibraryFilter,
    search: Entity<InputState>,
    page: Option<LibraryPage>,
    selected: Option<Uuid>,
    show_inspector: bool,
    receipt: Option<RetiredRecord>,
    retirement: Option<Retirement>,
    pending: Option<Pending>,
    worker: Option<FileActionWorker>,
    local_pending: Option<LocalIntent>,
    // The download inspector and library share the same single-flight worker.
    // Never display a file result on a different row or revision.
    artifact_scope: Option<(Uuid, u64)>,
    slow_local: bool,
    error: Option<LibraryError>,
    notice: Option<Notice>,
    catalog_stale: bool,
    focus: FocusHandle,
    list_focus: FocusHandle,
    inspector_focus: FocusHandle,
    retirement_focus: FocusHandle,
    return_focus: Option<WeakFocusHandle>,
    scroll: UniformListScrollHandle,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<LibraryEvent> for LibraryView {}
impl LibraryView {
    pub fn new(lang: Language, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ltext(lang, "downloads-gui-search-placeholder"))
        });
        let subscriptions =
            vec![
                cx.subscribe_in(&search, window, |this, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.first(cx);
                    }
                }),
            ];
        Self {
            lang,
            connected: false,
            filter: LibraryFilter::Completed,
            search,
            page: None,
            selected: None,
            show_inspector: false,
            receipt: None,
            retirement: None,
            pending: None,
            worker: None,
            local_pending: None,
            artifact_scope: None,
            slow_local: false,
            error: None,
            notice: None,
            catalog_stale: false,
            focus: cx.focus_handle(),
            list_focus: cx.focus_handle().tab_stop(true),
            inspector_focus: cx.focus_handle().tab_stop(true),
            retirement_focus: cx.focus_handle(),
            return_focus: None,
            scroll: UniformListScrollHandle::new(),
            _subscriptions: subscriptions,
        }
    }
    pub fn operation_pending(&self) -> bool {
        self.pending.is_some()
    }
    pub fn can_show_receipt(&self) -> bool {
        !self.busy() && self.retirement.is_none()
    }
    fn busy(&self) -> bool {
        self.pending.is_some() || self.local_pending.is_some()
    }
    pub fn set_language(&mut self, lang: Language, window: &mut Window, cx: &mut Context<Self>) {
        self.lang = lang;
        self.search.update(cx, |input, cx| {
            input.set_placeholder(ltext(lang, "downloads-gui-search-placeholder"), window, cx)
        });
        cx.notify();
    }
    pub fn focus_target(&self) -> FocusHandle {
        if self.show_inspector {
            self.inspector_focus.clone()
        } else {
            self.list_focus.clone()
        }
    }
    pub fn open(&mut self, cx: &mut Context<Self>) {
        if let Some(query) = open_query(
            self.page.as_ref(),
            self.pending.is_some(),
            self.filter,
            self.search.read(cx).value().as_ref(),
        ) {
            self.query(query, cx);
        }
        cx.notify();
    }
    pub fn show_receipt(
        &mut self,
        receipt: RetiredRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy() || self.retirement.is_some() {
            self.error = Some(LibraryError::Local("library-gui-finish-pending"));
            cx.notify();
            return;
        }
        let query = receipt_query(&receipt);
        self.filter = query.filter;
        self.search.update(cx, |state, cx| {
            state.set_value(query.search, window, cx);
        });
        self.page = None;
        self.selected = None;
        self.catalog_stale = false;
        self.error = None;
        self.notice = None;
        self.receipt = Some(receipt);
        self.artifact_scope = None;
        self.show_inspector = true;
        cx.notify();
    }
    pub(super) fn selected(&self) -> Option<&LibraryEntry> {
        selected_entry(self.page.as_ref(), self.selected, self.receipt.as_ref())
    }
    fn begin(&mut self, command: Command, kind: PendingKind, cx: &mut Context<Self>) {
        if self.busy() || !self.connected {
            return;
        }
        self.artifact_scope = match &kind {
            PendingKind::Artifact(intent) => Some((intent.id, intent.revision)),
            _ => None,
        };
        self.pending = Some(Pending { kind, after: None });
        self.error = None;
        self.notice = None;
        cx.emit(LibraryEvent::Send(Box::new(command)));
        cx.notify();
    }
    fn query(&mut self, query: LibraryQuery, cx: &mut Context<Self>) {
        if self.retirement.is_some() {
            return;
        }
        if let Err(problem) = query.validate() {
            self.error = Some(problem.into());
            cx.notify();
            return;
        }
        let request = Uuid::new_v4();
        self.begin(
            Command::ListLibrary {
                request_id: request,
                query: query.clone(),
            },
            PendingKind::List { request, query },
            cx,
        );
    }
    fn first(&mut self, cx: &mut Context<Self>) {
        let query = LibraryQuery {
            filter: self.filter,
            search: self.search.read(cx).value().to_string(),
            ..Default::default()
        };
        self.query(query, cx);
    }
    fn dirty_query(&self, cx: &App) -> bool {
        self.page.as_ref().is_some_and(|page| {
            page.query.filter != self.filter
                || page.query.search != self.search.read(cx).value().as_ref()
        })
    }
    fn navigate(&mut self, direction: PageDirection, cx: &mut Context<Self>) {
        let blocked = self.busy()
            || !self.connected
            || self.catalog_stale
            || self.dirty_query(cx)
            || self.retirement.is_some();
        if let Some(query) = navigation_query(self.page.as_ref(), direction, blocked) {
            self.query(query, cx);
        }
    }
    fn next(&mut self, cx: &mut Context<Self>) {
        self.navigate(PageDirection::Older, cx);
    }
    fn previous(&mut self, cx: &mut Context<Self>) {
        self.navigate(PageDirection::Newer, cx);
    }
    pub fn command_queued(&mut self, after: u64, cx: &mut Context<Self>) {
        if let Some(pending) = &mut self.pending {
            pending.after = Some(after);
        }
        cx.notify();
    }
    pub fn command_failed(&mut self, error: String, cx: &mut Context<Self>) {
        self.pending = None;
        self.error = Some(LibraryError::Technical(error));
        cx.notify();
    }
    pub fn reconnected(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.connected = false;
        if self.local_pending.is_none() {
            self.artifact_scope = None;
        }
        catalog_unavailable(self.page.as_ref(), &mut self.catalog_stale);
        self.notice = Some(Notice::Local("library-gui-reconnected"));
        cx.notify();
    }
    fn remove_cached(&mut self, id: Uuid) {
        if let Some(page) = &mut self.page {
            let count = page.entries.len();
            page.entries.retain(|entry| entry.job.id != id);
            if page.entries.len() != count {
                page.total = page.total.saturating_sub(1);
                page.older = None;
                page.newer = None;
                self.catalog_stale = true;
            }
        }
        if self.selected == Some(id) {
            self.selected = self
                .page
                .as_ref()
                .and_then(|page| page.entries.first().map(|entry| entry.job.id));
        }
    }
    pub fn sync(&mut self, view: &ClientView, cx: &mut Context<Self>) {
        let connected_changed = self.connected != view.connected;
        self.connected = view.connected;
        if !view.connected {
            catalog_unavailable(self.page.as_ref(), &mut self.catalog_stale);
        }
        if let Some(result) = view
            .last_library
            .as_ref()
            .and_then(|outcome| self.pending.as_ref()?.page(outcome))
        {
            self.pending = None;
            match retain_page_result(&mut self.page, &mut self.catalog_stale, result) {
                Ok(()) => {
                    if let Some(page) = &self.page {
                        let previous_selection = self.selected;
                        (self.selected, self.receipt) = page_selection(page, self.selected);
                        if self.receipt.is_some() {
                            self.show_inspector = true;
                        } else if previous_selection != self.selected || self.selected.is_none() {
                            self.show_inspector = false;
                        }
                    }
                    self.error = None;
                }
                Err(error) => self.error = Some(error),
            }
            cx.notify();
        }
        if let Some(result) = view
            .last_retirement
            .as_ref()
            .and_then(|outcome| self.pending.as_ref()?.retirement(outcome))
        {
            self.pending = None;
            match result {
                Ok(receipt) => {
                    self.retirement = None;
                    self.remove_cached(receipt.id);
                    self.receipt = Some(receipt);
                    self.show_inspector = true;
                    self.notice = Some(Notice::Local("library-gui-retired"));
                    self.error = None;
                }
                Err(error) => self.error = Some(error),
            }
            cx.notify();
        }
        if let Some(result) = view
            .last_artifact
            .as_ref()
            .and_then(|outcome| self.pending.as_ref()?.artifact(outcome))
        {
            let pending = self.pending.take();
            if let Some(Pending {
                kind: PendingKind::Artifact(intent),
                ..
            }) = pending
            {
                match result {
                    Ok(target) => {
                        if self.worker.is_none() {
                            match FileActionWorker::spawn() {
                                Ok(worker) => self.worker = Some(worker),
                                Err(problem) => self.error = Some(problem.into()),
                            }
                        }
                        if let Some(worker) = &self.worker {
                            match worker.submit(intent.request, target, intent.action, intent.mode)
                            {
                                Ok(()) => {
                                    self.local_pending = Some(intent);
                                    self.error = None;
                                }
                                Err(problem) => self.error = Some(problem.into()),
                            }
                        }
                    }
                    Err(error) => self.error = Some(error),
                }
            }
            cx.notify();
        }
        if let Some(outcome) = self.worker.as_ref().and_then(FileActionWorker::take_result)
            && let Some(result) = self
                .local_pending
                .as_ref()
                .and_then(|intent| intent.outcome(&outcome))
        {
            self.local_pending = None;
            self.slow_local = false;
            match result {
                Ok(result) => {
                    self.notice = Some(Notice::FileResult(result));
                    self.error = None;
                }
                Err(error) => {
                    self.error = Some(error);
                    self.notice = None;
                }
            }
            cx.notify();
        }
        let slow = self
            .worker
            .as_ref()
            .and_then(FileActionWorker::elapsed)
            .is_some_and(|elapsed| elapsed >= Duration::from_secs(10));
        if slow != self.slow_local {
            self.slow_local = slow;
            cx.notify();
        }
        if connected_changed {
            cx.notify();
        }
    }
    fn select(&mut self, id: Uuid, inspect: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() || self.retirement.is_some() {
            return;
        }
        self.selected = Some(id);
        self.receipt = None;
        self.show_inspector = inspect;
        if inspect {
            self.return_focus = window.focused(cx).map(|focus| focus.downgrade());
            self.inspector_focus.focus(window, cx);
        }
        cx.notify();
    }
    fn move_selection(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self.busy() || self.retirement.is_some() {
            return;
        }
        let Some(page) = &self.page else {
            return;
        };
        let old = self
            .selected
            .and_then(|id| page.entries.iter().position(|entry| entry.job.id == id));
        let Some(next) = selection_index(old, page.entries.len(), forward) else {
            return;
        };
        self.selected = Some(page.entries[next].job.id);
        self.receipt = None;
        self.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
        cx.notify();
    }
    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        if self.retirement.take().is_some() {
            self.inspector_focus.focus(window, cx);
            cx.notify();
            return;
        }
        self.show_inspector = false;
        self.receipt = None;
        if let Some(target) = self
            .return_focus
            .as_ref()
            .and_then(WeakFocusHandle::upgrade)
            && self.focus.contains(&target, window)
            && !self.inspector_focus.contains(&target, window)
        {
            target.focus(window, cx);
        } else {
            self.list_focus.focus(window, cx);
        }
        cx.notify();
    }
    fn prepare_action(&mut self, action: FileAction, mode: FileActionMode, cx: &mut Context<Self>) {
        if self.busy() || self.retirement.is_some() || self.catalog_stale {
            return;
        }
        let Some(entry) = self.selected() else {
            return;
        };
        if action != FileAction::OpenDirectory && !entry.can_open {
            return;
        }
        self.request_artifact(entry.job.id, entry.job.revision, action, mode, cx);
    }

    pub(crate) fn artifact_feedback(&self, id: Uuid, revision: u64) -> Option<(bool, String)> {
        if self.artifact_scope != Some((id, revision)) {
            return None;
        }
        if self.busy() {
            let key = if self.slow_local {
                "library-gui-local-slow"
            } else {
                "library-gui-local-pending"
            };
            return Some((false, ltext(self.lang, key)));
        }
        if let Some(error) = &self.error {
            return Some((true, error.present(self.lang)));
        }
        self.notice
            .as_ref()
            .map(|notice| (false, notice.present(self.lang)))
    }

    pub(crate) fn request_artifact(
        &mut self,
        id: Uuid,
        revision: u64,
        action: FileAction,
        mode: FileActionMode,
        cx: &mut Context<Self>,
    ) {
        if !self.can_show_receipt() || !self.connected {
            return;
        }
        let intent = LocalIntent {
            request: Uuid::new_v4(),
            id,
            revision,
            action,
            mode,
        };
        self.begin(
            Command::ArtifactTarget {
                id: intent.id,
                expected_revision: intent.revision,
            },
            PendingKind::Artifact(intent),
            cx,
        );
    }
    fn request_retirement(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() || self.catalog_stale {
            return;
        }
        self.retirement = self.selected().and_then(Retirement::for_entry);
        if self.retirement.is_some() {
            self.retirement_focus.focus(window, cx);
        }
        cx.notify();
    }
    fn confirm_retirement(&mut self, cx: &mut Context<Self>) {
        let Some(confirmation) = self.retirement.clone() else {
            return;
        };
        self.begin(
            Command::RetireRecord {
                id: confirmation.id,
                expected_revision: confirmation.revision,
            },
            PendingKind::Retire {
                id: confirmation.id,
                revision: confirmation.revision,
            },
            cx,
        );
    }
    fn rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let entries: Vec<_> = range
            .filter_map(|index| self.page.as_ref()?.entries.get(index).cloned())
            .collect();
        let wide = window.viewport_size().width >= px(720.);
        let icons = wide && (!self.show_inspector || window.viewport_size().width >= px(1120.));
        let rtl = self.lang.is_rtl();
        entries
            .into_iter()
            .map(|entry| {
                let id = entry.job.id;
                let selected = self.selected == Some(id);
                let title = row_title(&entry, self.lang);
                let job = &entry.job;
                let state = liquid_i18n::job_state(locale(self.lang), &job.state);
                let size = job
                    .total
                    .map(|n| liquid_i18n::compact_bytes(locale(self.lang), n))
                    .unwrap_or_else(|| ltext(self.lang, "library-gui-unknown-size"));
                div()
                    .id(SharedString::from(format!("library-entry-{id}")))
                    .role(Role::ListBoxOption)
                    .aria_label(title)
                    .aria_selected(selected)
                    .w_full()
                    .h(px(76.))
                    .flex()
                    .gap_3()
                    .items_center()
                    .when(rtl, |row| row.flex_row_reverse())
                    .overflow_hidden()
                    .px(if wide { px(22.) } else { px(12.) })
                    .border_b_1()
                    .border_color(color(DIVIDER))
                    .bg(color(if selected { SELECTION } else { BACKGROUND }))
                    .when(!selected, |row| row.hover(|s| s.bg(color(PANEL))))
                    .cursor_pointer()
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.select(id, true, window, cx)),
                    )
                    .when(icons, |row| row.child(file_tile(&job.name)))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .gap_3()
                                    .items_center()
                                    .when(rtl, |row| row.flex_row_reverse())
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(liquid_i18n::display_value(&job.name)),
                                    )
                                    .child(state_badge(&job.state, state)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .when(rtl, |row| row.flex_row_reverse())
                                    .text_size(px(12.))
                                    .child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "library-row-origin-{id}"
                                            )))
                                            .role(Role::Label)
                                            .flex_1()
                                            .min_w_0()
                                            .text_color(color(MUTED))
                                            .truncate()
                                            .child(lformat(
                                                self.lang,
                                                "library-gui-value",
                                                &[(
                                                    "value",
                                                    Arg::Message(&liquid_i18n::display_value(
                                                        &job.source,
                                                    )),
                                                )],
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_color(color(TEXT_SECONDARY))
                                            .font_family(cx.theme().mono_font_family.clone())
                                            .child(size),
                                    ),
                            ),
                    )
                    .child(
                        Icon::new(if rtl {
                            Glyph::ChevronLeft
                        } else {
                            Glyph::ChevronRight
                        })
                        .size_4()
                        .text_color(color(MUTED)),
                    )
                    .into_any_element()
            })
            .collect()
    }
    fn inspector(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut panel = div()
            .id("library-inspector")
            .role(Role::Region)
            .aria_label(ltext(self.lang, "library-gui-record"))
            .track_focus(&self.inspector_focus)
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .overflow_y_scroll()
            .p_4()
            .gap_3()
            .child(
                Button::new("library-back")
                    .ghost()
                    .justify_start()
                    .icon(if self.lang.is_rtl() {
                        Glyph::ChevronRight
                    } else {
                        Glyph::ChevronLeft
                    })
                    .text_color(color(TEXT_SECONDARY))
                    .label(ltext(self.lang, "library-gui-back-results"))
                    .disabled(self.busy())
                    .on_click(cx.listener(|this, _, window, cx| this.back(window, cx))),
            );
        if let Some(receipt) = &self.receipt {
            return panel
                .child(label(
                    "library-retired-receipt",
                    receipt_message(receipt, self.lang),
                ))
                .child(label(
                    "library-retired-limit",
                    ltext(self.lang, "library-gui-receipt-limit"),
                ))
                .into_any_element();
        }
        let Some(entry) = self.selected() else {
            return panel
                .child(label(
                    "library-no-selection",
                    ltext(self.lang, "library-gui-select-record"),
                ))
                .into_any_element();
        };
        let job = &entry.job;
        panel = panel
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                    .child(file_tile(&job.name))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .id("library-record-name")
                                    .role(Role::Heading)
                                    .aria_level(2)
                                    .aria_label(record_identity(
                                        &job.name,
                                        job.id,
                                        job.revision,
                                        self.lang,
                                        false,
                                    ))
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .whitespace_normal()
                                    .child(liquid_i18n::display_value(&job.name)),
                            )
                            .child(state_badge(
                                &job.state,
                                liquid_i18n::job_state(locale(self.lang), &job.state),
                            )),
                    ),
            )
            .child(label(
                "library-record-destination",
                lformat(
                    self.lang,
                    "library-gui-destination",
                    &[(
                        "path",
                        Arg::Message(&liquid_i18n::display_value(
                            &job.destination.display().to_string(),
                        )),
                    )],
                ),
            ))
            .child(label(
                "library-record-size",
                lformat(
                    self.lang,
                    "library-gui-recorded-size",
                    &[(
                        "size",
                        Arg::Message(
                            &job.total
                                .map(|n| liquid_i18n::compact_bytes(locale(self.lang), n))
                                .unwrap_or_else(|| ltext(self.lang, "library-gui-unknown")),
                        ),
                    )],
                ),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .when(entry.can_open, |actions| {
                        actions
                            .child(
                                Button::new("library-open-file")
                                    .primary()
                                    .icon(Glyph::File)
                                    .label(ltext(self.lang, "library-gui-open-file"))
                                    .disabled(self.busy() || self.catalog_stale || !self.connected)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.prepare_action(
                                            FileAction::OpenFile,
                                            FileActionMode::Dispatch,
                                            cx,
                                        )
                                    })),
                            )
                            .child(
                                Button::new("library-reveal-file")
                                    .icon(Glyph::FolderOpen)
                                    .label(ltext(self.lang, "library-gui-reveal-file"))
                                    .disabled(self.busy() || self.catalog_stale || !self.connected)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.prepare_action(
                                            FileAction::RevealFile,
                                            FileActionMode::Dispatch,
                                            cx,
                                        )
                                    })),
                            )
                            .child(
                                Button::new("library-probe-file")
                                    .ghost()
                                    .label(ltext(self.lang, "library-gui-probe-file"))
                                    .disabled(self.busy() || self.catalog_stale || !self.connected)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.prepare_action(
                                            FileAction::OpenFile,
                                            FileActionMode::Probe,
                                            cx,
                                        )
                                    })),
                            )
                    })
                    .child(
                        Button::new("library-open-directory")
                            .label(ltext(self.lang, "library-gui-open-directory"))
                            .disabled(self.busy() || self.catalog_stale || !self.connected)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.prepare_action(
                                    FileAction::OpenDirectory,
                                    FileActionMode::Dispatch,
                                    cx,
                                )
                            })),
                    )
                    .when(entry.can_retire, |actions| {
                        actions.child(
                            Button::new("library-retire-record")
                                .ghost()
                                .label(ltext(self.lang, "library-gui-retire"))
                                .disabled(self.busy() || self.catalog_stale || !self.connected)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.request_retirement(window, cx)
                                })),
                        )
                    }),
            )
            .child(label(
                "library-record-identity",
                record_identity(&job.name, job.id, job.revision, self.lang, false),
            ))
            .child(label(
                "library-record-order",
                history_order(entry, self.lang),
            ))
            .child(label(
                "library-integrity-history",
                ltext(self.lang, "library-gui-integrity-history"),
            ))
            .child(label(
                "library-reference-status",
                verification_message(&job.verification, self.lang),
            ))
            .when_some(job.problem.as_ref(), |p, problem| {
                let text = liquid_i18n::library_problem_detail(locale(self.lang), problem);
                p.child(
                    div()
                        .id("library-historical-problem")
                        .role(Role::Alert)
                        .aria_label(text.clone())
                        .whitespace_normal()
                        .text_color(color(ERROR_TEXT))
                        .child(text),
                )
            })
            .when_some(job.local_sha256.clone(), |p, hash| {
                p.child(label(
                    "library-historical-hash",
                    lformat(
                        self.lang,
                        "library-gui-hash-completion",
                        &[("hash", Arg::Text(&hash))],
                    ),
                ))
            })
            .when_some(job.expected_sha256.clone(), |p, hash| {
                p.child(label(
                    "library-reference",
                    lformat(
                        self.lang,
                        "library-gui-hash-reference",
                        &[("hash", Arg::Text(&hash))],
                    ),
                ))
            });
        if let Some(confirmation) = &self.retirement {
            panel = panel.child(
                div()
                    .id("library-retirement")
                    .role(Role::Region)
                    .aria_label(ltext(self.lang, "library-gui-confirm-retirement"))
                    .track_focus(&self.retirement_focus)
                    .key_context("LiquidLibraryRetirement")
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p_3()
                    .border_1()
                    .border_color(color(BORDER))
                    .child(label(
                        "library-retirement-identity",
                        record_identity(
                            &confirmation.name,
                            confirmation.id,
                            confirmation.revision,
                            self.lang,
                            true,
                        ),
                    ))
                    .child(label(
                        "library-retirement-scope",
                        ltext(self.lang, "library-gui-retirement-scope"),
                    ))
                    .child(
                        Button::new("library-confirm-retirement")
                            .danger()
                            .label(ltext(self.lang, "library-gui-retire-keep-files"))
                            .disabled(self.busy() || !self.connected)
                            .on_click(cx.listener(|this, _, _, cx| this.confirm_retirement(cx))),
                    )
                    .child(
                        Button::new("library-cancel-retirement")
                            .ghost()
                            .label(ltext(self.lang, "library-gui-keep-record"))
                            .disabled(self.busy())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.retirement = None;
                                cx.notify();
                            })),
                    ),
            );
        }
        panel.into_any_element()
    }
}
fn label(id: &'static str, value: impl Into<SharedString>) -> AnyElement {
    let value = value.into();
    div()
        .id(id)
        .role(Role::Label)
        .aria_label(value.clone())
        .whitespace_normal()
        .text_size(px(13.))
        .text_color(color(TEXT_SECONDARY))
        .child(value)
        .into_any_element()
}
pub fn receipt_message(receipt: &RetiredRecord, lang: Language) -> String {
    let id = receipt.id.to_string();
    let previous = receipt.previous_revision.to_string();
    let revision = receipt.revision.to_string();
    let sequence = receipt.sequence.to_string();
    lformat(
        lang,
        "library-gui-receipt",
        &[
            ("id", Arg::Text(&id)),
            ("previous", Arg::Text(&previous)),
            ("revision", Arg::Text(&revision)),
            ("sequence", Arg::Text(&sequence)),
        ],
    )
}

fn verification_message(verification: &liquid_protocol::Verification, lang: Language) -> String {
    use liquid_protocol::Verification;
    match verification {
        Verification::NotRequested => ltext(lang, "library-gui-verification-none"),
        Verification::Pending => ltext(lang, "library-gui-verification-pending"),
        Verification::Matched => ltext(lang, "library-gui-verification-matched"),
        Verification::Mismatch => ltext(lang, "library-gui-verification-mismatch"),
    }
}
fn file_result_message(result: &FileActionResult, lang: Language) -> String {
    match result.status {
        FileActionStatus::Validated if result.action == FileAction::OpenDirectory => {
            ltext(lang, "library-gui-file-validated-directory")
        }
        FileActionStatus::Validated => ltext(lang, "library-gui-file-validated"),
        FileActionStatus::Submitted => ltext(lang, "library-gui-file-submitted"),
    }
}
impl Render for LibraryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let narrow = window.viewport_size().width < px(980.);
        let busy = self.busy();
        let count = self.page.as_ref().map_or(0, |page| page.entries.len());
        let dirty = self.dirty_query(cx);
        let navigation_blocked =
            busy || !self.connected || dirty || self.catalog_stale || self.retirement.is_some();
        let mut panel = div()
            .id("library-workspace")
            .role(Role::Region)
            .aria_label(ltext(self.lang, "library-gui-workspace"))
            .track_focus(&self.focus)
            .key_context("LiquidLibrary")
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .on_action(cx.listener(|this, _: &SearchLibrary, window, cx| {
                this.search.read(cx).focus_handle(cx).focus(window, cx)
            }))
            .on_action(cx.listener(|this, _: &ConfirmRetirement, _, cx| {
                if this.retirement.is_some() {
                    this.confirm_retirement(cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .px_6()
                    .py_4()
                    .gap_3()
                    .border_b_1()
                    .border_color(color(DIVIDER))
                    .child(
                        div()
                            .id("library-heading")
                            .role(Role::Group)
                            .aria_label(ltext(self.lang, "library-gui-heading"))
                            .flex()
                            .items_center()
                            .gap_1()
                            .p_1()
                            .bg(color(SIDEBAR))
                            .rounded(px(10.))
                            .child(
                                Button::new("library-completed")
                                    .ghost()
                                    .label(liquid_i18n::library_filter(
                                        locale(self.lang),
                                        LibraryFilter::Completed,
                                    ))
                                    .toggled(self.filter == LibraryFilter::Completed)
                                    .when(self.filter == LibraryFilter::Completed, |b| {
                                        b.bg(color(SELECTION)).text_color(color(PRIMARY))
                                    })
                                    .disabled(busy || self.retirement.is_some())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.filter = LibraryFilter::Completed;
                                        this.first(cx);
                                    })),
                            )
                            .child(
                                Button::new("library-history")
                                    .ghost()
                                    .label(liquid_i18n::library_filter(
                                        locale(self.lang),
                                        LibraryFilter::History,
                                    ))
                                    .toggled(self.filter == LibraryFilter::History)
                                    .when(self.filter == LibraryFilter::History, |b| {
                                        b.bg(color(SELECTION)).text_color(color(PRIMARY))
                                    })
                                    .disabled(busy || self.retirement.is_some())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.filter = LibraryFilter::History;
                                        this.first(cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w(px(268.))
                            .items_center()
                            .gap_2()
                            .child(
                                div().flex_1().min_w_0().child(
                                    crate::app::add_editor::clearable_input(
                                        self.lang,
                                        &self.search,
                                        &ltext(self.lang, "downloads-gui-search"),
                                        Input::new(&self.search)
                                            .prefix(
                                                Icon::new(Glyph::Search)
                                                    .size_4()
                                                    .text_color(color(MUTED)),
                                            )
                                            .id("library-search")
                                            .aria_label(ltext(
                                                self.lang,
                                                "library-gui-search-label",
                                            )),
                                        busy || self.retirement.is_some(),
                                        cx,
                                    ),
                                ),
                            )
                            .child(
                                Button::new("library-refresh")
                                    .icon(Glyph::RefreshCw)
                                    .accessibility_label(ltext(self.lang, "library-gui-refresh"))
                                    .tooltip(ltext(self.lang, "library-gui-search-help"))
                                    .disabled(busy || !self.connected || self.retirement.is_some())
                                    .on_click(cx.listener(|this, _, _, cx| this.first(cx))),
                            ),
                    ),
            )
            .when(self.page.is_none() && self.pending.is_none(), |p| {
                p.child(label(
                    "library-unavailable",
                    ltext(self.lang, "library-gui-unavailable"),
                ))
            })
            .when(dirty, |p| {
                p.child(label(
                    "library-query-draft",
                    ltext(self.lang, "library-gui-query-draft"),
                ))
            })
            .when(self.catalog_stale, |p| {
                p.child(label(
                    "library-catalog-stale",
                    ltext(self.lang, "library-gui-catalog-stale"),
                ))
            })
            .when_some(
                self.error.as_ref().map(|error| error.present(self.lang)),
                |p, error| {
                    p.child(
                        div()
                            .id("library-error")
                            .role(Role::Alert)
                            .aria_label(error.clone())
                            .whitespace_normal()
                            .text_color(color(ERROR_TEXT))
                            .p_3()
                            .child(error),
                    )
                },
            )
            .when_some(
                self.notice.as_ref().map(|notice| notice.present(self.lang)),
                |p, notice| {
                    p.child(
                        div()
                            .id("library-notice")
                            .accessibility_id("library-notice")
                            .role(Role::Status)
                            .aria_label(notice.clone())
                            .whitespace_normal()
                            .text_color(color(SUCCESS_TEXT))
                            .p_3()
                            .child(notice),
                    )
                },
            )
            .when(self.local_pending.is_some(), |p| {
                p.child(label(
                    "library-local-pending",
                    ltext(self.lang, "library-gui-local-pending"),
                ))
            })
            .when(self.pending.is_some(), |p| {
                p.child(label(
                    "library-command-pending",
                    ltext(self.lang, "library-gui-command-pending"),
                ))
            })
            .when(self.slow_local, |p| {
                p.child(label(
                    "library-local-slow",
                    ltext(self.lang, "library-gui-local-slow"),
                ))
            });
        let list = div()
            .id("library-list")
            .role(Role::ListBox)
            .aria_label(ltext(self.lang, "library-gui-results"))
            .track_focus(&self.list_focus)
            .key_context("LiquidLibraryList")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .on_action(
                cx.listener(|this, _: &NextLibraryEntry, _, cx| this.move_selection(true, cx)),
            )
            .on_action(
                cx.listener(|this, _: &PreviousLibraryEntry, _, cx| this.move_selection(false, cx)),
            )
            .on_action(cx.listener(|this, _: &InspectLibraryEntry, window, cx| {
                if let Some(id) = this.selected {
                    this.select(id, true, window, cx);
                }
            }))
            .when(
                count == 0
                    && self.receipt.is_none()
                    && self
                        .page
                        .as_ref()
                        .is_some_and(|page| page.retired_record.is_none()),
                |p| {
                    let key = if self
                        .page
                        .as_ref()
                        .is_some_and(|p| !p.query.search.is_empty())
                    {
                        "library-gui-empty"
                    } else if self.filter == LibraryFilter::History {
                        "library-gui-history-empty"
                    } else {
                        "library-gui-archive-empty"
                    };
                    let text = ltext(self.lang, key);
                    p.child(
                        div()
                            .id("library-empty")
                            .role(Role::Status)
                            .aria_label(text.clone())
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .items_center()
                            .gap_4()
                            .px_5()
                            .text_color(color(TEXT_SECONDARY))
                            .child(
                                div()
                                    .flex()
                                    .size(px(68.))
                                    .rounded_full()
                                    .justify_center()
                                    .items_center()
                                    .bg(color(SECONDARY).opacity(0.14))
                                    .child(
                                        Icon::new(Glyph::LibraryBig)
                                            .size_8()
                                            .text_color(color(0xd9c7ff)),
                                    ),
                            )
                            .child(div().whitespace_normal().child(text)),
                    )
                },
            )
            .when_some(
                self.page
                    .as_ref()
                    .and_then(|page| page.retired_record.as_ref()),
                |p, receipt| {
                    p.child(label(
                        "library-result-receipt",
                        receipt_message(receipt, self.lang),
                    ))
                    .child(label(
                        "library-result-receipt-help",
                        ltext(self.lang, "library-gui-receipt-help"),
                    ))
                },
            )
            .when(count > 0, |list| {
                list.child(
                    uniform_list("library-rows", count, cx.processor(Self::rows))
                        .track_scroll(&self.scroll)
                        .flex_1()
                        .min_h(px(0.)),
                )
            })
            .when(
                count > 0 || self.page.as_ref().is_some_and(|page| page.total > 0),
                |body| {
                    body.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .p_3()
                            .child(
                                Button::new("library-first")
                                    .ghost()
                                    .label(ltext(self.lang, "library-gui-first"))
                                    .disabled(busy || !self.connected || self.retirement.is_some())
                                    .on_click(cx.listener(|this, _, _, cx| this.first(cx))),
                            )
                            .child(
                                Button::new("library-previous")
                                    .ghost()
                                    .label(ltext(self.lang, "library-gui-previous"))
                                    .disabled(
                                        navigation_query(
                                            self.page.as_ref(),
                                            PageDirection::Newer,
                                            navigation_blocked,
                                        )
                                        .is_none(),
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| this.previous(cx))),
                            )
                            .child(
                                Button::new("library-next")
                                    .ghost()
                                    .label(ltext(self.lang, "library-gui-next"))
                                    .disabled(
                                        navigation_query(
                                            self.page.as_ref(),
                                            PageDirection::Older,
                                            navigation_blocked,
                                        )
                                        .is_none(),
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| this.next(cx))),
                            )
                            .when_some(self.page.as_ref(), |p, page| {
                                p.child(label("library-page-count", page_position(page, self.lang)))
                            }),
                    )
                },
            );
        let body = div()
            .flex()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .when(!(narrow && self.show_inspector), |body| body.child(list))
            .when(self.show_inspector, |body| {
                body.child(
                    div()
                        .flex()
                        .min_w(px(0.))
                        .min_h(px(0.))
                        .when(narrow, |p| p.flex_1())
                        .when(!narrow, |p| {
                            p.w(px(366.))
                                .border_l_1()
                                .border_color(color(DIVIDER))
                                .bg(color(SIDEBAR))
                        })
                        .child(self.inspector(cx)),
                )
            });
        panel = panel.child(body);
        panel
    }
}

#[cfg(test)]
mod tests {
    use liquid_protocol::controls::ControlFailure;
    fn plain(value: &str) -> String {
        value
            .chars()
            .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
            .collect()
    }
    use super::{
        LibraryError, Notice, catalog_unavailable, history_order, locale, record_identity,
        retain_page_result, row_title,
    };
    use super::{
        LocalIntent, Pending, PendingKind, Retirement, file_result_message, navigation_query,
        open_query, page_position, page_selection, receipt_query, selected_entry, selection_index,
    };
    use crate::locale::Language;
    use liquid_protocol::{
        Job, JobState, TransferPolicy, Uuid, Verification,
        catalog::PageDirection,
        client::{ArtifactOutcome, LibraryOutcome, RetirementOutcome},
        file_actions::FileActionOutcome,
        library::{
            ArtifactTarget, FileAction, FileActionMode, FileActionResult, FileActionStatus,
            LibraryCursor, LibraryEntry, LibraryFilter, LibraryPage, LibraryQuery, RetiredRecord,
        },
    };
    fn entry() -> LibraryEntry {
        LibraryEntry {
            job: Job {
                placement: Default::default(),
                mirror_origins: vec![],
                policy: TransferPolicy::default(),
                metrics: Default::default(),
                expected_sha256: None,
                verification: Verification::NotRequested,
                durable_bytes: 3,
                resumable: false,
                id: Uuid::new_v4(),
                revision: 7,
                generation: 1,
                name: "fixture.bin".into(),
                source: "https://example.test".into(),
                destination: std::env::temp_dir().join("fixture.bin"),
                state: JobState::Completed,
                received: 3,
                total: Some(3),
                local_sha256: None,
                problem: None,
            },
            ordinal: 19,
            recorded_at: None,
            can_open: true,
            can_retire: true,
        }
    }

    #[test]
    fn library_problem_keeps_full_public_detail_language_and_exact_page_owner() {
        let request = Uuid::new_v4();
        let sequence = (1_u64 << 53) + 19;
        let pending = Pending {
            kind: PendingKind::List {
                request,
                query: LibraryQuery::default(),
            },
            after: Some(sequence),
        };
        let message = "é".repeat(256);
        let action = "ñ".repeat(256);
        let problem = liquid_protocol::Problem {
            abbreviated: true,
            ..liquid_protocol::Problem::new("unknown_library_condition", &message, &action)
        };
        let failure = ControlFailure::from_problem(problem.clone(), false);
        let mut outcome = LibraryOutcome {
            completed_command: sequence,
            request_id: request,
            result: Err(failure.clone()),
        };
        assert!(pending.page(&outcome).is_none());
        outcome.completed_command += 1;
        outcome.request_id = Uuid::new_v4();
        assert!(pending.page(&outcome).is_none());
        outcome.request_id = request;
        let error = pending.page(&outcome).unwrap().unwrap_err();
        assert_eq!(error, LibraryError::Failure(failure));
        let es = error.present(Language::Es);
        let en = error.present(Language::En);
        for rendered in [&es, &en] {
            assert!(rendered.contains(&message));
            assert!(rendered.contains(&action));
            assert!(!rendered.contains('\u{fffd}'));
        }
        assert_ne!(es, en);
        let LibraryError::Failure(retained) = error else {
            unreachable!()
        };
        assert_eq!(retained.problem, Some(problem));
        assert!(!retained.indeterminate);
        let opaque = LibraryError::Technical("library_cursor_stale is opaque text".into());
        assert_eq!(
            opaque.present(Language::En),
            liquid_i18n::library_failure(
                locale(Language::En),
                &ControlFailure::local("library_cursor_stale is opaque text", false)
            )
        );
    }

    #[test]
    fn local_action_problem_and_notice_keep_probe_dispatch_and_language_separate() {
        let intent = intent();
        let problem = liquid_protocol::Problem::new(
            "file_action_rejected",
            "public message",
            "public action",
        );
        let mut outcome = FileActionOutcome {
            request_id: Uuid::new_v4(),
            result: Err(problem.clone()),
        };
        assert!(intent.outcome(&outcome).is_none());
        outcome.request_id = intent.request;
        let error = intent.outcome(&outcome).unwrap().unwrap_err();
        let LibraryError::Failure(failure) = &error else {
            unreachable!()
        };
        assert_eq!(failure.problem.as_ref(), Some(&problem));
        assert!(!failure.indeterminate);
        assert_ne!(error.present(Language::Es), error.present(Language::En));
        let result = FileActionResult {
            request_id: intent.request,
            id: intent.id,
            revision: intent.revision,
            action: intent.action,
            mode: intent.mode,
            status: FileActionStatus::Validated,
            identity_checked: true,
            content_verified: false,
        };
        let notice = Notice::FileResult(result.clone());
        assert!(
            notice
                .present(Language::Es)
                .contains("contenido no se ha verificado")
        );
        assert!(notice.present(Language::En).contains("not verified"));
        let Notice::FileResult(retained) = notice else {
            unreachable!()
        };
        assert_eq!(retained, result);
        assert_eq!(retained.mode, FileActionMode::Probe);
        assert!(!retained.content_verified);
    }

    #[test]
    fn failed_read_and_worker_reset_keep_one_page_query_and_confirmation_until_ack() {
        let mut query = LibraryQuery {
            search: "café-東京".into(),
            limit: 1,
            ..Default::default()
        };
        let request = Uuid::new_v4();
        let original = single_row_page(request, query.clone(), 313);
        let confirmation = Retirement::for_entry(&original.entries[0]).unwrap();
        let mut page = Some(original.clone());
        let mut stale = false;
        let error = LibraryError::Failure(ControlFailure::transport("read failed"));
        assert_eq!(
            retain_page_result(&mut page, &mut stale, Err(error.clone())),
            Err(error)
        );
        catalog_unavailable(page.as_ref(), &mut stale);
        let retained = page.as_ref().unwrap();
        assert!(stale);
        assert_eq!(retained.request_id, request);
        assert_eq!(retained.query, query);
        assert_eq!(retained.entries[0].job.id, original.entries[0].job.id);
        assert_eq!(retained.revision, original.revision);
        assert!(navigation_query(Some(retained), PageDirection::Older, stale).is_none());
        assert_eq!(confirmation.id, original.entries[0].job.id);
        assert_eq!(confirmation.revision, original.entries[0].job.revision);
        query.search.push_str(" draft");
        assert_ne!(query, retained.query);
        let next_request = Uuid::new_v4();
        let pending = Pending {
            kind: PendingKind::List {
                request: next_request,
                query: query.clone(),
            },
            after: Some(5),
        };
        let mut outcome = LibraryOutcome {
            completed_command: 6,
            request_id: request,
            result: Ok(single_row_page(next_request, query.clone(), 313)),
        };
        assert!(pending.page(&outcome).is_none());
        assert_eq!(page.as_ref().unwrap().request_id, request);
        outcome.request_id = next_request;
        retain_page_result(&mut page, &mut stale, pending.page(&outcome).unwrap()).unwrap();
        assert!(!stale);
        assert_eq!(page.as_ref().unwrap().request_id, next_request);
        assert_eq!(page.as_ref().unwrap().query, query);
        let mut absent = false;
        catalog_unavailable(None, &mut absent);
        assert!(!absent);
    }

    #[test]
    fn library_presentation_preserves_utf8_exact_large_numbers_and_original_record() {
        let mut record = entry();
        record.job.name = "café-東京\n\u{202e}".repeat(150);
        record.job.revision = (1_u64 << 53) + 31;
        record.ordinal = (1_u64 << 53) + 33;
        record.recorded_at = None;
        let original_name = record.job.name.clone();
        for lang in [Language::Es, Language::En] {
            let title = row_title(&record, lang);
            let identity = record_identity(
                &record.job.name,
                record.job.id,
                record.job.revision,
                lang,
                false,
            );
            let order = history_order(&record, lang);
            assert!(title.contains("café-東京"));
            assert!(title.contains("..."));
            assert!(!title.contains('\n'));
            assert!(!title.contains('\u{202e}'));
            assert!(!title.contains('\u{fffd}'));
            assert!(identity.contains(&record.job.revision.to_string()));
            assert!(identity.contains(&record.job.id.to_string()));
            assert!(order.contains(&record.ordinal.to_string()));
            assert!(!order.contains("1970"));
            assert!(title.len() <= liquid_i18n::MAX_RENDERED_BYTES);
        }
        assert_ne!(
            row_title(&record, Language::Es),
            row_title(&record, Language::En)
        );
        assert_eq!(record.job.name, original_name);
        assert_eq!(record.job.revision, (1_u64 << 53) + 31);
        assert_eq!(record.recorded_at, None);
    }
    // A legal313-record model stays below the current512 retained-record cap.
    // It exercises the actual GUI navigation/ACK helpers; it is not Store or
    // native painting evidence, nor a claim about10000-record capacity.
    fn single_row_page(request_id: Uuid, query: LibraryQuery, ordinal: u64) -> LibraryPage {
        let mut row = entry();
        row.ordinal = ordinal;
        row.job.id = Uuid::from_u128(u128::from(ordinal));
        let cursor = |direction| LibraryCursor {
            revision: 313,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: ordinal,
            direction,
        };
        LibraryPage {
            request_id,
            revision: 313,
            total: 313,
            offset: 313 - ordinal,
            entries: vec![row],
            older: (ordinal > 1).then(|| cursor(PageDirection::Older)),
            newer: (ordinal < 313).then(|| cursor(PageDirection::Newer)),
            query,
            retired_record: None,
        }
    }
    #[test]
    fn navigation_walks313_pages_in_both_directions_with_one_retained_page() {
        let mut page = single_row_page(
            Uuid::new_v4(),
            LibraryQuery {
                limit: 1,
                ..Default::default()
            },
            313,
        );
        assert!(page.matches(page.request_id, &page.query));
        assert!(navigation_query(Some(&page), PageDirection::Newer, false).is_none());
        let mut sequence = 0;
        for direction in [PageDirection::Older, PageDirection::Newer] {
            for step in 1..313_u64 {
                let query = navigation_query(Some(&page), direction, false).unwrap();
                let request = Uuid::new_v4();
                let pending = Pending {
                    kind: PendingKind::List {
                        request,
                        query: query.clone(),
                    },
                    after: Some(sequence),
                };
                let ordinal = match direction {
                    PageDirection::Older => 313 - step,
                    PageDirection::Newer => 1 + step,
                };
                let outcome = LibraryOutcome {
                    completed_command: sequence + 1,
                    request_id: request,
                    result: Ok(single_row_page(request, query, ordinal)),
                };
                page = pending.page(&outcome).unwrap().unwrap();
                sequence += 1;
                assert_eq!(page.entries.len(), 1);
                assert_eq!(page.entries[0].ordinal, ordinal);
                assert_eq!(page.offset, 313 - ordinal);
                assert_eq!(
                    page_selection(&page, Some(page.entries[0].job.id)),
                    (Some(page.entries[0].job.id), None)
                );
                assert_eq!(
                    plain(&page_position(&page, Language::Es)),
                    format!("{}–{} / 313 · r313", 314 - ordinal, 314 - ordinal)
                );
            }
            assert!(navigation_query(Some(&page), direction, false).is_none());
        }
        assert_eq!(sequence, 624);
        assert_eq!(page.offset, 0);
        assert!(page.query.cursor.is_some());
    }
    #[test]
    fn navigation_uses_current_edges_and_blocks_receipts_or_unavailable_scope() {
        let query = LibraryQuery {
            limit: 1,
            ..Default::default()
        };
        let mut page = single_row_page(Uuid::new_v4(), query, 200);
        assert!(navigation_query(None, PageDirection::Older, false).is_none());
        for direction in [PageDirection::Older, PageDirection::Newer] {
            assert!(navigation_query(Some(&page), direction, true).is_none());
            let next = navigation_query(Some(&page), direction, false).unwrap();
            assert_eq!(next.limit, page.query.limit);
            assert_eq!(next.filter, page.query.filter);
            assert_eq!(next.search, page.query.search);
            assert_eq!(next.cursor.as_ref().unwrap().direction, direction);
            assert_eq!(next.cursor.as_ref().unwrap().edge_ordinal, 200);
        }
        page.retired_record = Some(RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 7,
            revision: 8,
            sequence: 9,
        });
        for direction in [PageDirection::Older, PageDirection::Newer] {
            assert!(navigation_query(Some(&page), direction, false).is_none());
        }
    }
    #[test]
    fn byte_limited_ranges_use_server_offset_instead_of_a_page_counter() {
        let query = LibraryQuery {
            cursor: Some(LibraryCursor {
                revision: 9,
                query_fingerprint: LibraryQuery::default().fingerprint(),
                edge_ordinal: 6,
                direction: PageDirection::Older,
            }),
            ..Default::default()
        };
        let mut first = entry();
        first.ordinal = 5;
        let mut last = entry();
        last.ordinal = 4;
        let edge = |ordinal, direction| LibraryCursor {
            revision: 9,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: ordinal,
            direction,
        };
        let mut page = LibraryPage {
            request_id: Uuid::new_v4(),
            revision: 9,
            total: 9,
            offset: 4,
            older: Some(edge(4, PageDirection::Older)),
            newer: Some(edge(5, PageDirection::Newer)),
            query,
            entries: vec![first, last],
            retired_record: None,
        };
        assert!(page.matches(page.request_id, &page.query));
        assert_eq!(plain(&page_position(&page, Language::Es)), "5–6 / 9 · r9");
        page.entries.clear();
        page.offset = 0;
        page.total = 0;
        page.query.cursor = None;
        page.older = None;
        page.newer = None;
        assert!(page.matches(page.request_id, &page.query));
        assert_eq!(plain(&page_position(&page, Language::Es)), "0 / 0 · r9");
    }
    #[test]
    fn navigation_ack_rejects_wrong_direction_position_and_stale_epoch() {
        let retained = single_row_page(
            Uuid::new_v4(),
            LibraryQuery {
                limit: 1,
                ..Default::default()
            },
            313,
        );
        let query = navigation_query(Some(&retained), PageDirection::Older, false).unwrap();
        let request = Uuid::new_v4();
        let pending = Pending {
            kind: PendingKind::List {
                request,
                query: query.clone(),
            },
            after: Some(10),
        };
        let valid = single_row_page(request, query, 312);
        let mut outcome = LibraryOutcome {
            completed_command: 11,
            request_id: request,
            result: Ok(valid.clone()),
        };
        assert!(pending.page(&outcome).unwrap().is_ok());
        outcome
            .result
            .as_mut()
            .unwrap()
            .query
            .cursor
            .as_mut()
            .unwrap()
            .direction = PageDirection::Newer;
        assert!(pending.page(&outcome).unwrap().is_err());
        outcome.result = Ok(valid.clone());
        outcome.result.as_mut().unwrap().offset = 0;
        assert!(pending.page(&outcome).unwrap().is_err());
        outcome.result = Ok(valid.clone());
        outcome.result.as_mut().unwrap().revision += 1;
        assert!(pending.page(&outcome).unwrap().is_err());
        outcome.result = Err(ControlFailure::transport(
            "library_cursor_stale; refresh the first page",
        ));
        assert!(pending.page(&outcome).unwrap().is_err());
        assert_eq!(retained.offset, 0);
        assert_eq!(retained.entries[0].ordinal, 313);
        assert!(retained.query.cursor.is_none());
    }
    #[test]
    fn keyboard_selection_targets_every_page_row_and_stays_within_bounds() {
        assert_eq!(selection_index(None, 0, true), None);
        assert_eq!(selection_index(None, 32, true), Some(0));
        assert_eq!(selection_index(None, 32, false), Some(0));
        assert_eq!(selection_index(Some(0), 32, false), Some(0));
        for index in 0..31 {
            assert_eq!(selection_index(Some(index), 32, true), Some(index + 1));
            assert_eq!(selection_index(Some(index + 1), 32, false), Some(index));
        }
        assert_eq!(selection_index(Some(31), 32, true), Some(31));
        assert_eq!(selection_index(Some(0), 1, true), Some(0));
    }
    #[test]
    fn page_ack_binds_request_sequence_query_and_cursor_revision() {
        let request = Uuid::new_v4();
        let query = LibraryQuery::default();
        let pending = Pending {
            kind: PendingKind::List {
                request,
                query: query.clone(),
            },
            after: Some(5),
        };
        let page = LibraryPage {
            request_id: request,
            query: query.clone(),
            revision: 12,
            total: 1,
            offset: 0,
            entries: vec![entry()],
            older: None,
            newer: None,
            retired_record: None,
        };
        let mut outcome = LibraryOutcome {
            completed_command: 5,
            request_id: request,
            result: Ok(page.clone()),
        };
        assert!(pending.page(&outcome).is_none());
        outcome.completed_command = 6;
        assert!(pending.page(&outcome).unwrap().is_ok());
        outcome.request_id = Uuid::new_v4();
        assert!(pending.page(&outcome).is_none());
        outcome.request_id = request;
        outcome.result.as_mut().unwrap().query.filter = LibraryFilter::History;
        assert!(pending.page(&outcome).unwrap().is_err());
        outcome.result = Ok(page.clone());
        outcome.result.as_mut().unwrap().total = 2;
        outcome.result.as_mut().unwrap().older = Some(LibraryCursor {
            revision: 11,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: 19,
            direction: PageDirection::Older,
        });
        assert!(pending.page(&outcome).unwrap().is_err());
        outcome.result = Ok(page);
        outcome.result.as_mut().unwrap().request_id = Uuid::new_v4();
        assert!(pending.page(&outcome).unwrap().is_err());
    }
    #[test]
    fn receipt_lookup_ack_is_exact_and_cannot_select_a_job_or_artifact() {
        let record = entry();
        let request = Uuid::new_v4();
        let receipt = RetiredRecord {
            id: record.job.id,
            previous_revision: record.job.revision,
            revision: record.job.revision + 1,
            sequence: 33,
        };
        let query = LibraryQuery {
            search: format!(" {} ", receipt.id),
            ..Default::default()
        };
        let pending = Pending {
            kind: PendingKind::List {
                request,
                query: query.clone(),
            },
            after: Some(8),
        };
        let page = LibraryPage {
            request_id: request,
            query,
            revision: 34,
            total: 0,
            offset: 0,
            entries: vec![],
            older: None,
            newer: None,
            retired_record: Some(receipt.clone()),
        };
        let mut outcome = LibraryOutcome {
            completed_command: 8,
            request_id: request,
            result: Ok(page.clone()),
        };
        assert!(pending.page(&outcome).is_none());
        outcome.completed_command = 9;
        let accepted = pending.page(&outcome).unwrap().unwrap();
        let (selected, shown_receipt) = page_selection(&accepted, Some(record.job.id));
        assert_eq!(selected, None);
        assert_eq!(shown_receipt, Some(receipt));
        assert!(accepted.entries.is_empty());
        assert!(
            selected
                .and_then(|id| accepted.entries.iter().find(|row| row.job.id == id))
                .is_none()
        );
        outcome
            .result
            .as_mut()
            .unwrap()
            .retired_record
            .as_mut()
            .unwrap()
            .id = Uuid::new_v4();
        assert!(pending.page(&outcome).unwrap().is_err());
        outcome.result = Ok(page);
        outcome.result.as_mut().unwrap().entries.push(record);
        outcome.result.as_mut().unwrap().total = 1;
        assert!(pending.page(&outcome).unwrap().is_err());
    }
    #[test]
    fn a_new_page_replaces_a_receipt_with_only_its_current_job_selection() {
        let record = entry();
        let request = Uuid::new_v4();
        let mut page = LibraryPage {
            request_id: request,
            query: LibraryQuery::default(),
            revision: 35,
            total: 1,
            offset: 0,
            entries: vec![record.clone()],
            older: None,
            newer: None,
            retired_record: None,
        };
        assert_eq!(
            page_selection(&page, Some(Uuid::new_v4())),
            (Some(record.job.id), None)
        );
        assert_eq!(
            page_selection(&page, Some(record.job.id)),
            (Some(record.job.id), None)
        );
        page.entries.clear();
        page.total = 0;
        assert_eq!(page_selection(&page, Some(record.job.id)), (None, None));
    }
    #[test]
    fn contextual_receipt_opens_its_exact_lookup_and_survives_the_matching_ack() {
        let receipt = RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 9,
            revision: 10,
            sequence: 41,
        };
        let draft = receipt_query(&receipt);
        assert_eq!(draft.search, receipt.id.to_string());
        assert_eq!(draft.filter, LibraryFilter::History);
        let query = open_query(None, false, draft.filter, &draft.search).unwrap();
        assert_eq!(query, draft);
        let request = Uuid::new_v4();
        let pending = Pending {
            kind: PendingKind::List {
                request,
                query: query.clone(),
            },
            after: Some(12),
        };
        let page = LibraryPage {
            request_id: request,
            query,
            revision: 42,
            total: 0,
            offset: 0,
            entries: vec![],
            older: None,
            newer: None,
            retired_record: Some(receipt.clone()),
        };
        let outcome = LibraryOutcome {
            completed_command: 13,
            request_id: request,
            result: Ok(page.clone()),
        };
        let accepted = pending.page(&outcome).unwrap().unwrap();
        assert_eq!(page_selection(&accepted, None), (None, Some(receipt)));
        assert!(open_query(Some(&page), false, draft.filter, &draft.search).is_none());
        assert!(open_query(None, true, draft.filter, &draft.search).is_none());
    }
    #[test]
    fn contextual_receipt_blocks_a_job_selection_from_a_previous_page() {
        let record = entry();
        let page = LibraryPage {
            request_id: Uuid::new_v4(),
            query: LibraryQuery::default(),
            revision: 42,
            total: 1,
            offset: 0,
            entries: vec![record.clone()],
            older: None,
            newer: None,
            retired_record: None,
        };
        let receipt = RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: 9,
            revision: 10,
            sequence: 41,
        };
        assert!(selected_entry(Some(&page), Some(record.job.id), Some(&receipt)).is_none());
        assert_eq!(
            selected_entry(Some(&page), Some(record.job.id), None).map(|entry| entry.job.id),
            Some(record.job.id)
        );
    }
    #[test]
    fn retirement_captures_nominal_identity_and_retains_scope_after_conflict() {
        let mut entry = entry();
        let confirmation = Retirement::for_entry(&entry).unwrap();
        let id = confirmation.id;
        entry.job.name = "renamed.bin".into();
        entry.job.revision += 1;
        assert_eq!(confirmation.name, "fixture.bin");
        assert_eq!(confirmation.revision, 7);
        entry.can_retire = false;
        assert!(Retirement::for_entry(&entry).is_none());
        let pending = Pending {
            kind: PendingKind::Retire {
                id,
                revision: confirmation.revision,
            },
            after: Some(2),
        };
        let mut outcome = RetirementOutcome {
            completed_command: 3,
            id,
            expected_revision: 7,
            result: Err(ControlFailure::transport("revision_conflict")),
        };
        assert!(pending.retirement(&outcome).unwrap().is_err());
        assert_eq!(confirmation.id, id);
        outcome.expected_revision = 8;
        assert!(pending.retirement(&outcome).is_none());
        outcome.expected_revision = 7;
        outcome.result = Ok(RetiredRecord {
            id,
            previous_revision: 7,
            revision: 8,
            sequence: 20,
        });
        assert!(pending.retirement(&outcome).unwrap().is_ok());
        outcome.result.as_mut().unwrap().id = Uuid::new_v4();
        assert!(pending.retirement(&outcome).unwrap().is_err());
        outcome.result = Ok(RetiredRecord {
            id,
            previous_revision: 7,
            revision: 9,
            sequence: 20,
        });
        assert!(pending.retirement(&outcome).unwrap().is_err());
    }
    fn intent() -> LocalIntent {
        LocalIntent {
            request: Uuid::new_v4(),
            id: Uuid::new_v4(),
            revision: 7,
            action: FileAction::OpenFile,
            mode: FileActionMode::Probe,
        }
    }
    #[test]
    fn an_artifact_reply_never_dispatches_for_another_record_or_revision() {
        let intent = intent();
        let pending = Pending {
            kind: PendingKind::Artifact(intent.clone()),
            after: Some(9),
        };
        let target = ArtifactTarget {
            id: intent.id,
            revision: 7,
            destination: std::env::temp_dir().join("fixture.bin"),
            published: false,
            identity: None,
            length: None,
        };
        let mut outcome = ArtifactOutcome {
            completed_command: 9,
            id: intent.id,
            expected_revision: 7,
            result: Ok(target.clone()),
        };
        assert!(pending.artifact(&outcome).is_none());
        outcome.completed_command = 10;
        assert!(pending.artifact(&outcome).unwrap().is_ok());
        outcome.expected_revision = 8;
        assert!(pending.artifact(&outcome).is_none());
        outcome.expected_revision = 7;
        outcome.result.as_mut().unwrap().id = Uuid::new_v4();
        assert!(pending.artifact(&outcome).unwrap().is_err());
        outcome.result = Ok(ArtifactTarget {
            revision: 8,
            ..target
        });
        assert!(pending.artifact(&outcome).unwrap().is_err());
    }
    #[test]
    fn local_results_bind_full_explicit_action_and_cannot_claim_content_verification() {
        let intent = intent();
        let result = FileActionResult {
            request_id: intent.request,
            id: intent.id,
            revision: 7,
            action: FileAction::OpenFile,
            mode: FileActionMode::Probe,
            status: FileActionStatus::Validated,
            identity_checked: true,
            content_verified: false,
        };
        let mut outcome = FileActionOutcome {
            request_id: intent.request,
            result: Ok(result.clone()),
        };
        assert!(intent.outcome(&outcome).unwrap().is_ok());
        outcome.request_id = Uuid::new_v4();
        assert!(intent.outcome(&outcome).is_none());
        outcome.request_id = intent.request;
        outcome.result.as_mut().unwrap().action = FileAction::RevealFile;
        assert!(intent.outcome(&outcome).unwrap().is_err());
        outcome.result = Ok(FileActionResult {
            content_verified: true,
            ..result.clone()
        });
        assert!(intent.outcome(&outcome).unwrap().is_err());
        outcome.result = Ok(FileActionResult {
            status: FileActionStatus::Submitted,
            ..result.clone()
        });
        assert!(intent.outcome(&outcome).unwrap().is_err());
        outcome.result = Ok(FileActionResult {
            identity_checked: false,
            ..result.clone()
        });
        assert!(intent.outcome(&outcome).unwrap().is_err());
        let text = file_result_message(&result, Language::Es);
        assert!(text.contains("contenido no se ha verificado"));
        assert!(text.contains("ni se ha enviado una apertura"));
        let submitted = FileActionResult {
            mode: FileActionMode::Dispatch,
            status: FileActionStatus::Submitted,
            ..result
        };
        let text = file_result_message(&submitted, Language::En);
        assert!(text.contains("does not confirm"));
    }
}
