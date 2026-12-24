//! Shared navigation, keyboard hints and status colors for the terminal.
use super::*;
use liquid_i18n::{Arg, SectionLabel};

impl Theme {
    /// Keep all added surfaces in the terminal's chosen color mode. Monochrome
    /// uses attributes only, even if COLORTERM or WT_SESSION is present.
    fn color(self, rgb: u32, indexed: u8, basic: Color) -> Option<Color> {
        match self.base.bg? {
            Color::Rgb(..) => Some(Color::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)),
            Color::Indexed(_) => Some(Color::Indexed(indexed)),
            _ => Some(basic),
        }
    }
    pub(super) fn panel(self) -> Style {
        Style {
            bg: self.color(0x1c222d, 235, Color::Reset),
            ..self.base
        }
    }
    pub(super) fn action(self) -> Style {
        if self.base.bg.is_none() {
            return self.selected.add_modifier(Modifier::BOLD);
        }
        Style {
            bg: self.accent.fg,
            fg: self.color(0x121620, 234, Color::Black),
            ..self.accent
        }
    }
    pub(super) fn secondary(self) -> Style {
        Style {
            fg: self.color(0xd9c7ff, 183, Color::LightMagenta),
            ..self.base
        }
    }
    /// Brand purple is for separators on the base surface. Labels use the
    /// lighter secondary text color for normal-sized terminal glyphs.
    pub(super) fn decoration(self) -> Style {
        Style {
            fg: self.color(0x8b5cf6, 99, Color::Magenta),
            ..self.base
        }
    }
    pub(super) fn track(self) -> Style {
        Style {
            fg: self.color(0x91a0b5, 245, Color::DarkGray),
            ..self.base
        }
    }
    pub(super) fn warning(self) -> Style {
        Style {
            fg: self.color(0xf5c26b, 222, Color::Yellow),
            ..self.base
        }
    }
    pub(super) fn progress(self, state: &JobState) -> Style {
        match state {
            JobState::Completed => Style {
                fg: self.color(0x10b981, 36, Color::Green),
                ..self.base
            },
            JobState::Failed | JobState::Interrupted => self.error,
            JobState::Paused | JobState::Pausing => self.warning(),
            JobState::Transferring | JobState::Finalizing => self.accent,
            _ => self.muted,
        }
    }
    pub(super) fn state(self, state: &JobState) -> Style {
        match state {
            JobState::Completed => self.success,
            JobState::Transferring | JobState::Finalizing => self.accent,
            JobState::Pausing | JobState::Paused => self.warning(),
            JobState::Failed | JobState::Interrupted => self.error,
            JobState::Queued => self.secondary(),
            _ => self.muted,
        }
    }
    pub(super) fn on_panel(self, style: Style) -> Style {
        Style {
            bg: self.panel().bg,
            ..style
        }
    }
    /// Preserve every translated word, including composite shortcuts, and only
    /// color the keycaps. This stays readable when a terminal strips all SGR.
    pub(super) fn shortcuts(self, hint: &str) -> Line<'static> {
        let mut parts = Vec::new();
        for token in hint.split_inclusive(char::is_whitespace) {
            let token_text = token.trim();
            let key = if token_text == ":" {
                token_text
            } else {
                token_text.trim_end_matches(':')
            };
            let hot = key.len() == 1 && key.is_ascii()
                || key.starts_with('F') && key[1..].parse::<u8>().is_ok()
                || key.starts_with("Ctrl+")
                || matches!(
                    key,
                    "Enter"
                        | "Esc"
                        | "Tab"
                        | "Home"
                        | "End"
                        | "Space"
                        | "Espacio"
                        | "Arrows"
                        | "←/→"
                        | "Up/Down"
                        | "Left/Right"
                        | "o/O"
                        | "Esc/Enter"
                        | "q/Enter"
                );
            let style = if hot {
                self.on_panel(self.accent)
            } else {
                self.on_panel(self.muted)
            };
            parts.push(Span::styled(token.to_owned(), style));
        }
        Line::from(parts)
    }
    pub(super) fn footer(self, frame: &mut Frame, area: Rect, hint: &str) {
        let lines = multiselect::wrapped(&[hint.to_owned()], area.width)
            .into_iter()
            .map(|line| self.shortcuts(&line.to_string()))
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(lines).style(self.panel()), area);
    }
}

pub(super) fn columns(s: &str) -> usize {
    // The backend writes each cluster independently. Measuring the entire
    // Arabic line would count lam + alef as one cell and clip its last glyph.
    if s.is_ascii() {
        return s.len();
    }
    s.graphemes(true).map(|g| Span::raw(g).width()).sum()
}

fn aligned(area: Rect, cells: usize, right: bool) -> Rect {
    let width = cells.min(usize::from(area.width)) as u16;
    let x = if right { area.right() - width } else { area.x };
    Rect::new(x, area.y, width, area.height)
}

/// Truncate presentation only, preserving complete Unicode grapheme clusters.
pub(super) fn fit(s: &str, available: usize, ascii: bool) -> String {
    if columns(s) <= available {
        return s.to_owned();
    }
    if available == 0 {
        return String::new();
    }
    let suffix = if ascii {
        &"..."[..available.min(3)]
    } else {
        "…"
    };
    let mut remaining = available - columns(suffix);
    let mut out = String::new();
    for grapheme in s.graphemes(true) {
        let n = columns(grapheme);
        if n > remaining {
            break;
        }
        remaining -= n;
        out.push_str(grapheme);
    }
    out.push_str(suffix);
    out
}

impl App {
    pub(super) fn command_hint(&self) -> String {
        format!(": {}", self.tr("cli-shell-commands"))
    }
    pub(super) fn dashboard_hints(&self, snapshot: &Snapshot, area: Rect) -> String {
        let job = self.selected(snapshot);
        let actions = self.actions_text(job, snapshot.catalog.recovering, area.width);
        let mut rows = Vec::new();
        if !actions.is_empty() {
            rows.push(actions);
        }
        let keys = self.tr("downloads-tui-f6-profile-a-add-l-links-b");
        if area.width < 76 {
            // Keep Help and Quit on-screen even with long translations or
            // three lines of contextual actions. Never split a key from its
            // label. The command picker still names every abbreviated action.
            let used = multiselect::wrapped(&rows, area.width).len();
            let remaining = usize::from(area.height).saturating_sub(used);
            let fits = |line: &str| columns(line) <= usize::from(area.width);
            if remaining < 2 {
                rows.push("a  /  F6  l  b  h  ,  g  ?  q".to_owned());
            } else if keys.lines().all(fits) {
                rows.push(keys);
            } else {
                let search = format!("/ {}", self.tr("downloads-gui-search"));
                let available = usize::from(area.width).saturating_sub(columns(&search) + 3);
                let add = fit(
                    &self.tr("downloads-tui-add-download"),
                    available,
                    self.ascii,
                );
                let gap = if columns(&add) + 2 <= available {
                    "   "
                } else {
                    " "
                };
                let shortcuts = format!(
                    "F6  l  b  h  ,  g   ? {}   q {}",
                    self.tr("downloads-tui-help"),
                    self.tr("downloads-gui-close"),
                );
                rows.push(format!("a {add}{gap}{search}"));
                rows.push(if fits(&shortcuts) {
                    shortcuts
                } else {
                    "F6  l  b  h  ,  g  ?  q".to_owned()
                });
            }
        } else {
            // Library and Settings already have their own navigation row at
            // this size. Use the space for full labels and the Enter action.
            rows.push(keys.lines().next().unwrap_or_default().to_owned());
            let mut controls = Vec::new();
            if job.is_some() {
                controls.push(format!("Enter {}", self.tr("downloads-tui-details")));
            }
            controls.extend([
                format!("/ {}", self.tr("downloads-gui-search")),
                format!("g {}", self.tr("downloads-gui-resources")),
                format!("? {}", self.tr("downloads-tui-help")),
                format!("q {}", self.tr("downloads-gui-close")),
            ]);
            rows.push(controls.join("   "));
        }
        rows.join("\n")
    }
    pub(super) fn add_hints(&self, area: Rect) -> String {
        let full = self.tr("forms-tui-tab-fields-enter-apply-esc-back-ctrl");
        let width = usize::from(area.width);
        full.lines()
            .take(usize::from(area.height))
            .enumerate()
            .map(|(index, line)| {
                if columns(line) <= width {
                    return line.to_owned();
                }
                let shorter = line.split_whitespace().collect::<Vec<_>>().join(" ");
                if columns(&shorter) <= width {
                    shorter
                } else if index == 0 {
                    format!(
                        "Tab  Enter {}  Esc {}",
                        self.tr("downloads-selection-apply"),
                        self.tr("downloads-gui-back")
                    )
                } else {
                    format!("Ctrl+G {}   F2", self.section(SectionLabel::Queues))
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub(super) fn settings_hints(&self, width: u16) -> String {
        let help = self.localized(&self.settings_home.help(if self.ascii {
            Language::En
        } else {
            self.locale()
        }));
        let origin = self.origin_label(self.settings_return.as_deref());
        let full = self.msg(
            "forms-tui-settings-home-help",
            &[
                ("help", Arg::Message(&help)),
                ("origin", Arg::Message(&origin)),
            ],
        );
        let fits = |line: &str| columns(line) <= usize::from(width);
        if full.lines().all(fits) {
            return full;
        }
        let choose = if fits(&help) {
            help
        } else {
            format!(
                "Tab   Enter   F7 {}",
                self.section(SectionLabel::Automations)
            )
        };
        let back = format!("Esc {origin}   q {}", self.tr("downloads-gui-close"));
        let back = if fits(&back) {
            back
        } else {
            format!(
                "Esc {}   q {}",
                self.tr("downloads-gui-back"),
                self.tr("downloads-gui-close")
            )
        };
        format!("{choose}\n{back}")
    }
    pub(super) fn draw_header(
        &self,
        frame: &mut Frame,
        area: Rect,
        title: &str,
        connected: bool,
        observation_failed: bool,
        snapshot: &Snapshot,
    ) {
        let [heading, nav] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
        let theme = self.theme;
        let rtl = self.language.is_rtl() && !self.ascii;
        let width = usize::from(heading.width);
        let page = self.msg(
            "downloads-tui-header-title",
            &[
                ("title", Arg::Message(title)),
                ("library", Arg::Message("")),
            ],
        );
        let page = page.trim_end();
        let current = connected && !observation_failed;
        let status = if observation_failed {
            self.tr(if connected {
                "downloads-gui-connected-stale"
            } else {
                "downloads-tui-unavailable"
            })
        } else if connected && snapshot.catalog.recovering {
            self.msg(
                "downloads-tui-recovery-count",
                &[(
                    "count",
                    Arg::Text(&snapshot.catalog.recovery_pending.to_string()),
                )],
            )
        } else if connected {
            self.tr("downloads-tui-connected")
        } else {
            self.tr("downloads-tui-connecting")
        };
        let indicator = if self.ascii || self.screen_reader {
            ""
        } else {
            "● "
        };
        let mut right = format!("{indicator}{status}");
        let status_style = if current && !snapshot.catalog.recovering {
            theme.success
        } else {
            theme.warning()
        };
        let spare = width.saturating_sub(columns(page) + 2);
        if columns(&right) > spare {
            right = status;
        }
        if columns(&right) > spare {
            right.clear();
        }
        let mut summary = String::new();
        if current && width >= 76 && matches!(self.mode, Mode::Downloads) {
            if !self.profile.is_empty() {
                let profile = self.msg(
                    "downloads-gui-profile-summary",
                    &[
                        ("profile", Arg::Text(&self.profile)),
                        ("active", Arg::Number(snapshot.active_transfers())),
                    ],
                );
                if columns(&profile) + columns(&right) + 3 <= spare {
                    summary = format!("{profile}   ");
                }
            }
            let rate = snapshot
                .jobs
                .iter()
                .filter(|job| job.state == JobState::Transferring)
                .map(|job| job.metrics.useful_bytes_per_second)
                .fold(0u64, u64::saturating_add);
            if rate != 0 {
                let formatted = self.localized(&liquid_i18n::compact_rate(self.locale(), rate));
                if columns(&summary) + columns(&formatted) + columns(&right) + 5 <= spare {
                    let arrow = if self.ascii || self.screen_reader {
                        ""
                    } else {
                        "↓ "
                    };
                    summary.push_str(&format!("{arrow}{formatted}   "));
                }
            }
        }
        let room = width.saturating_sub(columns(&summary) + columns(&right));
        let title = fit(page, room, self.ascii);
        let title_area = aligned(heading, columns(&title), rtl);
        let status_area = aligned(heading, columns(&summary) + columns(&right), !rtl);
        let title_line = Line::from(vec![
            Span::styled(
                if title.starts_with("Liquid / ") {
                    "Liquid / "
                } else {
                    ""
                },
                theme.on_panel(theme.accent),
            ),
            Span::styled(
                title.strip_prefix("Liquid / ").unwrap_or(&title).to_owned(),
                theme.panel().add_modifier(Modifier::BOLD),
            ),
        ]);
        let status_line = Line::from(vec![
            Span::styled(summary, theme.on_panel(theme.muted)),
            Span::styled(right, theme.on_panel(status_style)),
        ]);
        frame.render_widget(Block::default().style(theme.panel()), heading);
        frame.render_widget(title_line, title_area);
        frame.render_widget(status_line, status_area);
        if nav.height == 0 {
            return;
        }
        let mut hints = Vec::new();
        if let Some(links) = self.history_navigation(width) {
            let abbreviated = columns(&links) + 2 + columns(&self.command_hint()) > width;
            hints.push(links);
            if abbreviated {
                hints.push(":  F10".to_owned());
            }
        }
        if matches!(self.mode, Mode::SettingsHome) {
            hints.push(format!("F4 {}", self.tr("downloads-gui-switch-language")));
        } else if self.can_open_commands() {
            hints.push(self.command_hint());
        }
        if self.can_open_automations() {
            hints.push(self.msg(
                "downloads-tui-header-automations",
                &[(
                    "label",
                    Arg::Message(&self.section(SectionLabel::Automations)),
                )],
            ));
        }
        if self.can_open_tools() {
            hints.push(self.tr("tools-crawl-shortcut"));
        }
        if self.can_open_library() {
            hints.push(self.msg(
                "downloads-tui-header-library",
                &[
                    ("key", Arg::Text(&self.library_key().to_string())),
                    ("label", Arg::Message(&self.section(SectionLabel::Library))),
                ],
            ));
        }
        if self.can_open_settings() && !matches!(self.mode, Mode::ProfileSettings) {
            hints.push(self.msg(
                "downloads-tui-header-settings",
                &[("label", Arg::Message(&self.section(SectionLabel::Settings)))],
            ));
        }
        if self.can_open_commands() {
            hints.push(format!("F4 {}", self.tr("downloads-gui-switch-language")));
        }
        let mut text = String::new();
        for hint in hints {
            let gap = if text.is_empty() { "" } else { "  " };
            if columns(&text) + gap.len() + columns(hint.trim()) <= width {
                text.push_str(gap);
                text.push_str(hint.trim());
            }
        }
        if !text.is_empty() {
            frame.render_widget(Block::default().style(theme.panel()), nav);
            frame.render_widget(
                Paragraph::new(theme.shortcuts(&text)),
                aligned(nav, columns(&text), rtl),
            );
        }
    }
}
