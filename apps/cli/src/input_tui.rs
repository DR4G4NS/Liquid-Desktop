//! Shared single-line editors. The viewport never changes the draft or the
//! byte offset used to insert, delete and move over grapheme clusters.
use super::{
    App, Block, Field, Frame, Line, Modifier, Paragraph, Rect, Span, Style, chrome, configuration,
};
use ratatui::widgets::{BorderType, Padding};
use unicode_segmentation::UnicodeSegmentation;

/// Return the longest suffix that fits, without splitting a wide grapheme.
fn tail(text: &str, width: usize) -> &str {
    let mut available = width;
    let mut start = text.len();
    for (index, grapheme) in text.grapheme_indices(true).rev() {
        let Some(rest) = available.checked_sub(chrome::columns(grapheme)) else {
            break;
        };
        available = rest;
        start = index;
    }
    &text[start..]
}

/// Keep the beginning of a link or drive path and the end of the filename
/// when previewing a long value, even if the cursor is still at Home.
pub(super) fn preview(value: &str, width: usize, ascii: bool) -> String {
    if width < 12 || chrome::columns(value) <= width {
        return chrome::fit(value, width, ascii);
    }
    let end = tail(value, width / 2);
    format!(
        "{}{end}",
        chrome::fit(value, width - chrome::columns(end), ascii)
    )
}

impl App {
    fn rich_fields(&self) -> bool {
        !self.ascii && !self.screen_reader && self.theme.base.bg.is_some()
    }

    /// Bound the visual line length on a wide display. Keep the entire
    /// viewport available for short screens and plain/linear output.
    pub(super) fn form_area(&self, area: Rect) -> Rect {
        if !self.rich_fields() || area.width < 64 {
            return area;
        }
        let width = (area.width - 6).min(96);
        let top = area.height.saturating_sub(18) / 3;
        Rect::new(
            area.x + (area.width - width) / 2,
            area.y + top,
            width,
            area.height - top,
        )
    }

    pub(super) fn form_button(
        &self,
        mut label: String,
        position: usize,
        focus: Option<usize>,
    ) -> Span<'static> {
        let theme = self.theme;
        let selected = focus == Some(position);
        let style = match (focus, selected, position) {
            (None, _, _) => theme.muted,
            (_, true, _) => theme.action(),
            (_, _, 2) => theme.on_panel(theme.accent),
            (_, _, 3) => theme.on_panel(theme.secondary()),
            _ => theme.muted,
        };
        // The catalogues also supply plain terminal brackets. Use their
        // cells for equal padding and a persistent focus cue in color mode.
        if self.rich_fields()
            && let Some(text) = label.strip_prefix("[ ").and_then(|s| s.strip_suffix(" ]"))
        {
            label = format!("{} {text}  ", if selected { "›" } else { " " });
        }
        Span::styled(label, style)
    }

    /// The complete link is editable only while focused. Never repeat a
    /// signed query or a MEGA key in the preview.
    pub(super) fn draw_link_field(
        &self,
        frame: &mut Frame,
        area: Rect,
        field: &Field,
        label: &str,
        focused: bool,
    ) {
        if !focused && let Some((url, _)) = field.value.split_once(['?', '#']) {
            let suffix = if self.ascii { "..." } else { "…" };
            let masked = configuration::field(format!("{url}{suffix}"));
            self.draw_field(frame, area, &masked, label, false);
        } else {
            self.draw_input(
                frame,
                area,
                field,
                label,
                focused,
                Some("forms-gui-link-hint"),
            );
        }
    }

    pub(super) fn draw_field(
        &self,
        frame: &mut Frame,
        area: Rect,
        field: &Field,
        label: &str,
        focused: bool,
    ) {
        self.draw_input(frame, area, field, label, focused, None);
    }

    pub(super) fn draw_input(
        &self,
        frame: &mut Frame,
        area: Rect,
        field: &Field,
        label: &str,
        focused: bool,
        placeholder: Option<&'static str>,
    ) {
        if area.is_empty() {
            return;
        }
        let theme = self.theme;
        let rich = self.rich_fields();
        let heading = if focused { theme.accent } else { theme.muted };
        let marker = if focused { "> " } else { "" };
        let value =
            if rich && area.height >= 3 && chrome::columns(label) + 6 <= usize::from(area.width) {
                let edge = if focused { theme.accent } else { theme.track() };
                let frame_area = Rect::new(area.x, area.y, area.width, 3);
                let block = Block::bordered()
                    .border_type(BorderType::Rounded)
                    .style(theme.panel())
                    .border_style(theme.on_panel(edge))
                    .title(Span::styled(
                        format!(" {marker}{label} "),
                        theme.on_panel(heading),
                    ))
                    .padding(Padding::horizontal(1));
                let inner = block.inner(frame_area);
                frame.render_widget(block, frame_area);
                inner
            } else {
                // Narrow editors and plain terminals keep label + value on
                // adjacent lines, with no decoration mixed into editable text.
                let title = Rect::new(area.x, area.y, area.width, 1);
                let prefix = if focused { marker } else { "  " };
                frame.render_widget(Line::styled(format!("{prefix}{label}"), heading), title);
                if area.height < 2 {
                    return;
                }
                if area.height >= 3 && !self.screen_reader {
                    let glyph = if self.ascii { "-" } else { "─" };
                    let style = if focused {
                        theme.accent
                    } else {
                        theme.decoration()
                    };
                    frame.render_widget(
                        Line::styled(glyph.repeat(area.width.into()), style),
                        Rect::new(area.x, area.y + 2, area.width, 1),
                    );
                }
                Rect::new(area.x, area.y + 1, area.width, 1)
            };
        let width = usize::from(value.width);
        let style = if focused {
            theme.selected
        } else {
            theme.panel()
        };
        let (text, x) = if rich
            && field.value.is_empty()
            && let Some(hint) = placeholder
        {
            let hint = chrome::fit(&self.tr(hint), width, false);
            let muted = Style {
                bg: style.bg,
                ..theme.muted
            }
            .remove_modifier(Modifier::BOLD);
            (Line::styled(hint, muted), 0)
        } else if focused {
            // Ratatui scrolls in terminal cells. Starting the viewport inside
            // a wide glyph would shift the cursor off the insertion point.
            let before = self.clean(&field.value[..field.cursor]);
            let visible = tail(&before, width - 1);
            let x = chrome::columns(visible);
            let mut text = visible.to_owned();
            text.push_str(&self.clean(&field.value[field.cursor..]));
            (Line::from(text), x)
        } else {
            (
                Line::from(preview(&self.clean(&field.value), width, self.ascii)),
                0,
            )
        };
        frame.render_widget(Paragraph::new(text).style(style), value);
        if focused {
            frame.set_cursor_position((value.x + x as u16, value.y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Language, tui::Theme};
    use ratatui::{
        Terminal,
        backend::{Backend, TestBackend},
    };

    #[test]
    fn a_focused_frame_preserves_cursor_cells_and_reader_mode_uses_plain_text() {
        let mut app = App::new(Language::En, false, false);
        app.theme = Theme::for_terminal(false, "xterm", "truecolor", false);
        let mut terminal = Terminal::new(TestBackend::new(40, 3)).unwrap();
        let mut field = configuration::field(format!("{}界e\u{301}", "a".repeat(34)));
        for (reader, cursor, x) in [(false, field.value.len(), 37), (false, 0, 2), (true, 0, 0)] {
            app.screen_reader = reader;
            field.cursor = cursor;
            terminal
                .draw(|frame| app.draw_field(frame, frame.area(), &field, "URL", true))
                .unwrap();
            let position = terminal.backend_mut().get_cursor_position().unwrap();
            assert_eq!((position.x, position.y), (x, 1));
            let cells = &terminal.backend().buffer().content;
            assert_eq!(cells[0].symbol(), if reader { ">" } else { "╭" });
            if cursor > 0 {
                assert_eq!(cells[40 + usize::from(x) - 1].symbol(), "e\u{301}");
            }
        }
    }

    #[test]
    fn path_preview_keeps_both_ends_without_splitting_graphemes() {
        for width in 16..40 {
            let path = format!("D:/{}e\u{301}界.zip", "long/".repeat(8));
            let value = preview(&path, width, false);
            assert!(chrome::columns(&value) <= width);
            assert!(value.starts_with("D:/") && value.ends_with("e\u{301}界.zip"));
        }
    }
}
