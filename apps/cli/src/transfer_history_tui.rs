//! The profile has separate HTTP, file-transfer and torrent registries.
//! Their recent entries never become an HTTP selection, page or command.
use super::{
    App, ClientView, Frame, Language, Line, Mode, Modifier, Paragraph, Rect, Snapshot, Span,
    catalog::fit_name,
    chrome::{columns, fit},
    terminal_label,
};
use liquid_protocol::{tool_forms::Group, transfer_history::RecentTransfer};

impl App {
    pub(super) fn history_visible(&self) -> bool {
        let query = self.catalog.query();
        matches!(self.mode, Mode::Downloads)
            && !self.small
            && self.can_open_commands()
            && self.search.value == query.search
    }

    pub(super) fn poll_history(&mut self, view: &ClientView) {
        if !view.snapshot_current() {
            self.history.clear();
            return;
        }
        // The catalog only adopts a query after receiving the matching page.
        // Unsaved search text must never filter either protocol registry.
        let visible = self.history_visible() && self.catalog.page().is_some();
        if visible {
            self.history.set_query(self.catalog.query());
        }
        self.history.poll(&self.profile, &view.snapshot, visible);
    }

    pub(super) fn history_primary(&self, snapshot: &Snapshot) -> bool {
        self.history_visible()
            && self
                .catalog
                .page()
                .is_some_and(|page| page.entries.is_empty())
            && (!self.history.rows().is_empty()
                || self.history.unavailable()
                || (self.history.pending() && snapshot.background.running().next().is_none()))
    }

    /// The navigation row is already reserved, even at 40x14. In a mixed
    /// profile the HTTP table and its contextual controls keep every cell.
    pub(super) fn history_navigation(&self, width: usize) -> Option<String> {
        if !self.history_visible()
            || self
                .catalog
                .page()
                .is_none_or(|page| page.entries.is_empty())
            || (self.history.rows().is_empty() && !self.history.unavailable())
        {
            return None;
        }
        let links = self.history_links(width.saturating_sub(7));
        Some(if self.history.unavailable() {
            format!("{links}  ! F5")
        } else {
            links
        })
    }

    fn history_links(&self, width: usize) -> String {
        let count = |group| match self.history.count(group) {
            0 if self.history.pending() || self.history.unavailable() => String::new(),
            n => format!(" ({n})"),
        };
        let files = count(Group::Files);
        let torrents = count(Group::Torrents);
        let labels = format!(
            "1 {}{files}   2 {}{torrents}",
            self.tr("tools-group-files"),
            self.tr("tools-group-torrents")
        );
        if columns(&labels) <= width {
            labels
        } else {
            format!("1 FTP/SFTP{files}  2 BitTorrent{torrents}")
        }
    }

    pub(super) fn draw_history(&self, frame: &mut Frame, area: Rect, snapshot: &Snapshot) {
        let width = usize::from(area.width);
        let rows = self.history.rows();
        let mut lines = Vec::new();
        if usize::from(area.height) > 1 + 2 * rows.len() || area.width >= 65 {
            lines.push(Line::styled(
                fit(&self.tr("activity-recent"), width, self.ascii),
                self.theme.base.add_modifier(Modifier::BOLD),
            ));
        }
        lines.push(self.theme.shortcuts(&self.history_links(width)));
        if self.history.unavailable() {
            lines.push(Line::styled(
                fit(
                    &format!("F5  {}", self.tr("activity-history-error")),
                    width,
                    self.ascii,
                ),
                self.theme.warning(),
            ));
        } else if self.history.pending() {
            lines.push(Line::styled(
                self.tr("downloads-tui-loading"),
                self.theme.muted,
            ));
        }
        let other = snapshot
            .background
            .running()
            .filter(|(group, _)| !matches!(group, Group::Files | Group::Torrents))
            .map(|(group, n)| {
                self.localized(&liquid_i18n::running_tool_label(self.locale(), group, n))
            })
            .collect::<Vec<_>>();
        if !other.is_empty() {
            lines.push(Line::styled(
                fit(&format!("F10  {}", other.join("   ")), width, self.ascii),
                self.theme.accent,
            ));
        }
        let mut room = usize::from(area.height).saturating_sub(lines.len());
        if !snapshot.appearance.compact && room > 2 * rows.len() {
            lines.push(Line::default());
            room -= 1;
        }
        lines.extend(self.recent_lines(rows, width, room, snapshot.appearance.compact));
        frame.render_widget(Paragraph::new(lines), area);
    }

    fn recent_lines(
        &self,
        rows: &[RecentTransfer],
        width: usize,
        height: usize,
        compact: bool,
    ) -> Vec<Line<'static>> {
        let language = if self.ascii {
            Language::En
        } else {
            self.locale()
        };
        let two_lines = width < 65 && height >= 2 * rows.len();
        let spaced = !compact && !two_lines && height >= 2 * rows.len();
        let mut lines = Vec::new();
        for row in rows.iter().take(height) {
            let name = self.localized(&liquid_i18n::recent_title(row, language));
            let caption = self.localized(&terminal_label(
                language,
                liquid_i18n::recent_caption(row, language),
            ));
            let style = if row.complete() {
                self.theme.success
            } else if row.failed() {
                self.theme.error
            } else if row.active() {
                self.theme.accent
            } else {
                self.theme.secondary()
            };
            let bold = self.theme.base.add_modifier(Modifier::BOLD);
            if two_lines {
                lines.push(Line::styled(fit_name(&name, width, self.ascii), bold));
                lines.push(Line::styled(fit(&caption, width, self.ascii), style));
            } else {
                let available = width.saturating_sub(2);
                let title_width = (width / 3).max(available.saturating_sub(columns(&caption)));
                let title = fit_name(&name, title_width, self.ascii);
                let caption = fit(
                    &caption,
                    available.saturating_sub(columns(&title)),
                    self.ascii,
                );
                let gap = width.saturating_sub(columns(&title) + columns(&caption));
                lines.push(Line::from(vec![
                    Span::styled(title, bold),
                    Span::raw(" ".repeat(gap)),
                    Span::styled(caption, style),
                ]));
                if spaced {
                    lines.push(Line::default());
                }
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::{Effect, Event, KeyCode, KeyModifiers};
    use crossterm::event::KeyEvent;
    use liquid_protocol::{
        Command, Reply, Uuid,
        file_transfers::{FileJob, FileState, FileTransferReply, FileTransferRequest},
        torrents::{TorrentReply, TorrentRequest, TorrentState, TorrentSummary},
    };

    fn press(app: &mut App, code: KeyCode) -> Effect {
        app.handle(
            Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
            &Snapshot::default(),
        )
    }

    #[test]
    fn direct_protocol_lists_return_to_the_same_http_selection() {
        let mut app = App::new(Language::En, true, false);
        let selected = Uuid::new_v4();
        app.selection = Some(selected);
        for digit in ['1', '2'] {
            for code in [KeyCode::Char(digit), KeyCode::F(5)] {
                let reply = match (digit, press(&mut app, code)) {
                    ('1', Effect::Tool(Command::FileTransfer(FileTransferRequest::List))) => {
                        Reply::FileTransfer(FileTransferReply::Jobs(vec![]))
                    }
                    ('2', Effect::Tool(Command::Torrent(TorrentRequest::List))) => {
                        Reply::Torrent(TorrentReply::Jobs(vec![]))
                    }
                    _ => panic!("Expected only the requested read-only list"),
                };
                assert!(app.tools.open);
                app.tools.receive(Ok(reply), Language::En);
            }
            press(&mut app, KeyCode::Esc);
            assert!(!app.tools.open);
            assert_eq!(app.selection, Some(selected));
            assert!(matches!(app.mode, Mode::Downloads));
        }
    }

    #[test]
    fn numeric_shortcuts_leave_search_and_modal_input_alone() {
        let mut app = App::new(Language::En, true, false);
        press(&mut app, KeyCode::Char('/'));
        for digit in ['1', '2'] {
            press(&mut app, KeyCode::Char(digit));
        }
        assert_eq!(app.search.value, "12");
        assert!(!app.tools.open);
        assert!(!app.history_visible());
        press(&mut app, KeyCode::Esc);
        assert!(!app.history_visible()); // The draft remains visible.
        app.search = Default::default();
        assert!(app.history_visible());
        app.multi.open = true;
        assert!(!app.history_visible());
        app.multi.open = false;
        app.small = true;
        assert!(!app.history_visible());
        app.small = false;
        app.mode = Mode::ConfirmExit;
        assert!(!app.history_visible());
    }

    #[test]
    fn recent_names_and_localized_states_fit_without_paths_or_internal_ids() {
        let file = FileJob {
            id: Uuid::new_v4(),
            state: FileState::Completed,
            protocol: "sftp".into(),
            source: Some("private-host".into()),
            placement: Default::default(),
            durable_bytes: 2048,
            max_bytes: 999_999,
            output: "private/data.bin".into(),
            sha256: None,
            reference_verified: false,
            resume_with_reference: false,
            error: None,
        };
        let torrent = TorrentSummary {
            id: Uuid::new_v4(),
            name: Some("collection".into()),
            state: TorrentState::Downloading,
            available: false,
            received: 1024,
            wanted: 2048,
        };
        let rows = [RecentTransfer::from(&file), RecentTransfer::from(&torrent)];
        for (locale, ascii) in [
            (Language::En, true),
            (Language::Es, false),
            (Language::PtBr, false),
            (Language::Ar, false),
        ] {
            let app = App::new(locale, true, ascii);
            for (width, height, compact) in [
                (40, 4, false),
                (40, 4, true),
                (80, 10, false),
                (80, 4, true),
            ] {
                let lines = app.recent_lines(&rows, width, height, compact);
                assert!(lines.len() <= height && lines.iter().all(|line| line.width() <= width));
                let text = lines
                    .iter()
                    .map(Line::to_string)
                    .collect::<Vec<_>>()
                    .join("\n");
                for label in ["data.bin", "collection", "SFTP", "BitTorrent"] {
                    assert!(text.contains(label), "{text}");
                }
                assert!(text.contains(&app.tr("tools-files-completed")), "{text}");
                assert!(
                    text.contains(&app.tr("tools-torrents-downloading")),
                    "{text}"
                );
                assert!(!text.contains("private"));
                assert!(!text.contains(&file.id.to_string()));
                assert!(!text.contains(&torrent.id.to_string()));
                assert!(!ascii || text.is_ascii());
            }
        }
    }
}
