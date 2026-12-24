//! Keyboard-driven client for the provider, discovery and media commands.
use super::{
    Effect, Event, Field, Frame, KeyCode, KeyEventKind, KeyModifiers, Language, Paragraph, Rect,
    Theme,
};
use liquid_i18n::{FormAction, LoginContinuation, tool_reply_actions};
use liquid_i18n::{tool_catalog_lines, tool_label, tool_reply_lines};
use liquid_protocol::{
    Reply,
    tool_forms::{Group, InputKind, Tool},
};
use ratatui::{
    layout::{Constraint, Layout},
    text::Line,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Groups,
    Operations,
    Fields,
    Confirm,
    Waiting,
    Results,
    Actions,
    References,
}
pub(super) struct Panel {
    pub open: bool,
    from_downloads: bool,
    from_add: bool,
    library: Option<liquid_protocol::library::LibraryEntry>,
    page: Page,
    group: Group,
    tool: Tool,
    index: usize,
    scroll: u16,
    fields: Vec<Field>,
    rows: Vec<String>,
    summary: Vec<String>,
    show_details: bool,
    watch: liquid_protocol::receipt_watch::ReceiptWatch,
    actions: Vec<FormAction>,
    marked: BTreeSet<usize>,
    selection: Option<liquid_i18n::ToolPicker>,
    continuation: Option<LoginContinuation>,
    reference: Option<(liquid_i18n::FormReference, usize)>,
    candidates: Vec<liquid_i18n::ReferenceEntry>,
    link: Option<liquid_protocol::providers::SecretToken>,
    copied_to_terminal: bool,
    error: String,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            open: false,
            from_downloads: false,
            from_add: false,
            library: None,
            page: Page::Groups,
            group: Group::Providers,
            tool: Tool::Catalog,
            index: 0,
            scroll: 0,
            fields: vec![],
            rows: vec![],
            summary: vec![],
            show_details: false,
            watch: Default::default(),
            actions: vec![],
            marked: BTreeSet::new(),
            selection: None,
            continuation: None,
            reference: None,
            candidates: Vec::new(),
            link: None,
            copied_to_terminal: false,
            error: String::new(),
        }
    }
}
fn insert_multiline(field: &mut Field, text: &str) -> bool {
    if field.value.len().saturating_add(text.len()) > liquid_protocol::batch::MAX_BATCH_TEXT_BYTES
        || text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\r' | '\n' | '\t'))
    {
        return false;
    }
    field.value.insert_str(field.cursor, text);
    field.cursor = field.boundary_at_or_after(field.cursor + text.len());
    true
}

impl Panel {
    pub(super) fn active_page(&self) -> Option<Page> {
        self.open.then_some(self.page)
    }

    /// A match in the command palette only focuses the operation. In
    /// particular, a zero-field operation still requires Enter in Tools.
    pub(super) fn focus_operation(&mut self, group: Group, position: usize) {
        self.enter(Some(group), None);
        self.group = group;
        self.page = Page::Operations;
        self.index = position.min(Tool::all(group).len().saturating_sub(1));
        self.scroll = 0;
        self.error.clear();
    }

    pub fn enter(
        &mut self,
        context: Option<Group>,
        library: Option<liquid_protocol::library::LibraryEntry>,
    ) {
        self.library = library;
        if self.page == Page::Groups
            && let Some(group) = context
        {
            self.index = Group::ALL.iter().position(|g| *g == group).unwrap_or(0);
        }
        self.open = true;
    }
    /// Keep Add underneath the review form. Only the explicit Continue
    /// action in Tools may send the collection URL to the daemon.
    pub(super) fn review_collection(&mut self, source: &str) {
        self.enter(Some(Group::Providers), None);
        self.group = Group::Providers;
        self.edit(
            Tool::Resolve,
            Tool::Resolve.values(&[("family", "collection"), ("url", source)]),
        );
        self.index = self
            .tool
            .fields()
            .iter()
            .position(|f| f.id == "url")
            .unwrap_or(0);
        self.from_add = true;
    }
    /// The two direct Downloads shortcuts are restricted to read-only lists.
    /// Opening a follow-up form restores the ordinary Tools navigation.
    pub(super) fn open_list(&mut self, group: Group, lang: Language) -> Effect {
        if !matches!(group, Group::Files | Group::Torrents) {
            return Effect::None;
        }
        let Some(&list) = Tool::all(group).iter().find(|tool| {
            tool.id() == "list" && tool.fields().is_empty() && !tool.requires_confirmation()
        }) else {
            return Effect::None;
        };
        self.enter(Some(group), None);
        self.group = group;
        self.edit(list, vec![]);
        self.from_downloads = true;
        self.submit(lang)
    }
    fn values(&self) -> Vec<String> {
        self.fields.iter().map(|f| f.value.clone()).collect()
    }
    fn edit(&mut self, tool: Tool, values: Vec<String>) {
        self.watch.stop();
        self.from_downloads = false;
        self.from_add = false;
        self.link = None;
        self.copied_to_terminal = false;
        self.tool = tool;
        self.fields = values
            .into_iter()
            .map(|value| Field {
                cursor: value.len(),
                value,
            })
            .collect();
        self.page = Page::Fields;
        self.index = 0;
        self.scroll = 0;
        self.error.clear();
        self.rows.clear();
        self.summary.clear();
        self.show_details = false;
        self.actions.clear();
        self.reference = None;
        self.candidates.clear();
        self.marked.clear();
        self.selection = None;
        self.continuation = None;
    }
    fn step(&mut self, code: KeyCode, total: usize) {
        let last = total.saturating_sub(1);
        self.scroll = 0;
        self.index = match code {
            KeyCode::Up => self.index.saturating_sub(1),
            KeyCode::Down => self.index.saturating_add(1).min(last),
            KeyCode::PageUp => self.index.saturating_sub(5),
            KeyCode::PageDown => self.index.saturating_add(5).min(last),
            KeyCode::Home => 0,
            KeyCode::End => last,
            _ => self.index,
        };
    }
    pub(super) fn refresh_receipt(&mut self, profile: &str, lang: Language) {
        // Do not move the selected action under the cursor. Catch up when the
        // user returns to the result, before entering any new form.
        if self.active_page() != Some(Page::Results) {
            if self.active_page() != Some(Page::Actions) {
                self.watch.stop();
            }
            return;
        }
        if let Some(fresh) = self.watch.poll(profile) {
            let values = self.values();
            self.present_reply(&fresh, lang);
            self.update_actions(&fresh, &values, lang);
            self.index = self.index.min(self.result_rows().len().saturating_sub(1));
        }
    }

    fn present_reply(&mut self, reply: &Reply, lang: Language) {
        use liquid_protocol::{providers::ProviderReply, tool_forms::public_origin};
        self.rows = tool_reply_lines(reply, lang)
            .unwrap_or_else(|| vec![tool_label(lang, "tools-tui-unexpected-response").into()]);
        self.show_details = false;
        self.summary.clear();
        match reply {
            Reply::Provider(ProviderReply::Resolution { items }) => {
                for (index, item) in items.iter().enumerate() {
                    let name = liquid_i18n::display_value(&item.name);
                    let origin = public_origin(&item.url);
                    let size = item.bytes.map_or_else(
                        || liquid_i18n::text(lang, "downloads-tui-size-unknown"),
                        |bytes| liquid_i18n::compact_bytes(lang, bytes),
                    );
                    self.summary.push(format!("{}. {name}", index + 1));
                    self.summary.push(if origin.is_empty() {
                        format!("   {size}")
                    } else {
                        format!("   {size} · {origin}")
                    });
                }
            }
            // The first line is the localized next step. Keep the daemon
            // message, action and code accessible in the full diagnostic.
            Reply::Error(_) if self.rows.len() > 1 => self.summary.push(self.rows[0].clone()),
            _ => {}
        }
    }

    fn result_rows(&self) -> &[String] {
        if self.show_details || self.summary.is_empty() {
            &self.rows
        } else {
            &self.summary
        }
    }

    fn list_labels(&mut self, reply: &Reply, lang: Language) {
        use liquid_protocol::{
            file_transfers::FileTransferReply, torrents::TorrentReply,
            transfer_history::RecentTransfer,
        };
        // Keep the command bound to its UUID, including when filenames repeat.
        // The status and local name should fit before that ID in narrow views.
        let label = |row: RecentTransfer| {
            let id = row.id().to_string();
            format!(
                "{} · {} · {id}",
                liquid_i18n::recent_title(&row, lang),
                liquid_i18n::recent_caption(&row, lang)
            )
        };
        let labels: Vec<String> = match reply {
            Reply::FileTransfer(FileTransferReply::Jobs(jobs)) => {
                jobs.iter().map(RecentTransfer::from).map(label).collect()
            }
            Reply::Torrent(TorrentReply::Jobs(jobs)) => {
                jobs.iter().map(RecentTransfer::from).map(label).collect()
            }
            _ => return,
        };
        if !labels.is_empty() {
            self.rows = labels;
        }
    }

    fn torrent_picker(&self) -> Option<&liquid_i18n::ToolPicker> {
        self.selection.as_ref().filter(|picker| {
            matches!(picker.tool, Tool::Domain(op) if op.group == Group::Torrents && op.id == "start")
        })
    }
    fn update_actions(&mut self, reply: &Reply, values: &[String], lang: Language) {
        self.actions = tool_reply_actions(reply, self.tool, values, lang);
        self.selection = liquid_i18n::ToolPicker::from_reply(reply, self.tool, values);
        self.marked.clear();
        if let Some(picker) = self.torrent_picker() {
            // The generic start draft contains every file. Only the picker
            // can carry the user's exact selection into the review form.
            let start = picker.tool;
            self.actions.retain(|action| action.tool != start);
        }
    }
    pub fn receive(&mut self, result: Result<Reply, String>, lang: Language) {
        if self.page != Page::Waiting {
            return;
        }
        if let Some((reference, field)) = self.reference {
            let result = result.and_then(|reply| {
                reference.entries(&reply).ok_or_else(|| match reply {
                    Reply::Error(e) => format!("{} · {}", e.message, e.action),
                    _ => tool_label(lang, "tools-tui-unexpected-response").to_owned(),
                })
            });
            match result {
                Ok(values) if !values.is_empty() => {
                    self.candidates = values;
                    self.page = Page::References;
                    self.index = 0;
                }
                r => {
                    self.error = r
                        .err()
                        .unwrap_or_else(|| tool_label(lang, "tools-reference-empty").to_owned());
                    self.reference = None;
                    self.page = Page::Fields;
                    self.index = field;
                }
            }
            return;
        }
        let result = result.and_then(|reply| {
            liquid_protocol::tool_forms::allow_sensitive_reply(&reply, Some(self.tool))
                .then_some(reply)
                .ok_or_else(|| tool_label(lang, "tools-tui-unexpected-response").to_owned())
        });
        match result {
            Ok(reply) => {
                let locale = lang;
                self.watch.observe(&reply);
                self.link = liquid_protocol::tool_forms::copyable_link(&reply, self.tool)
                    .map(|link| liquid_protocol::providers::SecretToken::new(link.to_owned()));
                self.copied_to_terminal = false;
                self.present_reply(&reply, locale);
                let values = self.values();
                self.update_actions(&reply, &values, locale);
                if self.from_downloads {
                    self.list_labels(&reply, locale);
                }
                if self.tool == Tool::Authorize
                    && let Some(action) = self
                        .continuation
                        .take()
                        .and_then(|c| c.after_authorize(&reply, &values, locale))
                {
                    self.actions.insert(0, action);
                } else {
                    self.continuation = LoginContinuation::capture(&reply, self.tool, &values);
                }
                self.page = Page::Results;
                self.index = 0;
                self.scroll = 0;
            }
            Err(e) => {
                self.error = e;
                self.page = Page::Fields;
                self.index = self.fields.len();
            }
        }
    }
    fn submit(&mut self, lang: Language) -> Effect {
        if self.tool == Tool::Catalog {
            self.rows = tool_catalog_lines(lang);
            self.index = 0;
            self.page = Page::Results;
            return Effect::None;
        }
        match self.tool.checked_command(&self.values()) {
            Ok(c) => {
                for (f, input) in self.fields.iter_mut().zip(self.tool.fields()) {
                    if input.kind == InputKind::Secret {
                        f.value.clear();
                        f.cursor = 0;
                    }
                }
                self.error.clear();
                self.page = Page::Waiting;
                Effect::Tool(c)
            }
            Err(e) => {
                self.error = liquid_i18n::tool_form_error(lang, self.tool, e);
                self.page = Page::Fields;
                Effect::None
            }
        }
    }
    fn back(&mut self) {
        if (self.from_downloads && matches!(self.page, Page::Results | Page::Fields))
            || (self.from_add && self.page == Page::Fields)
        {
            *self = Self::default();
            return;
        }
        self.error.clear();
        if !matches!(self.page, Page::Waiting | Page::Actions) {
            self.continuation = None;
        }
        match self.page {
            Page::References => {
                if let Some((_, field)) = self.reference.take() {
                    self.index = field
                }
                self.candidates.clear();
                self.page = Page::Fields;
            }
            Page::Waiting => {}
            Page::Groups => {
                self.open = false;
            }
            Page::Operations => {
                self.page = Page::Groups;
                self.index = Group::ALL
                    .iter()
                    .position(|g| *g == self.group)
                    .unwrap_or(0);
            }
            Page::Fields => {
                self.fields.clear();
                self.page = Page::Operations;
                self.index = Tool::all(self.group)
                    .iter()
                    .position(|t| *t == self.tool)
                    .unwrap_or(0);
            }
            Page::Confirm | Page::Results => {
                if self.link.take().is_some() {
                    self.rows.clear();
                    self.actions.clear();
                }
                self.copied_to_terminal = false;
                self.page = Page::Fields;
                self.index = 0;
            }
            Page::Actions => {
                self.page = Page::Results;
                self.index = 0;
                self.scroll = 0;
            }
        }
    }
    fn marked_form(&mut self) {
        if let Some(picker) = &self.selection
            && let Some(draft) = picker.draft(self.marked.iter().copied())
        {
            self.edit(picker.tool, draft);
        }
    }
    pub fn handle(&mut self, event: Event, lang: Language) -> Effect {
        if let Event::Paste(text) = event {
            if self.page == Page::Fields
                && let Some(f) = self.fields.get_mut(self.index)
            {
                let spec = &self.tool.fields()[self.index];
                let accepted = if spec.kind == InputKind::Multiline {
                    insert_multiline(f, &text)
                } else {
                    f.insert(&text)
                };
                if !accepted {
                    self.error =
                        tool_label(lang, "tools-tui-this-field-rejected-the-pasted-text").into();
                }
            }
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
        if matches!(self.page, Page::Results | Page::Actions | Page::Confirm) {
            match key.code {
                KeyCode::Left => {
                    self.scroll = self.scroll.saturating_sub(12);
                    return Effect::None;
                }
                KeyCode::Right => {
                    self.scroll = self.scroll.saturating_add(12);
                    return Effect::None;
                }
                _ => {}
            }
        }
        if key.code == KeyCode::Esc {
            self.back();
            return Effect::None;
        }
        match self.page {
            Page::Groups => {
                if key.code == KeyCode::Enter {
                    self.group = Group::ALL[self.index];
                    self.page = Page::Operations;
                    self.index = 0;
                } else {
                    self.step(key.code, Group::ALL.len());
                }
            }
            Page::Operations => {
                let tools = Tool::all(self.group);
                if key.code == KeyCode::Enter {
                    let Some(&tool) = tools.get(self.index) else {
                        return Effect::None;
                    };
                    self.edit(tool, tool.library_values(self.library.as_ref()));
                    if tool.fields().is_empty() && !tool.requires_confirmation() {
                        return self.submit(lang);
                    }
                } else {
                    self.step(key.code, tools.len());
                }
            }
            Page::Fields => {
                let n = self.fields.len();
                if key.code == KeyCode::F(3)
                    && let Some(reference) = liquid_i18n::FormReference::at(self.tool, self.index)
                {
                    self.reference = Some((reference, self.index));
                    self.error.clear();
                    self.page = Page::Waiting;
                    return Effect::Tool(reference.command());
                }
                if let Some(spec) = self.tool.fields().get(self.index)
                    && !spec.choices.is_empty()
                    && matches!(key.code, KeyCode::Left | KeyCode::Right)
                {
                    let field = &mut self.fields[self.index];
                    let mut choices = spec.choices.to_vec();
                    if !spec.required {
                        choices.insert(0, "");
                    }
                    let next = match choices.iter().position(|s| *s == field.value) {
                        None => 0,
                        Some(index) if key.code == KeyCode::Left => {
                            (index + choices.len() - 1) % choices.len()
                        }
                        Some(index) => (index + 1) % choices.len(),
                    };
                    field.value = choices[next].into();
                    field.cursor = field.value.len();
                    self.error.clear();
                    return Effect::None;
                }
                if self
                    .tool
                    .fields()
                    .get(self.index)
                    .is_some_and(|spec| spec.kind == InputKind::Multiline)
                {
                    let text = match key.code {
                        KeyCode::Enter if key.modifiers == KeyModifiers::ALT => Some('\n'),
                        KeyCode::Char(c)
                            if !key
                                .modifiers
                                .intersects(KeyModifiers::ALT | KeyModifiers::CONTROL) =>
                        {
                            Some(c)
                        }
                        _ => None,
                    };
                    if let Some(c) = text {
                        self.error.clear();
                        if !insert_multiline(
                            &mut self.fields[self.index],
                            c.encode_utf8(&mut [0; 4]),
                        ) {
                            self.error =
                                tool_label(lang, "tools-tui-this-field-rejected-the-pasted-text")
                                    .into();
                        }
                        return Effect::None;
                    }
                }
                match key.code {
                    KeyCode::Tab => self.index = (self.index + 1) % (n + 1),
                    KeyCode::BackTab => self.index = (self.index + n) % (n + 1),
                    KeyCode::Enter if self.index == n => {
                        if self.tool.requires_confirmation() {
                            self.index = 0;
                            self.page = Page::Confirm
                        } else {
                            return self.submit(lang);
                        }
                    }
                    KeyCode::Enter => self.index = (self.index + 1) % (n + 1),
                    _ => {
                        if let Some(f) = self.fields.get_mut(self.index) {
                            f.key(key);
                            self.error.clear()
                        }
                    }
                }
            }
            Page::Confirm => {
                if key.code == KeyCode::Enter {
                    return self.submit(lang);
                }
                self.step(key.code, self.fields.len());
            }
            Page::References => {
                if key.code == KeyCode::Enter {
                    if let (Some((_, field)), Some(choice)) =
                        (self.reference, self.candidates.get(self.index))
                    {
                        self.fields[field].value.clone_from(&choice.value);
                        self.fields[field].cursor = choice.value.len();
                        self.back();
                    }
                } else {
                    self.step(key.code, self.candidates.len());
                }
            }
            Page::Waiting => {}
            Page::Results => {
                if key.code == KeyCode::F(2)
                    && key.kind == KeyEventKind::Press
                    && key.modifiers.is_empty()
                    && !self.summary.is_empty()
                {
                    self.show_details = !self.show_details;
                    self.index = 0;
                    self.scroll = 0;
                    return Effect::None;
                }
                if self.from_downloads
                    && key.code == KeyCode::F(5)
                    && key.kind == KeyEventKind::Press
                {
                    return self.submit(lang);
                }
                if key.code == KeyCode::F(4)
                    && let Some(link) = &self.link
                {
                    self.copied_to_terminal = true;
                    return Effect::CopyLink(link.clone());
                }
                if key.code == KeyCode::Tab
                    && (!self.actions.is_empty() || self.selection.is_some())
                {
                    self.page = Page::Actions;
                    self.index = 0;
                } else {
                    self.step(key.code, self.result_rows().len());
                }
            }
            Page::Actions => {
                let n = self
                    .selection
                    .as_ref()
                    .map_or(0, |picker| picker.items.len());
                let torrent = self.torrent_picker().is_some();
                let first_action = n + if torrent { 2 } else { 0 };
                let toggle = matches!(key.code, KeyCode::Char(' ') | KeyCode::Enter);
                if key.code == KeyCode::Tab {
                    self.page = Page::Results;
                    self.index = 0;
                } else if key.code == KeyCode::F(2)
                    || (torrent && self.index == n + 1 && key.code == KeyCode::Enter)
                {
                    self.marked_form();
                } else if torrent && self.index == n && toggle {
                    if self.marked.len() == n {
                        self.marked.clear();
                    } else {
                        self.marked.extend(0..n);
                    }
                } else if self.index < n && toggle {
                    if !self.marked.insert(self.index) {
                        self.marked.remove(&self.index);
                    }
                } else if key.code == KeyCode::Enter {
                    if let Some(action) = self.actions.get(self.index.saturating_sub(first_action))
                    {
                        let continuation = if action.tool == Tool::Authorize {
                            self.continuation.take()
                        } else {
                            None
                        };
                        self.edit(action.tool, action.values.clone());
                        self.continuation = continuation;
                    }
                } else {
                    self.step(key.code, first_action + self.actions.len());
                }
            }
        }
        Effect::None
    }
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        lang: Language,
        theme: Theme,
        ascii: bool,
    ) {
        let locale = if ascii { Language::En } else { lang };
        let label = |key| tool_label(locale, key);
        let mut rows = Vec::new();
        let title = match self.page {
            Page::Groups => {
                rows.extend(
                    Group::ALL
                        .iter()
                        .map(|g| tool_label(locale, g.label_key()).to_owned()),
                );
                label("tools-tui-tools")
            }
            Page::Operations => {
                rows.extend(
                    Tool::all(self.group)
                        .iter()
                        .map(|t| tool_label(locale, t.label_key()).to_owned()),
                );
                tool_label(locale, self.group.label_key())
            }
            Page::Fields | Page::Confirm => {
                for (index, (spec, f)) in self.tool.fields().iter().zip(&self.fields).enumerate() {
                    let value = if spec.kind == InputKind::Secret {
                        "*".repeat(f.value.chars().count().min(8))
                    } else if spec.id == "family"
                        && (index != self.index
                            || self.page != Page::Fields
                            || f.cursor == f.value.len())
                    {
                        // Arrows select a canonical choice at its end. When
                        // editing within the text, show the literal draft so
                        // the cursor maps to the actual insertion point.
                        liquid_i18n::provider_family_label(locale, &f.value).to_owned()
                    } else {
                        f.value.replace('\n', " | ")
                    };
                    rows.push(format!(
                        "{}: {}",
                        tool_label(locale, spec.label_key()),
                        value
                    ));
                }
                rows.push(label("tools-tui-continue").into());
                tool_label(locale, self.tool.label_key())
            }
            Page::References => {
                rows.extend(self.candidates.iter().map(|entry| entry.label.clone()));
                self.reference.map(|(r, _)| label(r.label())).unwrap_or("")
            }
            Page::Waiting => {
                rows.push(label("tools-tui-waiting-for-daemon").into());
                tool_label(locale, self.tool.label_key())
            }
            Page::Results => {
                rows = if !self.show_details && self.summary.len() == 1 {
                    // The localized recovery instruction should be readable
                    // without scrolling sideways on a 40-column terminal.
                    super::multiselect::wrapped(&self.summary, area.width.saturating_sub(2))
                        .into_iter()
                        .map(|line| line.to_string())
                        .collect()
                } else {
                    self.result_rows().to_vec()
                };
                tool_label(locale, self.tool.label_key())
            }
            Page::Actions => {
                if let Some(picker) = &self.selection {
                    let torrent = self.torrent_picker().is_some();
                    for (i, (_, text)) in picker.items.iter().enumerate() {
                        let mark = if self.marked.contains(&i) { "x" } else { " " };
                        rows.push(if torrent {
                            format!("[{mark}] {text}")
                        } else {
                            format!("[{mark}] {} {text}", i + 1)
                        });
                    }
                    if torrent {
                        let count = self.marked.len();
                        let total = picker.items.len();
                        let mark = if count == 0 {
                            " "
                        } else if count == total {
                            "x"
                        } else {
                            "-"
                        };
                        rows.push(format!("[{mark}] {}", label("tools-torrents-select-all")));
                        rows.push(format!(
                            "{} ({count}/{total})",
                            label("tools-review-torrent-files")
                        ));
                    }
                }
                rows.extend(self.actions.iter().map(|a| a.label.clone()));
                label("tools-tui-actions")
            }
        };
        let list_hint;
        let hint = match self.page {
            Page::Results if self.from_downloads => {
                let actions = if self.actions.is_empty() {
                    String::new()
                } else {
                    format!("Tab {}  ", label("tools-tui-actions"))
                };
                list_hint = format!(
                    "{actions}F5 {}  Esc {}",
                    liquid_i18n::text(locale, "library-gui-refresh"),
                    liquid_i18n::text(locale, "forms-gui-back")
                );
                list_hint.as_str()
            }
            Page::Fields
                if self
                    .tool
                    .fields()
                    .get(self.index)
                    .is_some_and(|s| s.kind == InputKind::Multiline) =>
            {
                label("tools-tui-multiline-hint")
            }
            Page::Fields
                if self
                    .tool
                    .fields()
                    .get(self.index)
                    .is_some_and(|s| !s.choices.is_empty()) =>
            {
                label("tools-tui-choice-hint")
            }
            Page::Fields if liquid_i18n::FormReference::at(self.tool, self.index).is_some() => {
                label("tools-tui-reference-hint")
            }
            Page::Fields => label("tools-tui-tab-field-enter-continue-esc-back"),
            Page::Confirm => label("tools-tui-enter-confirm-esc-edit"),
            Page::Waiting => label("tools-tui-ctrl-c-exit"),
            Page::Results if self.link.is_some() => label(if self.copied_to_terminal {
                "tools-tui-link-sent"
            } else {
                "tools-tui-link-copy"
            }),
            Page::Results if self.selection.is_some() || !self.actions.is_empty() => {
                label("tools-tui-tab-actions-arrows-read-esc-edit")
            }
            Page::Results => label("tools-tui-arrows-read-esc-edit"),
            Page::Actions => label("tools-tui-space-mark-f2-review-enter-choose-tab-result"),
            _ => label("tools-tui-up-down-choose-enter-open-esc-back"),
        };
        let clean = |text: &str| {
            let mut safe = crate::safe_text(text);
            safe.retain(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'));
            if ascii {
                safe.chars()
                    .map(|c| crate::tui::terminal_char(c, true))
                    .collect::<String>()
            } else {
                safe
            }
        };
        let menu = matches!(self.page, Page::Groups | Page::Operations);
        let note = if !self.error.is_empty() {
            Some((clean(&self.error), theme.error))
        } else if menu
            && let Some(label) = rows.get(self.index)
            && super::chrome::columns(label) + 2 > usize::from(area.width)
        {
            Some((clean(label), theme.secondary()))
        } else {
            None
        };
        let (lines, note_style) = note.map_or_else(
            || (Vec::new(), theme.base),
            |(text, style)| (super::multiselect::wrapped(&[text], area.width), style),
        );
        let details = self.page == Page::Results && !self.summary.is_empty();
        let [head, body, note, disclosure, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(lines.len().min(usize::from(area.height / 2)) as u16),
            Constraint::Length(u16::from(details)),
            Constraint::Length(2),
        ])
        .areas(area);
        let available = usize::from(body.height);
        let start = self
            .index
            .saturating_sub(available / 2)
            .min(rows.len().saturating_sub(available));
        frame.render_widget(
            Paragraph::new(clean(title)).style(theme.on_panel(theme.accent)),
            head,
        );
        for (offset, row) in rows.iter().skip(start).take(available).enumerate() {
            let index = start + offset;
            let selected = index == self.index && self.page != Page::Waiting;
            let mut text = clean(row);
            let style = if selected {
                theme.selected
            } else if details && !self.show_details && self.summary.len() > 1 && index % 2 == 1 {
                theme.secondary()
            } else {
                theme.base
            };
            let line = Rect::new(body.x, body.y + offset as u16, body.width, 1);
            let [marker, cell] =
                Layout::horizontal([Constraint::Length(2), Constraint::Min(1)]).areas(line);
            frame.render_widget(
                Paragraph::new(if selected { "> " } else { "  " }).style(style),
                marker,
            );
            if menu {
                text = super::chrome::fit(&text, usize::from(cell.width), ascii);
            }
            let columns = Line::from(text.as_str()).width();
            let visible = cell.width.saturating_sub(1) as usize;
            let mut scroll = if selected {
                self.scroll = usize::from(self.scroll).min(columns.saturating_sub(visible)) as u16;
                usize::from(self.scroll)
            } else {
                0
            };
            if selected
                && self.page == Page::Fields
                && let Some(field) = self.fields.get(index)
            {
                let spec = self.tool.fields()[index];
                let prefix = if spec.kind == InputKind::Secret {
                    "*".repeat(field.value[..field.cursor].chars().count().min(8))
                } else if spec.id == "family" && field.cursor == field.value.len() {
                    clean(liquid_i18n::provider_family_label(locale, &field.value))
                } else {
                    clean(&field.value[..field.cursor].replace('\n', " | "))
                };
                let cursor = Line::from(format!(
                    "{}: {}",
                    clean(tool_label(locale, spec.label_key())),
                    prefix
                ))
                .width();
                scroll = cursor.saturating_sub(visible);
                if cell.width > 0 {
                    frame.set_cursor_position((
                        cell.x + cursor.saturating_sub(scroll).min(visible) as u16,
                        cell.y,
                    ));
                }
            }
            frame.render_widget(
                Paragraph::new(text)
                    .style(style)
                    .scroll((0, scroll.min(u16::MAX as usize) as u16)),
                cell,
            );
        }
        if details {
            let indicator = if self.show_details { "-" } else { "+" };
            let label = liquid_i18n::text(locale, "activity-technical");
            theme.footer(
                frame,
                disclosure,
                &format!("F2 {}  {indicator}", clean(&label)),
            );
        }
        frame.render_widget(Paragraph::new(lines).style(note_style), note);
        if ascii {
            theme.footer(frame, footer, &clean(&hint.replace("←/→", "Left/Right")));
        } else {
            theme.footer(frame, footer, hint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use liquid_protocol::{Command, discovery::DiscoveryReply};
    use ratatui::{Terminal, backend::TestBackend};

    fn key(panel: &mut Panel, key: KeyCode) -> Effect {
        panel.handle(
            Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
            Language::En,
        )
    }

    fn rendered(panel: &mut Panel, width: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, 14)).unwrap();
        terminal
            .draw(|f| panel.draw(f, f.area(), Language::En, Theme::detect(true), false))
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    #[test]
    fn resolver_keeps_diagnostics_optional_and_actions_bound_to_the_reviewed_url() {
        use liquid_protocol::providers::{ProviderBackend, ProviderReply, ResolvedItem};
        let mut panel = Panel::default();
        panel.review_collection("https://archive.org/details/xfetch");
        let url = "https://example.org/private/path?token=secret#key";
        let item = ResolvedItem {
            id: "opaque-id".into(),
            name: "sample.zip".into(),
            url: url.into(),
            bytes: Some(2048),
            backend: ProviderBackend::NativeHttp,
            sha256: Some("a".repeat(64)),
            expires_unix: None,
        };
        let second = ResolvedItem {
            id: "second-id".into(),
            bytes: None,
            name: "more.zip".into(),
            ..item.clone()
        };
        panel.page = Page::Waiting;
        panel.receive(
            Ok(Reply::Provider(ProviderReply::Resolution {
                items: vec![item, second],
            })),
            Language::En,
        );
        let summary = rendered(&mut panel, 40);
        for shown in [
            "sample.zip",
            "more.zip",
            "https://example.org",
            "KiB",
            "unknown",
            "F2 Technical details",
        ] {
            assert!(summary.contains(shown), "{summary}");
        }
        for hidden in [
            "opaque-id",
            "SHA-256",
            "NativeHttp",
            "private",
            "secret",
            "#key",
        ] {
            assert!(!summary.contains(hidden), "{summary}");
        }
        assert!(matches!(key(&mut panel, KeyCode::F(2)), Effect::None));
        let details = rendered(&mut panel, 100);
        assert!(
            details.contains("opaque-id")
                && details.contains("SHA-256")
                && details.contains("NativeHttp")
        );
        assert!(!details.contains("secret") && !details.contains("private"));
        key(&mut panel, KeyCode::F(2));
        assert_eq!(rendered(&mut panel, 40), summary);
        key(&mut panel, KeyCode::Tab);
        assert!(matches!(key(&mut panel, KeyCode::Enter), Effect::None));
        assert!(panel.page == Page::Fields && panel.tool == Tool::SaveResolved);
        assert!(panel.fields.iter().any(|field| field.value == url));
    }

    #[test]
    fn result_error_wraps_the_recovery_and_reveals_diagnostics_only_on_request() {
        let mut panel = Panel::default();
        panel.review_collection("https://archive.org/details/xfetch");
        panel.page = Page::Waiting;
        panel.receive(
            Ok(Reply::Error(liquid_protocol::Problem::new(
                "provider_invalid",
                "internal reason",
                "extra advice",
            ))),
            Language::En,
        );
        let summary = rendered(&mut panel, 40);
        assert!(
            summary.contains("Check the family") && summary.contains("metadata."),
            "{summary}"
        );
        for hidden in ["provider_invalid", "internal reason", "extra advice"] {
            assert!(!summary.contains(hidden));
        }
        key(&mut panel, KeyCode::F(2));
        let details = rendered(&mut panel, 40);
        assert!(
            details.contains("provider_invalid")
                && details.contains("internal reason")
                && details.contains("extra advice")
        );
        key(&mut panel, KeyCode::Esc);
        assert!(panel.page == Page::Fields);
    }

    #[test]
    fn contextual_group_and_choice_navigation_work_with_the_keyboard() {
        let mut panel = Panel::default();
        panel.enter(Some(Group::Workflows), None);
        key(&mut panel, KeyCode::Enter);
        assert_eq!(panel.group, Group::Workflows);
        panel.edit(Tool::Resolve, Tool::Resolve.values(&[]));
        key(&mut panel, KeyCode::Right);
        assert_eq!(panel.fields[0].value, "collection");
        key(&mut panel, KeyCode::Left);
        assert_eq!(panel.fields[0].value, "direct");
        key(&mut panel, KeyCode::Left);
        assert_eq!(panel.fields[0].value, "media");
    }
    #[test]
    fn provider_choice_labels_keep_the_literal_draft_and_cursor() {
        use ratatui::backend::Backend;
        let mut panel = Panel::default();
        panel.edit(Tool::Resolve, Tool::Resolve.values(&[]));
        let mut terminal = Terminal::new(TestBackend::new(40, 14)).unwrap();
        let mut check = |panel: &mut Panel, value: &str, prefix: &str| {
            terminal
                .draw(|f| panel.draw(f, f.area(), Language::Es, Theme::detect(true), false))
                .unwrap();
            let rendered: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            let label = tool_label(Language::Es, "tools-field-family");
            assert!(
                rendered.contains(&format!("> {label}: {value}")),
                "{rendered}"
            );
            let pos = terminal.backend_mut().get_cursor_position().unwrap();
            assert_eq!(
                usize::from(pos.x),
                super::super::chrome::columns(&format!("> {label}: {prefix}"))
            );
        };
        check(&mut panel, "Archivo directo", "Archivo directo");
        key(&mut panel, KeyCode::Right);
        check(&mut panel, "Colección", "Colección");
        assert_eq!(panel.fields[0].value, "collection");
        key(&mut panel, KeyCode::Home);
        check(&mut panel, "collection", "");
        key(&mut panel, KeyCode::Char('x'));
        check(&mut panel, "xcollection", "x");
        assert_eq!(panel.fields[0].cursor, 1);
        key(&mut panel, KeyCode::Right);
        assert_eq!(panel.fields[0].value, "direct");
    }
    #[test]
    fn torrent_start_always_reviews_marked_file_ids_and_snapshot() {
        use liquid_protocol::torrents::{
            Metadata, Progress, TorrentFile, TorrentJob, TorrentReply, TorrentState, TorrentSummary,
        };
        let id = liquid_protocol::Uuid::new_v4();
        let reply = Reply::Torrent(TorrentReply::Job(Box::new(TorrentJob {
            summary: TorrentSummary {
                id,
                name: None,
                state: TorrentState::Ready,
                available: false,
                received: 0,
                wanted: 0,
            },
            metadata: Some(Metadata {
                snapshot: "reviewed".into(),
                v1: None,
                v2: None,
                private: false,
                trackers: 0,
                files: [(4, "skip"), (8, "keep")]
                    .map(|(index, path)| TorrentFile {
                        index,
                        path: path.into(),
                        bytes: 1,
                    })
                    .to_vec(),
            }),
            selection: None,
            status: Progress::default(),
            error: None,
        })));
        for review in [KeyCode::Enter, KeyCode::F(2)] {
            let mut panel = Panel::default();
            panel.enter(Some(Group::Torrents), None);
            let tool = Tool::all(Group::Torrents)[0];
            panel.edit(tool, tool.values(&[]));
            panel.page = Page::Waiting;
            panel.receive(Ok(reply.clone()), Language::En);
            key(&mut panel, KeyCode::Tab);
            assert!(panel.page == Page::Actions);
            let start = panel.torrent_picker().unwrap().tool;
            assert!(panel.actions.iter().all(|action| action.tool != start));
            key(&mut panel, KeyCode::F(2));
            assert!(panel.page == Page::Actions);
            key(&mut panel, KeyCode::Down);
            key(&mut panel, KeyCode::Down);
            key(&mut panel, KeyCode::Enter);
            assert_eq!(panel.marked.len(), 2);
            key(&mut panel, KeyCode::Char(' '));
            assert!(panel.marked.is_empty());
            key(&mut panel, KeyCode::Up);
            key(&mut panel, KeyCode::Char(' '));
            key(&mut panel, KeyCode::Down);
            key(&mut panel, KeyCode::Down);
            assert!(matches!(key(&mut panel, review), Effect::None));
            assert!(panel.page == Page::Fields);
            assert_eq!(panel.tool, start);
            assert_eq!(
                panel.values(),
                start.values(&[
                    ("id", &id.to_string()),
                    ("snapshot", "reviewed"),
                    ("files", "8"),
                ])
            );
        }
    }
    #[test]
    fn discovery_marks_two_out_of_three_without_submitting_until_reviewed() {
        let mut panel = Panel::default();
        panel.enter(None, None);
        panel.edit(
            Tool::Grab,
            Tool::Grab.values(&[("url", "https://source.invalid")]),
        );
        assert!(matches!(
            panel.submit(Language::En),
            Effect::Tool(Command::Discover(_))
        ));
        let urls: Vec<String> = ["first", "second", "third"]
            .map(|n| format!("https://source.invalid/{n}"))
            .to_vec();
        panel.receive(
            Ok(Reply::Discovery(DiscoveryReply {
                urls: urls.clone(),
                pages: 1,
                skipped: 0,
                truncated: false,
                reason: None,
            })),
            Language::En,
        );
        key(&mut panel, KeyCode::Tab);
        key(&mut panel, KeyCode::Char(' '));
        key(&mut panel, KeyCode::Down);
        key(&mut panel, KeyCode::Down);
        key(&mut panel, KeyCode::Char(' '));
        assert!(matches!(key(&mut panel, KeyCode::F(2)), Effect::None));
        assert_eq!(panel.tool, Tool::Metalink);
        assert_eq!(panel.fields[0].value, format!("{}\n{}", urls[0], urls[2]));
        panel.fields[1].value = std::env::temp_dir().display().to_string();
        panel.index = panel.fields.len();
        assert!(matches!(key(&mut panel, KeyCode::Enter), Effect::None));
        assert!(panel.page == Page::Confirm);
        assert!(
            matches!(key(&mut panel,KeyCode::Enter),Effect::Tool(Command::CreateBatch{text,..}) if text==format!("{}\n{}",urls[0],urls[2]))
        );
    }

    #[test]
    fn multiline_insert_realigns_cursor_when_neighbors_join_a_cluster() {
        let mut field = Field::default();
        assert!(insert_multiline(&mut field, "\u{301}end"));
        field.cursor = 0;
        assert!(insert_multiline(&mut field, "a"));
        assert_eq!(field.cursor, "a\u{301}".len());
        assert_eq!(&field.value[field.cursor..], "end");
    }

    #[test]
    fn multiline_import_accepts_edits_beyond_the_single_field_byte_budget() {
        let mut panel = Panel::default();
        panel.edit(Tool::Metalink, Tool::Metalink.values(&[]));
        panel.handle(Event::Paste("a".repeat(8192)), Language::En);
        key(&mut panel, KeyCode::Char('ñ'));
        panel.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT)),
            Language::En,
        );
        assert!(panel.fields[0].value.ends_with("ñ\n"));
        assert_eq!(panel.index, 0);
    }

    #[test]
    fn authorization_secret_stays_hidden_during_edit_and_confirmation_then_is_cleared() {
        let mut panel = Panel::default();
        panel.enter(None, None);
        panel.edit(
            Tool::Authorize,
            Tool::Authorize.values(&[
                ("label", "example"),
                ("origin", "https://source.invalid"),
                ("token", "synthetic-secret"),
            ]),
        );
        panel.index = 2;
        for confirmation in [false, true] {
            if confirmation {
                key(&mut panel, KeyCode::Tab);
                key(&mut panel, KeyCode::Enter);
            }
            let mut terminal = Terminal::new(TestBackend::new(40, 14)).unwrap();
            terminal
                .draw(|frame| {
                    panel.draw(
                        frame,
                        frame.area(),
                        Language::En,
                        Theme::for_terminal(true, "dumb", "", false),
                        true,
                    )
                })
                .unwrap();
            let screen: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(!screen.contains("synthetic-secret"));
            assert!(screen.contains("Access token: ********"));
        }
        assert!(matches!(
            key(&mut panel, KeyCode::Enter),
            Effect::Tool(Command::Provider(_))
        ));
        assert!(panel.fields[2].value.is_empty());
    }
}
