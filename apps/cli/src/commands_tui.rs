//! Searchable, keyboard-only navigation. The picker never executes IPC by
//! itself: regular shortcuts go through App::handle, and tool matches only
//! focus the corresponding operation. Enter in Tools still owns the review.
use super::chrome::{columns, fit};
use super::*;
use liquid_i18n::SectionLabel;
use liquid_protocol::tool_forms::{Group, Tool};

#[derive(Clone, Copy)]
enum Target {
    Shortcut(KeyCode),
    Operation(Group, usize),
}

struct Entry {
    label: String,
    hint: String,
    index: String,
    target: Target,
    stamp: Option<(Uuid, u64)>,
}

impl Entry {
    fn shortcut(key: KeyCode, label: String) -> Self {
        let hint = match key {
            KeyCode::Char(ch) => ch.to_string(),
            KeyCode::F(number) => format!("F{number}"),
            KeyCode::Enter => "Enter".into(),
            _ => String::new(),
        };
        Self {
            index: format!("{label} {hint}").to_lowercase(),
            label,
            hint,
            target: Target::Shortcut(key),
            stamp: None,
        }
    }
}

pub(super) struct Picker {
    entries: Vec<Entry>,
    visible: Vec<usize>,
    search: Field,
    index: usize,
    invalid: bool,
}

impl Picker {
    fn new(app: &App, snapshot: &Snapshot) -> Self {
        let mut entries = Vec::new();
        let downloads = matches!(app.mode, Mode::Downloads);
        entries.push(Entry::shortcut(
            KeyCode::Char('a'),
            app.tr("downloads-tui-add-download-2"),
        ));
        entries.push(Entry::shortcut(
            KeyCode::Char('/'),
            app.tr("downloads-gui-search"),
        ));
        if let Some(job) = app.selected(snapshot)
            && (!downloads || app.table.selected().is_some())
        {
            let mut add_job = |key, label| {
                let mut command = Entry::shortcut(key, app.tr(label));
                command.stamp = Some((job.id, job.revision));
                entries.push(command);
            };
            add_job(KeyCode::Enter, "downloads-tui-details");
            if !snapshot.catalog.recovering {
                if job.state == JobState::Held {
                    add_job(KeyCode::Char('s'), "downloads-control-start");
                }
                if can_pause(job) {
                    add_job(KeyCode::Char('p'), "downloads-control-pause");
                }
                if can_resume(job) {
                    add_job(KeyCode::Char('r'), "downloads-control-resume");
                }
                if can_retry(job) {
                    add_job(KeyCode::Char('R'), "downloads-gui-restart");
                    add_job(KeyCode::Char('u'), "forms-tui-change-link");
                }
                if can_edit_policy(job) {
                    add_job(KeyCode::Char('o'), "downloads-control-set-policy");
                }
                if can_edit_options(job) {
                    add_job(KeyCode::Char('O'), "downloads-control-apply-job-options");
                }
                if can_edit_mirrors(job) {
                    add_job(KeyCode::Char('m'), "downloads-control-set-mirrors");
                }
                if can_reassign(job) {
                    add_job(KeyCode::Char('v'), "downloads-control-set-job-queue");
                }
                if can_cancel(job) {
                    add_job(KeyCode::Char('c'), "downloads-gui-cancel-download");
                }
            }
        }
        for (key, section) in [
            (KeyCode::Char('l'), SectionLabel::Links),
            (KeyCode::Char('b'), SectionLabel::Queues),
            (KeyCode::F(7), SectionLabel::Automations),
            (KeyCode::Char('h'), SectionLabel::Library),
            (KeyCode::Char(','), SectionLabel::Settings),
        ] {
            if key == KeyCode::Char('h') && !app.can_open_library()
                || key == KeyCode::F(7) && !app.can_open_automations()
            {
                continue;
            }
            entries.push(Entry::shortcut(key, app.section(section)));
        }
        if downloads {
            entries.push(Entry::shortcut(KeyCode::F(6), app.tr("pc-gui-group")));
            entries.push(Entry::shortcut(
                KeyCode::Char('M'),
                app.tr("downloads-selection-review"),
            ));
            if !app.catalog.pending() {
                entries.push(Entry::shortcut(
                    KeyCode::Char('t'),
                    app.tr("downloads-gui-filter-by-state"),
                ));
                entries.push(Entry::shortcut(
                    KeyCode::Char('f'),
                    app.tr("downloads-tui-filter-queues"),
                ));
                entries.push(Entry::shortcut(
                    KeyCode::F(5),
                    app.tr("downloads-gui-refresh-first"),
                ));
            }
        }
        entries.push(Entry::shortcut(
            KeyCode::Char('g'),
            app.tr("downloads-gui-resources"),
        ));
        entries.push(Entry::shortcut(
            KeyCode::F(4),
            app.tr("downloads-gui-switch-language"),
        ));
        entries.push(Entry::shortcut(
            KeyCode::Char('?'),
            app.tr("downloads-tui-help"),
        ));

        // Index the same bounded form catalog as F10. The shell identifiers
        // also work as search terms when the translated label is unfamiliar.
        if app.can_open_tools() {
            entries.push(Entry::shortcut(KeyCode::F(10), app.tr("tools-tui-tools")));
            let lang = if app.ascii {
                Language::En
            } else {
                app.language
            };
            for group in Group::ALL {
                let group_label = app.localized(liquid_i18n::tool_label(lang, group.label_key()));
                for (position, tool) in Tool::all(group).iter().enumerate() {
                    let label = app.localized(liquid_i18n::tool_label(lang, tool.label_key()));
                    entries.push(Entry {
                        index: format!("{label} {group_label} liquid {} {}", group.id(), tool.id())
                            .to_lowercase(),
                        label,
                        hint: group_label.clone(),
                        target: Target::Operation(group, position),
                        stamp: None,
                    });
                }
            }
        }
        Self {
            visible: (0..entries.len()).collect(),
            entries,
            index: 0,
            search: Field::default(),
            invalid: false,
        }
    }

    fn filter(&mut self) {
        self.visible.clear();
        let query = self.search.value.to_lowercase();
        let terms = query.split_whitespace().collect::<Vec<_>>();
        self.visible.extend(
            self.entries
                .iter()
                .enumerate()
                .filter(|(_, row)| terms.iter().all(|term| row.index.contains(term)))
                .map(|(i, _)| i),
        );
        self.index = 0;
    }

    fn edit(&mut self, event: Event) {
        let mut next = self.search.clone();
        let valid = match event {
            Event::Paste(text) => text.len() <= MAX_JOB_SEARCH_BYTES && next.insert(&text),
            Event::Key(key) => {
                next.key(key);
                true
            }
            _ => return,
        };
        self.invalid = !valid || next.value.len() > MAX_JOB_SEARCH_BYTES;
        if !self.invalid {
            let changed = next.value != self.search.value;
            self.search = next;
            if changed {
                self.filter();
            }
        }
    }

    fn draw(&self, app: &App, frame: &mut Frame, area: Rect) {
        let [head, field, list, note, help] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(if self.invalid { 2 } else { 1 }),
            Constraint::Length(2),
        ])
        .areas(area);
        app.picker_title(
            frame,
            head,
            &app.command_hint(),
            self.index,
            self.visible.len(),
        );
        app.draw_field(
            frame,
            field,
            &self.search,
            &app.tr("downloads-gui-search"),
            true,
        );
        let count = usize::from(list.height);
        let first = self
            .index
            .saturating_sub(count / 2)
            .min(self.visible.len().saturating_sub(count));
        if self.visible.is_empty() {
            frame.render_widget(
                Paragraph::new(app.tr("tools-result-no-results"))
                    .style(app.theme.muted)
                    .centered(),
                list,
            );
        }
        for (row, &position) in self.visible.iter().skip(first).take(count).enumerate() {
            let entry = &self.entries[position];
            let selected = first + row == self.index;
            let width = usize::from(list.width);
            let hint = fit(&entry.hint, width / 3, app.ascii);
            let label = fit(
                &entry.label,
                width.saturating_sub(columns(&hint) + 5),
                app.ascii,
            );
            let gap = width.saturating_sub(columns(&hint) + columns(&label) + 3);
            let style = if selected {
                app.theme.selected
            } else {
                app.theme.base
            };
            let key_style = if selected {
                style
            } else {
                app.theme.secondary()
            };
            let line = Line::from(vec![
                Span::styled(if selected { "> " } else { "  " }, style),
                Span::styled(label, style),
                Span::styled(" ".repeat(gap), style),
                Span::styled(hint, key_style),
            ]);
            frame.render_widget(
                Paragraph::new(line).style(style),
                Rect::new(list.x, list.y + row as u16, list.width, 1),
            );
        }
        if self.invalid {
            frame.render_widget(
                Paragraph::new(
                    app.tr("forms-tui-search-accepts-at-most256-bytes-without-controls"),
                )
                .style(app.theme.error)
                .wrap(Wrap { trim: true }),
                note,
            );
        } else if let Some(entry) = self.visible.get(self.index).map(|&i| &self.entries[i])
            && let Target::Operation(group, position) = entry.target
        {
            let tool = Tool::all(group)[position];
            frame.render_widget(
                Paragraph::new(format!("liquid {} {}", group.id(), tool.id()))
                    .style(app.theme.muted),
                note,
            );
        }
        app.theme.footer(
            frame,
            help,
            &app.tr("tools-tui-up-down-choose-enter-open-esc-back"),
        );
    }
}

pub(super) enum Overlay {
    Commands(Picker),
    Language(usize),
}

fn advance(index: &mut usize, code: KeyCode, count: usize) -> bool {
    *index = match code {
        KeyCode::Down | KeyCode::Tab => index.saturating_add(1),
        KeyCode::Up | KeyCode::BackTab => index.saturating_sub(1),
        KeyCode::PageDown => index.saturating_add(5),
        KeyCode::PageUp => index.saturating_sub(5),
        KeyCode::Home => 0,
        KeyCode::End => usize::MAX,
        _ => return false,
    }
    .min(count.saturating_sub(1));
    true
}

impl App {
    pub(super) fn screen_identity(
        &self,
    ) -> (
        std::mem::Discriminant<Mode>,
        Option<std::mem::Discriminant<Overlay>>,
        Option<tools::Page>,
        Language,
    ) {
        (
            std::mem::discriminant(&self.mode),
            self.overlay.as_ref().map(std::mem::discriminant),
            self.tools.active_page(),
            self.language,
        )
    }

    pub(super) fn can_open_commands(&self) -> bool {
        matches!(self.mode, Mode::Downloads | Mode::Detail)
            && self.overlay.is_none()
            && self.can_open_settings()
            && !self.multi.open
            && !self.profile_control.open
            && !self.packages.open
            && !self.batch_origin.open
            && !self.tools.open
    }

    pub(super) fn try_picker(&mut self, event: &Event, snapshot: &Snapshot) -> bool {
        let Event::Key(key) = event else { return false };
        if key.kind != KeyEventKind::Press {
            return false;
        }
        let can_open = self.can_open_commands();
        let next = match key.code {
            KeyCode::Char(':')
                if can_open
                    && !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                Overlay::Commands(Picker::new(self, snapshot))
            }
            KeyCode::Char('p') if can_open && key.modifiers == KeyModifiers::CONTROL => {
                Overlay::Commands(Picker::new(self, snapshot))
            }
            KeyCode::F(4)
                if (can_open || matches!(self.mode, Mode::SettingsHome))
                    && key.modifiers.is_empty() =>
            {
                Overlay::Language(self.language as usize)
            }
            _ => return false,
        };
        self.overlay = Some(next);
        true
    }

    pub(super) fn handle_overlay(
        &mut self,
        mut overlay: Overlay,
        event: Event,
        snapshot: &Snapshot,
    ) -> Effect {
        if let Event::Key(key) = &event {
            if key.kind == KeyEventKind::Release {
                self.overlay = Some(overlay);
                return Effect::None;
            }
            if key.code == KeyCode::Esc {
                return Effect::None;
            }
            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                return Effect::Exit;
            }
            let accept = key.kind == KeyEventKind::Press
                && key.code == KeyCode::Enter
                && key.modifiers.is_empty();
            match &mut overlay {
                Overlay::Commands(picker) => {
                    if accept {
                        if !picker.invalid
                            && let Some(&position) = picker.visible.get(picker.index)
                        {
                            let entry = &picker.entries[position];
                            if entry.stamp.is_some_and(|stamp| {
                                self.selected(snapshot).map(|j| (j.id, j.revision)) != Some(stamp)
                            }) {
                                self.control_failure = None;
                                self.error =
                                    Some(self.tr(
                                        "downloads-tui-action-unavailable-in-this-state-wait-for",
                                    ));
                                return Effect::None;
                            }
                            match entry.target {
                                Target::Shortcut(code) => {
                                    return self.handle(
                                        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                                        snapshot,
                                    );
                                }
                                Target::Operation(group, position) => {
                                    self.tools.focus_operation(group, position);
                                    return Effect::None;
                                }
                            }
                        }
                    } else if matches!(key.code, KeyCode::Home | KeyCode::End)
                        || !advance(&mut picker.index, key.code, picker.visible.len())
                    {
                        // Keep Home/End local to the search editor.
                        picker.edit(event);
                    }
                }
                Overlay::Language(index) => {
                    if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                        return Effect::Exit;
                    }
                    if accept {
                        self.language = Language::ALL[*index];
                        return Effect::None;
                    }
                    advance(index, key.code, Language::ALL.len());
                }
            }
        } else if matches!(event, Event::Paste(_))
            && let Overlay::Commands(picker) = &mut overlay
        {
            picker.edit(event);
        }
        self.overlay = Some(overlay);
        Effect::None
    }

    fn picker_title(
        &self,
        frame: &mut Frame,
        area: Rect,
        title: &str,
        position: usize,
        len: usize,
    ) {
        let count = format!("{} / {len}", (position + 1).min(len));
        let room = usize::from(area.width).saturating_sub(columns(&count) + 2);
        let label = fit(title, room, self.ascii);
        frame.render_widget(
            Paragraph::new(label).style(self.theme.on_panel(self.theme.accent)),
            area,
        );
        frame.render_widget(
            Line::styled(count, self.theme.on_panel(self.theme.muted)).right_aligned(),
            area,
        );
    }

    fn help_rows(&self) -> Vec<String> {
        let mut rows = vec![
            format!("{}   Ctrl+P", self.command_hint()),
            format!("F4 {}", self.tr("downloads-gui-switch-language")),
            self.tr("tools-crawl-shortcut"),
            format!("l           {}", self.section(SectionLabel::Links)),
            format!("b           {}", self.section(SectionLabel::Queues)),
            format!("h           {}", self.section(SectionLabel::Library)),
        ];
        rows.extend(
            [
                "downloads-tui-f7-automations-weekly-schedule",
                "downloads-tui-f6-manual-profile-control-in-downloads",
                "downloads-tui-a-add-an-http-https-download",
                "downloads-tui-settings-keeps-the-current-form",
                "downloads-tui-literal-name-uuid-search-enter-applies",
                "downloads-tui-t-state-f-queue-newer-older-f5",
                "downloads-selection-tui-hint",
                "downloads-tui-up-down-select-pageup-pagedown-scroll",
                "downloads-tui-enter-inspect-selection",
                "downloads-tui-c-cancel-selection-with-confirmation",
                "downloads-tui-s-start-a-job-saved-in-queue",
                "downloads-tui-p-pause-and-save-pending-writes",
                "downloads-tui-r-resume-after-revalidation",
                "downloads-tui-r-restart-from-zero-confirm",
                "downloads-tui-u-change-link-and-restart-confirm",
                "downloads-tui-o-m-policy-mirrors",
                "downloads-tui-g-shared-profile-limits",
                "downloads-tui-tab-next-field-in-the-form",
                "downloads-tui-ctrl-u-clear-the-field-being-edited",
                "downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs",
            ]
            .map(|key| self.tr(key)),
        );
        rows
    }

    pub(super) fn draw_overlay(&self, frame: &mut Frame, area: Rect, overlay: &Overlay) {
        if let Overlay::Commands(picker) = overlay {
            picker.draw(self, frame, area);
            return;
        }
        let [head, list, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(2),
        ])
        .areas(area);
        let rows = usize::from(list.height);
        if let Overlay::Language(index) = *overlay {
            self.picker_title(
                frame,
                head,
                &self.tr("downloads-gui-switch-language"),
                index,
                Language::ALL.len(),
            );
            let start = index
                .saturating_sub(rows / 2)
                .min(Language::ALL.len().saturating_sub(rows));
            let entries = Language::ALL
                .iter()
                .enumerate()
                .skip(start)
                .take(rows)
                .map(|(i, lang)| {
                    let marker = if i == index { "> " } else { "  " };
                    let style = if i == index {
                        self.theme.selected
                    } else {
                        self.theme.base
                    };
                    let name = if self.ascii {
                        lang.tag()
                    } else {
                        lang.native_name()
                    };
                    let current = if *lang == self.language { "  *" } else { "" };
                    Line::styled(format!("{marker}{name}{current}"), style)
                })
                .collect::<Vec<_>>();
            frame.render_widget(Paragraph::new(entries), list);
            self.theme.footer(
                frame,
                footer,
                &self.tr("forms-tui-arrows-choose-enter-apply-esc-back-q"),
            );
        }
    }

    pub(super) fn move_help_cursor(&mut self, code: KeyCode) {
        let count = self.help_rows().len();
        advance(&mut self.help_cursor, code, count);
    }

    pub(super) fn draw_help(&self, frame: &mut Frame, area: Rect) {
        let position = self.help_cursor;
        let [head, list, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(2),
        ])
        .areas(area);
        let rows = usize::from(list.height);
        let help = self.help_rows();
        let lines = help
            .iter()
            .enumerate()
            .map(|(i, value)| {
                let marked = i == position;
                let label = format!("{} {value}", if marked { ">" } else { " " });
                let mut lines = multiselect::wrapped(&[label], list.width);
                if marked {
                    for line in &mut lines {
                        line.style = self.theme.selected;
                    }
                }
                lines
            })
            .collect::<Vec<_>>();
        let through_selection = lines.iter().take(position + 1).map(Vec::len).sum::<usize>();
        let start = through_selection.saturating_sub(rows);
        let visible = lines
            .into_iter()
            .flatten()
            .skip(start)
            .take(rows)
            .collect::<Vec<_>>();
        self.picker_title(
            frame,
            head,
            &self.tr("downloads-tui-help"),
            position,
            help.len(),
        );
        frame.render_widget(Paragraph::new(visible), list);
        let hint = format!(
            "{}   {}",
            self.tr("downloads-tui-up-down-select-pageup-pagedown-scroll"),
            self.tr("downloads-tui-esc-enter-back-2")
        );
        self.theme.footer(frame, footer, &hint);
    }
}
