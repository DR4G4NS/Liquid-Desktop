//! Catalog scope controls, separate from the queue used by a new acceptance.
use super::Theme;
use crate::{Language, safe_text};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use liquid_protocol::{JobState, Snapshot, Uuid, catalog::JobFilter, queues::MAX_QUEUES};
use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Paragraph, Wrap},
};

pub(super) fn next_filter(current: &JobFilter) -> JobFilter {
    JobFilter::State(match current {
        JobFilter::All => JobState::Held,
        JobFilter::State(JobState::Held) => JobState::Queued,
        JobFilter::State(JobState::Queued) => JobState::Transferring,
        JobFilter::State(JobState::Transferring) => JobState::Pausing,
        JobFilter::State(JobState::Pausing) => JobState::Paused,
        JobFilter::State(JobState::Paused) => JobState::Cancelling,
        JobFilter::State(JobState::Cancelling) => JobState::Finalizing,
        JobFilter::State(JobState::Finalizing) => JobState::Completed,
        JobFilter::State(JobState::Completed) => JobState::Cancelled,
        JobFilter::State(JobState::Cancelled) => JobState::Failed,
        JobFilter::State(JobState::Failed) => JobState::Interrupted,
        JobFilter::State(JobState::Interrupted) => return JobFilter::All,
    })
}

pub(super) enum Action {
    None,
    Select(Option<Uuid>),
    Back,
    Exit,
}
pub(super) struct QueueFilter {
    entries: Vec<(Option<Uuid>, String)>,
    index: usize,
}
impl QueueFilter {
    pub fn new(snapshot: &Snapshot, current: Option<Uuid>, language: Language) -> Self {
        let mut entries = vec![(
            None,
            crate::downloads::tr(language, "downloads-gui-all-queues"),
        )];
        entries.extend(
            snapshot
                .queues
                .iter()
                .take(MAX_QUEUES)
                .map(|entry| (Some(entry.queue.id), entry.queue.config.name.clone())),
        );
        if let Some(id) = current
            && !entries.iter().any(|(candidate, _)| *candidate == Some(id))
        {
            entries.push((
                Some(id),
                liquid_i18n::format(
                    crate::downloads::locale(language),
                    "downloads-help-filter-missing",
                    &[("id", liquid_i18n::Arg::Text(&id.to_string()))],
                ),
            ));
        }
        let index = entries
            .iter()
            .position(|(id, _)| *id == current)
            .unwrap_or(0);
        Self { entries, index }
    }
    pub fn handle(&mut self, event: Event) -> Action {
        let Event::Key(key) = event else {
            return Action::None;
        };
        if key.kind == KeyEventKind::Release {
            return Action::None;
        }
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Exit,
            KeyCode::Char('q') => Action::Exit,
            KeyCode::Esc => Action::Back,
            KeyCode::Up | KeyCode::Char('k') => {
                self.index = self.index.saturating_sub(1);
                Action::None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.index = self
                    .index
                    .saturating_add(1)
                    .min(self.entries.len().saturating_sub(1));
                Action::None
            }
            KeyCode::Home => {
                self.index = 0;
                Action::None
            }
            KeyCode::End => {
                self.index = self.entries.len().saturating_sub(1);
                Action::None
            }
            KeyCode::PageDown => {
                self.index = self
                    .index
                    .saturating_add(10)
                    .min(self.entries.len().saturating_sub(1));
                Action::None
            }
            KeyCode::PageUp => {
                self.index = self.index.saturating_sub(10);
                Action::None
            }
            KeyCode::Enter => Action::Select(self.entries[self.index].0),
            _ => Action::None,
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
                .filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
                .map(|c| crate::tui::terminal_char(c, ascii))
                .collect::<String>()
        };
        let height = usize::from(area.height).saturating_sub(2).max(1);
        let start = self
            .index
            .saturating_sub(height / 2)
            .min(self.entries.len().saturating_sub(height));
        let mut lines = vec![
            Line::from(clean(&crate::downloads::tr(
                language,
                "downloads-help-filter-scope",
            ))),
            Line::default(),
        ];
        for (index, (_, name)) in self.entries.iter().enumerate().skip(start).take(height) {
            let line = Line::from(format!(
                "{} {}",
                if index == self.index { ">" } else { " " },
                clean(name)
            ));
            lines.push(if index == self.index {
                line.style(theme.selected)
            } else {
                line.style(theme.base)
            });
        }
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
    }
}
