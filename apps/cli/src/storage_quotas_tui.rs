//! Four bounded client fields; Store and protocol own quota arithmetic/policy.
use super::{Field, Language, Theme, configuration};
use crossterm::event::{Event, KeyCode, KeyEventKind};
use liquid_protocol::{
    Command, client::StorageQuotasOutcome, controls::ControlFailure, storage::StorageQuotas,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Paragraph, Wrap},
};

#[derive(Clone, Debug)]
pub(super) enum EditorError {
    Local(&'static str),
    Failure(ControlFailure),
}

pub(super) struct Editor {
    pub fields: [Field; 4],
    pub focus: usize,
    pub revision: u64,
    pub baseline: StorageQuotas,
    pub pending_after: Option<u64>,
    pub comparison: Option<usize>,
    pub error: Option<EditorError>,
    pub notice: Option<&'static str>,
}
impl Editor {
    pub fn new(quotas: &StorageQuotas, revision: u64) -> Self {
        Self {
            fields: quotas.amounts().values().map(|n| {
                let value = n.to_string();
                Field {
                    cursor: value.len(),
                    value,
                }
            }),
            focus: 0,
            revision,
            baseline: quotas.clone(),
            pending_after: None,
            comparison: None,
            error: None,
            notice: None,
        }
    }
    pub fn values(&self) -> Result<StorageQuotas, ()> {
        let values = self.fields.each_ref().map(|field| {
            let value = field.value.trim();
            if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(());
            }
            value.parse::<u64>().map_err(|_| ())
        });
        let [job_json_bytes, metadata_bytes, ledger_bytes, event_bytes] = values;
        let quotas = StorageQuotas {
            job_json_bytes: job_json_bytes?,
            metadata_bytes: metadata_bytes?,
            ledger_bytes: ledger_bytes?,
            event_bytes: event_bytes?,
        };
        quotas.validate().map_err(|_| ())?;
        Ok(quotas)
    }
    pub fn reconcile(&mut self, outcome: Option<&StorageQuotasOutcome>) {
        let (Some(after), Some(outcome)) = (self.pending_after, outcome) else {
            return;
        };
        if outcome.expected_revision != self.revision
            || after.checked_add(1) != Some(outcome.completed_command)
        {
            return;
        }
        let Ok(expected) = self.values() else {
            return;
        };
        let result = outcome
            .result
            .as_ref()
            .map_err(|error| EditorError::Failure(error.clone()))
            .and_then(|applied| {
                if self.revision.checked_add(1) == Some(applied.revision)
                    && applied.quotas == expected
                {
                    Ok(applied)
                } else {
                    Err(EditorError::Local("resources-tui-unexpected-quota-ack"))
                }
            });
        self.pending_after = None;
        match result {
            Ok(applied) => {
                self.revision = applied.revision;
                self.baseline = applied.quotas.clone();
                self.error = None;
                self.notice = Some("resources-tui-quotas-saved");
            }
            Err(error) => {
                self.error = Some(error);
                self.notice = None;
            }
        }
    }
    pub fn failed_send(&mut self, error: String) {
        self.pending_after = None;
        self.error = Some(EditorError::Failure(ControlFailure::local(error, false)));
    }
    pub fn handle(
        &mut self,
        event: Event,
        current: Option<(&StorageQuotas, u64)>,
        after: u64,
        other_pending: bool,
        _lang: Language,
    ) -> Option<Command> {
        if self.pending_after.is_some() {
            return None;
        }
        if let Event::Paste(value) = &event {
            if self.comparison.is_none()
                && let Some(field) = self.fields.get_mut(self.focus)
            {
                field.insert(value.trim_end_matches(['\r', '\n']));
            }
            return None;
        }
        let Event::Key(key) = event else {
            return None;
        };
        if key.kind == KeyEventKind::Release {
            return None;
        }
        if let Some(index) = &mut self.comparison {
            match key.code {
                KeyCode::Esc => self.comparison = None,
                KeyCode::Down => *index = (*index + 1).min(3),
                KeyCode::Up => *index = index.saturating_sub(1),
                KeyCode::Home => *index = 0,
                KeyCode::End => *index = 3,
                _ => {}
            }
            return None;
        }
        match key.code {
            KeyCode::Tab => self.focus = (self.focus + 1) % 8,
            KeyCode::BackTab => self.focus = (self.focus + 7) % 8,
            KeyCode::Enter if self.focus < 4 => self.focus += 1,
            KeyCode::Enter if self.focus == 7 => self.comparison = Some(0),
            KeyCode::Enter if self.focus == 5 => {
                if let Some((_, revision)) = current {
                    self.revision = revision;
                    self.error = None;
                    self.notice = Some("resources-tui-revision-refreshed-four-fields-kept");
                }
            }
            KeyCode::Enter if self.focus == 6 => {
                if let Some((quotas, revision)) = current {
                    let focus = self.focus;
                    *self = Self::new(quotas, revision);
                    self.focus = focus;
                }
            }
            KeyCode::Enter => {
                if other_pending {
                    self.error = Some(EditorError::Local(
                        "resources-tui-wait-for-resource-confirmation-fields-are-kept",
                    ));
                    return None;
                }
                let Some((_, revision)) = current else {
                    self.error = Some(EditorError::Local(
                        "resources-tui-refresh-the-daemon-observation-before-applying",
                    ));
                    return None;
                };
                if revision != self.revision {
                    self.error = Some(EditorError::Local(
                        "resources-tui-quotas-changed-compare-and-refresh-the-revision",
                    ));
                    return None;
                }
                let Ok(quotas) = self.values() else {
                    self.error = Some(EditorError::Local(
                        "resources-tui-use-whole-bytes-from-65536-to-1099511627776",
                    ));
                    return None;
                };
                self.pending_after = Some(after);
                self.error = None;
                self.notice = None;
                return Some(Command::SetStorageQuotas {
                    quotas,
                    expected_revision: self.revision,
                });
            }
            _ => {
                if let Some(field) = self.fields.get_mut(self.focus) {
                    field.key(key);
                }
            }
        }
        None
    }
    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        current: Option<(&StorageQuotas, u64)>,
        lang: Language,
        visuals: (Theme, bool, bool),
    ) {
        let (theme, ascii, other_pending) = visuals;
        let [caption, body, message] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .areas(area);
        frame.render_widget(
            Paragraph::new(display(
                &msg(
                    lang,
                    "resources-tui-quota-caption",
                    &[
                        (
                            "revision",
                            liquid_i18n::Arg::Text(&self.revision.to_string()),
                        ),
                        (
                            "observed",
                            liquid_i18n::Arg::Text(&current.map_or_else(
                                || tr(lang, "resources-tui-na"),
                                |(_, revision)| format!("r{revision}"),
                            )),
                        ),
                    ],
                ),
                ascii,
                true,
            ))
            .style(theme.muted),
            caption,
        );
        if let Some(index) = self.comparison {
            let observed = current.map(|(quotas, _)| quotas.amounts().values());
            let base = self.baseline.amounts().values();
            let lines = (index..4)
                .flat_map(|i| {
                    [
                        Line::from(Self::labels(lang)[i].clone()),
                        Line::from(display(
                            &msg(
                                lang,
                                "resources-tui-quota-baseline-current",
                                &[
                                    ("base", liquid_i18n::Arg::Text(&base[i].to_string())),
                                    (
                                        "current",
                                        liquid_i18n::Arg::Text(&observed.map_or_else(
                                            || tr(lang, "resources-tui-na"),
                                            |values| values[i].to_string(),
                                        )),
                                    ),
                                ],
                            ),
                            ascii,
                            false,
                        )),
                        Line::from(display(
                            &msg(
                                lang,
                                "resources-tui-edited-value",
                                &[(
                                    "value",
                                    liquid_i18n::Arg::Message(&liquid_i18n::display_value(
                                        &self.fields[i].value,
                                    )),
                                )],
                            ),
                            ascii,
                            false,
                        )),
                    ]
                })
                .collect::<Vec<_>>();
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), body);
        } else {
            let mut labels = Self::labels(lang).to_vec();
            labels.extend([
                tr(lang, "resources-tui-apply"),
                tr(lang, "resources-tui-refresh-revision"),
                tr(lang, "resources-tui-discard-edit"),
                tr(lang, "resources-tui-compare-baseline-current-edited"),
            ]);
            let labels = labels.iter().map(String::as_str).collect::<Vec<_>>();
            configuration::field_rows(
                frame,
                body,
                &self.fields,
                &labels,
                self.focus,
                (theme, ascii, self.pending_after.is_some() || other_pending),
            );
        }
        let text = match &self.error {
            Some(EditorError::Local(key)) => tr(lang, key),
            Some(EditorError::Failure(failure)) => {
                liquid_i18n::resource_failure(crate::downloads::locale(lang), failure)
            }
            None => tr(
                lang,
                self.notice
                    .unwrap_or("resources-tui-lowering-preserves-credit-no-file-deletion"),
            ),
        };
        frame.render_widget(
            Paragraph::new(display(&text, ascii, false))
                .style(if self.error.is_some() {
                    theme.error
                } else {
                    theme.muted
                })
                .wrap(Wrap { trim: true }),
            message,
        );
    }
    fn labels(lang: Language) -> [String; 4] {
        [
            "resources-tui-quota-job-json",
            "resources-tui-quota-metadata",
            "resources-tui-quota-ledger",
            "resources-tui-events-b",
        ]
        .map(|key| tr(lang, key))
    }
}

fn display(value: &str, ascii: bool, multiline: bool) -> String {
    value
        .chars()
        .filter(|c| !ascii || !matches!(c, '\u{2066}'..='\u{2069}'))
        .map(|c| {
            if c == '\n' && multiline {
                c
            } else if c.is_control() {
                ' '
            } else {
                crate::tui::terminal_char(c, ascii)
            }
        })
        .collect()
}

fn tr(lang: Language, key: &'static str) -> String {
    super::terminal_translation(lang, key)
}
fn msg(lang: Language, key: &'static str, args: &[(&'static str, liquid_i18n::Arg<'_>)]) -> String {
    liquid_i18n::format(crate::downloads::locale(lang), key, args)
}
#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::client::{AppliedStorageQuotas, StorageQuotasOutcome};

    #[test]
    fn quota_failure_relocalizes_without_losing_problem_draft_cas_or_explicit_retry_identity() {
        use ratatui::{Terminal, backend::TestBackend};
        let quotas = StorageQuotas::default();
        let mut editor = Editor::new(&quotas, 7);
        editor.fields[0].value = "65536".into();
        editor.fields[0].cursor = editor.fields[0].value.len();
        editor.focus = 4;
        let event = || Event::Key(crossterm::event::KeyEvent::from(KeyCode::Enter));
        let original_command = editor
            .handle(event(), Some((&quotas, 7)), 9, false, Language::Es)
            .unwrap();
        let expected = serde_json::to_value(&original_command).unwrap();
        let problem = liquid_protocol::Problem::new(
            "revision_conflict",
            "PUBLIC_QUOTA_ERROR",
            "PUBLIC_QUOTA_ACTION",
        );
        editor.reconcile(Some(&StorageQuotasOutcome {
            completed_command: 11,
            expected_revision: 7,
            result: Err(ControlFailure::from_problem(problem.clone(), false)),
        }));
        assert_eq!(editor.pending_after, Some(9));
        editor.reconcile(Some(&StorageQuotasOutcome {
            completed_command: 10,
            expected_revision: 7,
            result: Err(ControlFailure::from_problem(problem.clone(), false)),
        }));
        assert!(
            matches!(&editor.error, Some(EditorError::Failure(failure)) if failure.problem.as_ref() == Some(&problem) && !failure.indeterminate)
        );
        for (lang, ascii) in [(Language::Es, false), (Language::En, true)] {
            for (width, height) in [(40, 14), (120, 30)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        editor.draw(
                            frame,
                            frame.area(),
                            Some((&quotas, 8)),
                            lang,
                            (Theme::detect(true), ascii, false),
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
                    "Quotas; draft"
                } else {
                    "Cuotas; borrador"
                }));
                assert!(
                    rendered.contains(if lang.english() { "Compare" } else { "Compara" }),
                    "the current language keeps the conflict action visible: {rendered}"
                );
                assert!(!rendered.contains("resources-tui-"));
                if ascii {
                    assert!(rendered.is_ascii());
                    assert!(!rendered.contains('?'));
                }
            }
            assert_eq!(editor.fields[0].value, "65536");
            assert_eq!(editor.focus, 4);
            assert_eq!(editor.revision, 7);
            assert_eq!(editor.baseline, quotas);
            assert!(editor.pending_after.is_none());
        }
        let retry = editor
            .handle(event(), Some((&quotas, 7)), 10, false, Language::En)
            .unwrap();
        assert_eq!(serde_json::to_value(retry).unwrap(), expected);
        assert_eq!(editor.pending_after, Some(10));
    }
    #[test]
    fn exact_quota_ack_is_required_and_other_commands_or_reservation_reads_do_not_confirm() {
        let q = StorageQuotas::default();
        let mut editor = Editor::new(&q, 7);
        editor.focus = 4;
        let event = || Event::Key(crossterm::event::KeyEvent::from(KeyCode::Enter));
        assert!(matches!(
            editor.handle(event(), Some((&q, 7)), 9, false, Language::En),
            Some(Command::SetStorageQuotas {
                expected_revision: 7,
                ..
            })
        ));
        editor.reconcile(None);
        assert_eq!(editor.pending_after, Some(9));
        editor.reconcile(Some(&StorageQuotasOutcome {
            completed_command: 11,
            expected_revision: 7,
            result: Ok(AppliedStorageQuotas {
                quotas: q.clone(),
                revision: 8,
            }),
        }));
        assert_eq!(editor.pending_after, Some(9));
        editor.reconcile(Some(&StorageQuotasOutcome {
            completed_command: 10,
            expected_revision: 6,
            result: Ok(AppliedStorageQuotas {
                quotas: q.clone(),
                revision: 8,
            }),
        }));
        assert_eq!(editor.pending_after, Some(9));
        editor.reconcile(Some(&StorageQuotasOutcome {
            completed_command: 10,
            expected_revision: 7,
            result: Ok(AppliedStorageQuotas {
                quotas: q.clone(),
                revision: 8,
            }),
        }));
        assert_eq!(editor.pending_after, None);
        assert_eq!(editor.revision, 8);
    }
    #[test]
    fn lowering_quota_and_conflicts_preserve_fields_focus_and_other_pending_owner() {
        let q = StorageQuotas::default();
        let mut editor = Editor::new(&q, 2);
        editor.fields[0].value = "65536".into();
        editor.focus = 4;
        let event = || Event::Key(crossterm::event::KeyEvent::from(KeyCode::Enter));
        assert!(
            editor
                .handle(event(), Some((&q, 2)), 3, true, Language::En)
                .is_none()
        );
        assert_eq!(editor.pending_after, None);
        assert_eq!(editor.focus, 4);
        assert_eq!(editor.fields[0].value, "65536");
        assert!(
            editor
                .handle(event(), Some((&q, 3)), 3, false, Language::En)
                .is_none()
        );
        assert!(editor.error.is_some());
        editor.focus = 5;
        editor.handle(event(), Some((&q, 3)), 3, false, Language::En);
        assert_eq!(editor.fields[0].value, "65536");
        assert_eq!(editor.focus, 5);
        assert_eq!(editor.baseline, q);
        assert_eq!(editor.revision, 3);
    }
}
