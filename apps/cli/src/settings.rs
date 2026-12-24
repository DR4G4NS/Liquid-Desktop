//! Bounded editors for the daemon's concrete transfer policy and limits.
use super::{AddForm, Field, Language, Theme};
use crossterm::event::{KeyCode, KeyEvent};
use liquid_protocol::{GlobalLimits, TransferMode, TransferPolicy, Uuid};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

#[derive(Clone)]
pub(super) enum Target {
    LinksPolicy,
    Add(Box<AddForm>),
    Job {
        id: Uuid,
        revision: u64,
        name: String,
    },
    Global {
        revision: u64,
    },
    Mirrors {
        id: Uuid,
        revision: u64,
        name: String,
    },
}

pub(super) enum Values {
    Patch(liquid_protocol::options::PolicyPatch),
    Fields(liquid_protocol::options::PolicyOverrides),
    Policy(TransferPolicy),
    Limits(GlobalLimits),
    Mirrors(Vec<String>),
}

#[derive(Clone)]
pub(super) struct Form {
    pub patch_fields: bool,
    pub inherit_fields: bool,
    pub target: Target,
    pub fields: Vec<Field>,
    pub focus: usize,
    pub pending_after: Option<u64>,
    pub comparison_index: Option<usize>,
    /// A read-only pane within this same editor, retaining focus and ACK owner.
    pub usage_scroll: Option<usize>,
    pub quotas_open: bool,
}

impl Form {
    pub fn patch(target: Target, patch: &liquid_protocol::options::PolicyPatch) -> Self {
        use liquid_protocol::options::{Override, PolicyOverrides};
        let effective = PolicyOverrides {
            mode: patch.mode.clone().unwrap_or(Override::Inherit),
            max_streams: patch.max_streams.clone().unwrap_or(Override::Inherit),
            bytes_per_second: patch.bytes_per_second.clone().unwrap_or(Override::Inherit),
        };
        let mut values = super::configuration::policy_values(&effective);
        for (index, keep) in [
            patch.mode.is_none(),
            patch.max_streams.is_none(),
            patch.bytes_per_second.is_none(),
        ]
        .into_iter()
        .enumerate()
        {
            if keep {
                values[index] = "keep".into();
            }
        }
        let mut result = Self::new(target, values.into());
        result.patch_fields = true;
        result
    }
    pub fn fields(target: Target, fields: &liquid_protocol::options::PolicyOverrides) -> Self {
        let mut result = Self::new(target, super::configuration::policy_values(fields).into());
        result.inherit_fields = true;
        result
    }
    pub fn policy(target: Target, policy: &TransferPolicy) -> Self {
        Self::new(
            target,
            vec![
                match policy.mode {
                    TransferMode::Auto => "auto",
                    TransferMode::Sequential => "sequential",
                    TransferMode::Manual => "manual",
                }
                .into(),
                policy.max_streams.to_string(),
                policy.bytes_per_second.unwrap_or(0).to_string(),
            ],
        )
    }
    pub fn limits(limits: &GlobalLimits, revision: u64) -> Self {
        Self::new(
            Target::Global { revision },
            vec![
                limits.active_jobs.to_string(),
                limits.global_streams.to_string(),
                limits.host_streams.to_string(),
                limits.volume_writers.to_string(),
                limits.global_bytes_per_second.unwrap_or(0).to_string(),
                limits.host_bytes_per_second.unwrap_or(0).to_string(),
            ],
        )
    }
    pub fn mirrors(id: Uuid, revision: u64, name: String) -> Self {
        Self::new(
            Target::Mirrors { id, revision, name },
            vec![String::new(); 4],
        )
    }
    fn new(target: Target, values: Vec<String>) -> Self {
        Self {
            patch_fields: false,
            inherit_fields: false,
            target,
            fields: values
                .into_iter()
                .map(|value| Field {
                    cursor: value.len(),
                    value,
                })
                .collect(),
            focus: 0,
            pending_after: None,
            comparison_index: None,
            usage_scroll: None,
            quotas_open: false,
        }
    }
    pub fn is_policy(&self) -> bool {
        matches!(
            self.target,
            Target::Add(_) | Target::Job { .. } | Target::LinksPolicy
        )
    }
    pub fn is_resources(&self) -> bool {
        matches!(self.target, Target::Global { .. })
    }
    pub fn controls(&self) -> usize {
        self.fields.len() + if self.is_resources() { 4 } else { 1 }
    }
    pub fn comparison_lines(
        &self,
        limits: &GlobalLimits,
        lang: Language,
        theme: Theme,
        ascii: bool,
    ) -> Vec<Line<'static>> {
        let observed = Self::limits(limits, 0);
        let clean = |value: &str| {
            crate::safe_text(value)
                .chars()
                .filter(|ch| !ascii || !matches!(ch, '\u{2066}'..='\u{2069}'))
                .map(|ch| crate::tui::terminal_char(ch, ascii))
                .collect::<String>()
        };
        self.fields
            .iter()
            .zip(observed.fields)
            .enumerate()
            .flat_map(|(index, (edited, current))| {
                [
                    Line::styled(
                        format!(
                            "{} {}",
                            if self.comparison_index == Some(index) {
                                ">"
                            } else {
                                " "
                            },
                            clean(&self.label(index, lang))
                        ),
                        if self.comparison_index == Some(index) {
                            theme.selected
                        } else {
                            theme.base
                        },
                    ),
                    Line::styled(
                        format!(
                            "  {}",
                            clean(&msg(
                                lang,
                                "resources-tui-current-value",
                                &[(
                                    "value",
                                    liquid_i18n::Arg::Message(&liquid_i18n::display_value(
                                        &current.value
                                    ))
                                )]
                            ))
                        ),
                        theme.muted,
                    ),
                    Line::styled(
                        format!(
                            "  {}",
                            clean(&msg(
                                lang,
                                "resources-tui-edited-value",
                                &[(
                                    "value",
                                    liquid_i18n::Arg::Message(&liquid_i18n::display_value(
                                        &edited.value
                                    ))
                                )]
                            ))
                        ),
                        theme.base,
                    ),
                ]
            })
            .collect()
    }
    pub fn values(&self) -> Result<Values, ()> {
        let number = |index: usize| {
            self.fields[index]
                .value
                .trim()
                .parse::<u64>()
                .map_err(|_| ())
        };
        let small = |index: usize| u16::try_from(number(index)?).map_err(|_| ());
        let rate = |index: usize| number(index).map(|value| (value != 0).then_some(value));
        if self.is_policy() {
            if self.patch_fields {
                let raw = [
                    self.fields[0].value.trim(),
                    self.fields[1].value.trim(),
                    self.fields[2].value.trim(),
                ];
                let fields = super::configuration::parse_policy(
                    raw.map(|v| if v == "keep" { "inherit" } else { v }),
                )?;
                return Ok(Values::Patch(liquid_protocol::options::PolicyPatch {
                    mode: (raw[0] != "keep").then_some(fields.mode),
                    max_streams: (raw[1] != "keep").then_some(fields.max_streams),
                    bytes_per_second: (raw[2] != "keep").then_some(fields.bytes_per_second),
                }));
            }
            if self.inherit_fields {
                return super::configuration::parse_policy([
                    &self.fields[0].value,
                    &self.fields[1].value,
                    &self.fields[2].value,
                ])
                .map(Values::Fields);
            }
            let mode = match self.fields[0].value.trim().to_ascii_lowercase().as_str() {
                "auto" => TransferMode::Auto,
                "sequential" => TransferMode::Sequential,
                "manual" => TransferMode::Manual,
                _ => return Err(()),
            };
            let policy = TransferPolicy {
                mode,
                max_streams: small(1)?,
                bytes_per_second: rate(2)?,
            };
            policy.validate().map_err(|_| ())?;
            Ok(Values::Policy(policy))
        } else if matches!(self.target, Target::Mirrors { .. }) {
            Ok(Values::Mirrors(
                self.fields
                    .iter()
                    .map(|field| field.value.trim())
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
                    .collect(),
            ))
        } else {
            let limits = GlobalLimits {
                active_jobs: small(0)?,
                global_streams: small(1)?,
                host_streams: small(2)?,
                volume_writers: small(3)?,
                global_bytes_per_second: rate(4)?,
                host_bytes_per_second: rate(5)?,
            };
            limits.validate().map_err(|_| ())?;
            Ok(Values::Limits(limits))
        }
    }
    pub fn edit(&mut self, key: KeyEvent) {
        if self.is_policy()
            && self.focus == 0
            && matches!(
                key.code,
                KeyCode::Char(' ') | KeyCode::Left | KeyCode::Right
            )
        {
            let modes: &[&str] = if self.patch_fields {
                &["keep", "inherit", "auto", "sequential", "manual"]
            } else if self.inherit_fields {
                &["inherit", "auto", "sequential", "manual"]
            } else {
                &["auto", "sequential", "manual"]
            };
            let old = modes
                .iter()
                .position(|mode| *mode == self.fields[0].value)
                .unwrap_or(0);
            let next =
                (old + if key.code == KeyCode::Left {
                    modes.len() - 1
                } else {
                    1
                }) % modes.len();
            self.fields[0] = Field {
                value: modes[next].into(),
                cursor: modes[next].len(),
            };
        } else if let Some(field) = self.fields.get_mut(self.focus) {
            field.key(key);
        }
    }
    pub fn title(&self, lang: Language) -> String {
        if self.patch_fields || self.inherit_fields {
            return tr(lang, "resources-tui-options-per-field");
        }
        match self.target {
            Target::Global { .. } => tr(lang, "resources-tui-profile-limits"),
            Target::Mirrors { .. } => tr(lang, "resources-tui-mirrors"),
            _ => tr(lang, "resources-tui-transfer-policy"),
        }
    }
    pub fn label(&self, index: usize, lang: Language) -> String {
        let key = if self.patch_fields {
            [
                "resources-tui-mode-keep-inherit-value",
                "resources-tui-streams-keep-inherit-1-64",
                "resources-tui-rate-keep-inherit-0",
            ][index]
        } else if self.inherit_fields {
            [
                "resources-tui-mode-inherit-value",
                "resources-tui-streams-inherit-1-64",
                "resources-tui-rate-inherit-0",
            ][index]
        } else if self.is_policy() {
            [
                "resources-tui-field-mode",
                "resources-tui-field-stream-ceiling",
                "resources-tui-field-bytes-per-second",
            ][index]
        } else if matches!(self.target, Target::Mirrors { .. }) {
            [
                "resources-tui-field-link-1",
                "resources-tui-field-link-2",
                "resources-tui-field-link-3",
                "resources-tui-field-link-4",
            ][index]
        } else {
            [
                "resources-tui-field-active-jobs",
                "resources-tui-field-global-streams",
                "resources-tui-field-host-streams",
                "resources-tui-field-volume-writers",
                "resources-tui-field-global-rate",
                "resources-tui-field-host-rate",
            ][index]
        };
        tr(lang, key)
    }
    pub fn draw_summary(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: Theme,
        lang: Language,
        ascii: bool,
    ) -> (Rect, Rect) {
        let rows = self
            .fields
            .len()
            .min(usize::from(
                area.height
                    .saturating_sub(if self.is_resources() { 6 } else { 4 }),
            ))
            .max(1);
        let [summary, field, apply, refresh, discard] = Layout::vertical([
            Constraint::Length(rows as u16),
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(u16::from(self.is_resources())),
            Constraint::Length(u16::from(self.is_resources())),
        ])
        .areas(area);
        let selected = self.focus.min(self.fields.len() - 1);
        let first = selected.saturating_sub(rows - 1);
        let lines = (first..(first + rows).min(self.fields.len()))
            .map(|index| {
                // Do not repeat potentially signed mirror URLs outside their field.
                let value = if matches!(self.target, Target::Mirrors { .. }) {
                    if self.fields[index].value.is_empty() {
                        tr(lang, "resources-tui-empty")
                    } else {
                        tr(lang, "resources-tui-supplied")
                    }
                } else {
                    self.fields[index].value.clone()
                };
                let value = liquid_i18n::display_value(&value);
                let value: String = value
                    .chars()
                    .filter(|ch| !ascii || !matches!(ch, '\u{2066}'..='\u{2069}'))
                    .map(|ch| crate::tui::terminal_char(ch, ascii))
                    .collect();
                Line::from(Span::styled(
                    format!(
                        "{} {}",
                        if self.focus == index { ">" } else { " " },
                        msg(
                            lang,
                            "resources-tui-field-value",
                            &[
                                ("label", liquid_i18n::Arg::Message(&self.label(index, lang))),
                                ("value", liquid_i18n::Arg::Message(&value)),
                            ]
                        )
                        .chars()
                        .filter(|ch| !ascii || !matches!(ch, '\u{2066}'..='\u{2069}'))
                        .collect::<String>()
                    ),
                    if self.focus == index {
                        theme.selected
                    } else {
                        theme.base
                    },
                ))
            })
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), summary);
        frame.render_widget(
            Paragraph::new(if self.pending_after.is_some() {
                tr(lang, "resources-tui-waiting-for-confirmation")
            } else if self.inherit_fields || self.patch_fields {
                tr(lang, "resources-tui-prepare-ctrl-g-previews")
            } else if matches!(self.target, Target::Mirrors { .. }) {
                tr(lang, "resources-tui-apply-list-empty-clears")
            } else {
                tr(lang, "resources-tui-apply")
            })
            .style(if self.focus == self.fields.len() {
                theme.selected
            } else {
                theme.accent
            }),
            apply,
        );
        if self.is_resources() {
            for (index, area, label) in [
                (
                    self.fields.len() + 1,
                    refresh,
                    tr(lang, "resources-tui-refresh-revision-keep-fields"),
                ),
                (
                    self.fields.len() + 2,
                    discard,
                    tr(lang, "resources-tui-discard-edits-reload-observed"),
                ),
            ] {
                frame.render_widget(
                    Paragraph::new(label).style(if self.focus == index {
                        theme.selected
                    } else {
                        theme.muted
                    }),
                    area,
                );
            }
        }
        (field, apply)
    }
}

fn tr(lang: Language, key: &'static str) -> String {
    super::terminal_translation(lang, key)
}
fn msg(lang: Language, key: &'static str, args: &[(&'static str, liquid_i18n::Arg<'_>)]) -> String {
    liquid_i18n::format(crate::downloads::locale(lang), key, args)
}
#[cfg(test)]
mod tests {
    use super::{Form, Values};
    use liquid_protocol::GlobalLimits;

    #[test]
    fn localized_limits_comparison_keeps_all_six_values_focus_revision_and_wire_command() {
        use super::{Language, Target, Theme};
        use liquid_protocol::Command;
        use ratatui::{Terminal, backend::TestBackend, widgets::Paragraph};
        let limits = GlobalLimits {
            active_jobs: 3,
            global_bytes_per_second: Some(1_048_576),
            host_bytes_per_second: Some(65_536),
            ..Default::default()
        };
        let mut form = Form::limits(&limits, 9_007_199_254_740_993);
        form.fields[0].value = "2".into();
        form.fields[4].value = "0".into();
        let original = form
            .fields
            .iter()
            .map(|field| (field.value.clone(), field.cursor))
            .collect::<Vec<_>>();
        let mut wire = Vec::new();
        for (lang, ascii) in [(Language::Es, false), (Language::En, true)] {
            for (width, height) in [(40, 14), (120, 30)] {
                let mut shown = String::new();
                for index in 0..6 {
                    form.focus = index;
                    form.comparison_index = Some(index);
                    let lines = form.comparison_lines(&limits, lang, Theme::detect(true), ascii);
                    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                    terminal
                        .draw(|frame| {
                            frame.render_widget(
                                Paragraph::new(lines.clone()).scroll(((index * 3) as u16, 0)),
                                frame.area(),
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
                    assert!(rendered.contains(&form.label(index, lang)), "{rendered}");
                    assert!(!rendered.contains("resources-tui-"));
                    if ascii {
                        assert!(rendered.is_ascii());
                    }
                    shown.push_str(&rendered);
                }
                assert!(shown.contains("1048576"));
                assert!(shown.contains("65536"));
            }
            let Target::Global { revision } = form.target else {
                panic!("resource target")
            };
            let Values::Limits(values) = form.values().unwrap() else {
                panic!("limits")
            };
            wire.push(
                serde_json::to_value(Command::SetLimits {
                    limits: values,
                    expected_revision: revision,
                })
                .unwrap(),
            );
        }
        assert_eq!(wire[0], wire[1]);
        assert_eq!(
            form.fields
                .iter()
                .map(|field| (field.value.clone(), field.cursor))
                .collect::<Vec<_>>(),
            original
        );
        assert_eq!(form.focus, 5);
        assert!(matches!(
            form.target,
            Target::Global {
                revision: 9_007_199_254_740_993
            }
        ));
    }

    #[test]
    fn profile_limit_editor_preserves_defaults_and_clears_rate_caps_explicitly() {
        let defaults = GlobalLimits::default();
        let Values::Limits(unchanged) = Form::limits(&defaults, 3).values().unwrap() else {
            panic!("profile limits")
        };
        assert_eq!(unchanged, defaults);
        let mut form = Form::limits(
            &GlobalLimits {
                active_jobs: 50,
                volume_writers: 64,
                global_bytes_per_second: Some(8192),
                host_bytes_per_second: Some(4096),
                ..defaults
            },
            7,
        );
        form.fields[4].value = "0".into();
        form.fields[5].value = "0".into();
        let Values::Limits(edited) = form.values().unwrap() else {
            panic!("profile limits")
        };
        assert_eq!(edited.active_jobs, 50);
        assert_eq!(edited.volume_writers, 64);
        assert_eq!(edited.global_bytes_per_second, None);
        assert_eq!(edited.host_bytes_per_second, None);
    }

    #[test]
    fn profile_limit_editor_rejects_invalid_capacity_without_mutating_its_draft() {
        for field in [0, 3] {
            for invalid in ["0", "65", "65536", "-1"] {
                let mut form = Form::limits(&GlobalLimits::default(), 9);
                form.fields[field].value = invalid.into();
                assert!(form.values().is_err());
                assert_eq!(form.fields[field].value, invalid);
            }
            for valid in ["1", "50", "64"] {
                let mut form = Form::limits(&GlobalLimits::default(), 9);
                form.fields[field].value = valid.into();
                assert!(form.values().is_ok());
            }
        }
    }
}
