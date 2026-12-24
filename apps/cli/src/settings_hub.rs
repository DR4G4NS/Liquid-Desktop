//! Local settings navigation for daemon preferences and client-side diagnostics.
use super::Theme;
use crate::{Language, safe_text};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use liquid_protocol::{Appearance, Command, Uuid, client::ClientView};
use ratatui::{
    Frame,
    layout::Rect,
    style::Modifier,
    text::{Line, Span},
    widgets::Paragraph,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    None,
    TransferDefaults,
    Profiles,
    Resources,
    Change(Change),
    Browser,
    Back,
    Exit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Change {
    Compact,
    ConfirmExit,
    RememberAndClose,
}

struct Pending {
    id: Uuid,
    sequence: u64,
    close: bool,
}

#[derive(Default)]
pub(super) struct Screen {
    index: usize,
    observed: Option<Appearance>,
    pending: Option<Pending>,
    problem: Option<&'static str>,
}
const CATEGORIES: [Action; 6] = [
    Action::TransferDefaults,
    Action::Profiles,
    Action::Resources,
    Action::Change(Change::Compact),
    Action::Change(Change::ConfirmExit),
    Action::Browser,
];
impl Screen {
    /// The poll may still show the previous revision just after a write.
    /// A validated receipt can drive the next change. It only authorizes an
    /// exit if the user requested one and has not since pressed Escape.
    pub fn observe(&mut self, view: &ClientView) -> bool {
        self.observed = view.snapshot_current().then(|| {
            let snapshot = view.snapshot.appearance;
            view.last_appearance
                .as_ref()
                .and_then(|result| result.result.as_ref().ok())
                .filter(|applied| applied.revision > snapshot.revision)
                .copied()
                .unwrap_or(snapshot)
        });
        let Some(pending) = self.pending.as_ref() else {
            return false;
        };
        let Some(receipt) = view
            .last_appearance
            .as_ref()
            .filter(|r| r.request_id == pending.id && r.completed_command == pending.sequence)
        else {
            return false;
        };
        let close = pending.close;
        self.pending = None;
        match &receipt.result {
            Ok(saved) => close && !saved.confirm_exit,
            Err(failure) => {
                self.problem = Some(if failure.code() == Some("revision_conflict") {
                    "cli-appearance-conflict"
                } else {
                    "appearance-failed"
                });
                false
            }
        }
    }

    pub fn change(&mut self, change: Change, issued: u64) -> Option<Command> {
        if self.pending.is_some() {
            return None;
        }
        let mut desired = self.observed?;
        match change {
            Change::Compact => desired.compact = !desired.compact,
            Change::ConfirmExit => desired.confirm_exit = !desired.confirm_exit,
            Change::RememberAndClose => desired.confirm_exit = false,
        }
        let request_id = Uuid::new_v4();
        self.pending = Some(Pending {
            id: request_id,
            sequence: issued.wrapping_add(1),
            close: change == Change::RememberAndClose,
        });
        self.problem = None;
        Some(Command::SetAppearance {
            request_id,
            expected_revision: desired.revision,
            compact: desired.compact,
            confirm_exit: desired.confirm_exit,
        })
    }

    pub fn failed_send(&mut self) {
        self.pending = None;
        self.problem = Some("appearance-failed");
    }

    pub fn keep_open(&mut self) {
        if let Some(pending) = &mut self.pending {
            // Esc retracts the exit intent only. A sent command can still
            // change the shared preference.
            pending.close = false;
        }
        self.problem = None;
    }

    pub fn saving(&self) -> bool {
        self.pending.is_some()
    }

    pub fn status_key(&self) -> Option<&'static str> {
        if self.saving() {
            Some("appearance-saving")
        } else if self.observed.is_none() {
            Some("resources-tui-no-observation-connect-to-the-daemon")
        } else {
            self.problem
        }
    }

    pub fn handle(&mut self, event: Event) -> Action {
        let Event::Key(key) = event else {
            return Action::None;
        };
        if key.kind == KeyEventKind::Release {
            return Action::None;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Action::Exit;
        }
        match key.code {
            KeyCode::Esc => Action::Back,
            KeyCode::Char('q') => Action::Exit,
            KeyCode::Down | KeyCode::Tab => {
                self.index = (self.index + 1) % CATEGORIES.len();
                Action::None
            }
            KeyCode::Up | KeyCode::BackTab => {
                self.index = (self.index + CATEGORIES.len() - 1) % CATEGORIES.len();
                Action::None
            }
            KeyCode::Home => {
                self.index = 0;
                Action::None
            }
            KeyCode::End => {
                self.index = CATEGORIES.len() - 1;
                Action::None
            }
            KeyCode::Enter | KeyCode::Char(' ')
                if matches!(CATEGORIES[self.index], Action::Change(_)) =>
            {
                if key.kind == KeyEventKind::Press && key.modifiers.is_empty() {
                    CATEGORIES[self.index]
                } else {
                    Action::None
                }
            }
            KeyCode::Enter => CATEGORIES[self.index],
            _ => Action::None,
        }
    }
    pub fn help(&self, language: Language) -> String {
        if matches!(CATEGORIES[self.index], Action::Change(_)) {
            tr(language, "cli-appearance-toggle")
        } else {
            tr(language, "resources-tui-up-down-tab-choose-enter-open")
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
        let clean = |value: &str| {
            safe_text(value)
                .chars()
                .filter(|c| !ascii || !matches!(c, '\u{2066}'..='\u{2069}'))
                .map(|c| crate::tui::terminal_char(c, ascii))
                .collect::<String>()
        };
        let switch = |value| {
            let Some(value) = value else {
                return "[ - ]".to_owned();
            };
            let label = tr(
                language,
                if value {
                    "appearance-on"
                } else {
                    "appearance-off"
                },
            );
            format!("[ {label} ]")
        };
        let entries = [
            (
                tr(language, "resources-tui-transfer-defaults"),
                tr(
                    language,
                    "resources-tui-new-downloads-accepted-jobs-keep-their-options",
                ),
            ),
            (
                tr(language, "resources-tui-transfer-profiles"),
                tr(
                    language,
                    "resources-tui-reusable-recipes-selected-by-queues",
                ),
            ),
            (
                tr(language, "resources-tui-resources"),
                tr(
                    language,
                    "resources-tui-shared-limits-and-observed-logical-usage",
                ),
            ),
            (
                tr(language, "appearance-compact"),
                switch(self.observed.map(|v| v.compact)),
            ),
            (
                tr(language, "appearance-confirm-exit"),
                switch(self.observed.map(|v| v.confirm_exit)),
            ),
            (
                tr(language, "browser-settings-title"),
                tr(language, "browser-settings-description"),
            ),
        ];
        let rows = usize::from(area.height).max(1);
        let section = theme
            .on_panel(theme.secondary())
            .add_modifier(Modifier::BOLD);
        let mut content = vec![Line::styled(
            clean(&tr(language, "resources-tui-shared-daemon-settings")),
            section,
        )];
        let mut first = 0;
        for (index, (name, description)) in entries.iter().enumerate() {
            if rows >= 17 && index != 0 {
                content.push(Line::default());
            }
            if CATEGORIES[index] == Action::Change(Change::Compact) {
                content.push(Line::styled(
                    clean(&tr(language, "appearance-title")),
                    section,
                ));
            }
            if CATEGORIES[index] == Action::Browser {
                content.push(Line::styled(
                    clean(&tr(language, "browser-settings-local-group")),
                    section,
                ));
            }
            let selected = index == self.index;
            let title_row = content.len();
            let toggle = matches!(CATEGORIES[index], Action::Change(_));
            let label = if toggle {
                format!("{}  {}", clean(description), clean(name))
            } else {
                clean(name)
            };
            let width = area.width.saturating_sub(2);
            let wrapped = |s: String| super::multiselect::wrapped(&[s], width);
            let style = if selected { theme.selected } else { theme.base };
            for (i, mut line) in wrapped(label).into_iter().enumerate() {
                line.spans
                    .insert(0, Span::raw(if selected && i == 0 { "> " } else { "  " }));
                content.push(line.style(style));
            }
            // At 40x14, secondary descriptions yield to the selected item
            // so scrolling never opens on the tail of the previous paragraph.
            let detail = if toggle {
                selected.then(|| {
                    clean(&tr(
                        language,
                        self.status_key().unwrap_or("appearance-hint"),
                    ))
                })
            } else if selected || rows >= 17 {
                Some(clean(description))
            } else {
                None
            };
            if let Some(text) = detail {
                let style = if toggle && self.status_key().is_some() && !self.saving() {
                    theme.warning()
                } else {
                    theme.muted
                };
                for mut line in wrapped(text) {
                    line.spans.insert(0, Span::raw("  "));
                    content.push(line.style(style));
                }
            }
            if selected {
                first = content.len().saturating_sub(rows).min(title_row);
            }
        }
        let lines = content
            .into_iter()
            .skip(first)
            .take(rows)
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(lines), area);
    }
}

fn tr(lang: Language, key: &'static str) -> String {
    super::terminal_translation(lang, key)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use ratatui::{Terminal, backend::TestBackend};
    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }
    #[test]
    fn hub_keeps_categories_and_switches_visible_in_small_ascii_panes() {
        let mut screen = Screen::default();
        assert_eq!(screen.handle(key(KeyCode::Enter)), Action::TransferDefaults);
        screen.handle(key(KeyCode::Tab));
        assert_eq!(screen.handle(key(KeyCode::Enter)), Action::Profiles);
        screen.handle(key(KeyCode::Down));
        assert_eq!(screen.handle(key(KeyCode::Enter)), Action::Resources);
        assert_eq!(screen.handle(Event::Paste(",".into())), Action::None);
        for height in [5, 10] {
            let mut terminal = Terminal::new(TestBackend::new(40, height)).unwrap();
            terminal
                .draw(|frame| {
                    screen.draw(frame, frame.area(), Language::En, Theme::detect(true), true)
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
            assert!(rendered.contains("> Resources"));
        }
        screen.handle(key(KeyCode::End));
        assert_eq!(screen.handle(key(KeyCode::Enter)), Action::Browser);
        screen.handle(key(KeyCode::Home));
        assert_eq!(screen.handle(key(KeyCode::Enter)), Action::TransferDefaults);
        assert_eq!(screen.handle(key(KeyCode::Esc)), Action::Back);
    }
}
