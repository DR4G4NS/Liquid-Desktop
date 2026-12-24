use super::{Effect, Field, Mode};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use liquid_protocol::browser_integration::setup::{Operation, Outcome, Setup, SetupError};
use liquid_protocol::browser_integration::{BrowserStatus, DiagnosticError, DiagnosticWorker};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::Paragraph,
};
use std::path::PathBuf;

#[derive(Default)]
pub(super) struct Screen {
    worker: DiagnosticWorker,
    setup: Setup,
    refresh_after_setup: bool,
    profile: String,
    intake: Option<Field>,
    outcome: Option<Outcome>,
    setup_error: Option<SetupError>,
    last_status: Option<BrowserStatus>,
    error: Option<DiagnosticError>,
    scroll: usize,
    max_scroll: usize,
}

impl Screen {
    pub(super) fn refresh(&mut self, profile: &str) {
        self.profile = profile.to_owned();
        if self.worker.is_busy() {
            return;
        }
        self.scroll = 0;
        self.error = self.worker.start(profile).err();
    }

    fn start(&mut self, op: Operation) {
        if self.setup.busy() || self.profile.is_empty() {
            return;
        }
        self.scroll = 0;
        self.outcome = None;
        self.setup_error = self.setup.start(&self.profile, op).err();
    }

    pub(super) fn poll(&mut self) {
        if let Some(result) = self.setup.poll() {
            match result {
                Ok(outcome) => {
                    if matches!(outcome, Outcome::Installed | Outcome::Removed) {
                        self.refresh_after_setup = true;
                    }
                    self.outcome = Some(outcome);
                    self.setup_error = None;
                }
                Err(e) => self.setup_error = Some(e),
            }
        }
        if let Some(result) = self.worker.take_result() {
            match result {
                Ok(status) => {
                    self.last_status = Some(status);
                    self.error = None;
                }
                Err(error) => self.error = Some(error),
            }
        }
        if self.refresh_after_setup && !self.worker.is_busy() {
            self.refresh_after_setup = false;
            self.scroll = 0;
            self.error = self.worker.start(&self.profile).err();
        }
    }

    pub(super) fn handle(&mut self, event: Event, mode: &mut Mode) -> Effect {
        if let (Some(field), Event::Paste(text)) = (&mut self.intake, &event) {
            field.insert(text);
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
        if let Some(field) = &mut self.intake {
            match (key.code, key.modifiers) {
                (KeyCode::Esc, KeyModifiers::NONE) => self.intake = None,
                (KeyCode::Enter, KeyModifiers::NONE) if key.kind == KeyEventKind::Press => {
                    let intake = PathBuf::from(&field.value);
                    self.intake = None;
                    self.start(Operation::Plan { intake });
                }
                _ => field.key(key),
            }
            return Effect::None;
        }
        if !key.modifiers.is_empty() {
            return Effect::None;
        }
        match key.code {
            KeyCode::Char('q') => return Effect::Exit,
            KeyCode::Esc if self.outcome.is_some() || self.setup_error.is_some() => {
                self.outcome = None;
                self.setup_error = None;
                self.scroll = 0;
            }
            KeyCode::Esc => *mode = Mode::SettingsHome,
            KeyCode::Char('p') if !self.setup.busy() && key.kind == KeyEventKind::Press => {
                self.outcome = None;
                self.setup_error = None;
                self.scroll = 0;
                self.intake = Some(Field::default());
            }
            KeyCode::Char('r') if !self.setup.busy() && key.kind == KeyEventKind::Press => {
                self.start(Operation::ReviewRemoval)
            }
            KeyCode::Char('y') if !self.setup.busy() && key.kind == KeyEventKind::Press => {
                let op = match self.outcome.as_ref() {
                    Some(Outcome::Plan(plan)) if plan.applicable => {
                        Some(Operation::Apply(plan.clone()))
                    }
                    Some(Outcome::Removal { installation_id }) => Some(Operation::Remove {
                        installation_id: *installation_id,
                    }),
                    _ => None,
                };
                if let Some(op) = op {
                    self.start(op);
                }
            }
            KeyCode::F(5) if !self.worker.is_busy() && key.kind == KeyEventKind::Press => {
                return Effect::ReadBrowserStatus;
            }
            KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Down => self.scroll = self.scroll.saturating_add(1).min(self.max_scroll),
            KeyCode::Home => self.scroll = 0,
            KeyCode::End => self.scroll = self.max_scroll,
            _ => {}
        }
        Effect::None
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect, locale: liquid_i18n::Locale, ascii: bool) {
        let label = |key| liquid_i18n::text(locale, key);
        let mut lines = Vec::new();
        if let Some(outcome) = &self.outcome {
            lines.extend(liquid_i18n::setup_lines(locale, outcome));
        }
        if let Some(e) = self.setup_error.as_ref() {
            lines.push(liquid_i18n::setup_error(locale, *e));
        }
        if self.setup.busy() {
            lines.push(label("browser-status-loading"));
        } else {
            let action = match &self.outcome {
                Some(Outcome::Plan(plan)) if plan.applicable => Some("browser-setup-apply"),
                Some(Outcome::Removal { .. }) => Some("browser-setup-remove"),
                _ => None,
            };
            if let Some(action) = action {
                lines.insert(
                    0,
                    format!(
                        "y {}   Esc {}",
                        label(action),
                        label("browser-setup-cancel")
                    ),
                );
            } else if matches!(self.outcome, Some(Outcome::Plan(_))) {
                lines.insert(0, format!("Esc {}", label("browser-setup-cancel")));
            } else {
                lines.insert(
                    0,
                    format!(
                        "p {}   r {}",
                        label("browser-setup-plan"),
                        label("browser-setup-review-removal")
                    ),
                );
            }
        }
        let separate = lines.len();
        if let Some(error) = self.error {
            lines.push(liquid_i18n::browser_diagnostic_error(locale, error));
        } else if self.worker.is_busy() {
            lines.push(liquid_i18n::text(locale, "browser-status-loading"));
        }
        if let Some(status) = &self.last_status {
            if lines.len() > separate {
                lines.push(liquid_i18n::text(locale, "browser-status-last"));
            }
            lines.extend(liquid_i18n::browser_status_lines(locale, status));
        } else if lines.len() == separate {
            lines.push(liquid_i18n::text(locale, "browser-status-idle"));
        }
        for line in &mut lines {
            *line = line
                .chars()
                .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
                .map(|c| match c {
                    '…' if ascii => '.',
                    _ => crate::tui::terminal_char(c, ascii),
                })
                .collect();
        }
        let wrapped = super::multiselect::wrapped(&lines, area.width);
        self.max_scroll = wrapped.len().saturating_sub(usize::from(area.height));
        self.scroll = self.scroll.min(self.max_scroll);
        frame.render_widget(
            Paragraph::new(wrapped).scroll((self.scroll as u16, 0)),
            area,
        );
    }
}

impl super::App {
    pub(super) fn draw_browser_settings(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        locale: liquid_i18n::Locale,
    ) {
        if let Some(field) = &self.browser_status.intake {
            let [field_area, hints] =
                Layout::vertical([Constraint::Length(2), Constraint::Min(0)]).areas(area);
            let label = |key| liquid_i18n::text(locale, key);
            self.draw_field(
                frame,
                field_area,
                field,
                &label("browser-setup-intake"),
                true,
            );
            let keys = format!(
                "Enter {}   Esc {}",
                label("browser-setup-plan"),
                label("browser-setup-cancel")
            );
            self.theme.footer(frame, hints, &keys);
        } else {
            self.browser_status.draw(frame, area, locale, self.ascii);
        }
    }
}
