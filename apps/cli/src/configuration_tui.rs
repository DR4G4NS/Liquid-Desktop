//! Small keyboard editors for the daemon's reusable transfer recipes.
use super::{Field, Theme};
use crate::{Language, absolute_output, safe_text};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use liquid_protocol::{
    Command, Snapshot, TransferMode, TransferPolicy, Uuid,
    client::ConfigurationOutcome,
    controls::ControlFailure,
    options::{
        ConfigurationOperation, Override, PolicyOverrides, TransferDefaults, TransferOverrides,
        TransferProfile, TransferProfileConfig,
    },
};
use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Paragraph, Wrap},
};

/// Keep canonical SDK failures and inspection text intact until presentation.
#[derive(Clone)]
pub(super) enum PresentationError {
    Local(&'static str),
    Failure(ControlFailure),
    Technical(String),
}
impl PresentationError {
    pub(super) fn render(&self, lang: Language) -> String {
        match self {
            Self::Local(key) => tr(lang, key),
            Self::Failure(failure) => {
                liquid_i18n::configuration_failure(crate::downloads::locale(lang), failure)
            }
            Self::Technical(detail) => msg(
                lang,
                "configuration-tui-inspection-technical",
                &[(
                    "detail",
                    liquid_i18n::Arg::Text(liquid_i18n::technical_detail(detail)),
                )],
            ),
        }
    }
}
pub(super) fn tr(lang: Language, key: &'static str) -> String {
    super::terminal_translation(lang, key)
}
pub(super) fn msg(
    lang: Language,
    key: &'static str,
    args: &[(&'static str, liquid_i18n::Arg<'_>)],
) -> String {
    liquid_i18n::format(crate::downloads::locale(lang), key, args)
}
pub(super) fn presentation(value: &str, ascii: bool) -> String {
    value
        .chars()
        .filter(|c| {
            (!c.is_control() || *c == '\n') && (!ascii || !matches!(c, '\u{2066}'..='\u{2069}'))
        })
        .map(|c| crate::tui::terminal_char(c, ascii))
        .collect()
}

pub(super) fn field(value: String) -> Field {
    Field {
        cursor: value.len(),
        value,
    }
}

pub(super) fn field_rows(
    frame: &mut Frame,
    area: Rect,
    fields: &[Field],
    labels: &[&str],
    focus: usize,
    visuals: (Theme, bool, bool),
) {
    let (theme, ascii, pending) = visuals;
    let clean = |v: &str| {
        safe_text(v)
            .chars()
            .filter(|c| !ascii || !matches!(c, '\u{2066}'..='\u{2069}'))
            .map(|c| crate::tui::terminal_char(c, ascii))
            .collect::<String>()
    };
    let first = focus.saturating_sub(area.height.saturating_sub(1) as usize);
    for (offset, index) in (first..labels.len()).take(area.height as usize).enumerate() {
        let value = fields
            .get(index)
            .map(|f| format!("{}: {}", labels[index], clean(&f.value)))
            .unwrap_or_else(|| labels[index].into());
        let cursor = fields
            .get(index)
            .map(|f| {
                Line::from(format!(
                    "> {}: {}",
                    labels[index],
                    clean(&f.value[..f.cursor])
                ))
                .width()
            })
            .unwrap_or(0);
        let scroll = if index == focus {
            cursor
                .saturating_sub(area.width.saturating_sub(1) as usize)
                .min(u16::MAX as usize) as u16
        } else {
            0
        };
        let row = Rect::new(area.x, area.y + offset as u16, area.width, 1);
        frame.render_widget(
            Paragraph::new(Line::styled(
                format!("{} {value}", if index == focus { ">" } else { " " }),
                if index == focus {
                    theme.selected
                } else {
                    theme.base
                },
            ))
            .scroll((0, scroll)),
            row,
        );
        if index == focus && index < fields.len() && area.width > 0 && !pending {
            frame.set_cursor_position((
                area.x + (cursor.saturating_sub(scroll as usize) as u16).min(area.width - 1),
                row.y,
            ));
        }
    }
}
pub(super) fn scroll_limit(lines: &[Line<'_>], width: u16, height: u16) -> u16 {
    let width = usize::from(width.max(1));
    lines
        .iter()
        .map(|line| line.width().max(1).div_ceil(width))
        .sum::<usize>()
        .saturating_sub(usize::from(height))
        .min(u16::MAX as usize) as u16
}
pub(super) fn policy_values(value: &PolicyOverrides) -> [String; 3] {
    [
        match value.mode {
            Override::Inherit => "inherit",
            Override::Set(TransferMode::Auto) => "auto",
            Override::Set(TransferMode::Sequential) => "sequential",
            Override::Set(TransferMode::Manual) => "manual",
        }
        .into(),
        match value.max_streams {
            Override::Inherit => "inherit".into(),
            Override::Set(v) => v.to_string(),
        },
        match value.bytes_per_second {
            Override::Inherit => "inherit".into(),
            Override::Set(v) => v.unwrap_or(0).to_string(),
        },
    ]
}
pub(super) fn directory_value(value: &Override<Option<std::path::PathBuf>>) -> String {
    match value {
        Override::Inherit => "inherit".into(),
        Override::Set(None) => "none".into(),
        Override::Set(Some(path)) => path.to_string_lossy().into_owned(),
    }
}
pub(super) fn parse_policy(values: [&str; 3]) -> Result<PolicyOverrides, ()> {
    let value = PolicyOverrides {
        mode: match values[0].trim().to_ascii_lowercase().as_str() {
            "inherit" => Override::Inherit,
            "auto" => Override::Set(TransferMode::Auto),
            "sequential" => Override::Set(TransferMode::Sequential),
            "manual" => Override::Set(TransferMode::Manual),
            _ => return Err(()),
        },
        max_streams: if values[1].trim() == "inherit" {
            Override::Inherit
        } else {
            Override::Set(values[1].trim().parse().map_err(|_| ())?)
        },
        bytes_per_second: if values[2].trim() == "inherit" {
            Override::Inherit
        } else {
            let v: u64 = values[2].trim().parse().map_err(|_| ())?;
            Override::Set((v != 0).then_some(v))
        },
    };
    value.validate().map_err(|_| ())?;
    Ok(value)
}
pub(super) fn parse_directory(value: &str) -> Result<Override<Option<std::path::PathBuf>>, ()> {
    match value.trim() {
        "" | "inherit" => Ok(Override::Inherit),
        "none" => Ok(Override::Set(None)),
        path => Ok(Override::Set(Some(
            absolute_output(path.into()).map_err(|_| ())?,
        ))),
    }
}

#[allow(
    clippy::large_enum_variant,
    reason = "Commands are bounded control-plane values; keep them inline without another allocation per command"
)]
pub(super) enum Action {
    None,
    Send(Command),
    Back,
    Exit,
}
enum Page {
    List,
    Edit(Form),
    Remove(TransferProfile),
    Inspect(Box<liquid_protocol::options::TransferProfileSummary>, u16),
}
struct Form {
    id: Option<Uuid>,
    revision: u64,
    key: Uuid,
    defaults: bool,
    fields: Vec<Field>,
    focus: usize,
    submitted: Option<TransferProfileConfig>,
}
impl Form {
    fn profile(value: Option<&TransferProfile>) -> Self {
        let values = value.map_or_else(
            || {
                vec![
                    "".into(),
                    "inherit".into(),
                    "inherit".into(),
                    "inherit".into(),
                    "inherit".into(),
                ]
            },
            |v| {
                let p = policy_values(&v.config.overrides.policy);
                vec![
                    v.config.name.clone(),
                    p[0].clone(),
                    p[1].clone(),
                    p[2].clone(),
                    directory_value(&v.config.overrides.directory),
                ]
            },
        );
        Self {
            id: value.map(|v| v.id),
            revision: value.map_or(0, |v| v.revision),
            key: Uuid::new_v4(),
            defaults: false,
            fields: values.into_iter().map(field).collect(),
            focus: 0,
            submitted: None,
        }
    }
    fn defaults(value: &TransferDefaults) -> Self {
        let p = policy_values(&PolicyOverrides::from_policy(&value.policy));
        Self {
            id: None,
            revision: value.revision,
            key: Uuid::new_v4(),
            defaults: true,
            fields: vec![
                p[0].clone(),
                p[1].clone(),
                p[2].clone(),
                directory_value(&Override::Set(value.directory.clone())),
            ]
            .into_iter()
            .map(field)
            .collect(),
            focus: 0,
            submitted: None,
        }
    }
    fn overrides(&self) -> Result<TransferOverrides, ()> {
        let offset = usize::from(!self.defaults);
        Ok(TransferOverrides {
            policy: parse_policy([
                &self.fields[offset].value,
                &self.fields[offset + 1].value,
                &self.fields[offset + 2].value,
            ])?,
            directory: parse_directory(&self.fields[offset + 3].value)?,
        })
    }
}
pub(super) struct Screen {
    preserve_back: bool,
    finished: bool,
    page: Page,
    index: usize,
    pending: Option<(ConfigurationOperation, u64)>,
    error: Option<PresentationError>,
}
impl Screen {
    pub fn profiles() -> Self {
        Self {
            preserve_back: false,
            finished: false,
            page: Page::List,
            index: 0,
            pending: None,
            error: None,
        }
    }
    pub fn defaults(snapshot: &Snapshot) -> Self {
        Self {
            page: Page::Edit(Form::defaults(&snapshot.transfer_defaults)),
            ..Self::profiles()
        }
    }
    pub fn profiles_for_settings() -> Self {
        Self {
            preserve_back: true,
            ..Self::profiles()
        }
    }
    pub fn defaults_for_settings(snapshot: &Snapshot) -> Self {
        Self {
            preserve_back: true,
            ..Self::defaults(snapshot)
        }
    }
    pub fn finished(&self) -> bool {
        self.finished
    }
    pub fn can_open_settings(&self) -> bool {
        self.pending.is_none()
            && match &self.page {
                Page::List | Page::Inspect(..) => true,
                Page::Edit(form) => form.focus >= form.fields.len(),
                Page::Remove(_) => false,
            }
    }
    pub fn reconcile(&mut self, outcome: Option<&ConfigurationOutcome>) {
        let (Some((operation, after)), Some(outcome)) = (self.pending, outcome) else {
            return;
        };
        if operation != outcome.operation || outcome.completed_command <= after {
            return;
        }
        self.pending = None;
        match &outcome.result {
            Ok(_) => {
                self.finished = matches!(operation, ConfigurationOperation::SetDefaults { .. });
                self.page = Page::List;
                self.error = None;
            }
            Err(e) => self.error = Some(PresentationError::Failure(e.clone())),
        }
    }
    pub fn failed_send(&mut self, error: String) {
        self.pending = None;
        self.error = Some(PresentationError::Failure(ControlFailure::local(
            error, false,
        )));
    }
    pub fn handle(&mut self, event: Event, snapshot: &Snapshot, issued: u64) -> Action {
        if self.pending.is_some() {
            return Action::None;
        }
        if let Event::Paste(value) = &event {
            if let Page::Edit(f) = &mut self.page
                && let Some(target) = f.fields.get_mut(f.focus)
                && !target.insert(value.trim_end_matches(['\r', '\n']))
            {
                self.error = Some(PresentationError::Local("configuration-tui-input-invalid"));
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
        match &mut self.page {
            Page::List => match key.code {
                KeyCode::Esc => return Action::Back,
                KeyCode::Char('q') => return Action::Exit,
                KeyCode::Down => {
                    self.index =
                        (self.index + 1).min(snapshot.transfer_profiles.len().saturating_sub(1))
                }
                KeyCode::Up => self.index = self.index.saturating_sub(1),
                KeyCode::Char('n') => self.page = Page::Edit(Form::profile(None)),
                KeyCode::Enter | KeyCode::Char('e') => {
                    if let Some(v) = snapshot.transfer_profiles.get(self.index) {
                        self.page = Page::Edit(Form::profile(Some(&v.profile)));
                    }
                }
                KeyCode::Char('v') => {
                    if let Some(v) = snapshot.transfer_profiles.get(self.index) {
                        self.page = Page::Inspect(Box::new(v.clone()), 0);
                    }
                }
                KeyCode::Char('x') => {
                    if let Some(v) = snapshot.transfer_profiles.get(self.index) {
                        self.page = Page::Remove(v.profile.clone());
                    }
                }
                KeyCode::Char('d') if !self.preserve_back => {
                    self.page = Page::Edit(Form::defaults(&snapshot.transfer_defaults))
                }
                _ => {}
            },
            Page::Inspect(_, scroll) => match key.code {
                KeyCode::Esc | KeyCode::Enter => self.page = Page::List,
                KeyCode::Down | KeyCode::PageDown => *scroll = scroll.saturating_add(1),
                KeyCode::Up | KeyCode::PageUp => *scroll = scroll.saturating_sub(1),
                _ => {}
            },
            Page::Remove(value) => match key.code {
                KeyCode::Esc | KeyCode::Enter => self.page = Page::List,
                KeyCode::Char('x') => {
                    self.pending = Some((
                        ConfigurationOperation::RemoveProfile {
                            id: value.id,
                            revision: value.revision,
                        },
                        issued,
                    ));
                    return Action::Send(Command::RemoveTransferProfile {
                        id: value.id,
                        expected_revision: value.revision,
                    });
                }
                _ => {}
            },
            Page::Edit(form) => {
                let length = form.fields.len();
                let controls = length + 2 + usize::from(self.preserve_back);
                match key.code {
                    KeyCode::Esc if self.preserve_back => return Action::Back,
                    KeyCode::Esc if form.defaults => return Action::Back,
                    KeyCode::Esc => self.page = Page::List,
                    KeyCode::Tab => form.focus = (form.focus + 1) % controls,
                    KeyCode::BackTab => form.focus = (form.focus + controls - 1) % controls,
                    KeyCode::Enter if form.focus < length => form.focus += 1,
                    KeyCode::Enter if form.focus == length + 1 => {
                        if form.defaults {
                            form.revision = snapshot.transfer_defaults.revision;
                        } else if let Some(value) = snapshot
                            .transfer_profiles
                            .iter()
                            .find(|v| Some(v.profile.id) == form.id)
                        {
                            form.revision = value.profile.revision;
                        }
                        self.error = None;
                    }
                    KeyCode::Enter if self.preserve_back && form.focus == length + 2 => {
                        if form.defaults {
                            *form = Form::defaults(&snapshot.transfer_defaults);
                        } else {
                            self.page = Page::List;
                        }
                        self.error = None;
                    }
                    KeyCode::Enter => {
                        let overrides = match form.overrides() {
                            Ok(v) => v,
                            Err(()) => {
                                self.error = Some(PresentationError::Local(
                                    "configuration-tui-fields-invalid",
                                ));
                                return Action::None;
                            }
                        };
                        let (command, operation) = if form.defaults {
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
                                self.error = Some(PresentationError::Local(
                                    "configuration-tui-defaults-cannot-inherit",
                                ));
                                return Action::None;
                            };
                            (
                                Command::SetTransferDefaults {
                                    defaults: TransferDefaults {
                                        revision: form.revision,
                                        policy: TransferPolicy {
                                            mode,
                                            max_streams,
                                            bytes_per_second,
                                        },
                                        directory,
                                    },
                                    expected_revision: form.revision,
                                },
                                ConfigurationOperation::SetDefaults {
                                    revision: form.revision,
                                },
                            )
                        } else {
                            let config = TransferProfileConfig {
                                name: form.fields[0].value.trim().into(),
                                overrides,
                            };
                            if config.validate().is_err() {
                                self.error = Some(PresentationError::Local(
                                    "configuration-tui-profile-invalid",
                                ));
                                return Action::None;
                            }
                            if let Some(id) = form.id {
                                (
                                    Command::PatchTransferProfile {
                                        id,
                                        expected_revision: form.revision,
                                        config,
                                    },
                                    ConfigurationOperation::PatchProfile {
                                        id,
                                        revision: form.revision,
                                    },
                                )
                            } else {
                                if form.submitted.as_ref().is_some_and(|old| old != &config) {
                                    form.key = Uuid::new_v4();
                                }
                                form.submitted = Some(config.clone());
                                (
                                    Command::CreateTransferProfile {
                                        config,
                                        idempotency_key: form.key,
                                    },
                                    ConfigurationOperation::CreateProfile { key: form.key },
                                )
                            }
                        };
                        self.pending = Some((operation, issued));
                        self.error = None;
                        return Action::Send(command);
                    }
                    _ => {
                        if let Some(value) = form.fields.get_mut(form.focus) {
                            value.key(key);
                        }
                    }
                }
            }
        }
        Action::None
    }
    pub fn help(&self, lang: Language) -> String {
        if self.preserve_back {
            return match self.page {
                Page::List => tr(lang, "configuration-tui-n-new-e-edit-v-sources-x"),
                Page::Edit(_) => tr(
                    lang,
                    "configuration-tui-tab-save-refresh-discard-enter-choose-esc",
                ),
                Page::Remove(_) => tr(lang, "configuration-tui-x-confirm-removal-esc-keep"),
                Page::Inspect(..) => tr(lang, "configuration-tui-up-down-scroll-esc-back"),
            };
        }
        match self.page {
            Page::List => tr(lang, "configuration-tui-n-new-e-edit-v-sources-x-2"),
            Page::Edit(_) => tr(
                lang,
                "configuration-tui-tab-fields-save-revision-enter-apply-inherit",
            ),
            Page::Remove(_) => tr(lang, "configuration-tui-x-confirm-removal-esc-back"),
            Page::Inspect(..) => tr(lang, "configuration-tui-up-down-scroll-esc-back"),
        }
    }
    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        snapshot: &Snapshot,
        lang: Language,
        theme: Theme,
        ascii: bool,
    ) {
        let clean = |value: &str| {
            safe_text(value)
                .chars()
                .filter(|c| !ascii || !matches!(c, '\u{2066}'..='\u{2069}'))
                .map(|c| crate::tui::terminal_char(c, ascii))
                .collect::<String>()
        };
        let body = Rect::new(area.x, area.y, area.width, area.height.saturating_sub(2));
        match &self.page {
            Page::Inspect(value, scroll) => {
                let mut lines = vec![
                    liquid_i18n::display_value(&value.profile.config.name),
                    msg(
                        lang,
                        "configuration-tui-record-revision",
                        &[
                            ("id", liquid_i18n::Arg::Text(&value.profile.id.to_string())),
                            (
                                "revision",
                                liquid_i18n::Arg::Text(&value.profile.revision.to_string()),
                            ),
                        ],
                    ),
                    msg(
                        lang,
                        "configuration-tui-policy-summary",
                        &[
                            (
                                "mode",
                                liquid_i18n::Arg::Message(&liquid_i18n::transfer_mode(
                                    crate::downloads::locale(lang),
                                    value.policy.mode,
                                )),
                            ),
                            (
                                "streams",
                                liquid_i18n::Arg::Number(value.policy.max_streams),
                            ),
                            (
                                "rate",
                                liquid_i18n::Arg::Message(&liquid_i18n::bandwidth_cap(
                                    crate::downloads::locale(lang),
                                    value.policy.bytes_per_second,
                                )),
                            ),
                        ],
                    ),
                ];
                lines.extend(liquid_i18n::source_lines(
                    crate::downloads::locale(lang),
                    &value.origins,
                ));
                lines.push(msg(
                    lang,
                    "configuration-tui-inspected-directory",
                    &[(
                        "directory",
                        liquid_i18n::Arg::Message(
                            &value
                                .directory
                                .as_ref()
                                .map(|path| liquid_i18n::display_value(&path.to_string_lossy()))
                                .unwrap_or_else(|| tr(lang, "configuration-tui-no-directory")),
                        ),
                    )],
                ));
                lines.push(liquid_i18n::option_origin(
                    crate::downloads::locale(lang),
                    value.directory_origin,
                ));
                let lines = lines
                    .into_iter()
                    .map(|v| Line::from(clean(&v)))
                    .collect::<Vec<_>>();
                let max = scroll_limit(&lines, body.width, body.height);
                frame.render_widget(
                    Paragraph::new(lines)
                        .wrap(Wrap { trim: true })
                        .scroll(((*scroll).min(max), 0)),
                    body,
                );
            }
            Page::List => {
                let mut lines = vec![Line::from(tr(lang, "configuration-tui-transfer-profiles"))];
                let visible = body.height.saturating_sub(1) as usize;
                for (i, value) in snapshot
                    .transfer_profiles
                    .iter()
                    .enumerate()
                    .skip(self.index.saturating_sub(visible.saturating_sub(1)))
                    .take(visible)
                {
                    lines.push(Line::styled(
                        format!(
                            "{} {}",
                            if i == self.index { ">" } else { " " },
                            clean(&msg(
                                lang,
                                "configuration-tui-profile-row",
                                &[
                                    (
                                        "name",
                                        liquid_i18n::Arg::Message(&liquid_i18n::display_value(
                                            &value.profile.config.name
                                        ))
                                    ),
                                    (
                                        "revision",
                                        liquid_i18n::Arg::Text(&value.profile.revision.to_string())
                                    ),
                                ]
                            ))
                        ),
                        if i == self.index {
                            theme.selected
                        } else {
                            theme.base
                        },
                    ));
                }
                frame.render_widget(Paragraph::new(lines), body);
            }
            Page::Remove(value) => frame.render_widget(
                Paragraph::new(presentation(
                    &msg(
                        lang,
                        "configuration-tui-remove-confirmation",
                        &[
                            (
                                "name",
                                liquid_i18n::Arg::Message(&liquid_i18n::display_value(
                                    &value.config.name,
                                )),
                            ),
                            ("id", liquid_i18n::Arg::Text(&value.id.to_string())),
                            (
                                "revision",
                                liquid_i18n::Arg::Text(&value.revision.to_string()),
                            ),
                        ],
                    ),
                    ascii,
                ))
                .wrap(Wrap { trim: true }),
                body,
            ),
            Page::Edit(form) => {
                let keys: &[&str] = if form.defaults {
                    &[
                        "configuration-tui-default-mode",
                        "configuration-tui-default-streams",
                        "configuration-tui-default-rate",
                        "configuration-tui-default-directory",
                    ]
                } else {
                    &[
                        "configuration-tui-profile-name",
                        "configuration-tui-profile-mode",
                        "configuration-tui-profile-streams",
                        "configuration-tui-profile-rate",
                        "configuration-tui-profile-directory",
                    ]
                };
                let mut labels = keys.iter().map(|key| tr(lang, key)).collect::<Vec<_>>();
                frame.render_widget(
                    Paragraph::new(presentation(
                        &msg(
                            lang,
                            "configuration-tui-editor-revision",
                            &[
                                (
                                    "target",
                                    liquid_i18n::Arg::Message(&tr(
                                        lang,
                                        if form.defaults {
                                            "configuration-tui-transfer-defaults"
                                        } else {
                                            "configuration-tui-transfer-profile"
                                        },
                                    )),
                                ),
                                (
                                    "revision",
                                    liquid_i18n::Arg::Text(&form.revision.to_string()),
                                ),
                            ],
                        ),
                        ascii,
                    )),
                    Rect::new(body.x, body.y, body.width, body.height.min(1)),
                );
                labels.extend([
                    tr(lang, "configuration-tui-save"),
                    tr(lang, "configuration-tui-refresh-revision-keep-fields"),
                ]);
                if self.preserve_back {
                    labels.push(if form.defaults {
                        tr(lang, "configuration-tui-discard-edits-reload-observed")
                    } else {
                        tr(lang, "configuration-tui-discard-edit-return-to-list")
                    });
                }
                let labels = labels.iter().map(String::as_str).collect::<Vec<_>>();
                field_rows(
                    frame,
                    Rect::new(
                        body.x,
                        body.y + body.height.min(1),
                        body.width,
                        body.height.saturating_sub(1),
                    ),
                    &form.fields,
                    &labels,
                    form.focus,
                    (theme, ascii, self.pending.is_some()),
                );
            }
        }
        let message = self.error.as_ref().map_or_else(
            || {
                tr(
                    lang,
                    if self.pending.is_some() {
                        "configuration-tui-waiting"
                    } else {
                        "configuration-tui-caps-stay"
                    },
                )
            },
            |error| error.render(lang),
        );
        frame.render_widget(
            Paragraph::new(clean(&message))
                .style(if self.error.is_some() {
                    theme.error
                } else {
                    theme.muted
                })
                .wrap(Wrap { trim: true }),
            Rect::new(
                area.x,
                body.bottom(),
                area.width,
                area.height.saturating_sub(body.height),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use liquid_protocol::options::{ConfigurationValue, TransferProfile};
    use ratatui::{
        Terminal,
        backend::{Backend, TestBackend},
    };
    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn defaults_locales_keep_canonical_fields_large_cas_and_identical_wire_values_at_two_sizes() {
        let revision = 9_007_199_254_740_993;
        let mut state = Snapshot::default();
        state.transfer_defaults.revision = revision;
        state.transfer_defaults.directory = Some(std::env::temp_dir().join("Liquid-niño-文件"));
        let mut commands = Vec::new();
        for (lang, ascii) in [(Language::Es, false), (Language::En, true)] {
            let mut screen = Screen::defaults_for_settings(&state);
            let Page::Edit(form) = &mut screen.page else {
                panic!("defaults")
            };
            form.fields[0] = field("sequential".into());
            form.fields[2] = field("0".into());
            let original = form
                .fields
                .iter()
                .map(|field| (field.value.clone(), field.cursor))
                .collect::<Vec<_>>();
            for (width, height) in [(40, 14), (120, 30)] {
                for focus in 0..7 {
                    let Page::Edit(form) = &mut screen.page else {
                        panic!("draft")
                    };
                    form.focus = focus;
                    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                    terminal
                        .draw(|frame| {
                            screen.draw(
                                frame,
                                frame.area(),
                                &state,
                                lang,
                                Theme::detect(true),
                                ascii,
                            )
                        })
                        .unwrap();
                    let rendered = terminal
                        .backend()
                        .buffer()
                        .content
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>();
                    assert!(!rendered.contains("configuration-tui-"));
                    assert!(rendered.contains("9007199254740993"));
                    if ascii {
                        assert!(rendered.is_ascii());
                    }
                }
            }
            let Page::Edit(form) = &mut screen.page else {
                panic!("draft retained")
            };
            assert_eq!(
                form.fields
                    .iter()
                    .map(|field| (field.value.clone(), field.cursor))
                    .collect::<Vec<_>>(),
                original
            );
            assert_eq!(form.revision, revision);
            form.focus = 4;
            let Action::Send(command) = screen.handle(key(KeyCode::Enter), &state, 0) else {
                panic!("save")
            };
            assert!(
                matches!(&command, Command::SetTransferDefaults { expected_revision, defaults }
                if *expected_revision == revision && defaults.revision == revision
                    && defaults.policy.mode == TransferMode::Sequential && defaults.policy.bytes_per_second.is_none()
                    && defaults.directory == state.transfer_defaults.directory)
            );
            commands.push(serde_json::to_value(command).unwrap());
        }
        assert_eq!(commands[0], commands[1]);
    }

    #[test]
    fn profile_failure_relocalizes_and_explicit_retries_preserve_the_exact_creation_nonce_and_draft()
     {
        let state = Snapshot::default();
        let mut screen = Screen::profiles_for_settings();
        screen.handle(key(KeyCode::Char('n')), &state, 3);
        let Page::Edit(form) = &mut screen.page else {
            panic!("profile")
        };
        form.fields[0] = field("Vídeos 文件".into());
        form.fields[3] = field("0".into());
        form.fields[4] = field("none".into());
        form.focus = 5;
        let Action::Send(command) = screen.handle(key(KeyCode::Enter), &state, 3) else {
            panic!("create")
        };
        let Command::CreateTransferProfile {
            idempotency_key,
            config,
        } = &command
        else {
            panic!("creation")
        };
        let nonce = *idempotency_key;
        assert_eq!(config.overrides.policy.mode, Override::Inherit);
        assert_eq!(
            config.overrides.policy.bytes_per_second,
            Override::Set(None)
        );
        assert_eq!(config.overrides.directory, Override::Set(None));
        let problem = liquid_protocol::Problem::new(
            "configuration_conflict",
            "PUBLIC_CONFIGURATION_MESSAGE",
            "PUBLIC_CONFIGURATION_ACTION",
        );
        let outcome = |key, sequence, failure| ConfigurationOutcome {
            completed_command: sequence,
            operation: ConfigurationOperation::CreateProfile { key },
            result: Err(failure),
        };
        screen.reconcile(Some(&outcome(
            Uuid::new_v4(),
            4,
            ControlFailure::from_problem(problem.clone(), false),
        )));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&outcome(
            nonce,
            4,
            ControlFailure::from_problem(problem.clone(), false),
        )));
        assert!(
            matches!(&screen.error, Some(PresentationError::Failure(failure)) if failure.problem.as_ref() == Some(&problem) && !failure.indeterminate)
        );
        for (lang, ascii) in [(Language::Es, false), (Language::En, true)] {
            for (width, height) in [(40, 14), (120, 30)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        screen.draw(
                            frame,
                            frame.area(),
                            &state,
                            lang,
                            Theme::detect(true),
                            ascii,
                        )
                    })
                    .unwrap();
                let rendered = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert!(rendered.contains(if lang.english() {
                    "Refresh"
                } else {
                    "Actualiza"
                }));
                assert!(!rendered.contains("configuration-tui-"));
                if ascii {
                    assert!(rendered.is_ascii());
                }
            }
        }
        let Action::Send(retry) = screen.handle(key(KeyCode::Enter), &state, 4) else {
            panic!("explicit retry")
        };
        assert_eq!(
            serde_json::to_value(&retry).unwrap(),
            serde_json::to_value(&command).unwrap()
        );
        screen.reconcile(Some(&outcome(
            nonce,
            5,
            ControlFailure::transport("reply lost"),
        )));
        assert!(
            matches!(&screen.error, Some(PresentationError::Failure(failure)) if failure.indeterminate && failure.problem.is_none())
        );
        screen.reconcile(None);
        let Page::Edit(form) = &screen.page else {
            panic!("unknown acceptance is not a new profile")
        };
        assert_eq!(form.key, nonce);
        assert_eq!(form.focus, 5);
        assert_eq!(form.fields[0].value, "Vídeos 文件");
        assert_eq!(form.fields[3].value, "0");
        assert_eq!(form.fields[4].value, "none");
        assert!(form.submitted.is_some());
        assert!(screen.pending.is_none());
    }
    #[test]
    fn settings_defaults_back_keeps_fields_and_discard_reloads_observed_without_saving() {
        let mut state = Snapshot::default();
        let mut screen = Screen::defaults_for_settings(&state);
        let Page::Edit(form) = &mut screen.page else {
            panic!("defaults")
        };
        form.fields[0] = field("sequential".into());
        form.focus = 4;
        assert!(matches!(
            screen.handle(key(KeyCode::Esc), &state, 0),
            Action::Back
        ));
        let Page::Edit(form) = &mut screen.page else {
            panic!("draft kept")
        };
        assert_eq!(form.fields[0].value, "sequential");
        assert_eq!(form.focus, 4);
        state.transfer_defaults.revision = 7;
        state.transfer_defaults.policy.mode = TransferMode::Manual;
        form.focus = 5;
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &state, 0),
            Action::None
        ));
        let Page::Edit(form) = &mut screen.page else {
            panic!("refresh")
        };
        assert_eq!(form.revision, 7);
        assert_eq!(form.fields[0].value, "sequential");
        form.focus = 6;
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &state, 0),
            Action::None
        ));
        let Page::Edit(form) = &screen.page else {
            panic!("discard")
        };
        assert_eq!(form.fields[0].value, "manual");
        assert_eq!(form.focus, 0);
        assert!(screen.pending.is_none());
    }
    #[test]
    fn settings_profile_comma_is_text_and_back_retains_the_form_until_explicit_discard() {
        let state = Snapshot::default();
        let mut screen = Screen::profiles_for_settings();
        screen.handle(key(KeyCode::Char('n')), &state, 0);
        screen.handle(Event::Paste("kept".into()), &state, 0);
        screen.handle(key(KeyCode::Char(',')), &state, 0);
        assert!(!screen.can_open_settings());
        assert!(matches!(
            screen.handle(key(KeyCode::Esc), &state, 0),
            Action::Back
        ));
        let Page::Edit(form) = &mut screen.page else {
            panic!("profile draft")
        };
        assert_eq!(form.fields[0].value, "kept,");
        form.focus = 5;
        assert!(screen.can_open_settings());
        let Action::Send(Command::CreateTransferProfile {
            idempotency_key, ..
        }) = screen.handle(key(KeyCode::Enter), &state, 0)
        else {
            panic!("profile pending")
        };
        assert!(matches!(
            screen.handle(key(KeyCode::Esc), &state, 0),
            Action::None
        ));
        assert!(matches!(
            screen.handle(key(KeyCode::Tab), &state, 0),
            Action::None
        ));
        assert!(
            matches!(&screen.page,Page::Edit(form) if form.focus==5&&form.fields[0].value=="kept,")
        );
        screen.reconcile(Some(&ConfigurationOutcome {
            completed_command: 1,
            operation: ConfigurationOperation::CreateProfile {
                key: idempotency_key,
            },
            result: Err(ControlFailure::local("conflict", false)),
        }));
        screen.handle(key(KeyCode::Tab), &state, 0);
        screen.handle(key(KeyCode::Tab), &state, 0);
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &state, 0),
            Action::None
        ));
        assert!(matches!(screen.page, Page::List));
    }
    #[test]
    fn field_inheritance_is_distinct_from_unlimited_and_absent_directory() {
        let fields = parse_policy(["manual", "inherit", "0"]).unwrap();
        assert_eq!(fields.mode, Override::Set(TransferMode::Manual));
        assert_eq!(fields.max_streams, Override::Inherit);
        assert_eq!(fields.bytes_per_second, Override::Set(None));
        assert_eq!(parse_directory("inherit").unwrap(), Override::Inherit);
        assert_eq!(parse_directory("none").unwrap(), Override::Set(None));
        assert!(parse_policy(["auto", "65", "inherit"]).is_err());
        assert_eq!(policy_values(&fields), ["manual", "inherit", "0"]);
    }
    #[test]
    fn profile_ack_requires_matching_intention_and_sequence_and_keeps_conflict_draft() {
        let state = Snapshot::default();
        let mut screen = Screen::profiles();
        screen.handle(key(KeyCode::Char('n')), &state, 4);
        let Page::Edit(form) = &mut screen.page else {
            panic!("profile form")
        };
        form.fields[0] = field("Vídeos".into());
        form.fields[3] = field("0".into());
        form.focus = 5;
        let Action::Send(Command::CreateTransferProfile {
            config,
            idempotency_key,
        }) = screen.handle(key(KeyCode::Enter), &state, 4)
        else {
            panic!("create profile")
        };
        assert_eq!(
            config.overrides.policy.bytes_per_second,
            Override::Set(None)
        );
        let profile = TransferProfile {
            id: Uuid::new_v4(),
            revision: 1,
            config,
        };
        screen.reconcile(Some(&ConfigurationOutcome {
            completed_command: 5,
            operation: ConfigurationOperation::CreateProfile {
                key: Uuid::new_v4(),
            },
            result: Ok(ConfigurationValue::Profile(profile.clone())),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&ConfigurationOutcome {
            completed_command: 4,
            operation: ConfigurationOperation::CreateProfile {
                key: idempotency_key,
            },
            result: Ok(ConfigurationValue::Profile(profile.clone())),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&ConfigurationOutcome {
            completed_command: 5,
            operation: ConfigurationOperation::CreateProfile {
                key: idempotency_key,
            },
            result: Err(ControlFailure::local("revision conflict", false)),
        }));
        let Page::Edit(form) = &screen.page else {
            panic!("draft")
        };
        assert_eq!(form.fields[0].value, "Vídeos");
        assert_eq!(form.fields[3].value, "0");
        let Action::Send(Command::CreateTransferProfile {
            idempotency_key: retry,
            ..
        }) = screen.handle(key(KeyCode::Enter), &state, 5)
        else {
            panic!("retry")
        };
        assert_eq!(retry, idempotency_key);
        screen.reconcile(Some(&ConfigurationOutcome {
            completed_command: 6,
            operation: ConfigurationOperation::CreateProfile {
                key: idempotency_key,
            },
            result: Ok(ConfigurationValue::Profile(profile)),
        }));
        assert!(matches!(screen.page, Page::List));
    }
    #[test]
    fn defaults_revision_refresh_preserves_draft_and_global_cannot_inherit() {
        let mut state = Snapshot::default();
        let mut screen = Screen::defaults(&state);
        let Page::Edit(form) = &mut screen.page else {
            panic!("defaults")
        };
        form.fields[0] = field("inherit".into());
        form.focus = 4;
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &state, 0),
            Action::None
        ));
        assert!(screen.error.is_some());
        let Page::Edit(form) = &mut screen.page else {
            panic!("defaults")
        };
        form.fields[0] = field("sequential".into());
        form.focus = 5;
        state.transfer_defaults.revision = 8;
        screen.handle(key(KeyCode::Enter), &state, 0);
        let Page::Edit(form) = &mut screen.page else {
            panic!("defaults")
        };
        assert_eq!(form.fields[0].value, "sequential");
        form.focus = 4;
        let Action::Send(Command::SetTransferDefaults {
            expected_revision,
            defaults,
        }) = screen.handle(key(KeyCode::Enter), &state, 0)
        else {
            panic!("set defaults")
        };
        assert_eq!(expected_revision, 8);
        assert_eq!(defaults.policy.mode, TransferMode::Sequential);
    }
    #[test]
    fn profile_fields_remain_reachable_at_40x14_with_ascii_cursor_and_unicode_draft() {
        let state = Snapshot::default();
        let mut screen = Screen::profiles();
        screen.page = Page::Edit(Form::profile(None));
        let Page::Edit(form) = &mut screen.page else {
            panic!("profile")
        };
        let path = format!("{}末尾", "long/path/".repeat(28));
        form.fields[4] = field(path.clone());
        form.focus = 4;
        let mut terminal = Terminal::new(TestBackend::new(40, 10)).unwrap();
        terminal
            .draw(|f| screen.draw(f, f.area(), &state, Language::En, Theme::detect(true), true))
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(rendered.is_ascii());
        assert!(rendered.contains("??"));
        let cursor = terminal.backend_mut().get_cursor_position().unwrap();
        assert!(cursor.x < 40 && cursor.y < 10);
        let Page::Edit(form) = &mut screen.page else {
            panic!("profile")
        };
        assert_eq!(form.fields[4].value, path);
        form.focus = 5;
        terminal
            .draw(|f| screen.draw(f, f.area(), &state, Language::En, Theme::detect(true), true))
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(rendered.contains("[ Save ]"));
    }
}
