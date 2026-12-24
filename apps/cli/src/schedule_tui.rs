//! Weekly schedule section. Only the daemon resolves civil time or owns effects.
use super::{Field, Theme, configuration};
use crate::{Language, safe_text, schedule};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use liquid_protocol::{
    Command, FoldPolicy, GapPolicy, MisfirePolicy, ScheduleChange, SchedulePreview, ScheduleState,
    Uuid, WeeklySchedule,
    client::ClientView,
    controls::{ControlFailure, ControlPhase},
    format_schedule_hhmm, parse_schedule_hhmm,
    schedule_client::PendingScheduleUpdate,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Paragraph, Wrap},
};
use std::time::{Duration, Instant};

const PREVIEW_AGE: Duration = Duration::from_secs(30);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Home,
    Edit,
    Preview,
    Remove,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    Saved,
    Draft,
}
pub(super) enum Action {
    None,
    Send(Box<Command>),
    Back,
    Exit,
}

struct Draft {
    days: u8,
    day_cursor: usize,
    fields: [Field; 3],
    focus: usize,
    base_revision: u64,
}
#[derive(Debug)]
enum DraftError {
    DaysRequired,
    DistinctTimes,
    Problem(liquid_protocol::Problem),
}
impl DraftError {
    fn text(&self, language: Language) -> String {
        match self {
            Self::DaysRequired => schedule::tr(language, "schedule-tui-days-required"),
            Self::DistinctTimes => schedule::tr(language, "schedule-tui-distinct-times"),
            Self::Problem(problem) => liquid_i18n::problem(schedule::locale(language), problem),
        }
    }
}

impl Draft {
    fn new(state: &ScheduleState) -> Self {
        let field = |value: String| Field {
            cursor: value.len(),
            value,
        };
        let (days, start, end, zone) = state.spec.as_ref().map_or(
            (0, "22:00".into(), "06:00".into(), String::new()),
            |spec| {
                (
                    spec.days,
                    format_schedule_hhmm(spec.start_minute),
                    format_schedule_hhmm(spec.end_minute),
                    spec.zone.clone(),
                )
            },
        );
        Self {
            days,
            day_cursor: 0,
            fields: [field(start), field(end), field(zone)],
            focus: 0,
            base_revision: state.revision,
        }
    }
    fn spec(&self) -> Result<WeeklySchedule, (usize, DraftError)> {
        if self.days == 0 {
            return Err((0, DraftError::DaysRequired));
        }
        let start = parse_schedule_hhmm(&self.fields[0].value)
            .map_err(|problem| (1, DraftError::Problem(problem)))?;
        let end = parse_schedule_hhmm(&self.fields[1].value)
            .map_err(|problem| (2, DraftError::Problem(problem)))?;
        if start == end {
            return Err((2, DraftError::DistinctTimes));
        }
        let spec = WeeklySchedule {
            days: self.days,
            start_minute: start,
            end_minute: end,
            zone: self.fields[2].value.clone(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        };
        spec.validate_structural()
            .map_err(|problem| (3, DraftError::Problem(problem)))?;
        Ok(spec)
    }
    fn displayed_fields(&self, language: Language) -> Vec<Field> {
        let labels = [
            "schedule-tui-day-mon",
            "schedule-tui-day-tue",
            "schedule-tui-day-wed",
            "schedule-tui-day-thu",
            "schedule-tui-day-fri",
            "schedule-tui-day-sat",
            "schedule-tui-day-sun",
        ];
        let parts = labels
            .into_iter()
            .enumerate()
            .map(|(day, key)| {
                let label = schedule::tr(language, key);
                format!(
                    "{}{label}{}",
                    if day == self.day_cursor { ">" } else { "" },
                    if self.days & (1 << day) != 0 {
                        '+'
                    } else {
                        '-'
                    }
                )
            })
            .collect::<Vec<_>>();
        let cursor = parts
            .iter()
            .take(self.day_cursor)
            .map(|part| part.len() + 1)
            .sum();
        let value = parts.join(" ");
        let mut fields = vec![Field { cursor, value }];
        fields.extend(self.fields.iter().cloned());
        fields
    }
}
struct PreviewRequest {
    request_id: Uuid,
    spec: WeeklySchedule,
    scope: Scope,
    after: u64,
    schedule_revision: u64,
    profile_revision: u64,
    ui_revision: u64,
    started: Instant,
}
struct PreviewBinding {
    value: SchedulePreview,
    scope: Scope,
    schedule_revision: u64,
    profile_revision: u64,
    ui_revision: u64,
    received: Instant,
}
pub(super) struct Screen {
    latest: Option<ScheduleState>,
    current: bool,
    explicit_read_current: bool,
    profile_revision: Option<u64>,
    draft: Option<Draft>,
    page: Page,
    focus: usize,
    info_scroll: u16,
    ui_revision: u64,
    read_after: Option<u64>,
    read_started: Option<Instant>,
    preview_pending: Option<PreviewRequest>,
    preview: Option<PreviewBinding>,
    pending: Option<PendingScheduleUpdate>,
    routed_update: Option<Uuid>,
    error: Option<String>,
    failure: Option<ControlFailure>,
    notice: Option<String>,
}
impl Default for Screen {
    fn default() -> Self {
        Self {
            latest: None,
            current: false,
            explicit_read_current: false,
            profile_revision: None,
            draft: None,
            page: Page::Home,
            focus: 0,
            info_scroll: 0,
            ui_revision: 0,
            read_after: None,
            read_started: None,
            preview_pending: None,
            preview: None,
            pending: None,
            routed_update: None,
            error: None,
            failure: None,
            notice: None,
        }
    }
}
impl Screen {
    pub fn enter(&mut self, after: u64) -> Action {
        self.page = Page::Home;
        self.focus = 0;
        self.info_scroll = 0;
        self.read(after)
    }
    pub fn can_navigate(&self) -> bool {
        self.page == Page::Home
    }
    fn install(&mut self, state: &ScheduleState) {
        if state.validate_structural().is_ok()
            && self
                .latest
                .as_ref()
                .is_none_or(|old| state.revision >= old.revision)
        {
            self.latest = Some(state.clone());
        }
    }
    pub fn observe(&mut self, view: &ClientView, language: Language) {
        if !view.connected || view.schedule_error.is_some() {
            self.explicit_read_current = false;
        }
        self.current = view.connected
            && view.schedule_error.is_none()
            && (view.snapshot_current() || self.explicit_read_current);
        self.profile_revision = view
            .profile_control
            .as_ref()
            .filter(|value| {
                view.connected && view.profile_control_error.is_none() && value.validate().is_ok()
            })
            .map(|value| value.revision);
        if let Some(state) = &view.schedule {
            self.install(state);
        }
        if let (Some(after), Some(read)) = (self.read_after, &view.last_schedule_read)
            && read.completed_command == after.wrapping_add(1)
        {
            self.read_after = None;
            self.read_started = None;
            match &read.result {
                Ok(state) => {
                    self.install(state);
                    self.current = view.connected;
                    self.explicit_read_current = true;
                    self.error = None;
                    self.failure = None;
                    let changed_base = self
                        .draft
                        .as_ref()
                        .is_some_and(|draft| draft.base_revision != state.revision);
                    if changed_base {
                        self.invalidate_preview();
                    }
                    self.notice = Some(if changed_base {
                        schedule::tr(language, "schedule-tui-refreshed-conflict")
                    } else {
                        schedule::tr(language, "schedule-tui-refreshed")
                    });
                }
                Err(failure) => {
                    self.failure = Some(failure.clone());
                    self.error = None;
                }
            }
        }
        if self
            .read_started
            .is_some_and(|started| started.elapsed() >= Duration::from_secs(30))
        {
            self.read_after = None;
            self.read_started = None;
            self.error = Some(schedule::tr(language, "schedule-tui-read-expired"));
        }
        if self.preview_pending.as_ref().is_some_and(|request| {
            !view.connected || request.started.elapsed() >= Duration::from_secs(30)
        }) {
            self.preview_pending = None;
            self.error = Some(schedule::tr(language, "schedule-tui-preview-unconfirmed"));
        }
        if let Some(request) = self.preview_pending.take() {
            if let Some(outcome) = view.last_schedule_preview.as_ref().filter(|outcome| {
                outcome.completed_command == request.after.wrapping_add(1)
                    && outcome.request_id == request.request_id
                    && outcome.spec_digest == request.spec.digest()
                    && outcome.limit == 4
            }) {
                match &outcome.result {
                    Ok(value)
                        if value.matches(request.request_id, &request.spec, 4)
                            && request.ui_revision == self.ui_revision =>
                    {
                        self.preview = Some(PreviewBinding {
                            value: value.clone(),
                            scope: request.scope,
                            schedule_revision: request.schedule_revision,
                            profile_revision: request.profile_revision,
                            ui_revision: request.ui_revision,
                            received: Instant::now(),
                        });
                        self.page = Page::Preview;
                        self.focus = 1;
                        self.info_scroll = 0;
                        self.error = None;
                        self.failure = None;
                        self.notice = None;
                    }
                    Ok(_) => {
                        self.error = Some(schedule::tr(language, "schedule-tui-preview-mismatch"))
                    }
                    Err(failure) => {
                        self.failure = Some(failure.clone());
                        self.error = None;
                    }
                }
            } else {
                self.preview_pending = Some(request);
            }
        }
        if let Some(mut pending) = self.pending.take() {
            pending.reconcile(view);
            if let Some(state) = pending.record() {
                self.install(state);
                // Routing follows the SDK's bound receipt, including an
                // accepted Enable still awaiting its write barriers. A
                // background Snapshot cannot acknowledge an unknown request.
                if self.routed_update != Some(pending.intent().request_id)
                    && matches!(
                        &pending.intent().change,
                        ScheduleChange::Enable { .. } | ScheduleChange::Remove
                    )
                {
                    self.page = Page::Home;
                    self.focus = 0;
                    self.info_scroll = 0;
                    self.preview = None;
                    self.routed_update = Some(pending.intent().request_id);
                }
            }
            if pending.is_finished() {
                if let Some(failure) = pending.failure() {
                    if failure.code() == Some("schedule_conflict") && self.draft.is_some() {
                        self.notice =
                            Some(schedule::tr(language, "schedule-tui-conflict-guidance"));
                    }
                    self.failure = Some(failure.clone());
                    self.error = None;
                    self.preview = None;
                } else {
                    let saved = match &pending.intent().change {
                        ScheduleChange::Save { spec } => Some(spec),
                        _ => None,
                    };
                    if let (Some(state), Some(draft)) = (pending.record(), &mut self.draft) {
                        let unchanged = draft.spec().ok().as_ref() == state.spec.as_ref();
                        if unchanged
                            && (saved.is_some()
                                || draft.base_revision == pending.intent().expected_revision)
                        {
                            draft.base_revision = state.revision;
                        }
                    }
                    self.preview = None;
                    self.error = None;
                    self.failure = None;
                    self.notice = Some(schedule::tr(language, "schedule-tui-receipt-confirmed"));
                }
            } else {
                self.pending = Some(pending);
            }
        }
        if let Some(failure) = &view.schedule_error {
            self.failure = Some(failure.clone());
            self.error = None;
        }
        self.focus = self
            .focus
            .min(self.action_labels(language).len().saturating_sub(1));
    }
    pub fn failed_send(&mut self, command: &Command, error: String) {
        match command {
            Command::GetSchedule => {
                self.read_after = None;
                self.read_started = None;
            }
            Command::PreviewSchedule { .. } => self.preview_pending = None,
            Command::UpdateSchedule { .. } => {
                if let Some(pending) = &mut self.pending {
                    pending.failed_send(error.clone());
                }
            }
            _ => {}
        }
        self.failure = Some(ControlFailure::local(error, false));
        self.error = None;
    }
    fn read(&mut self, after: u64) -> Action {
        if self.read_after.is_some() {
            return Action::None;
        }
        self.read_after = Some(after);
        self.read_started = Some(Instant::now());
        Action::Send(Box::new(Command::GetSchedule))
    }
    fn ready(&self) -> bool {
        self.current
            && self.latest.is_some()
            && self.read_after.is_none()
            && self.preview_pending.is_none()
            && self.pending.is_none()
    }
    fn invalidate_preview(&mut self) {
        self.ui_revision = self.ui_revision.wrapping_add(1);
        self.preview = None;
    }
    fn begin_edit(&mut self, language: Language) {
        if self.draft.is_none()
            && let Some(state) = &self.latest
        {
            self.draft = Some(Draft::new(state));
        }
        if self.draft.is_some() {
            self.page = Page::Edit;
            self.error = None;
            self.failure = None;
            self.info_scroll = 0;
        } else {
            self.error = Some(schedule::tr(language, "schedule-tui-read-first"));
        }
    }
    fn draft_spec(&mut self, language: Language) -> Option<WeeklySchedule> {
        match self.draft.as_ref()?.spec() {
            Ok(spec) => Some(spec),
            Err((focus, error)) => {
                if let Some(draft) = &mut self.draft {
                    draft.focus = focus;
                }
                self.page = Page::Edit;
                self.error = Some(error.text(language));
                None
            }
        }
    }
    fn request_preview(&mut self, scope: Scope, after: u64, language: Language) -> Action {
        if !self.ready() {
            self.error = Some(schedule::tr(language, "schedule-tui-preview-blocked"));
            return Action::None;
        }
        let spec = match scope {
            Scope::Saved => self.latest.as_ref().and_then(|state| state.spec.clone()),
            Scope::Draft => self.draft_spec(language),
        };
        let Some(spec) = spec else {
            self.error = Some(schedule::tr(language, "schedule-tui-complete-editor"));
            return Action::None;
        };
        let Some(profile_revision) = self.profile_revision else {
            self.error = Some(schedule::tr(
                language,
                "schedule-tui-profile-observation-required",
            ));
            return Action::None;
        };
        let request_id = Uuid::new_v4();
        let schedule_revision = self.latest.as_ref().expect("ready has state").revision;
        self.preview = None;
        self.preview_pending = Some(PreviewRequest {
            request_id,
            spec: spec.clone(),
            scope,
            after,
            schedule_revision,
            profile_revision,
            ui_revision: self.ui_revision,
            started: Instant::now(),
        });
        self.error = None;
        self.failure = None;
        self.notice = Some(schedule::tr(language, "schedule-tui-requesting-preview"));
        Action::Send(Box::new(Command::PreviewSchedule {
            request_id,
            spec,
            limit: 4,
        }))
    }
    fn preview_valid(&self) -> bool {
        let (Some(binding), Some(state), Some(profile)) =
            (&self.preview, &self.latest, self.profile_revision)
        else {
            return false;
        };
        binding.received.elapsed() < PREVIEW_AGE
            && binding.ui_revision == self.ui_revision
            && binding.schedule_revision == state.revision
            && binding.profile_revision == profile
            && state.spec.as_ref() == Some(&binding.value.spec)
            && state.tzdb_version == binding.value.tzdb_version
            && state.tzdb_sha256 == binding.value.tzdb_sha256
            && (binding.scope != Scope::Draft
                || self.draft.as_ref().is_some_and(|draft| {
                    draft.base_revision == state.revision
                        && draft.spec().ok().as_ref() == Some(&binding.value.spec)
                }))
    }
    fn mutate(
        &mut self,
        change: ScheduleChange,
        revision: u64,
        after: u64,
        language: Language,
    ) -> Action {
        if !self.ready() {
            self.error = Some(schedule::tr(language, "schedule-tui-mutation-blocked"));
            return Action::None;
        }
        let command = Command::UpdateSchedule {
            request_id: Uuid::new_v4(),
            expected_revision: revision,
            change,
        };
        self.pending = PendingScheduleUpdate::new(&command, after);
        self.error = None;
        self.failure = None;
        self.notice = None;
        Action::Send(Box::new(command))
    }
    fn enable(&mut self, after: u64, language: Language) -> Action {
        if !self.preview_valid() {
            self.error = Some(schedule::tr(language, "schedule-tui-enable-stale"));
            return Action::None;
        }
        let binding = self.preview.as_ref().expect("valid preview exists");
        let change = ScheduleChange::Enable {
            expected_profile_revision: binding.profile_revision,
            preview_stamp: binding.value.stamp.clone(),
        };
        let revision = binding.schedule_revision;
        self.mutate(change, revision, after, language)
    }
    fn save(&mut self, after: u64, language: Language) -> Action {
        let Some(spec) = self.draft_spec(language) else {
            return Action::None;
        };
        let revision = self.draft.as_ref().expect("validated draft").base_revision;
        self.mutate(ScheduleChange::Save { spec }, revision, after, language)
    }
    pub fn handle(&mut self, event: Event, after: u64, language: Language) -> Action {
        if let Event::Paste(value) = &event {
            if self.page == Page::Edit
                && let Some(draft) = &mut self.draft
                && (1..=3).contains(&draft.focus)
            {
                let index = draft.focus - 1;
                let limit = if index == 2 { 64 } else { 5 };
                let mut field = draft.fields[index].clone();
                if field.insert(value) && field.value.len() <= limit {
                    draft.fields[index] = field;
                    self.invalidate_preview();
                    self.error = None;
                    self.failure = None;
                } else {
                    self.error = Some(schedule::tr(language, "schedule-tui-paste-invalid"));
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
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Action::Exit;
        }
        if key.code == KeyCode::F(5) {
            return self.read(after);
        }
        if key.code == KeyCode::PageDown {
            self.info_scroll = self.info_scroll.saturating_add(4);
            return Action::None;
        }
        if key.code == KeyCode::PageUp {
            self.info_scroll = self.info_scroll.saturating_sub(4);
            return Action::None;
        }
        match self.page {
            Page::Edit => self.handle_editor(key, after, language),
            Page::Home => {
                if matches!(key.code, KeyCode::Esc | KeyCode::F(7)) {
                    return Action::Back;
                }
                if key.code == KeyCode::Char('q') {
                    return Action::Exit;
                }
                let labels = self.action_labels(language);
                match key.code {
                    KeyCode::Tab | KeyCode::Down => self.focus = (self.focus + 1) % labels.len(),
                    KeyCode::BackTab | KeyCode::Up => {
                        self.focus = (self.focus + labels.len() - 1) % labels.len()
                    }
                    KeyCode::Enter => {
                        if self.focus == labels.len() - 1
                            && self
                                .pending
                                .as_ref()
                                .is_some_and(PendingScheduleUpdate::is_indeterminate)
                        {
                            let id = self.pending.as_ref().expect("pending").intent().request_id;
                            self.pending = None;
                            self.notice = Some(schedule::fmt(
                                language,
                                "schedule-tui-discarded",
                                &[("request", liquid_i18n::Arg::Text(&id.to_string()))],
                            ));
                            self.focus = 0;
                            return Action::None;
                        }
                        if self
                            .latest
                            .as_ref()
                            .is_some_and(|state| state.spec.is_some())
                        {
                            match self.focus {
                                0 => self.begin_edit(language),
                                1 | 2
                                    if self.focus == 1
                                        || self
                                            .latest
                                            .as_ref()
                                            .is_some_and(|state| !state.enabled) =>
                                {
                                    return self.request_preview(Scope::Saved, after, language);
                                }
                                2 => {
                                    let revision = self.latest.as_ref().expect("state").revision;
                                    return self.mutate(
                                        ScheduleChange::Disable,
                                        revision,
                                        after,
                                        language,
                                    );
                                }
                                3 => {
                                    self.page = Page::Remove;
                                    self.focus = 1;
                                    self.info_scroll = 0;
                                }
                                4 => return self.read(after),
                                5 => return Action::Back,
                                _ => {}
                            }
                        } else {
                            match self.focus {
                                0 => self.begin_edit(language),
                                1 => return self.read(after),
                                2 => return Action::Back,
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
                Action::None
            }
            Page::Preview => {
                match key.code {
                    KeyCode::Esc => self.return_from_preview(),
                    KeyCode::Tab | KeyCode::Down => self.focus = (self.focus + 1) % 3,
                    KeyCode::BackTab | KeyCode::Up => self.focus = (self.focus + 2) % 3,
                    KeyCode::Enter => match self.focus {
                        0 => return self.enable(after, language),
                        1 => self.return_from_preview(),
                        2 => {
                            let scope = self
                                .preview
                                .as_ref()
                                .map_or(Scope::Draft, |binding| binding.scope);
                            return self.request_preview(scope, after, language);
                        }
                        _ => {}
                    },
                    _ => {}
                }
                Action::None
            }
            Page::Remove => {
                match key.code {
                    KeyCode::Esc => {
                        self.page = Page::Home;
                        self.focus = 0;
                    }
                    KeyCode::Tab | KeyCode::BackTab | KeyCode::Left | KeyCode::Right => {
                        self.focus ^= 1
                    }
                    KeyCode::Enter if self.focus == 0 => {
                        let Some(revision) = self.latest.as_ref().map(|state| state.revision)
                        else {
                            return Action::None;
                        };
                        self.page = Page::Home;
                        self.focus = 0;
                        return self.mutate(ScheduleChange::Remove, revision, after, language);
                    }
                    KeyCode::Enter => {
                        self.page = Page::Home;
                        self.focus = 0;
                    }
                    _ => {}
                }
                Action::None
            }
        }
    }
    fn return_from_preview(&mut self) {
        self.page = if self
            .preview
            .as_ref()
            .is_some_and(|binding| binding.scope == Scope::Draft)
        {
            Page::Edit
        } else {
            Page::Home
        };
        self.focus = 0;
        self.info_scroll = 0;
    }
    fn handle_editor(&mut self, key: KeyEvent, after: u64, language: Language) -> Action {
        let Some(draft) = &mut self.draft else {
            self.page = Page::Home;
            return Action::None;
        };
        match key.code {
            KeyCode::Esc => {
                self.page = Page::Home;
                self.focus = 0;
            }
            KeyCode::Tab | KeyCode::Down => draft.focus = (draft.focus + 1) % 9,
            KeyCode::BackTab | KeyCode::Up => draft.focus = (draft.focus + 8) % 9,
            KeyCode::Left if draft.focus == 0 => draft.day_cursor = (draft.day_cursor + 6) % 7,
            KeyCode::Right if draft.focus == 0 => draft.day_cursor = (draft.day_cursor + 1) % 7,
            KeyCode::Char(' ') if draft.focus == 0 => {
                draft.days ^= 1 << draft.day_cursor;
                self.invalidate_preview();
                self.error = None;
                self.failure = None;
            }
            KeyCode::Enter if draft.focus >= 4 => match draft.focus {
                4 => return self.request_preview(Scope::Draft, after, language),
                5 => return self.save(after, language),
                6 => {
                    if self.ready()
                        && let (Some(state), Some(draft)) = (&self.latest, &mut self.draft)
                    {
                        draft.base_revision = state.revision;
                        self.invalidate_preview();
                        self.notice = Some(schedule::tr(language, "schedule-tui-rebased"));
                        self.error = None;
                        self.failure = None;
                    }
                }
                7 => {
                    if let Some(state) = &self.latest {
                        self.draft = Some(Draft::new(state));
                        self.invalidate_preview();
                        self.error = None;
                        self.failure = None;
                    }
                }
                8 => {
                    self.page = Page::Home;
                    self.focus = 0;
                }
                _ => {}
            },
            _ if (1..=3).contains(&draft.focus) => {
                let index = draft.focus - 1;
                let before = draft.fields[index].value.clone();
                let mut next = draft.fields[index].clone();
                next.key(key);
                if next.value.len() <= if index == 2 { 64 } else { 5 } {
                    let changed = next.value != before;
                    draft.fields[index] = next;
                    if changed {
                        self.invalidate_preview();
                        self.error = None;
                        self.failure = None;
                    }
                } else {
                    self.error = Some(schedule::tr(language, "schedule-tui-field-limit"));
                }
            }
            _ => {}
        }
        Action::None
    }
    fn action_labels(&self, language: Language) -> Vec<String> {
        let mut labels = match self.page {
            Page::Home
                if self
                    .latest
                    .as_ref()
                    .is_some_and(|state| state.spec.is_some()) =>
            {
                vec![
                    schedule::tr(language, "schedule-tui-action-edit"),
                    schedule::tr(language, "schedule-tui-action-preview-saved"),
                    if self.latest.as_ref().is_some_and(|state| state.enabled) {
                        schedule::tr(language, "schedule-tui-action-disable")
                    } else {
                        schedule::tr(language, "schedule-tui-action-review-enable")
                    },
                    schedule::tr(language, "schedule-tui-action-remove"),
                    schedule::tr(language, "schedule-tui-action-refresh"),
                    schedule::tr(language, "schedule-tui-action-back"),
                ]
            }
            Page::Home => vec![
                schedule::tr(language, "schedule-tui-action-create"),
                schedule::tr(language, "schedule-tui-action-refresh"),
                schedule::tr(language, "schedule-tui-action-back"),
            ],
            Page::Preview => vec![
                schedule::tr(language, "schedule-tui-action-enable"),
                schedule::tr(language, "schedule-tui-action-preview-back"),
                schedule::tr(language, "schedule-tui-action-preview-refresh"),
            ],
            Page::Remove => vec![
                schedule::tr(language, "schedule-tui-action-remove-confirm"),
                schedule::tr(language, "schedule-tui-action-remove-keep"),
            ],
            Page::Edit => vec![],
        };
        if self.page == Page::Home
            && self
                .pending
                .as_ref()
                .is_some_and(PendingScheduleUpdate::is_indeterminate)
        {
            labels.push(schedule::tr(
                language,
                "schedule-tui-action-discard-tracking",
            ));
        }
        labels
    }
    fn pending_line(&self, language: Language) -> Option<String> {
        let pending = self.pending.as_ref()?;
        let phase = schedule::tr(
            language,
            match pending.phase() {
                ControlPhase::AwaitingAck => "schedule-tui-phase-awaiting-ack",
                ControlPhase::AwaitingBarrier => "schedule-tui-phase-awaiting-barrier",
                ControlPhase::Indeterminate => "schedule-tui-phase-indeterminate",
                ControlPhase::Settled => "schedule-tui-phase-settled",
                ControlPhase::Rejected => "schedule-tui-phase-rejected",
                ControlPhase::Reconciled => "schedule-tui-phase-reconciled",
            },
        );
        Some(schedule::fmt(
            language,
            "schedule-tui-pending-receipt",
            &[
                ("phase", liquid_i18n::Arg::Message(&phase)),
                (
                    "request",
                    liquid_i18n::Arg::Text(&pending.intent().request_id.to_string()),
                ),
            ],
        ))
    }
    fn information(&self, language: Language) -> Vec<String> {
        let mut lines = if self.page == Page::Preview {
            self.preview.as_ref().map_or_else(
                || vec![schedule::tr(language, "schedule-tui-request-preview")],
                |binding| schedule::preview_lines(&binding.value, language),
            )
        } else if self.page == Page::Remove {
            vec![schedule::tr(language, "schedule-tui-remove-explanation")]
        } else {
            self.latest.as_ref().map_or_else(
                || vec![schedule::tr(language, "schedule-tui-unavailable")],
                |state| schedule::state_lines(state, language),
            )
        };
        if !self.current {
            lines.insert(0, schedule::tr(language, "schedule-tui-stale"));
        }
        if self.read_after.is_some() {
            lines.insert(0, schedule::tr(language, "schedule-tui-reading"));
        }
        if self.preview_pending.is_some() {
            lines.insert(0, schedule::tr(language, "schedule-tui-preview-computing"));
        }
        if self.page == Page::Preview && !self.preview_valid() {
            lines.insert(0, schedule::tr(language, "schedule-tui-cannot-enable"));
        }
        if let Some(pending) = &self.pending {
            if let Some(line) = self.pending_line(language) {
                lines.insert(0, line);
            }
            if let Some(failure) = pending.failure() {
                lines.insert(0, schedule::failure_text(language, failure));
            }
        }
        if let Some(notice) = &self.notice {
            lines.insert(0, notice.clone());
        }
        if let Some(error) = &self.error {
            lines.insert(0, error.clone());
        } else if let Some(failure) = &self.failure {
            lines.insert(0, schedule::failure_text(language, failure));
        }
        lines
    }
    pub fn help(&self, language: Language) -> String {
        match self.page {
            Page::Edit if self.draft.as_ref().is_some_and(|draft| draft.focus == 0) => {
                schedule::tr(language, "schedule-tui-help-days")
            }
            Page::Edit => schedule::tr(language, "schedule-tui-help-edit"),
            _ => schedule::tr(language, "schedule-tui-help-actions"),
        }
    }
    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        language: Language,
        theme: Theme,
        ascii: bool,
    ) {
        let clean = |text: &str| {
            safe_text(text)
                .chars()
                .filter(|c| !ascii || !matches!(c, '\u{2066}'..='\u{2069}'))
                .map(|c| crate::tui::terminal_char(c, ascii))
                .collect::<String>()
        };
        if self.page == Page::Edit
            && let Some(draft) = &self.draft
        {
            let [state_area, notice_area, fields_area] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(2),
                Constraint::Min(1),
            ])
            .areas(area);
            let actual = self
                .latest
                .as_ref()
                .map_or_else(|| "?".into(), |state| state.revision.to_string());
            let heading = self.pending_line(language).unwrap_or_else(|| {
                schedule::fmt(
                    language,
                    "schedule-tui-edit-revisions",
                    &[
                        (
                            "revision",
                            liquid_i18n::Arg::Text(&draft.base_revision.to_string()),
                        ),
                        ("current", liquid_i18n::Arg::Text(&actual)),
                    ],
                )
            });
            frame.render_widget(
                Paragraph::new(clean(&heading)).style(theme.muted),
                state_area,
            );
            let fallback = schedule::tr(language, "schedule-tui-policies");
            let failure = self
                .failure
                .as_ref()
                .or_else(|| {
                    self.pending
                        .as_ref()
                        .and_then(PendingScheduleUpdate::failure)
                })
                .map(|failure| schedule::failure_text(language, failure));
            let note = self
                .error
                .as_deref()
                .or(failure.as_deref())
                .or(self.notice.as_deref())
                .unwrap_or(&fallback);
            frame.render_widget(
                Paragraph::new(clean(note)).wrap(Wrap { trim: true }).style(
                    if self.error.is_some() || self.failure.is_some() {
                        theme.error
                    } else {
                        theme.muted
                    },
                ),
                notice_area,
            );
            let fields = draft.displayed_fields(language);
            let labels = [
                "schedule-tui-field-days",
                "schedule-tui-field-start",
                "schedule-tui-field-end",
                "schedule-tui-field-zone",
                "schedule-tui-field-preview",
                "schedule-tui-field-save",
                "schedule-tui-field-use-revision",
                "schedule-tui-field-discard-edit",
                "schedule-tui-field-back",
            ]
            .map(|key| schedule::tr(language, key));
            let label_refs = labels.iter().map(String::as_str).collect::<Vec<_>>();
            configuration::field_rows(
                frame,
                fields_area,
                &fields,
                &label_refs,
                draft.focus,
                (theme, ascii, false),
            );
            return;
        }
        let labels = self.action_labels(language);
        let [info_area, actions_area] = Layout::vertical([
            Constraint::Min(1),
            Constraint::Length(3.min(labels.len()) as u16),
        ])
        .areas(area);
        let lines = self
            .information(language)
            .into_iter()
            .map(|line| Line::from(clean(&line)))
            .collect::<Vec<_>>();
        let scroll = self.info_scroll.min(configuration::scroll_limit(
            &lines,
            info_area.width,
            info_area.height,
        ));
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .scroll((scroll, 0)),
            info_area,
        );
        let first = self
            .focus
            .saturating_sub(actions_area.height.saturating_sub(1) as usize);
        for (row, index) in (first..labels.len())
            .take(actions_area.height as usize)
            .enumerate()
        {
            let line = schedule::fmt(
                language,
                "schedule-tui-action-position",
                &[
                    (
                        "marker",
                        liquid_i18n::Arg::Text(if index == self.focus { ">" } else { " " }),
                    ),
                    (
                        "position",
                        liquid_i18n::Arg::Number(u16::try_from(index + 1).expect("bounded menu")),
                    ),
                    (
                        "total",
                        liquid_i18n::Arg::Number(
                            u16::try_from(labels.len()).expect("bounded menu"),
                        ),
                    ),
                    ("action", liquid_i18n::Arg::Message(&labels[index])),
                ],
            );
            frame.render_widget(
                Paragraph::new(clean(&line)).style(if index == self.focus {
                    theme.selected
                } else {
                    theme.base
                }),
                Rect::new(
                    actions_area.x,
                    actions_area.y + row as u16,
                    actions_area.width,
                    1,
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{
        ProfileControl, Reply, ScheduleEdgeKind, SchedulePosition, ScheduleRequest, ScheduleResult,
        ScheduleTransition,
        controls::ControlPhase,
        schedule_client::{SchedulePreviewOutcome, ScheduleReadOutcome, ScheduleUpdateOutcome},
    };
    use ratatui::{Terminal, backend::TestBackend};

    fn spec() -> WeeklySchedule {
        WeeklySchedule {
            days: 0b1000001,
            start_minute: 22 * 60,
            end_minute: 6 * 60,
            zone: "America/Mexico_City".into(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        }
    }
    fn state(revision: u64) -> ScheduleState {
        let change = ScheduleChange::Save { spec: spec() };
        let state = ScheduleState {
            revision,
            spec: Some(spec()),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            last_result: ScheduleResult::Saved,
            last_request: Some(ScheduleRequest {
                request_id: Uuid::new_v4(),
                action: change.action(),
                expected_revision: revision - 1,
                intent_digest: change.digest(revision - 1),
            }),
            ..Default::default()
        };
        state.validate_structural().unwrap();
        state
    }
    fn view(state: ScheduleState) -> ClientView {
        ClientView {
            connected: true,
            schedule: Some(state),
            profile_control: Some(ProfileControl::default()),
            ..Default::default()
        }
    }
    fn receipt(command: &Command, result: ScheduleResult) -> ScheduleState {
        let Command::UpdateSchedule {
            request_id,
            expected_revision,
            change,
        } = command
        else {
            panic!("schedule update");
        };
        let mut value = state(expected_revision + 1);
        value.last_result = result;
        value.last_request = Some(ScheduleRequest {
            request_id: *request_id,
            action: change.action(),
            expected_revision: *expected_revision,
            intent_digest: change.digest(*expected_revision),
        });
        match change {
            ScheduleChange::Enable { .. } => {
                value.enabled = true;
                value.watermark = Some(ScheduleTransition {
                    at_ms: 0,
                    kind: ScheduleEdgeKind::Close,
                    local: "1970-01-01T00:00:00".into(),
                    offset_seconds: 0,
                });
            }
            ScheduleChange::Remove => value.spec = None,
            _ => panic!("enable/remove regression receipt"),
        }
        assert!(value.acknowledges(command));
        value
    }
    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }
    fn loaded() -> (Screen, ClientView) {
        let mut screen = Screen::default();
        let view = view(state(1));
        screen.observe(&view, Language::En);
        (screen, view)
    }
    fn preview(command: &Command) -> SchedulePreview {
        let Command::PreviewSchedule {
            request_id, spec, ..
        } = command
        else {
            panic!("preview request");
        };
        let transition = |at_ms, kind| ScheduleTransition {
            at_ms,
            kind,
            local: "1970-01-01T00:00:00".into(),
            offset_seconds: 0,
        };
        let value = SchedulePreview {
            request_id: *request_id,
            spec: spec.clone(),
            spec_digest: spec.digest(),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            computed_at_ms: 100_000,
            current: SchedulePosition {
                allowed: false,
                last_transition: transition(0, ScheduleEdgeKind::Close),
            },
            next: (1..=4)
                .map(|index| {
                    transition(
                        100_000 + index * 100_000,
                        if index % 2 == 1 {
                            ScheduleEdgeKind::Open
                        } else {
                            ScheduleEdgeKind::Close
                        },
                    )
                })
                .collect(),
            stamp: "b".repeat(64),
            omitted_windows: 0,
        };
        value.validate_structural().unwrap();
        value
    }
    fn deliver_preview(screen: &mut Screen, view: &mut ClientView, after: u64) -> Command {
        let Action::Send(command) = screen.request_preview(Scope::Saved, after, Language::En)
        else {
            panic!("preview send");
        };
        view.last_schedule_preview = SchedulePreviewOutcome::from_reply(
            &command,
            after.wrapping_add(1),
            Ok(Reply::SchedulePreview(preview(&command))),
        );
        screen.observe(view, Language::En);
        *command
    }
    fn render(screen: &Screen, width: u16, height: u16) -> String {
        render_for(screen, width, height, Language::En, true)
    }
    fn render_for(
        screen: &Screen,
        width: u16,
        height: u16,
        language: Language,
        ascii: bool,
    ) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                screen.draw(
                    frame,
                    Rect::new(0, 1, width, height - 3),
                    language,
                    Theme::detect(true),
                    ascii,
                );
                frame.render_widget(
                    Paragraph::new(screen.help(language)),
                    Rect::new(0, height - 2, width, 2),
                );
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn editor_requires_explicit_days_strict_times_and_single_line_bounded_zone() {
        let mut screen = Screen::default();
        screen.observe(&view(ScheduleState::default()), Language::En);
        screen.begin_edit(Language::En);
        assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap_err().0, 0);
        screen.handle(key(KeyCode::Char(' ')), 0, Language::En);
        let draft = screen.draft.as_mut().unwrap();
        draft.focus = 3;
        screen.handle(
            Event::Paste("America/Mexico_City\n".into()),
            0,
            Language::En,
        );
        assert!(screen.draft.as_ref().unwrap().fields[2].value.is_empty());
        screen.handle(Event::Paste("America/Mexico_City".into()), 0, Language::En);
        assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap().days, 1);
        assert!(matches!(
            screen.handle(key(KeyCode::F(7)), 0, Language::En),
            Action::None
        ));
        assert_eq!(screen.page, Page::Edit);
        let draft = screen.draft.as_mut().unwrap();
        draft.fields[0] = Field {
            value: "9:00".into(),
            cursor: 4,
        };
        assert_eq!(draft.spec().unwrap_err().0, 1);
        draft.fields[0] = Field {
            value: "06:00".into(),
            cursor: 5,
        };
        assert_eq!(draft.spec().unwrap_err().0, 2);
    }
    #[test]
    fn refresh_and_conflict_preserve_draft_and_base_until_explicit_comparison_choice() {
        let (mut screen, mut view) = loaded();
        screen.begin_edit(Language::En);
        screen.draft.as_mut().unwrap().fields[2] = Field {
            value: "Europe/Madrid".into(),
            cursor: 13,
        };
        assert!(matches!(
            screen.handle(key(KeyCode::F(5)), 7, Language::En),
            Action::Send(command) if matches!(*command, Command::GetSchedule)
        ));
        view.schedule = Some(state(2));
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 8,
            result: Ok(state(2)),
        });
        screen.observe(&view, Language::En);
        assert_eq!(screen.draft.as_ref().unwrap().base_revision, 1);
        assert_eq!(
            screen.draft.as_ref().unwrap().fields[2].value,
            "Europe/Madrid"
        );
        let Action::Send(command) = screen.save(8, Language::En) else {
            panic!("save");
        };
        assert!(
            matches!(command.as_ref(), Command::UpdateSchedule { expected_revision: 1, change: ScheduleChange::Save { spec }, .. } if spec.zone=="Europe/Madrid")
        );
        view.last_schedule_update = ScheduleUpdateOutcome::from_reply(
            &command,
            9,
            Ok(Reply::Error(liquid_protocol::Problem::new(
                "schedule_conflict",
                "Changed",
                "Refresh and compare",
            ))),
        );
        screen.observe(&view, Language::En);
        assert!(screen.pending.is_none());
        assert_eq!(
            screen.failure.as_ref().and_then(ControlFailure::code),
            Some("schedule_conflict")
        );
        assert_eq!(screen.draft.as_ref().unwrap().base_revision, 1);
        screen.handle(key(KeyCode::Esc), 9, Language::En);
        screen.begin_edit(Language::En);
        assert_eq!(
            screen.draft.as_ref().unwrap().fields[2].value,
            "Europe/Madrid"
        );
        screen.draft.as_mut().unwrap().focus = 6;
        screen.handle(key(KeyCode::Enter), 9, Language::En);
        assert_eq!(screen.draft.as_ref().unwrap().base_revision, 2);
        assert_eq!(
            screen.draft.as_ref().unwrap().fields[2].value,
            "Europe/Madrid"
        );
    }
    #[test]
    fn activation_binds_saved_spec_preview_profile_revision_tzdb_and_freshness() {
        let (mut screen, mut view) = loaded();
        deliver_preview(&mut screen, &mut view, 10);
        assert!(screen.preview_valid());
        assert_eq!(screen.focus, 1);
        let Action::Send(command) = screen.enable(11, Language::En) else {
            panic!("enable");
        };
        assert!(matches!(
            *command,
            Command::UpdateSchedule {
                expected_revision: 1,
                change: ScheduleChange::Enable {
                    expected_profile_revision: 0,
                    ..
                },
                ..
            }
        ));
        screen.pending = None;
        screen.preview.as_mut().unwrap().received = Instant::now() - Duration::from_secs(31);
        assert!(!screen.preview_valid());
        screen.preview.as_mut().unwrap().received = Instant::now();
        screen.profile_revision = Some(1);
        assert!(!screen.preview_valid());
        screen.profile_revision = Some(0);
        screen.latest.as_mut().unwrap().tzdb_sha256 = "c".repeat(64);
        assert!(!screen.preview_valid());
        screen.latest = Some(state(2));
        assert!(!screen.preview_valid());
        assert!(matches!(screen.enable(12, Language::En), Action::None));
    }
    #[test]
    fn editing_away_and_back_during_preview_still_invalidates_its_receipt() {
        let (mut screen, mut view) = loaded();
        screen.begin_edit(Language::En);
        let Action::Send(command) = screen.request_preview(Scope::Draft, 2, Language::En) else {
            panic!("preview");
        };
        screen.draft.as_mut().unwrap().focus = 0;
        screen.handle(key(KeyCode::Char(' ')), 3, Language::En);
        screen.handle(key(KeyCode::Char(' ')), 3, Language::En);
        assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap(), spec());
        view.last_schedule_preview = SchedulePreviewOutcome::from_reply(
            &command,
            3,
            Ok(Reply::SchedulePreview(preview(&command))),
        );
        screen.observe(&view, Language::En);
        assert!(screen.preview.is_none());
        assert_eq!(screen.page, Page::Edit);
        assert!(screen.error.as_ref().unwrap().contains("edit changed"));
    }
    #[test]
    fn foreign_preview_nonce_or_completion_never_enables_even_identical_calendar() {
        let (mut screen, mut view) = loaded();
        let Action::Send(command) = screen.request_preview(Scope::Saved, u64::MAX, Language::En)
        else {
            panic!("preview");
        };
        view.last_schedule_preview = SchedulePreviewOutcome::from_reply(
            &command,
            1,
            Ok(Reply::SchedulePreview(preview(&command))),
        );
        screen.observe(&view, Language::En);
        assert!(screen.preview.is_none());
        assert!(screen.preview_pending.is_some());
        let mut wrong = preview(&command);
        wrong.request_id = Uuid::new_v4();
        view.last_schedule_preview = Some(SchedulePreviewOutcome {
            completed_command: 0,
            request_id: wrong.request_id,
            spec_digest: wrong.spec_digest.clone(),
            limit: 4,
            result: Ok(wrong),
        });
        screen.observe(&view, Language::En);
        assert!(screen.preview.is_none());
        view.last_schedule_preview = SchedulePreviewOutcome::from_reply(
            &command,
            0,
            Ok(Reply::SchedulePreview(preview(&command))),
        );
        screen.observe(&view, Language::En);
        assert!(screen.preview_valid());
    }
    #[test]
    fn lost_ack_keeps_nonce_snapshot_cannot_ack_and_explicit_exact_read_resolves() {
        let (mut screen, mut view) = loaded();
        screen.begin_edit(Language::En);
        let Action::Send(command) = screen.save(4, Language::En) else {
            panic!("save");
        };
        let Command::UpdateSchedule {
            request_id,
            expected_revision,
            ref change,
        } = *command
        else {
            panic!("update");
        };
        let mut receipt = state(2);
        receipt.last_request = Some(ScheduleRequest {
            request_id,
            action: change.action(),
            expected_revision,
            intent_digest: change.digest(expected_revision),
        });
        view.schedule = Some(receipt.clone());
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&command, 5, Err("reply lost".into()));
        screen.observe(&view, Language::En);
        assert_eq!(
            screen.pending.as_ref().unwrap().phase(),
            ControlPhase::Indeterminate
        );
        assert_eq!(
            screen.pending.as_ref().unwrap().intent().request_id,
            request_id
        );
        assert!(matches!(screen.save(5, Language::En), Action::None));
        let mut foreign = receipt.clone();
        foreign.last_request.as_mut().unwrap().request_id = Uuid::new_v4();
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 6,
            result: Ok(foreign),
        });
        screen.observe(&view, Language::En);
        assert!(screen.pending.as_ref().unwrap().is_indeterminate());
        assert!(matches!(
            screen.handle(key(KeyCode::F(5)), 6, Language::En),
            Action::Send(command) if matches!(*command, Command::GetSchedule)
        ));
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 7,
            result: Ok(receipt),
        });
        screen.observe(&view, Language::En);
        assert!(screen.pending.is_none());
        assert_eq!(screen.draft.as_ref().unwrap().base_revision, 2);
    }
    #[test]
    fn bounded_read_failure_and_worker_exit_release_only_query_guard_keep_edit_and_nonce() {
        let (mut screen, _) = loaded();
        screen.begin_edit(Language::En);
        let Action::Send(command) = screen.save(3, Language::En) else {
            panic!("save");
        };
        let Command::UpdateSchedule { request_id, .. } = *command else {
            panic!("update");
        };
        screen
            .pending
            .as_mut()
            .unwrap()
            .mark_indeterminate("worker exited before receipt".into());
        assert!(
            matches!(screen.read(4), Action::Send(command) if matches!(*command, Command::GetSchedule))
        );
        let mut offline = ClientView {
            connected: false,
            last_schedule_read: Some(ScheduleReadOutcome {
                completed_command: 6,
                result: Err(ControlFailure::transport("foreign read")),
            }),
            ..Default::default()
        };
        screen.observe(&offline, Language::En);
        assert_eq!(screen.read_after, Some(4));
        offline.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 5,
            result: Err(ControlFailure::transport("RPC deadline ended")),
        });
        screen.observe(&offline, Language::En);
        assert!(screen.read_after.is_none());
        assert!(screen.read_started.is_none());
        assert!(screen.draft.is_some());
        assert_eq!(
            screen.pending.as_ref().unwrap().intent().request_id,
            request_id
        );
        assert!(
            matches!(screen.read(6), Action::Send(command) if matches!(*command, Command::GetSchedule))
        );
        screen.read_started = Some(Instant::now() - Duration::from_secs(31));
        offline.last_schedule_read = None;
        screen.observe(&offline, Language::En);
        assert!(screen.read_after.is_none());
        assert!(screen.read_started.is_none());
        assert!(screen.error.as_ref().unwrap().contains("deadline ended"));
        assert_eq!(
            screen.pending.as_ref().unwrap().intent().request_id,
            request_id
        );
        assert!(
            matches!(screen.read(7), Action::Send(command) if matches!(*command, Command::GetSchedule))
        );
        screen.failed_send(
            &Command::GetSchedule,
            "Channel closed before acceptance".into(),
        );
        assert!(screen.read_after.is_none());
        assert!(screen.read_started.is_none());
        assert_eq!(
            screen.pending.as_ref().unwrap().intent().request_id,
            request_id
        );
    }
    #[test]
    fn enable_receipt_returns_home_once_while_write_barrier_keeps_its_exact_pending_intent() {
        let (mut screen, mut view) = loaded();
        screen.begin_edit(Language::En);
        let draft = screen.draft.as_ref().unwrap().spec().unwrap();
        deliver_preview(&mut screen, &mut view, 10);
        assert_eq!(screen.page, Page::Preview);
        let Action::Send(command) = screen.enable(11, Language::En) else {
            panic!("enable");
        };
        let accepted = receipt(&command, ScheduleResult::WaitingBarrier);
        let request_id = accepted.last_request.as_ref().unwrap().request_id;
        // Even a matching background state is insufficient before the ACK.
        view.schedule = Some(accepted.clone());
        screen.observe(&view, Language::En);
        assert_eq!(screen.page, Page::Preview);
        assert!(screen.pending.as_ref().unwrap().record().is_none());
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&command, 12, Ok(Reply::Schedule(accepted.clone())));
        screen.observe(&view, Language::En);
        assert_eq!(screen.page, Page::Home);
        assert_eq!(screen.focus, 0);
        assert_eq!(screen.info_scroll, 0);
        assert!(screen.preview.is_none());
        let pending = screen.pending.as_ref().unwrap();
        assert_eq!(pending.phase(), ControlPhase::AwaitingBarrier);
        assert_eq!(pending.intent().request_id, request_id);
        assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap(), draft);
        screen.focus = 2;
        screen.info_scroll = 3;
        screen.observe(&view, Language::En);
        assert_eq!(screen.focus, 2);
        assert_eq!(screen.info_scroll, 3);
        let mut settled = accepted;
        settled.last_result = ScheduleResult::Paused;
        view.schedule = Some(settled);
        screen.observe(&view, Language::En);
        assert_eq!(screen.page, Page::Home);
        assert!(screen.pending.is_none());
        assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap(), draft);
    }
    #[test]
    fn unknown_enable_stays_on_preview_until_explicit_exact_get_then_routes_home() {
        let (mut screen, mut view) = loaded();
        screen.begin_edit(Language::En);
        let draft = screen.draft.as_ref().unwrap().spec().unwrap();
        deliver_preview(&mut screen, &mut view, 20);
        let Action::Send(command) = screen.enable(21, Language::En) else {
            panic!("enable");
        };
        let accepted = receipt(&command, ScheduleResult::WaitingBarrier);
        let request_id = accepted.last_request.as_ref().unwrap().request_id;
        view.schedule = Some(accepted.clone());
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&command, 22, Err("ACK lost".into()));
        screen.observe(&view, Language::En);
        assert_eq!(screen.page, Page::Preview);
        assert!(screen.pending.as_ref().unwrap().is_indeterminate());
        assert_eq!(
            screen.pending.as_ref().unwrap().intent().request_id,
            request_id
        );
        screen.observe(&view, Language::En);
        assert_eq!(screen.page, Page::Preview);
        let mut foreign = accepted.clone();
        foreign.last_request.as_mut().unwrap().request_id = Uuid::new_v4();
        assert!(
            matches!(screen.read(22), Action::Send(command) if matches!(*command, Command::GetSchedule))
        );
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 23,
            result: Ok(foreign),
        });
        screen.observe(&view, Language::En);
        assert_eq!(screen.page, Page::Preview);
        assert!(screen.pending.as_ref().unwrap().is_indeterminate());
        assert!(
            matches!(screen.read(23), Action::Send(command) if matches!(*command, Command::GetSchedule))
        );
        view.last_schedule_read = Some(ScheduleReadOutcome {
            completed_command: 24,
            result: Ok(accepted),
        });
        screen.observe(&view, Language::En);
        assert_eq!(screen.page, Page::Home);
        assert!(screen.preview.is_none());
        assert_eq!(
            screen.pending.as_ref().unwrap().phase(),
            ControlPhase::AwaitingBarrier
        );
        assert_eq!(
            screen.pending.as_ref().unwrap().intent().request_id,
            request_id
        );
        assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap(), draft);
    }
    #[test]
    fn accepted_remove_returns_home_clears_preview_and_preserves_the_local_draft() {
        let (mut screen, mut view) = loaded();
        screen.begin_edit(Language::En);
        let draft = screen.draft.as_ref().unwrap().spec().unwrap();
        deliver_preview(&mut screen, &mut view, 30);
        screen.page = Page::Remove;
        screen.focus = 1;
        screen.info_scroll = 8;
        let Action::Send(command) = screen.mutate(ScheduleChange::Remove, 1, 31, Language::En)
        else {
            panic!("remove");
        };
        let accepted = receipt(&command, ScheduleResult::Removed);
        view.schedule = Some(accepted.clone());
        view.last_schedule_update =
            ScheduleUpdateOutcome::from_reply(&command, 32, Ok(Reply::Schedule(accepted)));
        screen.observe(&view, Language::En);
        assert_eq!(screen.page, Page::Home);
        assert_eq!(screen.focus, 0);
        assert_eq!(screen.info_scroll, 0);
        assert!(screen.pending.is_none());
        assert!(screen.preview.is_none());
        assert!(screen.latest.as_ref().unwrap().spec.is_none());
        assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap(), draft);
        for (width, height) in [(40, 14), (120, 30)] {
            let output = render(&screen, width, height);
            assert!(output.contains("Receipt confirmed"));
            assert!(output.contains("Create / resume local draft"));
            assert!(!output.contains("Cannot enable"));
            assert!(!output.contains("Request a preview."));
        }
    }
    #[test]
    fn translated_typed_conflict_retains_problem_draft_and_never_infers_code_from_text() {
        for language in [Language::Es, Language::En] {
            let (mut screen, mut view) = loaded();
            screen.begin_edit(language);
            let draft = screen.draft.as_ref().unwrap().spec().unwrap();
            let Action::Send(command) = screen.save(2, language) else {
                panic!("save");
            };
            view.last_schedule_update = ScheduleUpdateOutcome::from_reply(
                &command,
                3,
                Ok(Reply::Error(liquid_protocol::Problem::new(
                    "schedule_conflict",
                    "RAW_ES_ONLY",
                    "RAW_ACTION_ONLY",
                ))),
            );
            screen.observe(&view, language);
            assert_eq!(
                screen.failure.as_ref().and_then(ControlFailure::code),
                Some("schedule_conflict")
            );
            assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap(), draft);
            let information = screen.information(language).join("\n");
            assert!(information.contains("F5"));
            assert!(!information.contains("RAW_ES_ONLY"));
            assert!(!information.contains("RAW_ACTION_ONLY"));
            let (mut uncertain, mut view) = loaded();
            uncertain.begin_edit(language);
            let Action::Send(command) = uncertain.save(4, language) else {
                panic!("save");
            };
            view.last_schedule_update =
                ScheduleUpdateOutcome::from_reply(&command, 5, Err("schedule_conflict".into()));
            uncertain.observe(&view, language);
            assert!(uncertain.pending.as_ref().unwrap().is_indeterminate());
            assert_eq!(
                uncertain
                    .pending
                    .as_ref()
                    .unwrap()
                    .failure()
                    .and_then(ControlFailure::code),
                None
            );
            assert!(
                uncertain.notice.is_none(),
                "A transport string must not select conflict guidance"
            );
        }
    }
    #[test]
    fn indeterminate_problem_keeps_action_and_phase_visible_without_message_argument_fallback() {
        // Message values shed their nested directional scopes before Fluent
        // adds the outer scope. Compare content after removing only isolates.
        let without_isolates = |value: &str| {
            value
                .chars()
                .filter(|character| !matches!(character, '\u{2066}'..='\u{2069}'))
                .collect::<String>()
        };
        for language in [Language::Es, Language::En] {
            let (mut screen, mut view) = loaded();
            screen.begin_edit(language);
            let draft = screen.draft.as_ref().unwrap().spec().unwrap();
            let Action::Send(command) = screen.save(8, language) else {
                panic!("save");
            };
            let request_id = screen.pending.as_ref().unwrap().intent().request_id;
            view.last_schedule_update = ScheduleUpdateOutcome::from_reply(
                &command,
                9,
                Ok(Reply::Error(liquid_protocol::Problem::new(
                    "schedule_indeterminate",
                    "RAW_MESSAGE",
                    "RAW_ACTION",
                ))),
            );
            screen.observe(&view, language);
            let pending = screen.pending.as_ref().unwrap();
            assert_eq!(pending.phase(), ControlPhase::Indeterminate);
            assert_eq!(pending.intent().request_id, request_id);
            let failure = pending.failure().unwrap();
            assert_eq!(failure.code(), Some("schedule_indeterminate"));
            let human = schedule::failure_text(language, failure);
            let long_message = human.repeat(3);
            assert!(long_message.len() > liquid_i18n::MAX_ARGUMENT_BYTES);
            assert!(long_message.len() <= liquid_i18n::MAX_RENDERED_BYTES);
            let composed = schedule::fmt(
                language,
                "schedule-cli-unknown-detail",
                &[("detail", liquid_i18n::Arg::Message(&long_message))],
            );
            assert!(
                without_isolates(&composed).contains(&without_isolates(&long_message)),
                "{composed}"
            );
            assert!(!composed.contains("[schedule-"));
            let information = screen.information(language).join("\n");
            assert!(without_isolates(&information).contains(&without_isolates(&human)));
            assert!(!information.contains("RAW_MESSAGE"));
            assert!(!information.contains("RAW_ACTION"));
            let output = render_for(&screen, 120, 30, language, false);
            let phase = schedule::tr(language, "schedule-tui-phase-indeterminate");
            let content = without_isolates(&output);
            assert!(content.contains(&without_isolates(&phase)), "{output}");
            assert!(
                content.contains(if language.english() {
                    "Keep the request identifier"
                } else {
                    "Conserva el identificador"
                }),
                "{output}"
            );
            assert!(!output.contains("[schedule-"));
            assert!(!output.contains("schedule-problem-indeterminate"));
            assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap(), draft);
            assert!(matches!(screen.save(9, language), Action::None));
            assert_eq!(
                screen.pending.as_ref().unwrap().intent().request_id,
                request_id
            );
        }
    }
    #[test]
    fn localized_editor_viewport_keeps_all_actions_and_ascii_removes_only_format_isolates() {
        let keys = [
            "schedule-tui-field-days",
            "schedule-tui-field-start",
            "schedule-tui-field-end",
            "schedule-tui-field-zone",
            "schedule-tui-field-preview",
            "schedule-tui-field-save",
            "schedule-tui-field-use-revision",
            "schedule-tui-field-discard-edit",
            "schedule-tui-field-back",
        ];
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            let (mut screen, _) = loaded();
            screen.begin_edit(language);
            let before = screen.draft.as_ref().unwrap().spec().unwrap();
            for (width, height) in [(40, 14), (120, 30)] {
                for (focus, key) in keys.into_iter().enumerate() {
                    screen.draft.as_mut().unwrap().focus = focus;
                    let output = render_for(&screen, width, height, language, ascii);
                    let expected = schedule::tr(language, key);
                    assert!(output.contains(&format!("> {expected}")), "{output}");
                    assert!(output.contains("F5"));
                    if ascii {
                        assert!(output.is_ascii());
                        assert!(!output.contains('?'), "{output}");
                        assert!(!output.contains('\u{2068}'));
                        assert!(!output.contains('\u{2069}'));
                    }
                }
            }
            assert_eq!(screen.draft.as_ref().unwrap().spec().unwrap(), before);
            assert!(screen.pending.is_none());
            assert!(screen.read_started.is_none());
        }
    }
    #[test]
    fn every_action_and_editor_focus_remains_visible_without_color_at_small_and_large_sizes() {
        let (mut screen, _) = loaded();
        for (width, height) in [(40, 14), (120, 30)] {
            for index in 0..6 {
                screen.focus = index;
                let output = render(&screen, width, height);
                assert!(output.contains(&format!("> {}/6", index + 1)), "{output}");
                assert!(output.contains("Tab Action"));
                assert!(output.is_ascii());
            }
            screen.begin_edit(Language::En);
            let labels = [
                "Days",
                "Start",
                "End",
                "IANA zone",
                "Preview",
                "Save disabled",
                "Use current revision",
                "Discard edit; load saved",
                "Back; keep edit",
            ];
            for (focus, label) in labels.into_iter().enumerate() {
                screen.draft.as_mut().unwrap().focus = focus;
                let output = render(&screen, width, height);
                assert!(
                    output.contains(&format!("> {label}")),
                    "focus {focus}: {output}"
                );
                assert!(output.contains("Esc Keep"));
                assert!(output.is_ascii());
            }
            screen.page = Page::Home;
        }
    }
}
