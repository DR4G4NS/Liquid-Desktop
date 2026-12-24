//! Queue forms and selectors. No inheritance or transfer execution lives here.
use super::configuration;
use super::{AddForm, Field, Theme};
use crate::{Language, safe_text};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use liquid_protocol::{
    Command, Job, Snapshot, TransferPolicy, Uuid,
    client::QueueOutcome,
    controls::ControlFailure,
    queues::{
        Priority, Queue, QueueAddOptions, QueueConfig, QueueDestination, QueueOperation,
        QueueSelection, QueueSummary,
    },
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Paragraph, Wrap},
};

fn text(lang: Language, ascii: bool, value: &str) -> String {
    let _ = lang;
    safe_text(value)
        .chars()
        .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
        .map(|c| crate::tui::terminal_char(c, ascii))
        .collect()
}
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
/// Strip Fluent bidi isolation before Ratatui computes cell widths in both modes.
fn present(value: &str, ascii: bool) -> String {
    value
        .chars()
        .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
        .map(|c| crate::tui::terminal_char(c, ascii))
        .collect()
}
fn viewed(value: &str) -> String {
    liquid_i18n::display_value(value)
}
fn draw_diagnostic(
    frame: &mut Frame,
    area: Rect,
    error: Option<&PreviewError>,
    scroll: u16,
    language: Language,
    theme: Theme,
    ascii: bool,
) {
    let mut text = tr(language, "queues-tui-diagnostic-title");
    if let Some(error) = error {
        text.push('\n');
        text.push_str(&error.present(language, ascii));
    }
    text.push('\n');
    text.push_str(&tr(language, "queues-tui-diagnostic-help"));
    let lines = present(&text, ascii)
        .lines()
        .map(|line| Line::from(line.to_owned()))
        .collect::<Vec<_>>();
    let max = configuration::scroll_limit(&lines, area.width, area.height);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .style(theme.base)
            .scroll((scroll.min(max), 0)),
        area,
    );
}
fn priority(value: &str) -> Option<Priority> {
    match value.trim().to_ascii_lowercase().as_str() {
        "low" | "baja" => Some(Priority::Low),
        "normal" => Some(Priority::Normal),
        "high" | "alta" => Some(Priority::High),
        _ => None,
    }
}
fn priority_name(value: Priority) -> &'static str {
    match value {
        Priority::Low => "low",
        Priority::Normal => "normal",
        Priority::High => "high",
    }
}
fn next_priority(value: Priority, back: bool) -> Priority {
    match (value, back) {
        (Priority::Low, false) | (Priority::High, true) => Priority::Normal,
        (Priority::Normal, false) | (Priority::Low, true) => Priority::High,
        _ => Priority::Low,
    }
}
fn field(value: String) -> Field {
    Field {
        cursor: value.len(),
        value,
    }
}

#[allow(
    clippy::large_enum_variant,
    reason = "Commands are bounded control-plane values; keep them inline without another allocation per command"
)]
pub(super) enum Action {
    None,
    Send(Command),
    Downloads,
    Exit,
}
enum Page {
    Options(Box<QueueSummary>, u16),
    List,
    Edit(Form),
    Remove(Queue),
}
struct Form {
    id: Option<Uuid>,
    revision: u64,
    key: Uuid,
    submitted: Option<QueueConfig>,
    fields: Vec<Field>,
    observed_queue_rate: Option<u64>,
    focus: usize,
}
impl Form {
    fn new(queue: Option<&QueueSummary>) -> Self {
        let mut config = queue.map(|s| s.queue.config.clone()).unwrap_or_else(|| {
            let mut config = Queue::general().config;
            config.name = String::new();
            config.active_jobs = 4;
            config
        });
        crate::configuration::normalize_queue(&mut config);
        let values = configuration::policy_values(&config.overrides.policy);
        Self {
            id: queue.map(|s| s.queue.id),
            revision: queue.map_or(0, |s| s.queue.revision),
            key: Uuid::new_v4(),
            submitted: None,
            observed_queue_rate: config.aggregate_bytes_per_second,
            focus: 0,
            fields: vec![
                field(config.name),
                field(priority_name(config.priority).into()),
                field(config.active_jobs.to_string()),
                field(configuration::directory_value(&config.overrides.directory)),
                field(
                    if config.overrides.policy.is_empty() {
                        "inherit"
                    } else {
                        "custom"
                    }
                    .into(),
                ),
                field(values[0].clone()),
                field(values[1].clone()),
                field(values[2].clone()),
                field(
                    config
                        .profile
                        .map_or_else(|| "none".into(), |id| id.to_string()),
                ),
                field(liquid_i18n::queue_rate_input(
                    config.aggregate_bytes_per_second,
                )),
            ],
        }
    }
    const RATE: usize = 9;
    const SAVE: usize = 10;
    const REFRESH: usize = 11;
    fn config(&self) -> Result<QueueConfig, &'static str> {
        const OTHER: &str = "queues-tui-check-name-low-normal-high-priority-jobs1";
        let value = |index: usize| self.fields[index].value.trim();
        let policy = match value(4).to_ascii_lowercase().as_str() {
            "inherit" | "heredar" => Default::default(),
            "custom" | "personalizar" => {
                configuration::parse_policy([value(5), value(6), value(7)]).map_err(|_| OTHER)?
            }
            _ => return Err(OTHER),
        };
        let directory = configuration::parse_directory(value(3)).map_err(|_| OTHER)?;
        let config = QueueConfig {
            profile: match value(8) {
                "" | "none" => None,
                value => Some(value.parse().map_err(|_| OTHER)?),
            },
            overrides: liquid_protocol::options::TransferOverrides { policy, directory },
            name: value(0).into(),
            priority: priority(value(1)).ok_or(OTHER)?,
            aggregate_bytes_per_second: liquid_i18n::parse_queue_rate_input(value(Self::RATE))?,
            active_jobs: value(2).parse().map_err(|_| OTHER)?,
            directory: None,
            policy: None,
        };
        config.validate().map_err(|_| OTHER)?;
        Ok(config)
    }
}
#[derive(Clone)]
struct QueueCatalog {
    queues: Vec<QueueSummary>,
    profiles: Vec<liquid_protocol::options::TransferProfileSummary>,
    defaults: liquid_protocol::options::TransferDefaults,
}
impl QueueCatalog {
    fn observed(snapshot: &Snapshot) -> Self {
        Self {
            queues: snapshot.queues.clone(),
            profiles: snapshot.transfer_profiles.clone(),
            defaults: snapshot.transfer_defaults.clone(),
        }
    }
    fn editor_projection(&self) -> Snapshot {
        // Only configuration fields are consumed by the nested editor. This
        // private projection is never sent over IPC or used as an ACK.
        Snapshot {
            queues: self.queues.clone(),
            transfer_profiles: self.profiles.clone(),
            transfer_defaults: self.defaults.clone(),
            ..Default::default()
        }
    }
}
pub(super) struct Screen {
    observed: Option<QueueCatalog>,
    observation_current: bool,
    configuration: Option<configuration::Screen>,
    page: Page,
    index: usize,
    pending: Option<(QueueOperation, u64)>,
    error: Option<PreviewError>,
    notice: Option<&'static str>,
    diagnostic_scroll: Option<u16>,
}
impl Default for Screen {
    fn default() -> Self {
        Self {
            observed: None,
            observation_current: false,
            configuration: None,
            page: Page::List,
            index: 0,
            pending: None,
            error: None,
            notice: None,
            diagnostic_scroll: None,
        }
    }
}
impl Screen {
    pub fn observe_queues(&mut self, snapshot: &Snapshot, current: bool) {
        self.observation_current =
            current && liquid_protocol::queues::configuration_snapshot_valid(snapshot);
        if self.observation_current {
            self.observed = Some(QueueCatalog::observed(snapshot));
        }
    }
    pub fn can_open_settings(&self) -> bool {
        self.pending.is_none()
            && self.diagnostic_scroll.is_none()
            && self.configuration.as_ref().map_or(
                match &self.page {
                    Page::List | Page::Options(..) => true,
                    Page::Edit(form) => form.focus >= form.fields.len(),
                    Page::Remove(_) => false,
                },
                configuration::Screen::can_open_settings,
            )
    }
    pub fn reconcile_configuration(
        &mut self,
        outcome: Option<&liquid_protocol::client::ConfigurationOutcome>,
    ) {
        if let Some(screen) = &mut self.configuration {
            screen.reconcile(outcome);
            if screen.finished() {
                self.configuration = None;
                self.notice = Some("queues-tui-confirmed");
            }
        }
    }
    pub fn reconcile(&mut self, outcome: Option<&QueueOutcome>) {
        let (Some((operation, after)), Some(outcome)) = (self.pending, outcome) else {
            return;
        };
        if operation != outcome.operation || outcome.completed_command <= after {
            return;
        }
        self.pending = None;
        match &outcome.result {
            Ok(_) => {
                self.page = Page::List;
                self.error = None;
                self.notice = Some("queues-tui-confirmed");
            }
            Err(error) => {
                self.error = Some(error.clone().into());
                self.notice = None;
            }
        }
    }
    pub fn failed_send(&mut self, error: String) {
        if let Some(screen) = &mut self.configuration {
            screen.failed_send(error.clone());
        }
        self.pending = None;
        self.error = Some(error.into());
    }
    pub fn handle(
        &mut self,
        event: Event,
        _snapshot: &Snapshot,
        issued: u64,
        _language: Language,
    ) -> Action {
        let observed = self
            .observed
            .as_ref()
            .map(QueueCatalog::editor_projection)
            .unwrap_or_default();
        let snapshot = &observed;

        if let Some(screen) = &mut self.configuration {
            return match screen.handle(event, snapshot, issued) {
                configuration::Action::None => Action::None,
                configuration::Action::Send(command) => Action::Send(command),
                configuration::Action::Exit => Action::Exit,
                configuration::Action::Back => {
                    self.configuration = None;
                    Action::None
                }
            };
        }
        if let Some(scroll) = &mut self.diagnostic_scroll {
            if let Event::Key(key) = event
                && key.kind != KeyEventKind::Release
            {
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    return Action::Exit;
                }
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
        if let Event::Paste(value) = event {
            if self.pending.is_none()
                && let Page::Edit(form) = &mut self.page
                && form.focus < form.fields.len()
            {
                if !form.fields[form.focus].insert(value.trim_end_matches(['\r', '\n'])) {
                    self.error = Some(PreviewError::Local(
                        "queues-tui-input-too-long-or-contains-controls",
                    ));
                } else if (5..8).contains(&form.focus) {
                    form.fields[4] = field("custom".into());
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
        if self.pending.is_some() {
            return Action::None;
        }
        if key.code == KeyCode::Char('v')
            && self.error.is_some()
            && !matches!(&self.page,Page::Edit(form) if form.focus<form.fields.len())
        {
            self.diagnostic_scroll = Some(0);
            return Action::None;
        }
        match &mut self.page {
            Page::List => match key.code {
                KeyCode::Char('v') => {
                    if let Some(value) = snapshot.queues.get(self.index) {
                        self.page = Page::Options(Box::new(value.clone()), 0);
                    }
                }
                KeyCode::Char('p') => self.configuration = Some(configuration::Screen::profiles()),
                KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    if self.observation_current {
                        self.configuration = Some(configuration::Screen::defaults(snapshot));
                    } else {
                        self.error = Some(PreviewError::Local("queues-tui-observation-required"));
                    }
                }
                KeyCode::Esc | KeyCode::Char('d') => return Action::Downloads,
                KeyCode::Char('q') => return Action::Exit,
                KeyCode::Down => {
                    self.index = (self.index + 1).min(snapshot.queues.len().saturating_sub(1))
                }
                KeyCode::Up => self.index = self.index.saturating_sub(1),
                KeyCode::Char('n') => {
                    self.page = Page::Edit(Form::new(None));
                    self.error = None;
                    self.notice = None;
                }
                KeyCode::Enter | KeyCode::Char('e') => {
                    if let Some(queue) = snapshot.queues.get(self.index) {
                        self.page = Page::Edit(Form::new(Some(queue)));
                        self.error = None;
                        self.notice = None;
                    }
                }
                KeyCode::Char('x') => {
                    if let Some(queue) = snapshot.queues.get(self.index) {
                        self.page = Page::Remove(queue.queue.clone());
                        self.error = None;
                        self.notice = None;
                    }
                }
                _ => {}
            },
            Page::Remove(queue) => match key.code {
                KeyCode::Esc | KeyCode::Enter => {
                    self.page = Page::List;
                    self.error = None;
                }
                KeyCode::Char('x') => {
                    let (id, revision) = (queue.id, queue.revision);
                    self.pending = Some((QueueOperation::Remove { id, revision }, issued));
                    return Action::Send(Command::RemoveQueue {
                        id,
                        expected_revision: revision,
                    });
                }
                _ => {}
            },
            Page::Options(_, scroll) => match key.code {
                KeyCode::Esc | KeyCode::Enter => self.page = Page::List,
                KeyCode::Down | KeyCode::PageDown => *scroll = scroll.saturating_add(1),
                KeyCode::Up | KeyCode::PageUp => *scroll = scroll.saturating_sub(1),
                _ => {}
            },
            Page::Edit(form) => match key.code {
                KeyCode::Esc => {
                    self.page = Page::List;
                    self.error = None;
                }
                KeyCode::Tab => form.focus = (form.focus + 1) % (Form::REFRESH + 1),
                KeyCode::BackTab => form.focus = (form.focus + Form::REFRESH) % (Form::REFRESH + 1),
                KeyCode::Enter if form.focus < Form::SAVE => form.focus += 1,
                KeyCode::Enter if form.focus == Form::REFRESH => {
                    if !self.observation_current {
                        self.error = Some(PreviewError::Local("queues-tui-observation-required"));
                        return Action::None;
                    }
                    if let Some(id) = form.id
                        && let Some(queue) = snapshot.queues.iter().find(|s| s.queue.id == id)
                    {
                        let cap = queue.queue.config.aggregate_bytes_per_second;
                        if let Some(value) = liquid_i18n::refreshed_queue_rate_input(
                            &form.fields[Form::RATE].value,
                            form.observed_queue_rate,
                            cap,
                        ) {
                            form.fields[Form::RATE] = field(value);
                        }
                        form.observed_queue_rate = cap;
                        form.revision = queue.queue.revision;
                        self.error = None;
                        self.notice =
                            Some("queues-tui-revision-refreshed-visible-fields-are-kept-save");
                    }
                }
                KeyCode::Enter => {
                    let config = match form.config() {
                        Ok(config) => config,
                        Err(key) => {
                            self.error = Some(PreviewError::Local(key));
                            return Action::None;
                        }
                    };
                    if let Some(id) = form.id {
                        self.pending = Some((
                            QueueOperation::Patch {
                                id,
                                revision: form.revision,
                            },
                            issued,
                        ));
                        return Action::Send(Command::PatchQueue {
                            id,
                            expected_revision: form.revision,
                            config,
                        });
                    }
                    if form.submitted.as_ref().is_some_and(|old| old != &config) {
                        form.key = Uuid::new_v4();
                    }
                    form.submitted = Some(config.clone());
                    self.pending = Some((QueueOperation::Create { key: form.key }, issued));
                    return Action::Send(Command::CreateQueue {
                        config,
                        idempotency_key: form.key,
                    });
                }
                KeyCode::Left | KeyCode::Right if form.focus == 8 => {
                    let mut ids = vec![None];
                    ids.extend(
                        snapshot
                            .transfer_profiles
                            .iter()
                            .map(|p| Some(p.profile.id)),
                    );
                    let current = ids
                        .iter()
                        .position(|id| {
                            id.map_or_else(|| "none".into(), |id| id.to_string())
                                == form.fields[8].value
                        })
                        .unwrap_or(0);
                    let next = (current
                        + if key.code == KeyCode::Left {
                            ids.len() - 1
                        } else {
                            1
                        })
                        % ids.len();
                    form.fields[8] =
                        field(ids[next].map_or_else(|| "none".into(), |id| id.to_string()));
                }
                _ if form.focus < Form::SAVE => {
                    let old = form.fields[form.focus].value.clone();
                    form.fields[form.focus].key(key);
                    if (5..8).contains(&form.focus) && form.fields[form.focus].value != old {
                        form.fields[4] = field("custom".into());
                    }
                }
                _ => {}
            },
        }
        Action::None
    }
    pub fn help(&self, language: Language) -> String {
        if self.diagnostic_scroll.is_some() {
            return tr(language, "queues-tui-diagnostic-help");
        }
        if let Some(screen) = &self.configuration {
            return screen.help(language);
        }
        match self.page {
            Page::List => tr(language, "queues-tui-n-new-e-edit-v-sources-p"),
            Page::Edit(_) => tr(
                language,
                "queues-tui-tab-fields-save-revision-enter-apply-esc",
            ),
            Page::Remove(_) => tr(language, "queues-tui-x-confirm-removal-esc-enter-back"),
            Page::Options(..) => tr(language, "queues-tui-up-down-scroll-esc-back"),
        }
    }
    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        _snapshot: &Snapshot,
        language: Language,
        theme: Theme,
        ascii: bool,
    ) {
        let observed = self
            .observed
            .as_ref()
            .map(QueueCatalog::editor_projection)
            .unwrap_or_default();
        let snapshot = &observed;

        if let Some(screen) = &self.configuration {
            screen.draw(frame, area, snapshot, language, theme, ascii);
            return;
        }
        if let Some(scroll) = self.diagnostic_scroll {
            draw_diagnostic(
                frame,
                area,
                self.error.as_ref(),
                scroll,
                language,
                theme,
                ascii,
            );
            return;
        }
        let clean = |v: &str| present(v, ascii);
        let [body, status] = Layout::vertical([
            Constraint::Min(1),
            Constraint::Length(if self.error.is_some() { 3 } else { 1 }),
        ])
        .areas(area);
        match &self.page {
            Page::Options(summary, scroll) => {
                let mut lines = vec![
                    viewed(&summary.queue.config.name),
                    format!("{} r{}", summary.queue.id, summary.queue.revision),
                    liquid_i18n::queue_aggregate_line(
                        crate::downloads::locale(language),
                        summary.queue.config.aggregate_bytes_per_second,
                    ),
                    liquid_i18n::format(
                        crate::downloads::locale(language),
                        "queues-gui-rate",
                        &[(
                            "rate",
                            liquid_i18n::Arg::Message(&liquid_i18n::bandwidth_cap(
                                crate::downloads::locale(language),
                                summary.effective_policy.bytes_per_second,
                            )),
                        )],
                    ),
                    tr(language, "queues-common-rate-scope"),
                ];
                if let Some(resolved) = &summary.resolved {
                    lines.extend(liquid_i18n::resolved_lines(
                        crate::downloads::locale(language),
                        resolved,
                    ));
                } else {
                    lines.push(tr(
                        language,
                        "queues-tui-daemon-supplied-no-field-sources-refresh",
                    ));
                }
                let lines = lines
                    .into_iter()
                    .flat_map(|line| {
                        line.lines()
                            .map(|part| Line::from(clean(part)))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>();
                let max = configuration::scroll_limit(&lines, body.width, body.height);
                frame.render_widget(
                    Paragraph::new(lines)
                        .wrap(Wrap { trim: true })
                        .scroll(((*scroll).min(max), 0)),
                    body,
                );
            }
            Page::List => {
                let state = if self.observation_current {
                    "queues-tui-catalog-current"
                } else if self.observed.is_some() {
                    "queues-tui-catalog-last-known"
                } else {
                    "queues-tui-catalog-unavailable"
                };
                let mut lines = vec![
                    Line::from(clean(&tr(
                        language,
                        "queues-tui-admission-priority-not-bandwidth",
                    ))),
                    Line::from(clean(&tr(language, state))),
                ];
                let visible = body.height.saturating_sub(2) as usize;
                let start = self.index.saturating_sub(visible.saturating_sub(1));
                for (index, summary) in snapshot.queues.iter().enumerate().skip(start).take(visible)
                {
                    let row = message(
                        language,
                        "queues-tui-list-row",
                        &[
                            (
                                "name",
                                liquid_i18n::Arg::Message(&viewed(&summary.queue.config.name)),
                            ),
                            ("active", liquid_i18n::Arg::Number(summary.active)),
                            (
                                "limit",
                                liquid_i18n::Arg::Number(summary.queue.config.active_jobs),
                            ),
                            ("waiting", liquid_i18n::Arg::Number(summary.waiting)),
                        ],
                    );
                    lines.push(Line::styled(
                        format!(
                            "{} {}",
                            if index == self.index { ">" } else { " " },
                            clean(&row)
                        ),
                        if index == self.index {
                            theme.selected
                        } else {
                            theme.base
                        },
                    ));
                }
                frame.render_widget(Paragraph::new(lines), body);
            }
            Page::Remove(queue) => frame.render_widget(
                Paragraph::new(vec![
                    Line::from(clean(&viewed(&queue.config.name))),
                    Line::from(format!("{} r{}", queue.id, queue.revision)),
                    Line::from(clean(&tr(
                        language,
                        "queues-tui-remove-configuration-only-reassign-jobs-first-if",
                    ))),
                ])
                .wrap(Wrap { trim: true }),
                body,
            ),
            Page::Edit(form) => {
                let [context, list] =
                    Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(body);
                let context_text = if form.focus == 8 {
                    let id = form.fields[8].value.parse::<Uuid>().ok();
                    let profile = id
                        .and_then(|id| {
                            snapshot
                                .transfer_profiles
                                .iter()
                                .find(|p| p.profile.id == id)
                        })
                        .map(|p| {
                            format!("{} r{}", viewed(&p.profile.config.name), p.profile.revision)
                        })
                        .unwrap_or_else(|| {
                            tr(
                                language,
                                if id.is_some() {
                                    "queues-tui-profile-unavailable"
                                } else {
                                    "queues-tui-global"
                                },
                            )
                        });
                    format!(
                        "{}: {}\n{}",
                        tr(language, "queues-tui-selected-profile"),
                        profile,
                        tr(
                            language,
                            "queues-tui-arrows-cycle-none-uses-global-defaults"
                        )
                    )
                } else if form.focus == Form::RATE {
                    tr(language, "queues-common-rate-scope")
                } else {
                    tr(
                        language,
                        "queues-tui-priority-ceiling-upcoming-admissions-directory-policy-new",
                    )
                };
                frame.render_widget(
                    Paragraph::new(clean(&context_text)).wrap(Wrap { trim: true }),
                    context,
                );
                const LABELS: [&str; Form::REFRESH + 1] = [
                    "queues-tui-field-name",
                    "queues-tui-field-priority",
                    "queues-tui-field-active",
                    "queues-tui-field-directory",
                    "queues-tui-field-policy",
                    "queues-tui-field-mode",
                    "queues-tui-field-streams",
                    "queues-tui-field-rate",
                    "queues-tui-field-profile",
                    "queues-common-rate-field",
                    "queues-tui-save",
                    "queues-tui-refresh-revision",
                ];
                let height = list.height as usize;
                let start = form.focus.saturating_sub(height.saturating_sub(1));
                for (offset, index) in (start..LABELS.len()).take(height).enumerate() {
                    let label = clean(&tr(language, LABELS[index]));
                    let value = if index < Form::SAVE {
                        format!(
                            "{label}: {}",
                            text(language, ascii, &form.fields[index].value)
                        )
                    } else {
                        label.clone()
                    };
                    let cursor_columns = if index < Form::SAVE {
                        Line::from(format!(
                            "> {label}: {}",
                            text(
                                language,
                                ascii,
                                &form.fields[index].value[..form.fields[index].cursor]
                            )
                        ))
                        .width()
                    } else {
                        0
                    };
                    let scroll = if index == form.focus {
                        cursor_columns
                            .saturating_sub(list.width.saturating_sub(1) as usize)
                            .min(u16::MAX as usize) as u16
                    } else {
                        0
                    };
                    let row = Rect::new(list.x, list.y + offset as u16, list.width, 1);
                    frame.render_widget(
                        Paragraph::new(Line::styled(
                            format!("{} {value}", if index == form.focus { ">" } else { " " }),
                            if index == form.focus {
                                theme.selected
                            } else {
                                theme.base
                            },
                        ))
                        .scroll((0, scroll)),
                        row,
                    );
                    if index == form.focus
                        && index < Form::SAVE
                        && list.width > 0
                        && self.pending.is_none()
                    {
                        frame.set_cursor_position((
                            list.x
                                + (cursor_columns.saturating_sub(scroll as usize) as u16)
                                    .min(list.width - 1),
                            row.y,
                        ));
                    }
                }
            }
        }
        let message_text = if let Some(error) = &self.error {
            format!(
                "{}\n{}",
                clean(&tr(language, "queues-tui-diagnostic-open")),
                error.present(language, ascii)
            )
        } else if let Some(key) = self.notice {
            clean(&tr(language, key))
        } else if self.pending.is_some() {
            clean(&tr(language, "queues-tui-waiting-for-confirmation"))
        } else {
            String::new()
        };
        frame.render_widget(
            Paragraph::new(message_text)
                .style(if self.error.is_some() {
                    theme.error
                } else {
                    theme.muted
                })
                .wrap(Wrap { trim: true }),
            status,
        );
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AddQueue {
    pub resolved: Option<Box<liquid_protocol::options::ResolvedOptions>>,
    pub fields: liquid_protocol::options::PolicyOverrides,
    pub stamp: Option<liquid_protocol::options::ConfigurationStamp>,
    pub selection: QueueSelection,
    pub name: String,
    pub priority: Priority,
    pub inherit_policy: bool,
    pub inherit_directory: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BatchQueue {
    pub resolved: Option<Box<liquid_protocol::options::ResolvedOptions>>,
    pub options: liquid_protocol::batch::BatchQueueOptions,
    pub name: String,
    pub inherit_directory: bool,
}
impl BatchQueue {
    pub fn from_add(queue: &AddQueue, _policy: &TransferPolicy) -> Self {
        Self {
            resolved: queue.resolved.clone(),
            options: liquid_protocol::batch::BatchQueueOptions {
                fields: Some(if queue.inherit_policy {
                    Default::default()
                } else {
                    queue.fields.clone()
                }),
                patch: None,
                configuration_stamp: queue.stamp.clone(),
                selection: queue.selection,
                priority: queue.priority,
                policy_override: None,
            },
            name: queue.name.clone(),
            inherit_directory: queue.inherit_directory,
        }
    }
}
#[derive(Clone)]
pub(super) enum SelectionTarget {
    Add(Box<AddForm>),
    Batch {
        binding: Option<BatchQueue>,
        policy: TransferPolicy,
        directory: std::path::PathBuf,
        review: bool,
    },
    Job {
        id: Uuid,
        revision: u64,
        name: String,
        policy: TransferPolicy,
        policy_origin: liquid_protocol::queues::OptionOrigin,
        destination: std::path::PathBuf,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum PreviewError {
    Local(&'static str),
    Technical(String),
    Configuration(liquid_protocol::controls::ControlFailure),
}
impl PreviewError {
    fn present(&self, language: Language, ascii: bool) -> String {
        let locale = crate::downloads::locale(language);
        let value = match self {
            Self::Local(key) => tr(language, key),
            Self::Technical(value) => message(
                language,
                "queues-tui-technical-error",
                &[(
                    "detail",
                    liquid_i18n::Arg::Text(liquid_i18n::technical_detail(value)),
                )],
            ),
            Self::Configuration(failure) => match &failure.problem {
                Some(problem) => liquid_i18n::queue_problem_detail(locale, problem),
                None => liquid_i18n::queue_failure(locale, failure),
            },
        };
        present(&value, ascii)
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
impl From<liquid_protocol::controls::ControlFailure> for PreviewError {
    fn from(failure: liquid_protocol::controls::ControlFailure) -> Self {
        Self::Configuration(failure)
    }
}
impl std::ops::Deref for PreviewError {
    type Target = str;
    fn deref(&self) -> &str {
        match self {
            Self::Local(key) => key,
            Self::Technical(message) => message,
            Self::Configuration(failure) => &failure.message,
        }
    }
}

pub(super) struct Selector {
    refresh_after: Option<(u64, std::time::Instant)>,
    refresh_retired: bool,
    show_sources: bool,
    source_scroll: u16,
    batch_scope: Option<(Uuid, u64)>,
    preview: Option<Box<liquid_protocol::options::OptionsPreview>>,
    preview_pending: Option<(Uuid, u64)>,
    target: SelectionTarget,
    choices: Vec<QueueSummary>,
    observed_choices: Vec<QueueSummary>,
    observation_current: bool,
    preferred_id: Option<Uuid>,
    preferred_unavailable: bool,
    index: usize,
    priority: Priority,
    inherit_policy: bool,
    inherit_directory: bool,
    focus: usize,
    pending: Option<()>,
    error: Option<PreviewError>,
    diagnostic_scroll: Option<u16>,
}
pub(super) enum SelectionAction {
    None,
    Add(Box<AddForm>),
    Detail,
    Send(Command),
    Exit,
    Batch {
        binding: Option<BatchQueue>,
        apply: bool,
    },
}
impl Selector {
    pub fn refresh_failed(&mut self, error: String) -> bool {
        if self.refresh_after.take().is_none() {
            return false;
        }
        self.error = Some(error.into());
        true
    }
    pub fn reconcile_inspection(
        &mut self,
        outcome: Option<&liquid_protocol::client::InspectionOutcome>,
        snapshot: &Snapshot,
    ) {
        let Some((after, started)) = self.refresh_after else {
            return;
        };
        if started.elapsed() >= std::time::Duration::from_secs(30) {
            self.refresh_after = None;
            self.error = Some(PreviewError::Local("queues-tui-refresh-timeout"));
            return;
        }
        let SelectionTarget::Job {
            id,
            revision,
            name,
            policy,
            policy_origin,
            destination,
        } = &mut self.target
        else {
            return;
        };
        let Some(outcome) = outcome.filter(|outcome| {
            outcome.id == *id && after.checked_add(1) == Some(outcome.completed_command)
        }) else {
            return;
        };
        self.refresh_after = None;
        match &outcome.result {
            Ok(liquid_protocol::inspection::InspectionRecord::Job(job))
                if job.id == *id && job.revision >= *revision =>
            {
                *revision = job.revision;
                *name = job.name.clone();
                *policy = job.policy.clone();
                *policy_origin = job.placement.policy_origin;
                *destination = job.destination.clone();
                self.refresh_retired = false;
                self.error = None;
                self.refresh_choices(snapshot);
            }
            Ok(liquid_protocol::inspection::InspectionRecord::Retired(receipt))
                if receipt.matches(*id, receipt.previous_revision)
                    && receipt.previous_revision >= *revision =>
            {
                self.refresh_retired = true;
                self.error = Some(PreviewError::Local("queues-tui-record-retired"));
            }
            Ok(_) => self.error = Some(PreviewError::Local("queues-tui-refresh-mismatch")),
            Err(error) => self.error = Some(error.clone().into()),
        }
    }
    pub fn observe_queues(&mut self, snapshot: &Snapshot, current: bool) {
        self.observation_current =
            current && liquid_protocol::queues::configuration_snapshot_valid(snapshot);
        if self.observation_current {
            self.observed_choices = snapshot.queues.clone();
        }
    }
    fn choice(&self) -> Option<&QueueSummary> {
        if self.preferred_unavailable {
            None
        } else {
            self.choices.get(self.index)
        }
    }
    fn refresh_choices(&mut self, snapshot: &Snapshot) -> bool {
        if !self.observation_current
            || !liquid_protocol::queues::configuration_snapshot_valid(snapshot)
        {
            return false;
        }
        let chosen = self.choice().cloned();
        let wanted = chosen
            .as_ref()
            .map(|choice| choice.queue.id)
            .or(self.preferred_id);
        let mut choices = self.observed_choices.clone();
        if let Some(index) =
            wanted.and_then(|id| choices.iter().position(|choice| choice.queue.id == id))
        {
            self.index = index;
            self.preferred_unavailable = false;
        } else if let Some(chosen) = chosen {
            self.index = choices.len();
            choices.push(chosen);
            self.preferred_unavailable = false;
        } else {
            self.index = 0;
            self.preferred_unavailable = wanted.is_some();
        }
        self.preferred_id = wanted;
        self.choices = choices;
        true
    }
    pub fn batch(
        binding: Option<BatchQueue>,
        policy: TransferPolicy,
        directory: std::path::PathBuf,
        review: bool,
        snapshot: &Snapshot,
        current: bool,
    ) -> Self {
        let current = current && liquid_protocol::queues::configuration_snapshot_valid(snapshot);
        let preferred_id = binding
            .as_ref()
            .map(|binding| binding.options.selection.queue_id);
        let choices = if current {
            snapshot.queues.clone()
        } else {
            Vec::new()
        };
        let index = binding
            .as_ref()
            .and_then(|b| {
                choices
                    .iter()
                    .position(|s| s.queue.id == b.options.selection.queue_id)
            })
            .unwrap_or(0);
        Self {
            refresh_after: None,
            refresh_retired: false,
            show_sources: false,
            source_scroll: 0,
            batch_scope: None,
            preview: None,
            preview_pending: None,
            priority: binding
                .as_ref()
                .map_or(Priority::Normal, |b| b.options.priority),
            inherit_policy: binding.as_ref().is_none_or(|b| {
                b.options
                    .fields
                    .as_ref()
                    .map_or(b.options.policy_override.is_none(), |fields| {
                        fields.is_empty()
                    })
            }),
            inherit_directory: binding.as_ref().is_some_and(|b| b.inherit_directory),
            target: SelectionTarget::Batch {
                binding,
                policy,
                directory,
                review,
            },
            preferred_unavailable: preferred_id
                .is_some_and(|id| !choices.iter().any(|choice| choice.queue.id == id)),
            observed_choices: choices.clone(),
            choices,
            observation_current: current,
            preferred_id,
            index,
            focus: 0,
            pending: None,
            error: None,
            diagnostic_scroll: None,
        }
    }
    pub fn add(form: &AddForm, snapshot: &Snapshot, current: bool) -> Self {
        let chosen = form.queue.as_ref();
        let current = current && liquid_protocol::queues::configuration_snapshot_valid(snapshot);
        let preferred_id = chosen.map(|queue| queue.selection.queue_id);
        let choices = if current {
            snapshot.queues.clone()
        } else {
            Vec::new()
        };
        let index = preferred_id
            .and_then(|id| choices.iter().position(|choice| choice.queue.id == id))
            .unwrap_or(0);
        Self {
            refresh_after: None,
            refresh_retired: false,
            show_sources: false,
            source_scroll: 0,
            batch_scope: None,
            preview: None,
            preview_pending: None,
            target: SelectionTarget::Add(Box::new(form.clone())),
            preferred_unavailable: preferred_id
                .is_some_and(|id| !choices.iter().any(|choice| choice.queue.id == id)),
            observed_choices: choices.clone(),
            choices,
            observation_current: current,
            preferred_id,
            index,
            priority: chosen.map_or(Priority::Normal, |q| q.priority),
            inherit_policy: chosen.is_none_or(|q| q.inherit_policy),
            inherit_directory: chosen.is_some_and(|q| q.inherit_directory),
            focus: 0,
            pending: None,
            error: None,
            diagnostic_scroll: None,
        }
    }
    pub fn job(job: &Job, snapshot: &Snapshot, current: bool) -> Self {
        let current = current && liquid_protocol::queues::configuration_snapshot_valid(snapshot);
        let choices = if current {
            snapshot.queues.clone()
        } else {
            Vec::new()
        };
        let preferred_id = Some(job.placement.queue_id);
        let index = choices
            .iter()
            .position(|choice| choice.queue.id == job.placement.queue_id)
            .unwrap_or(0);
        Self {
            refresh_after: None,
            refresh_retired: false,
            show_sources: false,
            source_scroll: 0,
            batch_scope: None,
            preview: None,
            preview_pending: None,
            target: SelectionTarget::Job {
                id: job.id,
                revision: job.revision,
                name: job.name.clone(),
                policy: job.policy.clone(),
                policy_origin: job.placement.policy_origin,
                destination: job.destination.clone(),
            },
            preferred_unavailable: !choices
                .iter()
                .any(|choice| choice.queue.id == job.placement.queue_id),
            observed_choices: choices.clone(),
            choices,
            observation_current: current,
            preferred_id,
            index,
            priority: job.placement.priority,
            inherit_policy: false,
            inherit_directory: false,
            focus: 0,
            pending: None,
            error: None,
            diagnostic_scroll: None,
        }
    }
    fn has_directory_choice(&self) -> bool {
        matches!(
            self.target,
            SelectionTarget::Add(_) | SelectionTarget::Batch { .. }
        )
    }
    fn has_reset(&self) -> bool {
        matches!(
            self.target,
            SelectionTarget::Add(_) | SelectionTarget::Batch { review: false, .. }
        )
    }
    fn allow_policy(&self) -> bool {
        matches!(
            self.target,
            SelectionTarget::Add(_) | SelectionTarget::Batch { .. }
        )
    }
    pub fn owns_control(&self, id: Uuid) -> bool {
        self.pending.is_some()
            && matches!(self.target, SelectionTarget::Job { id: target, .. } if target == id)
    }
    /// Only the application's scoped control owner may finish this mutation.
    pub fn finish_control(
        &mut self,
        id: Uuid,
        error: Option<ControlFailure>,
        reconciled: bool,
        observed: Option<&Job>,
    ) -> bool {
        if !self.owns_control(id) {
            return false;
        }
        self.pending = None;
        if let Some(error) = error {
            self.error = Some(error.into());
            false
        } else if reconciled {
            if let SelectionTarget::Job { revision, .. } = &mut self.target
                && let Some(job) = observed.filter(|job| job.id == id)
            {
                *revision = job.revision;
            }
            self.error = Some(PreviewError::Local("queues-tui-original-unproven"));
            false
        } else {
            true
        }
    }
    pub fn reconcile_options(&mut self, outcome: Option<&liquid_protocol::client::OptionsOutcome>) {
        let (Some((id, after)), Some(outcome)) = (self.preview_pending, outcome) else {
            return;
        };
        if outcome.request_id != id || outcome.completed_command <= after {
            return;
        }
        self.preview_pending = None;
        match &outcome.result {
            Ok(value)
                if value.request_id == id
                    && value.job_id.is_none()
                    && self.choice().is_some_and(|choice| {
                        value.resolved.stamp.queue == choice.queue.selection()
                    })
                    && match self.batch_scope {
                        Some((batch, revision)) => {
                            value.batch_id == Some(batch) && value.batch_revision == Some(revision)
                        }
                        None => value.batch_id.is_none() && value.batch_revision.is_none(),
                    } =>
            {
                self.preview = Some(Box::new(value.clone()));
                self.error = None;
            }
            Ok(_) => {
                self.preview = None;
                self.error = Some(PreviewError::Local("queues-tui-preview-mismatch"));
            }
            Err(error) => {
                self.error = Some(error.clone().into());
                self.preview = None;
            }
        }
    }
    pub fn set_batch_scope(&mut self, id: Uuid, revision: u64) {
        self.batch_scope = Some((id, revision));
        self.inherit_policy = false;
    }
    pub fn failed_send(&mut self, error: String) {
        self.pending = None;
        self.preview_pending = None;
        self.refresh_after = None;
        self.error = Some(error.into());
    }
    pub fn handle(&mut self, event: Event, snapshot: &Snapshot, issued: u64) -> SelectionAction {
        let Event::Key(key) = event else {
            return SelectionAction::None;
        };
        if key.kind == KeyEventKind::Release {
            return SelectionAction::None;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return SelectionAction::Exit;
        }
        if self.pending.is_some() || self.preview_pending.is_some() || self.refresh_after.is_some()
        {
            if key.code == KeyCode::Char('q') {
                return SelectionAction::Exit;
            }
            return SelectionAction::None;
        }
        if let Some(scroll) = &mut self.diagnostic_scroll {
            match key.code {
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('v') => self.diagnostic_scroll = None,
                KeyCode::Down | KeyCode::PageDown => *scroll = scroll.saturating_add(1),
                KeyCode::Up | KeyCode::PageUp => *scroll = scroll.saturating_sub(1),
                _ => {}
            }
            return SelectionAction::None;
        }
        if key.code == KeyCode::Char('v') && self.error.is_some() && !self.show_sources {
            self.diagnostic_scroll = Some(0);
            return SelectionAction::None;
        }
        if key.code == KeyCode::Char('v') && self.preview.is_some() {
            self.show_sources = !self.show_sources;
            return SelectionAction::None;
        }
        if self.show_sources {
            match key.code {
                KeyCode::Esc => self.show_sources = false,
                KeyCode::Down | KeyCode::PageDown => {
                    self.source_scroll = self.source_scroll.saturating_add(1)
                }
                KeyCode::Up | KeyCode::PageUp => {
                    self.source_scroll = self.source_scroll.saturating_sub(1)
                }
                _ => {}
            }
            return SelectionAction::None;
        }
        let count = if self.has_reset() { 7 } else { 6 };
        match key.code {
            KeyCode::Esc => {
                return match &self.target {
                    SelectionTarget::Add(form) => SelectionAction::Add(form.clone()),
                    SelectionTarget::Batch { binding, .. } => SelectionAction::Batch {
                        binding: binding.clone(),
                        apply: false,
                    },
                    _ => SelectionAction::Detail,
                };
            }
            KeyCode::Tab => self.focus = (self.focus + 1) % count,
            KeyCode::BackTab => self.focus = (self.focus + count - 1) % count,
            KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') => {
                self.preview = None;
                let back = key.code == KeyCode::Left;
                match self.focus {
                    0 if !self.choices.is_empty() => {
                        self.index = if self.preferred_unavailable {
                            if back { self.choices.len() - 1 } else { 0 }
                        } else if back {
                            (self.index + self.choices.len() - 1) % self.choices.len()
                        } else {
                            (self.index + 1) % self.choices.len()
                        };
                        self.preferred_id = Some(self.choices[self.index].queue.id);
                        self.preferred_unavailable = false;
                    }
                    1 => self.priority = next_priority(self.priority, back),
                    2 if self.allow_policy() => self.inherit_policy = !self.inherit_policy,
                    3 if self.has_directory_choice() => {
                        self.inherit_directory = !self.inherit_directory
                    }
                    _ => {}
                }
            }
            KeyCode::Enter if self.focus < 4 => self.focus += 1,
            KeyCode::Enter if self.focus == 5 => {
                self.preview = None;
                if let SelectionTarget::Job { id, .. } = &self.target {
                    self.refresh_after = Some((issued, std::time::Instant::now()));
                    return SelectionAction::Send(Command::Inspect { id: *id });
                }
                if self.refresh_choices(snapshot) {
                    self.error = None;
                } else {
                    self.error = Some(PreviewError::Local("queues-tui-observation-required"));
                }
            }
            KeyCode::Enter if self.focus == 6 => {
                if matches!(self.target, SelectionTarget::Batch { review: false, .. }) {
                    return SelectionAction::Batch {
                        binding: None,
                        apply: true,
                    };
                }
                if let SelectionTarget::Add(form) = &self.target {
                    let mut form = form.clone();
                    form.queue = None;
                    form.defaults_pending = false;
                    form.idempotency_key = Uuid::new_v4();
                    form.submitted = None;
                    return SelectionAction::Add(form);
                }
            }
            KeyCode::Enter => {
                if self.refresh_retired {
                    return SelectionAction::None;
                }
                let Some(choice) = self.choice() else {
                    return SelectionAction::None;
                };
                let selection = choice.queue.selection();
                if !matches!(self.target, SelectionTarget::Job { .. }) && self.preview.is_none() {
                    let fields = if self.inherit_policy {
                        Default::default()
                    } else {
                        match &self.target {
                            SelectionTarget::Add(form) => form
                                .queue
                                .as_ref()
                                .map(|q| q.fields.clone())
                                .filter(|v| !v.is_empty())
                                .unwrap_or_else(|| {
                                    liquid_protocol::options::PolicyOverrides::from_policy(
                                        &form.policy,
                                    )
                                }),
                            SelectionTarget::Batch {
                                binding, policy, ..
                            } => binding
                                .as_ref()
                                .and_then(|b| b.options.fields.clone())
                                .unwrap_or_else(|| {
                                    liquid_protocol::options::PolicyOverrides::from_policy(policy)
                                }),
                            _ => unreachable!(),
                        }
                    };
                    let request_id = Uuid::new_v4();
                    self.preview_pending = Some((request_id, issued));
                    if let Some((id, expected_revision)) = self.batch_scope {
                        let patch = if let SelectionTarget::Batch { binding, .. } = &self.target {
                            binding
                                .as_ref()
                                .and_then(|b| b.options.patch.clone())
                                .unwrap_or_default()
                        } else {
                            Default::default()
                        };
                        let patch = if self.inherit_policy {
                            liquid_protocol::options::PolicyPatch {
                                mode: Some(liquid_protocol::options::Override::Inherit),
                                max_streams: Some(liquid_protocol::options::Override::Inherit),
                                bytes_per_second: Some(liquid_protocol::options::Override::Inherit),
                            }
                        } else {
                            patch
                        };
                        return SelectionAction::Send(Command::PreviewBatchOptions {
                            request_id,
                            id,
                            expected_revision,
                            selection,
                            patch,
                            inherit_directory: self.inherit_directory,
                        });
                    }
                    return SelectionAction::Send(Command::PreviewOptions {
                        request_id,
                        selection,
                        fields,
                    });
                }
                match &self.target {
                    SelectionTarget::Batch {
                        policy, binding, ..
                    } => {
                        let fields = if self.batch_scope.is_none() {
                            Some(if self.inherit_policy {
                                Default::default()
                            } else {
                                binding
                                    .as_ref()
                                    .and_then(|b| b.options.fields.clone())
                                    .unwrap_or_else(|| {
                                        liquid_protocol::options::PolicyOverrides::from_policy(
                                            policy,
                                        )
                                    })
                            })
                        } else {
                            None
                        };
                        let patch = if self.batch_scope.is_some() {
                            Some(if self.inherit_policy {
                                liquid_protocol::options::PolicyPatch {
                                    mode: Some(liquid_protocol::options::Override::Inherit),
                                    max_streams: Some(liquid_protocol::options::Override::Inherit),
                                    bytes_per_second: Some(
                                        liquid_protocol::options::Override::Inherit,
                                    ),
                                }
                            } else {
                                binding
                                    .as_ref()
                                    .and_then(|b| b.options.patch.clone())
                                    .unwrap_or_default()
                            })
                        } else {
                            None
                        };
                        return SelectionAction::Batch {
                            binding: Some(BatchQueue {
                                resolved: self
                                    .preview
                                    .as_ref()
                                    .map(|p| Box::new(p.resolved.clone())),
                                options: liquid_protocol::batch::BatchQueueOptions {
                                    fields,
                                    patch,
                                    configuration_stamp: self
                                        .preview
                                        .as_ref()
                                        .map(|p| p.resolved.stamp.clone()),
                                    selection,
                                    priority: self.priority,
                                    policy_override: None,
                                },
                                name: choice.queue.config.name.clone(),
                                inherit_directory: self.inherit_directory,
                            }),
                            apply: true,
                        };
                    }
                    SelectionTarget::Add(original) => {
                        let mut form = original.clone();
                        let queue = AddQueue {
                            resolved: self.preview.as_ref().map(|p| Box::new(p.resolved.clone())),
                            fields: if self.inherit_policy {
                                Default::default()
                            } else {
                                form.queue
                                    .as_ref()
                                    .map(|q| q.fields.clone())
                                    .filter(|v| !v.is_empty())
                                    .unwrap_or_else(|| {
                                        liquid_protocol::options::PolicyOverrides::from_policy(
                                            &form.policy,
                                        )
                                    })
                            },
                            stamp: self.preview.as_ref().map(|p| p.resolved.stamp.clone()),
                            selection,
                            name: choice.queue.config.name.clone(),
                            priority: self.priority,
                            inherit_policy: self.inherit_policy,
                            inherit_directory: self.inherit_directory,
                        };
                        if form.queue.as_ref() != Some(&queue) {
                            form.idempotency_key = Uuid::new_v4();
                            form.submitted = None;
                        }
                        form.queue = Some(queue);
                        if let Some(preview) = &self.preview {
                            form.policy = preview.resolved.policy.clone();
                        }
                        form.defaults_pending = false;
                        return SelectionAction::Add(form);
                    }
                    SelectionTarget::Job { id, revision, .. } => {
                        self.pending = Some(());
                        return SelectionAction::Send(Command::SetJobQueue {
                            id: *id,
                            expected_revision: Some(*revision),
                            selection,
                            priority: self.priority,
                            inherit_policy: false,
                        });
                    }
                }
            }
            _ => {}
        }
        SelectionAction::None
    }
    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        language: Language,
        theme: Theme,
        ascii: bool,
    ) {
        if let Some(scroll) = self.diagnostic_scroll {
            draw_diagnostic(
                frame,
                area,
                self.error.as_ref(),
                scroll,
                language,
                theme,
                ascii,
            );
            return;
        }
        let clean = |v: &str| present(v, ascii);
        let choice = self.choice();
        if self.show_sources
            && let Some(preview) = &self.preview
        {
            let mut lines =
                liquid_i18n::resolved_lines(crate::downloads::locale(language), &preview.resolved);
            if let Some(choice) = choice {
                lines.push(liquid_i18n::queue_aggregate_line(
                    crate::downloads::locale(language),
                    choice.queue.config.aggregate_bytes_per_second,
                ));
            }
            lines.push(tr(language, "queues-tui-up-down-scroll-esc-back"));
            let lines = lines
                .into_iter()
                .map(|v| Line::from(clean(&v)))
                .collect::<Vec<_>>();
            let max = configuration::scroll_limit(&lines, area.width, area.height);
            let p = Paragraph::new(lines).wrap(Wrap { trim: true });
            frame.render_widget(p.scroll((self.source_scroll.min(max), 0)), area);
            return;
        }
        let mut values = vec![
            format!(
                "{}: {}",
                tr(language, "queues-tui-queue"),
                choice
                    .map(|s| {
                        let mut row = format!(
                            "{} r{}",
                            clean(&viewed(&s.queue.config.name)),
                            s.queue.revision
                        );
                        if let Some(cap) = s.queue.config.aggregate_bytes_per_second {
                            row.push_str(" · ");
                            row.push_str(&liquid_i18n::queue_aggregate_line(
                                crate::downloads::locale(language),
                                Some(cap),
                            ));
                        }
                        row
                    })
                    .unwrap_or_else(|| tr(language, "queues-tui-unavailable"))
            ),
            format!(
                "{}: {}",
                tr(language, "queues-tui-priority"),
                liquid_i18n::priority(crate::downloads::locale(language), self.priority)
            ),
            format!(
                "{}: {}",
                tr(language, "queues-tui-policy"),
                if self.inherit_policy {
                    tr(language, "queues-tui-inherit-queue-values")
                } else if self.has_directory_choice() {
                    tr(language, "queues-tui-use-form-policy")
                } else {
                    tr(language, "queues-tui-keep-applied-policy")
                }
            ),
            if let SelectionTarget::Batch { review: true, .. } = &self.target {
                format!(
                    "{}: {}",
                    tr(language, "queues-tui-directories"),
                    if self.inherit_directory {
                        tr(language, "queues-tui-replace-all-pending-directories")
                    } else {
                        tr(language, "queues-tui-keep-every-pending-destination")
                    }
                )
            } else if self.has_directory_choice() {
                format!(
                    "{}: {}",
                    tr(language, "queues-tui-destination"),
                    if self.inherit_directory {
                        tr(language, "queues-tui-field-name-in-inherited-directory")
                    } else {
                        tr(language, "queues-tui-explicit-form-path")
                    }
                )
            } else {
                tr(language, "queues-tui-destination-and-file-are-preserved")
            },
            if self.preview.is_some() {
                tr(language, "queues-tui-accept-preview")
            } else if matches!(self.target, SelectionTarget::Job { .. }) {
                tr(language, "queues-tui-apply")
            } else {
                tr(language, "queues-tui-preview")
            },
            tr(language, "queues-tui-refresh-revisions-keep-options"),
        ];
        if self.has_reset() {
            values.push(tr(language, "queues-tui-explicit-general-no-inheritance"));
        }
        let [context, list, details, message] = Layout::vertical([
            Constraint::Length(
                (if matches!(self.target, SelectionTarget::Job { .. }) {
                    2
                } else {
                    1
                }) + u16::from(!self.observation_current),
            ),
            Constraint::Min(3),
            Constraint::Length(2),
            Constraint::Length(if self.error.is_some() { 2 } else { 1 }),
        ])
        .areas(area);
        let title = match &self.target {
            SelectionTarget::Batch { review, .. } => {
                if *review {
                    tr(language, "queues-tui-pending-options-confirm-afterward")
                } else {
                    tr(
                        language,
                        "queues-tui-local-capture-choosing-queue-does-not-create",
                    )
                }
            }
            SelectionTarget::Add(_) => tr(
                language,
                "queues-tui-new-download-choosing-queue-does-not-add",
            ),
            SelectionTarget::Job {
                id, revision, name, ..
            } => format!("{}\n{id} r{revision}", clean(name)),
        };
        let title = if self.observation_current {
            title
        } else {
            format!(
                "{}\n{title}",
                tr(
                    language,
                    if self.choices.is_empty() {
                        "queues-tui-catalog-unavailable"
                    } else {
                        "queues-tui-catalog-last-known"
                    }
                )
            )
        };
        frame.render_widget(Paragraph::new(clean(&title)).style(theme.muted), context);
        let height = list.height as usize;
        let start = self.focus.saturating_sub(height.saturating_sub(1));
        frame.render_widget(
            Paragraph::new(
                values
                    .iter()
                    .enumerate()
                    .skip(start)
                    .take(height)
                    .map(|(i, value)| {
                        Line::styled(
                            clean(&format!(
                                "{} {value}",
                                if i == self.focus { ">" } else { " " }
                            )),
                            if i == self.focus {
                                theme.selected
                            } else {
                                theme.base
                            },
                        )
                    })
                    .collect::<Vec<_>>(),
            ),
            list,
        );
        let detail = if self.preview.is_none()
            && !matches!(self.target, SelectionTarget::Job { .. })
        {
            tr(
                language,
                "queues-tui-preview-to-see-resolved-values-and-sources",
            )
        } else {
            self.preview_policy()
                .map(|(policy, origin)| {
                    let source = match origin {
                        liquid_protocol::queues::OptionOrigin::Explicit => {
                            tr(language, "queues-tui-custom")
                        }
                        liquid_protocol::queues::OptionOrigin::Global => {
                            tr(language, "queues-tui-global")
                        }
                        liquid_protocol::queues::OptionOrigin::Queue { revision, .. } => {
                            format!("{} r{revision}", tr(language, "queues-tui-queue"))
                        }
                        origin => crate::queues::origin_text(origin, language),
                    };
                    let destination = match &self.target {
                        SelectionTarget::Batch { review: true, .. } if !self.inherit_directory => {
                            tr(language, "queues-tui-every-pending-destination-is-kept")
                        }
                        SelectionTarget::Batch { directory, .. } if !self.inherit_directory => {
                            clean(&directory.to_string_lossy())
                        }
                        SelectionTarget::Add(form) if !self.inherit_directory => {
                            clean(&form.destination.value)
                        }
                        SelectionTarget::Job { destination, .. } => {
                            clean(&destination.to_string_lossy())
                        }
                        _ => self
                            .preview
                            .as_ref()
                            .and_then(|p| p.resolved.directory.as_ref())
                            .or_else(|| {
                                choice
                                    .and_then(|s| s.resolved.as_ref())
                                    .and_then(|r| r.directory.as_ref())
                            })
                            .map(|p| clean(&p.to_string_lossy()))
                            .unwrap_or_else(|| tr(language, "queues-tui-no-inheritable-directory")),
                    };
                    format!(
                        "{} | {} / {} | {}\n{}",
                        source,
                        crate::mode_text(policy.mode, language),
                        policy.max_streams,
                        crate::rate_text(policy.bytes_per_second, language),
                        destination
                    )
                })
                .unwrap_or_default()
        };
        frame.render_widget(Paragraph::new(clean(&detail)).style(theme.muted), details);
        frame.render_widget(
            Paragraph::new(clean(
                &self
                    .error
                    .as_ref()
                    .map(|error| {
                        format!(
                            "{}\n{}",
                            tr(language, "queues-tui-diagnostic-open"),
                            error.present(language, ascii)
                        )
                    })
                    .unwrap_or_else(|| {
                        if self.pending.is_some()
                            || self.preview_pending.is_some()
                            || self.refresh_after.is_some()
                        {
                            tr(language, "queues-tui-waiting-for-confirmation")
                        } else if self.preview.is_some() {
                            tr(language, "queues-tui-enter-accept-v-sources-per-field")
                        } else if matches!(self.target, SelectionTarget::Job { .. }) {
                            tr(language, "queues-tui-esc-then-o-preview-apply-reset")
                        } else {
                            tr(
                                language,
                                "queues-tui-arrows-space-changes-tab-selects-action",
                            )
                        }
                    }),
            ))
            .style(if self.error.is_some() {
                theme.error
            } else {
                theme.muted
            })
            .wrap(Wrap { trim: true }),
            message,
        );
    }
    pub fn options(form: &AddForm, path: std::path::PathBuf) -> Option<QueueAddOptions> {
        form.queue.as_ref().map(|queue| QueueAddOptions {
            fields: Some(if queue.inherit_policy {
                Default::default()
            } else {
                queue.fields.clone()
            }),
            configuration_stamp: queue.stamp.clone(),
            selection: queue.selection,
            priority: queue.priority,
            destination: if queue.inherit_directory {
                QueueDestination::Inherited {
                    name: form.destination.value.trim().into(),
                }
            } else {
                QueueDestination::Explicit { path }
            },
            policy_override: None,
        })
    }
    fn preview_policy(&self) -> Option<(&TransferPolicy, liquid_protocol::queues::OptionOrigin)> {
        if let Some(preview) = &self.preview {
            return Some((&preview.resolved.policy, preview.resolved.origins.summary()));
        }
        if self.inherit_policy {
            self.choice()
                .map(|s| (&s.effective_policy, s.policy_origin))
        } else {
            Some(match &self.target {
                SelectionTarget::Batch { policy, .. } => {
                    (policy, liquid_protocol::queues::OptionOrigin::Explicit)
                }
                SelectionTarget::Add(form) => (
                    &form.policy,
                    liquid_protocol::queues::OptionOrigin::Explicit,
                ),
                SelectionTarget::Job {
                    policy,
                    policy_origin,
                    ..
                } => (policy, *policy_origin),
            })
        }
    }
}

#[cfg(test)]
pub(super) fn test_preview(
    command: &Command,
    snapshot: &Snapshot,
    completed_command: u64,
) -> liquid_protocol::client::OptionsOutcome {
    let (request_id, selection, batch_id, batch_revision) = match command {
        Command::PreviewOptions {
            request_id,
            selection,
            ..
        } => (*request_id, *selection, None, None),
        Command::PreviewBatchOptions {
            request_id,
            selection,
            id,
            expected_revision,
            ..
        } => (*request_id, *selection, Some(*id), Some(*expected_revision)),
        _ => panic!("preview command"),
    };
    let summary = snapshot
        .queues
        .iter()
        .find(|s| s.queue.id == selection.queue_id)
        .unwrap();
    liquid_protocol::client::OptionsOutcome {
        request_id,
        completed_command,
        result: Ok(liquid_protocol::options::OptionsPreview {
            request_id,
            job_id: None,
            job_revision: None,
            batch_id,
            batch_revision,
            destination: None,
            resolved: liquid_protocol::options::ResolvedOptions {
                policy: summary.effective_policy.clone(),
                origins: liquid_protocol::options::PolicyOrigins::uniform(summary.policy_origin),
                directory: summary.queue.config.directory.clone(),
                directory_origin: summary.policy_origin,
                stamp: liquid_protocol::options::ConfigurationStamp {
                    global_revision: snapshot.transfer_defaults.revision,
                    queue: selection,
                    profile: None,
                },
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ascii_boundary_preserves_shared_origin_and_rate_words_without_bidi_artifacts() {
        let origin = crate::queues::origin_text(
            liquid_protocol::queues::OptionOrigin::GlobalRevision { revision: 3 },
            Language::En,
        );
        let rate = crate::rate_text(Some(1_048_576), Language::En);
        let presentation = format!("{origin}\n{rate} / Vídeos");
        let rendered = text(Language::En, true, &presentation);
        assert!(rendered.contains("Global r3"), "{rendered}");
        assert!(rendered.contains("1048576 B/s"), "{rendered}");
        assert!(rendered.ends_with("V?deos"));
        assert_eq!(rendered.matches('?').count(), 1);
        assert!(rendered.is_ascii());
        assert!(
            !rendered.contains('\n'),
            "existing single-line sanitizing is retained"
        );
        assert_eq!(
            text(Language::Es, false, &presentation),
            present(&safe_text(&presentation), false)
        );
        assert!(
            presentation.ends_with("Vídeos"),
            "the input value remains exact"
        );
    }
    use super::*;
    use crossterm::event::KeyEvent;
    use liquid_protocol::TransferMode;
    use ratatui::{
        Terminal,
        backend::{Backend, TestBackend},
    };

    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }
    #[test]
    fn settings_leave_queue_editor_text_and_action_focus_intact() {
        let state = snapshot();
        let mut app = super::super::App::new(Language::En, true, true);
        app.mode = super::super::Mode::Queues;
        app.handle(key(KeyCode::Char('n')), &state);
        app.handle(Event::Paste("kept".into()), &state);
        app.handle(key(KeyCode::Char(',')), &state);
        assert!(matches!(app.mode, super::super::Mode::Queues));
        let Page::Edit(form) = &mut app.queues.page else {
            panic!("queue")
        };
        assert_eq!(form.fields[0].value, "kept,");
        form.focus = Form::SAVE;
        let original = form.config().unwrap();
        app.handle(key(KeyCode::Char(',')), &state);
        assert!(matches!(app.mode, super::super::Mode::SettingsHome));
        app.handle(key(KeyCode::Esc), &state);
        assert!(matches!(app.mode, super::super::Mode::Queues));
        let Page::Edit(form) = &app.queues.page else {
            panic!("queue restored")
        };
        assert_eq!(form.focus, Form::SAVE);
        assert_eq!(form.config().unwrap(), original);
    }
    fn summary() -> QueueSummary {
        let mut queue = Queue::general();
        queue.id = Uuid::new_v4();
        queue.revision = 7;
        queue.config.name = "Vídeos".into();
        queue.config.directory = Some(std::env::temp_dir());
        QueueSummary {
            resolved: None,
            effective_policy: TransferPolicy {
                mode: TransferMode::Sequential,
                max_streams: 1,
                bytes_per_second: Some(1024),
            },
            policy_origin: liquid_protocol::queues::OptionOrigin::Global,
            queue,
            active: 0,
            waiting: 0,
            held: 0,
        }
    }
    fn snapshot() -> Snapshot {
        let value = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            queues: {
                let mut general = summary();
                general.queue = Queue::general();
                vec![summary(), general]
            },
            ..Snapshot::default()
        };
        assert!(liquid_protocol::queues::configuration_snapshot_valid(
            &value
        ));
        value
    }

    #[test]
    fn queue_rate_field_is_reachable_and_rebases_only_when_untouched() {
        let mut state = snapshot();
        state.queues[0].queue.config.aggregate_bytes_per_second = Some(123);
        let mut screen = Screen::default();
        screen.observe_queues(&state, true);
        screen.handle(key(KeyCode::Enter), &state, 0, Language::En);
        for _ in 0..Form::RATE {
            screen.handle(key(KeyCode::Tab), &state, 0, Language::En);
        }
        let Page::Edit(f) = &screen.page else {
            panic!("edit")
        };
        assert_eq!(
            (f.focus, f.fields[Form::RATE].value.as_str()),
            (Form::RATE, "123")
        );
        for language in [Language::Es, Language::En] {
            let mut t = Terminal::new(TestBackend::new(40, 14)).unwrap();
            t.draw(|frame| {
                screen.draw(
                    frame,
                    frame.area(),
                    &state,
                    language,
                    Theme::detect(true),
                    false,
                )
            })
            .unwrap();
            let out: String = t
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(
                out.contains("123")
                    && out.contains(if language == Language::Es {
                        "cola"
                    } else {
                        "Queue cap"
                    }),
                "{out}"
            );
        }
        let refresh = |screen: &mut Screen, state: &Snapshot| {
            screen.observe_queues(state, true);
            let Page::Edit(form) = &mut screen.page else {
                panic!("draft")
            };
            form.focus = Form::REFRESH;
            assert!(matches!(
                screen.handle(key(KeyCode::Enter), state, 0, Language::En),
                Action::None
            ));
        };
        state.queues[0].queue.revision += 1;
        state.queues[0].queue.config.aggregate_bytes_per_second = Some(456);
        refresh(&mut screen, &state);
        let Page::Edit(f) = &mut screen.page else {
            panic!("draft")
        };
        assert_eq!(f.fields[Form::RATE].value, "456");
        f.fields[0] = field("renamed".into());
        assert_eq!(f.config().unwrap().aggregate_bytes_per_second, Some(456));
        f.fields[Form::RATE] = field("bad".into());
        f.focus = Form::SAVE;
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &state, 0, Language::En),
            Action::None
        ));
        assert!(screen.pending.is_none());
        let Page::Edit(f) = &mut screen.page else {
            panic!("draft")
        };
        f.fields[Form::RATE] = field("0".into());
        let policy = f.config().unwrap().overrides.policy;
        state.queues[0].queue.revision += 1;
        state.queues[0].queue.config.aggregate_bytes_per_second = Some(789);
        refresh(&mut screen, &state);
        let Page::Edit(f) = &mut screen.page else {
            panic!("draft")
        };
        assert_eq!(f.fields[Form::RATE].value, "0");
        f.focus = Form::SAVE;
        let Action::Send(Command::PatchQueue {
            config,
            expected_revision,
            ..
        }) = screen.handle(key(KeyCode::Enter), &state, 0, Language::En)
        else {
            panic!("patch")
        };
        assert_eq!(expected_revision, state.queues[0].queue.revision);
        assert_eq!(config.aggregate_bytes_per_second, None);
        assert_eq!(config.overrides.policy, policy);
        assert_eq!(config.name, "renamed");
    }

    #[test]
    fn queue_create_reconciles_only_its_intention_and_preserves_failed_fields() {
        let snapshot = snapshot();
        let mut screen = Screen::default();
        screen.observe_queues(&snapshot, true);
        screen.handle(key(KeyCode::Char('n')), &snapshot, 4, Language::En);
        let Page::Edit(form) = &mut screen.page else {
            panic!("new queue editor")
        };
        form.fields[0] = field("Mi cola".into());
        form.focus = Form::SAVE;
        let Action::Send(Command::CreateQueue {
            idempotency_key: key_id,
            config,
        }) = screen.handle(key(KeyCode::Enter), &snapshot, 4, Language::En)
        else {
            panic!("create command")
        };
        assert_eq!(config.name, "Mi cola");
        assert!(config.policy.is_none());
        screen.reconcile(Some(&QueueOutcome {
            operation: QueueOperation::Create {
                key: Uuid::new_v4(),
            },
            completed_command: 5,
            result: Ok(Some(summary().queue)),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&QueueOutcome {
            operation: QueueOperation::Create { key: key_id },
            completed_command: 4,
            result: Ok(Some(summary().queue)),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&QueueOutcome {
            operation: QueueOperation::Create { key: key_id },
            completed_command: 5,
            result: Err(ControlFailure::transport("ambiguous IPC")),
        }));
        let Page::Edit(form) = &screen.page else {
            panic!("draft retained")
        };
        assert_eq!(form.fields[0].value, "Mi cola");
        let Action::Send(Command::CreateQueue {
            idempotency_key: retry,
            ..
        }) = screen.handle(key(KeyCode::Enter), &snapshot, 5, Language::En)
        else {
            panic!("retry")
        };
        assert_eq!(retry, key_id);
        screen.reconcile(Some(&QueueOutcome {
            operation: QueueOperation::Create { key: key_id },
            completed_command: 6,
            result: Ok(Some(summary().queue)),
        }));
        assert!(matches!(screen.page, Page::List));
        screen.handle(key(KeyCode::Char('n')), &snapshot, 6, Language::En);
        let Page::Edit(form) = &mut screen.page else {
            panic!("new")
        };
        form.fields[0] = field("Mi cola".into());
        form.focus = Form::SAVE;
        let Action::Send(Command::CreateQueue {
            idempotency_key: new_key,
            ..
        }) = screen.handle(key(KeyCode::Enter), &snapshot, 6, Language::En)
        else {
            panic!("new intention")
        };
        assert_ne!(new_key, key_id);
    }

    #[test]
    fn queue_revision_refresh_is_explicit_and_keeps_visible_overrides() {
        let mut snapshot = snapshot();
        let mut screen = Screen::default();
        screen.observe_queues(&snapshot, true);
        screen.handle(key(KeyCode::Enter), &snapshot, 0, Language::En);
        let Page::Edit(form) = &mut screen.page else {
            panic!("edit")
        };
        form.fields[0] = field("Changed locally".into());
        form.fields[4] = field("custom".into());
        form.fields[5] = field("manual".into());
        form.fields[6] = field("4".into());
        form.focus = Form::SAVE;
        snapshot.queues[0].queue.revision = 8;
        let Action::Send(Command::PatchQueue {
            expected_revision,
            config,
            id,
        }) = screen.handle(key(KeyCode::Enter), &snapshot, 0, Language::En)
        else {
            panic!("patch")
        };
        assert_eq!(expected_revision, 7);
        assert_eq!(
            config.overrides.policy.max_streams,
            liquid_protocol::options::Override::Set(4)
        );
        screen.reconcile(Some(&QueueOutcome {
            operation: QueueOperation::Patch { id, revision: 7 },
            completed_command: 1,
            result: Err(ControlFailure::from_problem(
                liquid_protocol::Problem::new(
                    "revision_conflict",
                    "revision conflict",
                    "Refresh explicitly",
                ),
                false,
            )),
        }));
        let Page::Edit(form) = &mut screen.page else {
            panic!("draft retained")
        };
        assert_eq!(form.fields[0].value, "Changed locally");
        form.focus = Form::REFRESH;
        screen.observe_queues(&snapshot, true);
        screen.handle(key(KeyCode::Enter), &snapshot, 1, Language::En);
        let Page::Edit(form) = &mut screen.page else {
            panic!("editor")
        };
        assert_eq!(form.revision, 8);
        assert_eq!(form.fields[0].value, "Changed locally");
        form.focus = Form::SAVE;
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &snapshot, 1, Language::En),
            Action::Send(Command::PatchQueue {
                expected_revision: 8,
                ..
            })
        ));
    }

    #[test]
    fn choosing_queue_only_prepares_add_and_uses_captured_revision_and_explicit_inheritance() {
        let mut snapshot = snapshot();
        let form = AddForm {
            destination: field("archivo.bin".into()),
            ..AddForm::default()
        };
        let mut selector = Selector::add(&form, &snapshot, true);
        selector.inherit_directory = true;
        selector.focus = 4;
        snapshot.queues[0].queue.revision = 8;
        let SelectionAction::Send(preview) = selector.handle(key(KeyCode::Enter), &snapshot, 0)
        else {
            panic!("daemon preview before local preparation")
        };
        assert!(matches!(
            preview,
            Command::PreviewOptions {
                selection: QueueSelection {
                    expected_revision: 7,
                    ..
                },
                ..
            }
        ));
        selector.reconcile_options(Some(&test_preview(&preview, &snapshot, 1)));
        let SelectionAction::Add(prepared) = selector.handle(key(KeyCode::Enter), &snapshot, 0)
        else {
            panic!("local preparation")
        };
        let options =
            Selector::options(&prepared, std::env::temp_dir().join("unused.bin")).unwrap();
        assert_eq!(options.selection.expected_revision, 7);
        assert!(options.policy_override.is_none());
        assert!(
            matches!(options.destination,QueueDestination::Inherited{name}if name=="archivo.bin")
        );
        assert!(form.queue.is_none());
        assert_eq!(form.destination.value, "archivo.bin");
    }

    #[test]
    fn queue_forms_scroll_unicode_cursor_without_changing_the_private_path() {
        let snapshot = snapshot();
        let mut screen = Screen::default();
        screen.observe_queues(&snapshot, true);
        screen.handle(key(KeyCode::Char('n')), &snapshot, 0, Language::En);
        let Page::Edit(form) = &mut screen.page else {
            panic!("editor")
        };
        let path = format!("{}末尾", "carpeta/larga/".repeat(25));
        form.fields[3] = field(path.clone());
        form.focus = 3;
        let mut terminal = Terminal::new(TestBackend::new(40, 11)).unwrap();
        terminal
            .draw(|frame| {
                screen.draw(
                    frame,
                    frame.area(),
                    &snapshot,
                    Language::En,
                    Theme::detect(true),
                    true,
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
        assert!(rendered.is_ascii());
        assert!(rendered.contains("??"));
        let Page::Edit(form) = &screen.page else {
            panic!("editor")
        };
        assert_eq!(form.fields[3].value, path);
        let cursor = terminal.backend_mut().get_cursor_position().unwrap();
        assert!(cursor.x < 40 && cursor.y < 11);
    }

    #[test]
    fn selector_preview_retains_typed_failure_through_language_change_and_ignores_foreign_ack() {
        use liquid_protocol::{client::OptionsOutcome, controls::ControlFailure};
        let snapshot = snapshot();
        let mut form = AddForm::default();
        form.url.insert("https://example.test/caf\u{e9}");
        form.destination.insert("draft-caf\u{e9}.bin");
        let mut selector = Selector::add(&form, &snapshot, true);
        selector.priority = Priority::High;
        selector.inherit_policy = false;
        selector.focus = 4;
        let SelectionAction::Send(Command::PreviewOptions { request_id, .. }) =
            selector.handle(key(KeyCode::Enter), &snapshot, 10)
        else {
            panic!("preview carries its own request and completion scope")
        };
        let mut problem = liquid_protocol::Problem::new(
            "configuration_conflict",
            "Technical preview diagnostic",
            "Review this same draft",
        );
        problem.abbreviated = true;
        let failure = ControlFailure::from_problem(problem.clone(), false);
        for (request, sequence) in [(Uuid::new_v4(), 11), (request_id, 10)] {
            selector.reconcile_options(Some(&OptionsOutcome {
                request_id: request,
                completed_command: sequence,
                result: Err(failure.clone()),
            }));
            assert!(selector.preview_pending.is_some());
            assert!(selector.error.is_none());
        }
        selector.reconcile_options(Some(&OptionsOutcome {
            request_id,
            completed_command: 11,
            result: Err(failure),
        }));
        assert!(selector.preview_pending.is_none());
        assert!(selector.preview.is_none());
        let Some(PreviewError::Configuration(stored)) = &selector.error else {
            panic!("keep full Problem until rendering")
        };
        assert_eq!(stored.problem.as_ref(), Some(&problem));
        let mut rendered_locales = Vec::new();
        selector.handle(key(KeyCode::Char('v')), &snapshot, 11);
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
            terminal
                .draw(|frame| {
                    selector.draw(frame, frame.area(), language, Theme::detect(true), ascii)
                })
                .unwrap();
            let rendered: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            assert!(rendered.contains("configuration_conflict"));
            assert!(!rendered.contains("[configuration-"));
            if ascii {
                assert!(rendered.is_ascii());
            }
            rendered_locales.push(rendered);
        }
        assert_ne!(rendered_locales[0], rendered_locales[1]);
        assert_eq!(selector.priority, Priority::High);
        assert!(!selector.inherit_policy);
        let SelectionTarget::Add(kept) = &selector.target else {
            panic!("same Add draft")
        };
        assert_eq!(kept.url.value, form.url.value);
        assert_eq!(kept.destination.value, form.destination.value);
        selector.failed_send("configuration_conflict is a local technical diagnostic".into());
        assert!(matches!(&selector.error, Some(PreviewError::Technical(_))));
        assert_eq!(
            selector.error.as_deref(),
            Some("configuration_conflict is a local technical diagnostic")
        );
    }

    #[test]
    fn selector_preview_shows_the_chosen_policy_source_without_recomputing_inheritance() {
        let snapshot = snapshot();
        let form = AddForm {
            policy: TransferPolicy {
                mode: TransferMode::Manual,
                max_streams: 4,
                bytes_per_second: Some(4096),
            },
            ..AddForm::default()
        };
        let mut selector = Selector::add(&form, &snapshot, true);
        selector.inherit_policy = false;
        let (policy, origin) = selector.preview_policy().unwrap();
        assert_eq!(policy, &form.policy);
        assert_eq!(origin, liquid_protocol::queues::OptionOrigin::Explicit);
        selector.inherit_policy = true;
        let (policy, origin) = selector.preview_policy().unwrap();
        assert_eq!(policy, &snapshot.queues[0].effective_policy);
        assert_eq!(origin, snapshot.queues[0].policy_origin);
    }
    #[test]
    fn cold_assignment_refresh_keeps_choice_and_priority_until_exact_inspection_and_handles_retirement()
     {
        use liquid_protocol::{
            JobState, client::InspectionOutcome, inspection::InspectionRecord,
            library::RetiredRecord,
        };
        let mut state = snapshot();
        let mut job = super::super::tests::job("cold.bin", JobState::Completed);
        job.placement.queue_id = state.queues[0].queue.id;
        let mut selector = Selector::job(&job, &state, true);
        selector.priority = Priority::High;
        selector.inherit_directory = true;
        selector.error = Some("revision_conflict".into());
        let chosen = selector.choices[selector.index].queue.id;
        let mut changed = job.clone();
        changed.revision += 1;
        changed.policy.max_streams = 5;
        state.queues[0].queue.revision += 1;
        selector.focus = 5;
        assert!(
            matches!(selector.handle(key(KeyCode::Enter), &state, 10), SelectionAction::Send(Command::Inspect { id }) if id == job.id)
        );
        assert_eq!(selector.choices[selector.index].queue.revision, 7);
        assert_eq!(selector.error.as_deref(), Some("revision_conflict"));
        for (id, sequence) in [(Uuid::new_v4(), 11), (job.id, 10), (job.id, 12)] {
            selector.reconcile_inspection(
                Some(&InspectionOutcome {
                    id,
                    completed_command: sequence,
                    result: Ok(InspectionRecord::Job(Box::new(changed.clone()))),
                }),
                &state,
            );
            assert!(selector.refresh_after.is_some());
            assert_eq!(selector.error.as_deref(), Some("revision_conflict"));
        }
        selector.observe_queues(&state, true);
        selector.reconcile_inspection(
            Some(&InspectionOutcome {
                id: job.id,
                completed_command: 11,
                result: Ok(InspectionRecord::Job(Box::new(changed.clone()))),
            }),
            &state,
        );
        assert!(state.jobs.is_empty());
        assert_eq!(selector.choices[selector.index].queue.id, chosen);
        assert_eq!(selector.choices[selector.index].queue.revision, 8);
        assert_eq!(selector.priority, Priority::High);
        assert!(selector.inherit_directory);
        assert!(!selector.inherit_policy);
        assert!(
            matches!(&selector.target, SelectionTarget::Job { revision, policy, .. } if *revision == changed.revision && policy.max_streams == 5)
        );
        let mut terminal = Terminal::new(TestBackend::new(40, 14)).unwrap();
        terminal
            .draw(|f| selector.draw(f, f.area(), Language::En, Theme::detect(true), true))
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(rendered.contains(&format!("{} r{}", job.id, changed.revision)));
        selector.focus = 5;
        selector.handle(key(KeyCode::Enter), &state, 11);
        assert!(selector.refresh_failed("read failed".into()));
        assert!(!selector.refresh_failed("unowned".into()));
        selector.handle(key(KeyCode::Enter), &state, 12);
        selector.refresh_after.as_mut().unwrap().1 =
            std::time::Instant::now() - std::time::Duration::from_secs(31);
        selector.reconcile_inspection(None, &state);
        assert!(selector.refresh_after.is_none());
        assert!(
            selector
                .error
                .as_ref()
                .unwrap()
                .present(Language::En, true)
                .contains("timed out")
        );
        state.queues.clear();
        selector.handle(key(KeyCode::Enter), &state, 13);
        selector.reconcile_inspection(
            Some(&InspectionOutcome {
                id: job.id,
                completed_command: 14,
                result: Ok(InspectionRecord::Job(Box::new(changed.clone()))),
            }),
            &state,
        );
        assert_eq!(
            selector.choices[selector.index].queue.id, chosen,
            "missing queue never silently selects another UUID"
        );
        selector.handle(key(KeyCode::Enter), &state, 14);
        selector.reconcile_inspection(
            Some(&InspectionOutcome {
                id: job.id,
                completed_command: 15,
                result: Ok(InspectionRecord::Retired(RetiredRecord {
                    id: job.id,
                    previous_revision: changed.revision,
                    revision: changed.revision + 1,
                    sequence: 6,
                })),
            }),
            &state,
        );
        selector.focus = 4;
        assert!(matches!(
            selector.handle(key(KeyCode::Enter), &state, 15),
            SelectionAction::None
        ));
        assert!(selector.pending.is_none());
        assert_eq!(selector.priority, Priority::High);
        assert_eq!(selector.choices[selector.index].queue.id, chosen);
    }
    #[test]
    fn moving_jobs_keeps_policy_and_directs_reset_to_the_previewed_field_editor() {
        use liquid_protocol::JobState;
        let mut snapshot = snapshot();
        let profile_id = Uuid::new_v4();
        snapshot
            .transfer_profiles
            .push(liquid_protocol::options::TransferProfileSummary {
                profile: liquid_protocol::options::TransferProfile {
                    id: profile_id,
                    revision: 1,
                    config: liquid_protocol::options::TransferProfileConfig {
                        name: "Recipe".into(),
                        overrides: Default::default(),
                    },
                },
                policy: TransferPolicy::default(),
                origins: liquid_protocol::options::PolicyOrigins::uniform(
                    liquid_protocol::queues::OptionOrigin::Global,
                ),
                directory: None,
                directory_origin: liquid_protocol::queues::OptionOrigin::Global,
            });
        snapshot.queues[0].queue.config.profile = Some(profile_id);
        snapshot.queues[0]
            .queue
            .config
            .overrides
            .policy
            .bytes_per_second = liquid_protocol::options::Override::Set(None);
        for state in [JobState::Held, JobState::Paused, JobState::Completed] {
            let job = super::super::tests::job("kept.bin", state);
            let original = serde_json::to_value(&job).unwrap();
            let mut selector = Selector::job(&job, &snapshot, true);
            selector.focus = 2;
            for code in [KeyCode::Left, KeyCode::Right, KeyCode::Char(' ')] {
                assert!(matches!(
                    selector.handle(key(code), &snapshot, 3),
                    SelectionAction::None
                ));
                assert!(!selector.inherit_policy);
            }
            let mut terminal = Terminal::new(TestBackend::new(40, 10)).unwrap();
            terminal
                .draw(|f| selector.draw(f, f.area(), Language::En, Theme::detect(true), true))
                .unwrap();
            let rendered: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            assert!(rendered.contains("Keep applied policy"));
            assert!(rendered.contains("Esc then O"));
            selector.focus = 4;
            let SelectionAction::Send(Command::SetJobQueue {
                id,
                expected_revision,
                inherit_policy,
                ..
            }) = selector.handle(key(KeyCode::Enter), &snapshot, 3)
            else {
                panic!("metadata-only move")
            };
            assert_eq!(id, job.id);
            assert_eq!(expected_revision, Some(job.revision));
            assert!(!inherit_policy);
            assert_eq!(serde_json::to_value(&job).unwrap(), original);
        }
    }
    #[test]
    fn current_queue_observation_never_rebases_staged_selection_or_adopts_invalid_lists() {
        let state = snapshot();
        let mut screen = Screen::default();
        assert!(matches!(
            screen.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL)),
                &state,
                0,
                Language::Es
            ),
            Action::None
        ));
        assert!(
            screen.configuration.is_none(),
            "no invented defaults before a valid observation"
        );
        screen.observe_queues(&state, false);
        assert!(screen.observed.is_none());
        screen.observe_queues(&state, true);
        screen.handle(key(KeyCode::Enter), &state, 0, Language::Es);
        let Page::Edit(form) = &mut screen.page else {
            panic!("captured edit")
        };
        form.focus = Form::REFRESH;
        let revision = form.revision;
        let mut peer = state.clone();
        peer.queues[0].queue.revision += 1;
        screen.observe_queues(&peer, false);
        screen.handle(key(KeyCode::Enter), &peer, 0, Language::Es);
        assert!(matches!(&screen.page,Page::Edit(form) if form.revision==revision));
        assert!(screen.pending.is_none());
        let mut selector = Selector::add(&AddForm::default(), &state, false);
        assert!(selector.choices.is_empty());
        selector.priority = Priority::High;
        selector.inherit_directory = true;
        selector.observe_queues(&state, false);
        assert!(selector.choices.is_empty());
        selector.observe_queues(&state, true);
        assert!(
            selector.choices.is_empty(),
            "a new observation is not an explicit revision refresh"
        );
        selector.focus = 5;
        assert!(matches!(
            selector.handle(key(KeyCode::Enter), &state, 1),
            SelectionAction::None
        ));
        assert_eq!(
            selector.choice().unwrap().queue.id,
            state.queues[0].queue.id
        );
        let captured = selector.choice().unwrap().queue.selection();
        let mut newer = state.clone();
        newer.queues[0].queue.revision += 1;
        selector.observe_queues(&newer, true);
        assert_eq!(selector.choice().unwrap().queue.selection(), captured);
        let mut invalid = newer.clone();
        invalid
            .queues
            .retain(|queue| queue.queue.id != liquid_protocol::queues::GENERAL_QUEUE_ID);
        selector.observe_queues(&invalid, true);
        selector.handle(key(KeyCode::Enter), &invalid, 2);
        assert_eq!(selector.choice().unwrap().queue.selection(), captured);
        assert_eq!(
            selector.error,
            Some(PreviewError::Local("queues-tui-observation-required"))
        );
        selector.observe_queues(&newer, false);
        selector.handle(key(KeyCode::Enter), &newer, 3);
        assert_eq!(selector.choice().unwrap().queue.selection(), captured);
        selector.observe_queues(&newer, true);
        selector.handle(key(KeyCode::Enter), &newer, 4);
        assert_eq!(
            selector.choice().unwrap().queue.revision,
            captured.expected_revision + 1
        );
        let mut removed = newer.clone();
        removed.queues.remove(0);
        selector.observe_queues(&removed, true);
        selector.handle(key(KeyCode::Enter), &removed, 5);
        assert_eq!(
            selector.choice().unwrap().queue.id,
            captured.queue_id,
            "never silently choose General for a removed UUID"
        );
        assert_eq!(selector.priority, Priority::High);
        assert!(selector.inherit_directory);
        let form = AddForm {
            queue: Some(AddQueue {
                resolved: None,
                fields: Default::default(),
                stamp: None,
                selection: captured,
                name: "captured".into(),
                priority: Priority::High,
                inherit_policy: true,
                inherit_directory: true,
            }),
            ..Default::default()
        };
        let mut unavailable = Selector::add(&form, &removed, true);
        assert!(unavailable.choice().is_none());
        unavailable.focus = 4;
        assert!(matches!(
            unavailable.handle(key(KeyCode::Enter), &removed, 6),
            SelectionAction::None
        ));
        assert!(unavailable.preview_pending.is_none());
        unavailable.focus = 0;
        unavailable.handle(key(KeyCode::Right), &removed, 6);
        assert_eq!(
            unavailable.choice().unwrap().queue.id,
            liquid_protocol::queues::GENERAL_QUEUE_ID,
            "only an explicit choice abandons the missing identity"
        );
    }

    #[test]
    fn queue_refresh_keeps_unicode_draft_and_exact_large_cas_across_languages() {
        let mut state = snapshot();
        state.queues[0].queue.revision = 9_007_199_254_740_993;
        let mut screen = Screen::default();
        screen.observe_queues(&state, true);
        screen.handle(key(KeyCode::Enter), &state, 100, Language::Es);
        let Page::Edit(form) = &mut screen.page else {
            panic!("edit")
        };
        form.fields[0] = field("captura-café-ñ".into());
        form.fields[3] = field("none".into());
        form.fields[4] = field("custom".into());
        form.fields[7] = field("0".into());
        form.focus = Form::SAVE;
        let Action::Send(command) = screen.handle(key(KeyCode::Enter), &state, 100, Language::Es)
        else {
            panic!("patch")
        };
        let wire = serde_json::to_vec(&command).unwrap();
        let Command::PatchQueue {
            id,
            expected_revision,
            config,
        } = command
        else {
            panic!("patch")
        };
        assert_eq!(expected_revision, 9_007_199_254_740_993);
        assert_eq!(
            config.overrides.directory,
            liquid_protocol::options::Override::Set(None)
        );
        assert_eq!(
            config.overrides.policy.bytes_per_second,
            liquid_protocol::options::Override::Set(None)
        );
        let problem = liquid_protocol::Problem::new(
            "revision_conflict",
            &"publicé".repeat(45),
            &"actñ".repeat(80),
        );
        let failure = ControlFailure::from_problem(problem.clone(), false);
        screen.reconcile(Some(&QueueOutcome {
            operation: QueueOperation::Patch {
                id: Uuid::new_v4(),
                revision: expected_revision,
            },
            completed_command: 101,
            result: Err(failure.clone()),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&QueueOutcome {
            operation: QueueOperation::Patch {
                id,
                revision: expected_revision,
            },
            completed_command: 101,
            result: Err(failure),
        }));
        let Some(PreviewError::Configuration(retained)) = &screen.error else {
            panic!("typed")
        };
        assert_eq!(retained.problem.as_ref(), Some(&problem));
        let Page::Edit(form) = &mut screen.page else {
            panic!("draft")
        };
        form.focus = 0;
        screen.handle(key(KeyCode::Char('v')), &state, 101, Language::Es);
        assert!(
            screen.diagnostic_scroll.is_none(),
            "v remains text inside a field"
        );
        let Page::Edit(form) = &mut screen.page else {
            panic!("same draft")
        };
        assert_eq!(form.fields[0].value, "captura-café-ñv");
        form.fields[0].key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
        form.focus = Form::SAVE;
        assert!(matches!(
            screen.handle(key(KeyCode::Char('v')), &state, 101, Language::Es),
            Action::None
        ));
        assert!(screen.diagnostic_scroll.is_some());
        for language in [Language::Es, Language::En] {
            let diagnostic = screen.error.as_ref().unwrap().present(language, false);
            assert!(diagnostic.contains(&problem.message));
            assert!(diagnostic.contains(&problem.action));
            assert!(!diagnostic.contains("[queues-"));
            let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
            terminal
                .draw(|frame| {
                    screen.draw(
                        frame,
                        frame.area(),
                        &state,
                        language,
                        Theme::detect(true),
                        false,
                    )
                })
                .unwrap();
            let Page::Edit(form) = &screen.page else {
                panic!("same draft")
            };
            assert_eq!(form.fields[0].value, "captura-café-ñ");
            assert_eq!(form.revision, expected_revision);
        }
        let mut small = Terminal::new(TestBackend::new(40, 14)).unwrap();
        let mut recovered = false;
        for _ in 0..40 {
            screen.handle(key(KeyCode::Down), &state, 101, Language::En);
            small
                .draw(|frame| {
                    screen.draw(
                        frame,
                        frame.area(),
                        &state,
                        Language::En,
                        Theme::detect(true),
                        false,
                    )
                })
                .unwrap();
            let rendered: String = small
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
            recovered |= rendered.contains("actñactñ");
        }
        assert!(
            recovered,
            "the complete public recovery action is reachable at 40x14"
        );
        assert!(matches!(
            screen.handle(key(KeyCode::Esc), &state, 101, Language::En),
            Action::None
        ));
        assert!(screen.diagnostic_scroll.is_none());
        let mut current = state.clone();
        current.queues[0].queue.revision += 1;
        screen.observe_queues(&current, true);
        let Page::Edit(form) = &mut screen.page else {
            panic!("edit")
        };
        form.focus = Form::REFRESH;
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &current, 101, Language::Es),
            Action::None
        ));
        assert!(screen.pending.is_none(), "Refresh never saves");
        let Page::Edit(form) = &mut screen.page else {
            panic!("kept")
        };
        assert_eq!(form.revision, expected_revision + 1);
        assert_eq!(form.fields[0].value, config.name);
        form.focus = Form::SAVE;
        let Action::Send(refreshed) =
            screen.handle(key(KeyCode::Enter), &current, 101, Language::En)
        else {
            panic!("explicit save")
        };
        let mut original: serde_json::Value = serde_json::from_slice(&wire).unwrap();
        let mut changed = serde_json::to_value(refreshed).unwrap();
        // Isolate the one intended CAS change, keeping all canonical fields exact.
        assert_ne!(original, changed);
        original["expected_revision"] = serde_json::json!(expected_revision + 1);
        assert_eq!(original, changed);
        changed["expected_revision"] = serde_json::json!(expected_revision);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&wire).unwrap(),
            changed
        );
    }

    #[test]
    fn queue_unicode_transitions_strip_isolates_before_layout_and_ascii_keeps_spanish() {
        let mut state = snapshot();
        state.queues[0].queue.config.name = "captura-café-ñ".into();
        state.queues[0].queue.revision = 513;
        let before = serde_json::to_vec(&state).unwrap();
        for (language, ascii) in [
            (Language::Es, false),
            (Language::En, true),
            (Language::Es, true),
        ] {
            for (width, height) in [(120, 30), (40, 14)] {
                let mut screen = Screen::default();
                screen.observe_queues(&state, true);
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                for code in [
                    None,
                    Some(KeyCode::Enter),
                    Some(KeyCode::Esc),
                    Some(KeyCode::Char('x')),
                    Some(KeyCode::Enter),
                    Some(KeyCode::Char('x')),
                ] {
                    if let Some(code) = code {
                        screen.handle(key(code), &state, 1, language);
                    }
                    terminal
                        .draw(|frame| {
                            screen.draw(
                                frame,
                                frame.area(),
                                &state,
                                language,
                                Theme::detect(true),
                                ascii,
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
                    assert!(
                        !rendered
                            .chars()
                            .any(|c| matches!(c, '\u{2066}'..='\u{2069}'))
                    );
                    if ascii {
                        assert!(rendered.is_ascii());
                    }
                    if matches!(screen.page, Page::Remove(_)) {
                        assert!(
                            rendered.contains(if ascii {
                                "captura-caf?-?"
                            } else {
                                "captura-café-ñ"
                            }),
                            "{rendered}"
                        );
                        assert!(rendered.contains("r513"), "{rendered}");
                        assert!(
                            rendered.contains(if language.english() {
                                "Remove configuration"
                            } else {
                                "Retirar sólo"
                            }) || ascii
                                && language == Language::Es
                                && rendered.contains("Retirar s?lo"),
                            "{rendered}"
                        );
                    }
                }
                assert!(screen.pending.is_none(), "Enter always backs out of remove");
                let mut selector = Selector::add(&AddForm::default(), &state, true);
                selector.focus = 4;
                let SelectionAction::Send(preview) =
                    selector.handle(key(KeyCode::Enter), &state, 1)
                else {
                    panic!("preview")
                };
                selector.reconcile_options(Some(&test_preview(&preview, &state, 2)));
                for code in [
                    None,
                    Some(KeyCode::Char('v')),
                    Some(KeyCode::Esc),
                    Some(KeyCode::Char('v')),
                ] {
                    if let Some(code) = code {
                        selector.handle(key(code), &state, 2);
                    }
                    terminal
                        .draw(|frame| {
                            selector.draw(frame, frame.area(), language, Theme::detect(true), ascii)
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
                assert!(selector.preview.is_some());
            }
        }
        assert_eq!(serde_json::to_vec(&state).unwrap(), before);
    }

    #[test]
    fn assignment_typed_failure_and_reconciliation_preserve_owner_draft_until_exact_retry() {
        let state = snapshot();
        let mut job = super::super::tests::job("captura-café-ñ", liquid_protocol::JobState::Held);
        job.revision = 9_007_199_254_740_993;
        let before = serde_json::to_vec(&job).unwrap();
        let mut selector = Selector::job(&job, &state, true);
        selector.focus = 4;
        selector.priority = Priority::High;
        let SelectionAction::Send(first) = selector.handle(key(KeyCode::Enter), &state, 10) else {
            panic!("assignment")
        };
        let failure = ControlFailure::from_problem(
            liquid_protocol::Problem::new(
                "revision_conflict",
                "Public assignment diagnostic",
                "Inspect the same UUID",
            ),
            false,
        );
        assert!(!selector.finish_control(Uuid::new_v4(), Some(failure.clone()), false, None));
        assert!(selector.pending.is_some());
        assert!(selector.error.is_none());
        assert!(!selector.finish_control(job.id, Some(failure.clone()), false, None));
        assert!(
            matches!(&selector.error,Some(PreviewError::Configuration(stored))if stored==&failure)
        );
        for (language, ascii) in [
            (Language::Es, false),
            (Language::En, true),
            (Language::Es, true),
        ] {
            let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
            terminal
                .draw(|frame| {
                    selector.draw(frame, frame.area(), language, Theme::detect(true), ascii)
                })
                .unwrap();
            assert!(
                selector
                    .error
                    .as_ref()
                    .unwrap()
                    .present(language, ascii)
                    .contains("revision_conflict")
            );
        }
        let SelectionAction::Send(second) = selector.handle(key(KeyCode::Enter), &state, 11) else {
            panic!("explicit retry")
        };
        assert_eq!(
            serde_json::to_value(first).unwrap(),
            serde_json::to_value(second).unwrap()
        );
        let mut observed = job.clone();
        observed.revision += 1;
        assert!(
            !selector.finish_control(job.id, None, true, Some(&observed)),
            "inspection never proves original acceptance"
        );
        assert!(selector.pending.is_none());
        assert_eq!(selector.priority, Priority::High);
        assert!(matches!(
            selector.error,
            Some(PreviewError::Local("queues-tui-original-unproven"))
        ));
        assert_eq!(serde_json::to_vec(&job).unwrap(), before);
    }
}
