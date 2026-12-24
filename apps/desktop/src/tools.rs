//! Profile-scoped provider, discovery and media operations. The same typed
//! forms and ordinary local RPCs also back the terminal clients.
use super::*;
#[path = "transfer_history.rs"]
mod history;
use crate::path_field::{PathField, PathKind, PathPicker};
use gpui_kit::component::{
    Icon,
    checkbox::Checkbox,
    input::{Textarea, TextareaState},
    scroll::ScrollableElement as _,
};
use liquid_i18n::{
    FormAction, LoginContinuation, tool_catalog_lines, tool_label, tool_reply_actions,
    tool_reply_lines,
};
use liquid_protocol::{
    Reply,
    tool_forms::{self, Group, InputKind, Tool},
    tool_worker::ToolWorker,
};

pub(super) fn group_icon(group: Group) -> Glyph {
    match group {
        Group::Providers => Glyph::CircleUser,
        Group::Discovery => Glyph::Search,
        Group::Media => Glyph::FileVideoCamera,
        Group::Workflows => Glyph::Workflow,
        Group::Automation => Glyph::Calendar,
        Group::Torrents => Glyph::Network,
        Group::Files => Glyph::FolderOpen,
        Group::Uploads => Glyph::ArrowUp,
        Group::Sharing => Glyph::Link2,
    }
}

/// The same verb has the same affordance across transfer backends. A
/// domain-specific operation falls back to its group's icon.
fn operation_icon(tool: Tool, group: Group) -> Glyph {
    match tool.id() {
        "pause" => Glyph::Pause,
        "resume" | "restart" | "apply" => Glyph::Play,
        "start" | "receive" | "save" | "import" => match group {
            Group::Uploads => Glyph::ArrowUp,
            Group::Workflows => Glyph::Workflow,
            _ => Glyph::ArrowDownToLine,
        },
        "preview" | "discover" | "inspect" | "resolve" | "crawl" | "review-plugin"
        | "feed-preview" | "preview-extract" | "preview-command" | "preview-folder" => {
            Glyph::Search
        }
        "formats" => Glyph::ListMusic,
        "links" | "reveal-link" | "original-link" | "publish-link" => Glyph::Link2,
        "stats" => Glyph::ChartNoAxesCombined,
        "list" | "runs" | "catalog" | "jobs" | "deliveries" | "transfers" | "offers" | "grants"
        | "feed-items" => Glyph::ListOrdered,
        "artifacts" | "read" => Glyph::Files,
        "feeds" | "listen" | "feed-poll" => Glyph::Radio,
        "capabilities" | "components" | "plugins" | "install-plugin" => Glyph::Package,
        "new" | "add-destination" | "feed-save" | "hook-save" => Glyph::Plus,
        "rules" | "rule" | "conditions" | "set-conditions" | "retention" => {
            Glyph::SlidersHorizontal
        }
        "status" => Glyph::Activity,
        "authorize" | "recheck" | "confirm-remote" | "grant" | "grant-folder" | "password"
        | "unlock-vault" | "lock-vault" => Glyph::ShieldCheck,
        "retire" | "revoke" | "revoke-folder" | "revoke-link" | "abort" | "stop" | "forget"
        | "remove-destination" | "feed-remove" | "hook-remove" | "clear-stats" | "unpair"
        | "prune" => Glyph::Ban,
        _ => group_icon(group),
    }
}

fn path_kind(field: &tool_forms::Input) -> Option<PathKind> {
    // Output files and torrent trees must not exist when the daemon publishes.
    match (field.kind, field.id) {
        (InputKind::File | InputKind::Directory, "output") => Some(PathKind::NewPath),
        (InputKind::Directory, _) => Some(PathKind::Folder),
        (InputKind::File, _) => Some(PathKind::File),
        _ => None,
    }
}

fn tool_placeholder(group: Group, id: &str) -> &'static str {
    match (group, id) {
        (Group::Files, "url") => "ftp://…   ·   ftps://…   ·   sftp://…",
        (Group::Torrents, "magnet") => "magnet:?xt=…",
        (_, "url" | "origin") => "https://…",
        (_, "sha256" | "review-sha256") => "SHA-256",
        _ => "",
    }
}

fn primary_transfer(group: Group, operation: &str) -> bool {
    matches!(
        (group, operation),
        (Group::Files, "start") | (Group::Torrents, "prepare") | (Group::Providers, "resolve")
    )
}

// These fields are optional or have explicit defaults. The review always
// expands them so a hidden setting can never escape confirmation.
fn transfer_option(group: Group, field: &str) -> bool {
    match group {
        Group::Files => matches!(
            field,
            "username" | "account" | "host-pin" | "ssh-key" | "ca-file" | "tls-mode" | "max-bytes"
        ),
        Group::Torrents => matches!(
            field,
            "peers"
                | "max-peers"
                | "download-bps"
                | "upload-bps"
                | "seed-seconds"
                | "seed-ratio-percent"
        ),
        _ => false,
    }
}

enum Editor {
    Line(Entity<InputState>),
    Multi(Entity<TextareaState>),
}
impl Editor {
    fn value(&self, cx: &App) -> String {
        match self {
            Self::Line(v) => v.read(cx).value().to_string(),
            Self::Multi(v) => v.read(cx).value().to_string(),
        }
    }
    fn focus(&self, window: &mut Window, cx: &mut App) {
        match self {
            Self::Line(v) => v.read(cx).focus_handle(cx).focus(window, cx),
            Self::Multi(v) => v.read(cx).focus_handle(cx).focus(window, cx),
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum TransferOrigin {
    #[default]
    Catalog,
    Downloads,
    List {
        from_downloads: bool,
    },
}

pub(super) struct ToolPanel {
    origin: TransferOrigin,
    worker: ToolWorker,
    watch: liquid_protocol::receipt_watch::ReceiptWatch,
    reference: Option<(liquid_i18n::FormReference, usize)>,
    candidates: Vec<liquid_i18n::ReferenceEntry>,
    group: Group,
    login: Option<LoginContinuation>,
    tool: Option<Tool>,
    inputs: Vec<Editor>,
    picker: PathPicker,
    show_request_id: bool,
    show_technical: bool,
    show_transfer_options: bool,
    selected_torrent: bool,
    multiline_guards: Vec<Subscription>,
    confirmation: bool,
    context: Option<(Tool, Vec<String>)>,
    receipt: Option<(Reply, Tool, Vec<String>)>,
    discard_link: bool,
    notice_key: Option<&'static str>,
    form_error: Option<liquid_protocol::tool_forms::FormError>,
    lines: Vec<String>,
    actions: Vec<FormAction>,
    discovered: Vec<(String, bool)>,
    tracks: Vec<(String, String, bool)>,
    media_source: Option<(String, String)>,
    torrent_picker: Option<liquid_i18n::ToolPicker>,
    torrent_marked: std::collections::BTreeSet<usize>,
    scroll: ScrollHandle,
}

impl ToolPanel {
    pub(super) fn new(profile: String) -> Self {
        Self {
            origin: TransferOrigin::default(),
            worker: ToolWorker::new(profile),
            watch: Default::default(),
            reference: None,
            candidates: Vec::new(),
            group: Group::Providers,
            login: None,
            tool: None,
            inputs: Vec::new(),
            picker: PathPicker::default(),
            show_request_id: false,
            show_technical: false,
            show_transfer_options: false,
            selected_torrent: false,
            multiline_guards: Vec::new(),
            confirmation: false,
            context: None,
            receipt: None,
            discard_link: false,
            notice_key: None,
            form_error: None,
            lines: Vec::new(),
            actions: Vec::new(),
            discovered: Vec::new(),
            tracks: Vec::new(),
            media_source: None,
            torrent_picker: None,
            torrent_marked: Default::default(),
            scroll: ScrollHandle::new(),
        }
    }
    fn clear(&mut self) {
        self.origin = TransferOrigin::default();
        self.watch.stop();
        self.reference = None;
        self.candidates.clear();
        self.login = None;
        self.discard_link = false;
        self.receipt = None;
        self.notice_key = None;
        self.form_error = None;
        self.multiline_guards.clear();
        self.inputs.clear();
        self.show_request_id = false;
        self.show_technical = false;
        self.show_transfer_options = false;
        self.selected_torrent = false;
        self.picker = PathPicker::default();
        self.tool = None;
        self.lines.clear();
        self.actions.clear();
        self.confirmation = false;
        self.discovered.clear();
        self.tracks.clear();
        self.media_source = None;
        self.torrent_picker = None;
        self.torrent_marked.clear();
        self.scroll.set_offset(Point::default());
    }
    pub(super) fn activate(&mut self) {
        if let Some((reply, _, _)) = &self.receipt {
            self.watch.observe(reply);
        }
    }
    pub(super) fn leave(&mut self) {
        self.watch.stop();
        if self.worker.busy() {
            self.discard_link = true;
        }
        // Unsubmitted credentials and authorization continuations stay scoped to this view.
        if (self
            .receipt
            .as_ref()
            .is_some_and(|(r, t, _)| tool_forms::copyable_link(r, *t).is_some())
            || self.tool.is_some_and(|tool| {
                tool.fields()
                    .iter()
                    .any(|f| matches!(f.kind, InputKind::Secret))
            }))
            && !self.worker.busy()
        {
            self.clear();
        }
        self.login = None;
    }
    fn reading_transfer(&self) -> bool {
        self.worker.busy()
            && matches!(self.tool,Some(Tool::Domain(op)) if matches!((op.group,op.id),
            (Group::Files,"status"|"list")|(Group::Torrents,"inspect"|"list")))
    }
    #[cfg(all(test, feature = "headless-drop-tests"))]
    pub(super) fn fixture_collection(&mut self, reply: Reply, source: Vec<String>, lang: Language) {
        self.clear();
        self.group = Group::Providers;
        self.tool = Some(Tool::Resolve);
        self.receipt = Some((reply, Tool::Resolve, source));
        self.localize(lang);
    }

    #[cfg(all(test, feature = "headless-drop-tests"))]
    pub(super) fn fixture_torrent(&mut self, reply: Reply, lang: Language) {
        self.clear();
        self.group = Group::Torrents;
        let tool = *Tool::all(self.group)
            .iter()
            .find(|t| t.id() == "inspect")
            .unwrap();
        self.tool = Some(tool);
        self.torrent_picker = liquid_i18n::ToolPicker::from_reply(&reply, tool, &[]);
        self.receipt = Some((reply, tool, vec![]));
        self.localize(lang);
    }

    fn saved_file(&self) -> bool {
        matches!(
            self.receipt.as_ref(),
            Some((Reply::Job(_), Tool::SaveResolved, _))
        )
    }

    fn transfer(&self) -> Option<&Reply> {
        let (reply, _, _) = self.receipt.as_ref()?;
        match reply {
            Reply::Torrent(liquid_protocol::torrents::TorrentReply::Job(_))
            | Reply::FileTransfer(liquid_protocol::file_transfers::FileTransferReply::Job(_)) => {
                Some(reply)
            }
            _ => None,
        }
    }

    pub(super) fn poll(&mut self, lang: Language, profile: &str, visible: bool) -> bool {
        let Some(result) = self.worker.take_result() else {
            if visible
                && !self.worker.busy()
                && let Some(fresh) = self.watch.poll(profile)
                && let Some((last, tool, values)) = &mut self.receipt
            {
                self.torrent_picker = liquid_i18n::ToolPicker::from_reply(&fresh, *tool, values);
                *last = fresh;
                self.localize(lang);
                // Preserve scroll and focus for the user reading the receipt.
                return true;
            }
            return false;
        };
        if let Some((reference, _)) = self.reference {
            self.candidates.clear();
            self.lines.clear();
            match result {
                Ok(reply) => {
                    if let Some(entries) = reference.entries(&reply) {
                        self.candidates = entries;
                        if self.candidates.is_empty() {
                            self.lines
                                .push(tool_label(lang, "tools-reference-empty").to_owned());
                            self.reference = None;
                        }
                    } else {
                        self.reference = None;
                        if matches!(reply, Reply::Error(_)) {
                            self.lines = tool_reply_lines(&reply, lang).unwrap_or_default();
                        } else {
                            self.lines
                                .push(copy(lang, "forms-gui-tools-unexpected-receipt"));
                        }
                    }
                }
                Err(e) => {
                    self.reference = None;
                    self.lines.push(e);
                }
            }
            return true;
        }
        let Some((tool, context)) = self.context.take() else {
            return false;
        };
        self.lines.clear();
        if std::mem::take(&mut self.discard_link)
            && result
                .as_ref()
                .is_ok_and(|reply| tool_forms::copyable_link(reply, tool).is_some())
        {
            self.clear();
            return true;
        }
        let result = result.and_then(|reply| {
            tool_forms::allow_sensitive_reply(&reply, Some(tool))
                .then_some(reply)
                .ok_or_else(|| "Unexpected reply".to_owned())
        });
        match result {
            Ok(reply) => {
                if tool != Tool::Authorize {
                    self.login = LoginContinuation::capture(&reply, tool, &context);
                }
                if let Reply::Media(liquid_protocol::media_stream::MediaReply::Manifest(manifest)) =
                    &reply
                {
                    self.tracks = manifest
                        .tracks
                        .iter()
                        .map(|track| {
                            let label = format!(
                                "{} · {} · {} · {}",
                                liquid_i18n::display_value(&track.id),
                                liquid_i18n::display_value(&track.label),
                                liquid_i18n::display_value(&track.kind),
                                liquid_i18n::display_value(
                                    track.language.as_deref().unwrap_or("—")
                                )
                            );
                            (track.id.clone(), label, false)
                        })
                        .collect();
                    let source = |name: &str| {
                        tool.fields()
                            .iter()
                            .position(|f| f.id == name)
                            .and_then(|i| context.get(i))
                            .cloned()
                    };
                    self.media_source =
                        source("url").map(|url| (url, source("account").unwrap_or_default()));
                }
                if matches!(reply, Reply::Torrent(_)) {
                    self.torrent_picker =
                        liquid_i18n::ToolPicker::from_reply(&reply, tool, &context);
                }
                if let Reply::Discovery(found) = &reply {
                    self.discovered = found.urls.iter().cloned().map(|url| (url, false)).collect();
                }
                if visible {
                    self.watch.observe(&reply);
                }
                self.receipt = Some((reply, tool, context));
            }
            Err(_) => self.notice_key = Some("forms-gui-tools-lost-receipt"),
        }
        self.scroll.set_offset(Point::default());
        self.localize(lang);
        true
    }

    fn localize(&mut self, lang: Language) {
        if let Some(key) = self.notice_key {
            self.lines = vec![copy(lang, key)];
        } else if let (Some(tool), Some(error)) = (self.tool, self.form_error) {
            self.lines = vec![liquid_i18n::tool_form_error(lang, tool, error)];
        } else if self.confirmation {
            self.lines = vec![copy(lang, "forms-gui-tools-review-help")];
        } else if self.tool == Some(Tool::Catalog) {
            self.lines = tool_catalog_lines(lang);
        } else if let Some((reply, tool, context)) = &self.receipt {
            self.actions = tool_reply_actions(reply, *tool, context, lang);
            if *tool == Tool::Authorize
                && let Some(next) = self
                    .login
                    .as_ref()
                    .and_then(|c| c.after_authorize(reply, context, lang))
            {
                self.actions.insert(0, next);
            }
            self.lines = tool_reply_lines(reply, lang)
                .unwrap_or_else(|| vec![copy(lang, "forms-gui-tools-unexpected-receipt")]);
            if let Some(picker) = &self.torrent_picker {
                // The picker already displays every file and its original index.
                self.lines
                    .truncate(self.lines.len().saturating_sub(picker.items.len()));
            } else if self.media_source.is_some() {
                self.lines.truncate(1);
                self.actions.retain(|a| a.tool != Tool::Start);
            } else if !self.discovered.is_empty() {
                self.lines
                    .truncate(self.lines.len().saturating_sub(self.discovered.len()));
            }
        }
    }

    pub(super) fn set_language(&mut self, lang: Language) {
        self.localize(lang);
    }
}

fn valid_batch_text(value: &str) -> bool {
    value.len() <= liquid_protocol::batch::MAX_BATCH_TEXT_BYTES && !value.contains('\0')
}

fn copy(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(lang, key)
}

impl Downloads {
    pub(super) fn can_pick_tool(&self) -> bool {
        !self.tools.worker.busy() && self.tools.tool.is_none()
    }

    pub(super) fn tool_launcher(&self, group: Group, cx: &mut Context<Self>) -> AnyElement {
        let button = Button::new(match group {
            Group::Providers => "open-providers",
            Group::Discovery => "open-discovery",
            Group::Media => "open-media",
            Group::Workflows => "open-workflows",
            Group::Automation => "open-automation",
            Group::Torrents => "open-torrents",
            Group::Files => "open-files",
            Group::Uploads => "open-uploads",
            Group::Sharing => "open-sharing",
        })
        .ghost()
        .h(px(36.))
        .px_3()
        .rounded(px(9.))
        .cursor_pointer()
        .bg(color(PANEL))
        .text_color(color(TEXT_SECONDARY))
        .icon(group_icon(group))
        .label(tool_label(self.lang, group.label_key()));
        self.launch_group(button, group, cx)
    }

    pub(super) fn running_tool_launcher(
        &self,
        group: Group,
        count: u16,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let button = Button::new(("running-group", group as usize))
            .icon(group_icon(group))
            .h(px(36.))
            .cursor_pointer()
            .label(liquid_i18n::running_tool_label(
                display_locale(self.lang),
                group,
                count,
            ));
        self.launch_group(button, group, cx)
    }

    fn launch_group(&self, button: Button, group: Group, cx: &mut Context<Self>) -> AnyElement {
        button
            .disabled(self.tools.worker.busy() && self.tools.group != group)
            .on_click(cx.listener(move |this, _, window, cx| this.open_group(group, window, cx)))
            .into_any_element()
    }

    fn open_group(&mut self, group: Group, window: &mut Window, cx: &mut Context<Self>) {
        if self.tools.group != group {
            if self.tools.worker.busy() {
                return;
            }
            self.tools.clear();
            self.tools.group = group;
        }
        self.open_subview(Subview::ProfileTools, window, cx);
        cx.notify();
    }

    pub(super) fn other_downloads(
        &self,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let label = dtext(self.lang, "downloads-gui-other");
        let view = cx.weak_entity();
        let lang = self.lang;
        let busy = self.tools.worker.busy().then_some(self.tools.group);
        Button::new("other-downloads")
            .ghost()
            .h(px(40.))
            .bg(color(PANEL))
            .cursor_pointer()
            .text_color(color(TEXT_SECONDARY))
            .accessibility_label(label.clone())
            .when(compact, |button| {
                button.icon(Glyph::Layers).tooltip(label.clone())
            })
            .when(!compact, |button| button.label(label).dropdown_caret(true))
            .dropdown_menu(move |mut menu, _, _| {
                for group in [
                    Group::Torrents,
                    Group::Files,
                    Group::Media,
                    Group::Discovery,
                ] {
                    let owner = view.clone();
                    menu = menu.item(
                        PopupMenuItem::new(tool_label(lang, group.label_key()))
                            .icon(group_icon(group))
                            .disabled(busy.is_some_and(|active| active != group))
                            .on_click(move |_, window, cx| {
                                let _ =
                                    owner.update(cx, |this, cx| this.open_group(group, window, cx));
                            }),
                    );
                }
                menu
            })
    }
    pub(super) fn tool_launchers(
        &self,
        groups: &[Group],
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .px_6()
            .when(self.lang.is_rtl(), |r| r.flex_row_reverse())
            .children(
                groups
                    .iter()
                    .map(|group| self.tool_launcher(*group, cx))
                    .collect::<Vec<_>>(),
            )
    }
    pub(super) fn can_review_collection(&self) -> bool {
        !self.tools.worker.busy() && !self.tools.picker.busy() && !self.tools.confirmation
    }

    pub(super) fn review_collection(
        &mut self,
        source: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_review_collection() {
            return;
        }
        let fields = Tool::Resolve.values(&[("family", "collection"), ("url", &source)]);
        self.open_subview(Subview::ProfileTools, window, cx);
        self.select_tool(Tool::Resolve, fields, window, cx);
        self.tools.origin = TransferOrigin::Downloads;
        if let Some(Editor::Line(url)) = self.tools.inputs.get(1) {
            self.saved_focus[self.navigation.focus_slot()] =
                Some(url.read(cx).focus_handle(cx).downgrade());
        }
    }

    pub(super) fn provider_renewal(&self, job: &Job, cx: &mut Context<Self>) -> AnyElement {
        let fields = Tool::RenewJob.values(&[
            ("id", &job.id.to_string()),
            ("revision", &job.revision.to_string()),
            ("family", "session"),
            ("sha256", job.expected_sha256.as_deref().unwrap_or("")),
        ]);
        Button::new("inspect-provider-renewal")
            .small()
            .ghost()
            .label(tool_label(self.lang, Tool::RenewJob.label_key()))
            .disabled(!self.controls_ready() || self.tools.worker.busy())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_subview(Subview::ProfileTools, window, cx);
                this.select_tool(Tool::RenewJob, fields.clone(), window, cx);
            }))
            .into_any_element()
    }

    pub(super) fn tool_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tools.tool.is_some() && !self.tools.worker.busy() {
            match self.tools.origin {
                TransferOrigin::Downloads => {
                    self.tools.clear();
                    self.back_subview(window, cx);
                    return;
                }
                TransferOrigin::List { from_downloads }
                    if self.view.snapshot_current() && !self.tools.picker.busy() =>
                {
                    self.read_transfer(self.tools.group, None, window, cx);
                    if from_downloads {
                        self.tools.origin = TransferOrigin::Downloads;
                    }
                    return;
                }
                _ => {}
            }
            self.tools.clear();
            self.route_focus[self.navigation.focus_slot()].focus(window, cx);
            cx.notify();
        } else {
            self.back_subview(window, cx);
        }
    }
    pub(super) fn select_tool(
        &mut self,
        tool: Tool,
        values: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tools.worker.busy() {
            return;
        }
        let login = if tool == Tool::Authorize {
            self.tools.login.take()
        } else {
            None
        };
        self.tools.clear();
        self.tools.login = login;
        if let Some(group) = Group::ALL
            .into_iter()
            .find(|g| Tool::all(*g).contains(&tool))
        {
            self.tools.group = group;
        }
        let group = self.tools.group;
        self.tools.selected_torrent = group == Group::Torrents
            && tool.id() == "start"
            && tool
                .fields()
                .iter()
                .zip(&values)
                .filter(|(field, value)| matches!(field.id, "id" | "snapshot") && !value.is_empty())
                .count()
                == 2;
        self.tools.show_transfer_options =
            tool.fields().iter().zip(&values).any(|(field, value)| {
                (transfer_option(group, field.id)
                    || (tool == Tool::Resolve && field.id == "account"))
                    && value != field.default
            });
        self.tools.inputs = tool
            .fields()
            .iter()
            .enumerate()
            .map(|(index, field)| {
                let value = values.get(index).cloned().unwrap_or_default();
                if matches!(field.kind, InputKind::Multiline) {
                    let mut previous = value.clone();
                    let editor = cx.new(|cx| {
                        let mut input = TextareaState::new(window, cx).rows(4);
                        input.set_value(value, window, cx);
                        input
                    });
                    self.tools.multiline_guards.push(cx.subscribe_in(
                        &editor, window, move |this, state, event, window, cx| {
                            if matches!(event, InputEvent::Change) {
                                let text = state.read(cx).value();
                                if valid_batch_text(&text) {
                                    previous = text.to_string();
                                } else {
                                    state.update(cx, |input, cx| input.set_value(previous.clone(), window, cx));
                                    this.tools.notice_key=Some("links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul");
                                    this.tools.localize(this.lang);
                                    cx.notify();
                                }
                            }
                        }));
                    return Editor::Multi(editor);
                }
                Editor::Line(cx.new(|cx| {
                    let mut input = InputState::new(window, cx)
                        .placeholder(tool_placeholder(group, field.id))
                        .validate(|s, _| s.len() <= 8192 && !s.chars().any(char::is_control))
                        .masked(
                            matches!(field.kind, InputKind::Secret)
                                || (field.id == "url" && value.contains('?')),
                        );
                    input.set_value(value, window, cx);
                    input
                }))
            })
            .collect();
        self.tools.tool = Some(tool);
        if tool.fields().is_empty() && !tool.requires_confirmation() {
            self.run_tool(window, cx);
        } else if let Some((_, input)) =
            tool.fields()
                .iter()
                .zip(&self.tools.inputs)
                .find(|(field, _)| {
                    if self.tools.selected_torrent {
                        field.id == "output"
                    } else {
                        !matches!(field.id, "request-id" | "family") || tool.fields().len() == 1
                    }
                })
        {
            input.focus(window, cx);
        }
        cx.notify();
    }
    fn run_tool(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tools.worker.busy() || self.tools.picker.busy() {
            return;
        }
        let Some(tool) = self.tools.tool else { return };
        // A successful non-HTTP transfer becomes a receipt. A second
        // Ctrl+Enter must never resubmit the original form from behind it.
        if self.tools.transfer().is_some() || self.tools.saved_file() {
            return;
        }
        self.tools.watch.stop();
        let values = self
            .tools
            .inputs
            .iter()
            .map(|i| i.value(cx))
            .collect::<Vec<_>>();
        let en = self.lang;
        self.tools.scroll.set_offset(Point::default());
        self.tools.receipt = None;
        self.tools.show_technical = false;
        self.tools.notice_key = None;
        self.tools.form_error = None;
        self.tools.actions.clear();
        if tool == Tool::Catalog {
            self.tools.lines = tool_catalog_lines(en);
            cx.notify();
            return;
        }
        let command = match tool.checked_command(&values) {
            Ok(cmd) => cmd,
            Err(e) => {
                if matches!(e, tool_forms::FormError::InvalidUuid("request-id")) {
                    self.tools.show_request_id = true;
                    self.tools.show_transfer_options = true;
                }
                if matches!(self.tools.group, Group::Files | Group::Torrents) {
                    use tool_forms::FormError::*;
                    self.tools.show_transfer_options |= match e {
                        InvalidField(key)
                        | InvalidUuid(key)
                        | InvalidNumber(key)
                        | NativeAbsolutePath(key)
                        | AbsolutePath(key) => {
                            transfer_option(self.tools.group, key)
                                || (self.tools.selected_torrent && matches!(key, "snapshot" | "id"))
                        }
                        Peer | TlsMode => true,
                        _ => false,
                    };
                }
                self.tools.form_error = Some(e);
                self.tools.confirmation = false;
                self.tools.localize(en);
                cx.notify();
                return;
            }
        };
        // The review locks the displayed fields until the user edits or submits.
        if tool.requires_confirmation() && !self.tools.confirmation {
            self.tools.confirmation = true;
            self.tools.localize(en);
            cx.notify();
            return;
        }
        self.tools.confirmation = false;
        self.tools.reference = None;
        self.tools.candidates.clear();
        self.tools.discovered.clear();
        self.tools.tracks.clear();
        self.tools.media_source = None;
        self.tools.torrent_picker = None;
        self.tools.torrent_marked.clear();
        self.tools.actions.clear();
        self.tools.lines.clear();
        match self.tools.worker.submit(command) {
            Ok(()) => {
                let mut context = values;
                for (i, field) in tool.fields().iter().enumerate() {
                    if matches!(field.kind, InputKind::Secret) {
                        context[i].clear();
                        if let Editor::Line(editor) = &self.tools.inputs[i] {
                            editor.update(cx, |input, cx| input.set_value("", window, cx));
                        }
                    }
                }
                self.tools.context = Some((tool, context));
            }
            Err(e) => self.tools.lines.push(e),
        }
        cx.notify();
    }
    fn operation_choice(&self, tool: Tool, cx: &mut Context<Self>) -> Button {
        let title = tool_label(self.lang, tool.label_key());
        let rtl = self.lang.is_rtl();
        let featured = primary_transfer(self.tools.group, tool.id());
        Button::new(tool.id())
            .ghost()
            .bg(color(if featured { SELECTION } else { PANEL }))
            .when(featured, |b| b.border_1().border_color(color(FOCUS_EDGE)))
            .h(px(if featured { 62. } else { 50. }))
            .flex_1()
            .min_w_0()
            .px_4()
            .gap_3()
            .rounded(px(10.))
            .cursor_pointer()
            .justify_start()
            .when(rtl, |b| b.flex_row_reverse())
            .accessibility_label(title)
            .tooltip(title)
            .child(
                Icon::new(operation_icon(tool, self.tools.group))
                    .size_5()
                    .text_color(color(PRIMARY)),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_size(px(if featured { 16. } else { 14. }))
                    .when(featured, |label| label.font_weight(FontWeight::SEMIBOLD))
                    .when(rtl, |label| label.text_right())
                    .child(title),
            )
            .child(
                Icon::new(if rtl {
                    Glyph::ChevronLeft
                } else {
                    Glyph::ChevronRight
                })
                .size_4()
                .text_color(color(MUTED)),
            )
            .disabled(self.tools.worker.busy())
            .on_click(cx.listener(move |this, _, window, cx| {
                let artifact = (this.navigation.section == Section::Library)
                    .then(|| this.library.read(cx).selected())
                    .flatten();
                this.select_tool(tool, tool.library_values(artifact), window, cx)
            }))
    }

    fn tool_header(&self, cx: &mut Context<Self>) -> Div {
        let en = self.lang;
        let panel = &self.tools;
        let group = tool_label(en, panel.group.label_key());
        let rtl = en.is_rtl();
        div()
            .w_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
            .gap_3()
            .pb_3()
            .border_b_1()
            .border_color(color(DIVIDER))
            .child(
                Button::new("profile-tools-back")
                    .ghost()
                    .cursor_pointer()
                    .icon(if rtl {
                        Glyph::ArrowRight
                    } else {
                        Glyph::ArrowLeft
                    })
                    .label(copy(en, "forms-gui-back"))
                    .on_click(cx.listener(|this, _, window, cx| this.tool_back(window, cx))),
            )
            .child(div().w(px(1.)).h(px(20.)).bg(color(BORDER)))
            .child(
                Icon::new(group_icon(panel.group))
                    .size_5()
                    .text_color(color(PRIMARY)),
            )
            .child(
                div()
                    .id("profile-tools-heading")
                    .aria_label(group)
                    .role(Role::Heading)
                    .aria_level(2)
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .min_w_0()
                    .whitespace_normal()
                    .child(group),
            )
    }

    fn tool_catalog(&self, mut body: Div, layout: Layout, cx: &mut Context<Self>) -> Div {
        let panel = &self.tools;
        let rtl = self.lang.is_rtl();
        let cols = if layout.small { 1 } else { 2 };
        let tools = Tool::all(panel.group);
        let mut secondary = Vec::new();
        let choices = if let Some(&featured) = tools
            .iter()
            .find(|tool| primary_transfer(panel.group, tool.id()))
        {
            body = body.child(
                div()
                    .w_full()
                    .flex()
                    .flex_shrink_0()
                    .child(self.operation_choice(featured, cx)),
            );
            for &tool in tools {
                if tool != featured {
                    secondary.push(tool);
                }
            }
            secondary.sort_by_key(|tool| {
                !matches!(tool.id(), "list" | "capabilities" | "catalog" | "accounts")
            });
            secondary.as_slice()
        } else {
            tools
        };
        for (offset, line) in choices.chunks(cols).enumerate() {
            if !secondary.is_empty() && offset * cols == 2 {
                let title = copy(self.lang, "forms-gui-actions");
                body = body.child(
                    div()
                        .id("transfer-actions")
                        .role(Role::Heading)
                        .aria_level(3)
                        .aria_label(title.clone())
                        .when(rtl, |label| label.text_right())
                        .pt_3()
                        .mt_1()
                        .border_t_1()
                        .border_color(color(DIVIDER))
                        .text_color(color(TEXT_SECONDARY))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                );
            }
            let mut row = div()
                .w_full()
                .flex()
                .flex_shrink_0()
                .gap_3()
                .when(rtl, |row| row.flex_row_reverse());
            for &tool in line {
                row = row.child(self.operation_choice(tool, cx));
            }
            if line.len() < cols {
                row = row.child(div().flex_1().px_4());
            }
            body = body.child(row);
        }
        body
    }

    fn request_id_toggle(
        &self,
        index: usize,
        field: &tool_forms::Input,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let en = self.lang;
        let rtl = en.is_rtl();
        let panel = &self.tools;
        div().flex().when(rtl, |row| row.flex_row_reverse()).child(
            Button::new("toggle-tool-request-id")
                .ghost()
                .small()
                .icon(if panel.show_request_id {
                    Glyph::ChevronDown
                } else if rtl {
                    Glyph::ChevronLeft
                } else {
                    Glyph::ChevronRight
                })
                .label(tool_label(en, field.label_key()))
                .disabled(busy)
                .toggled(panel.show_request_id)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.tools.show_request_id = !this.tools.show_request_id;
                    if this.tools.show_request_id
                        && let Some(input) = this.tools.inputs.get(index)
                    {
                        input.focus(window, cx);
                    }
                    cx.notify();
                })),
        )
    }

    fn tool_input(
        &self,
        field: &tool_forms::Input,
        input: &Editor,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let en = self.lang;
        let rtl = en.is_rtl();
        let panel = &self.tools;
        if let (Some(kind), Editor::Line(editor)) = (path_kind(field), input) {
            panel.picker.field(
                PathField {
                    id: field.id,
                    label: tool_label(en, field.label_key()).to_owned(),
                    kind,
                    input: editor,
                    readonly: busy || panel.confirmation,
                },
                en,
                |this| &mut this.tools.picker,
                cx,
            )
        } else {
            div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().text_size(px(13.)).text_color(color(TEXT_SECONDARY))
                            .when(rtl, |d| d.text_right()).whitespace_normal().child(tool_label(en, field.label_key())))
                        .child(match input {
                            Editor::Line(i) => field_input(i)
                                .id(field.id)
                                .accessibility_id(field.id)
                                .aria_label(tool_label(en, field.label_key()))
                                .disabled(busy || panel.confirmation)
                                .into_any_element(),
                            Editor::Multi(i) => Textarea::new(i)
                                .on_paste({
                                    let weak = cx.entity().downgrade();
                                    move |clipboard, _, cx| {
                                        let invalid = clipboard.text().is_some_and(|s| !valid_batch_text(&s));
                                        if invalid {
                                            let _ = weak.update(cx, |this, cx| {
                                                this.tools.notice_key=Some("links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted");
                                                this.tools.localize(this.lang);
                                                cx.notify();
                                            });
                                        }
                                        invalid
                                    }
                                })
                                .accessibility_id(field.id)
                                .aria_label(tool_label(en, field.label_key()))
                                .disabled(busy || panel.confirmation)
                                .into_any_element(),
                        })
                .into_any_element()
        }
    }

    fn field_choices(
        &self,
        mut fields: Div,
        tool: Tool,
        index: usize,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let en = self.lang;
        let panel = &self.tools;
        let field = &tool.fields()[index];
        let input = &panel.inputs[index];
        if let Some(reference) = liquid_i18n::FormReference::at(tool, index) {
            fields = fields.child(
                Button::new(("choose-reference", index))
                    .small()
                    .label(tool_label(en, reference.label()))
                    .disabled(busy || panel.confirmation)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Err(e) = this.tools.worker.submit(reference.command()) {
                            this.tools.lines = vec![e];
                        } else {
                            this.tools.receipt = None;
                            this.tools.actions.clear();
                            this.tools.lines.clear();
                            this.tools.reference = Some((reference, index));
                            this.tools.candidates.clear();
                        }
                        cx.notify();
                    })),
            );
            if panel.reference.is_some_and(|(_, field)| field == index)
                && let Editor::Line(editor) = input
            {
                for (i, candidate) in panel.candidates.iter().enumerate() {
                    let editor = editor.clone();
                    fields = fields.child(
                        Button::new(("reference-option", i))
                            .small()
                            .label(candidate.label.clone())
                            .disabled(busy || panel.confirmation)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if let Some(entry) = this.tools.candidates.get(i) {
                                    editor.update(cx, |input, cx| {
                                        input.set_value(entry.value.clone(), window, cx)
                                    });
                                }
                                this.tools.reference = None;
                                this.tools.candidates.clear();
                                cx.notify();
                            })),
                    );
                }
            }
        }
        if !field.choices.is_empty()
            && let Editor::Line(editor) = input
        {
            let mut choices = div().flex().flex_wrap().gap_1();
            for (n, &value) in field.choices.iter().enumerate() {
                let editor = editor.clone();
                let selected = editor.read(cx).value().as_ref() == value;
                let label = if field.id == "family" {
                    liquid_i18n::provider_family_label(en, value)
                } else {
                    value
                };
                choices = choices.child(
                    choice(Button::new((field.id, n)), selected)
                        .h(px(36.))
                        .px_3()
                        .label(label)
                        .when(selected, |b| b.icon(Glyph::Check))
                        .when(!selected, |b| b.bg(color(RAISED)))
                        .disabled(busy || panel.confirmation)
                        .on_click(cx.listener(move |_, _, window, cx| {
                            editor.update(cx, |input, cx| input.set_value(value, window, cx));
                            cx.notify();
                        })),
                );
            }
            fields = fields.child(
                choices
                    .id(("tool-field-choices", index))
                    .role(Role::Group)
                    .aria_label(tool_label(en, field.label_key())),
            );
        }
        fields
    }

    fn tool_fields(&self, tool: Tool, busy: bool, cx: &mut Context<Self>) -> Div {
        let panel = &self.tools;
        let mut fields = div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded(px(12.))
            .bg(color(PANEL))
            .min_w_0();
        let mut options_shown = false;
        // Move the already reviewed identity to the end of the guided
        // route without changing the model indexes or the tab order on expand.
        let rows = tool.fields().iter().zip(&panel.inputs).enumerate();
        let identity = |key: &str| panel.selected_torrent && matches!(key, "id" | "snapshot");
        let order = rows
            .clone()
            .filter(|(_, (field, _))| !identity(field.id))
            .chain(rows.filter(|(_, (field, _))| identity(field.id)));
        for (index, (field, input)) in order {
            let advanced = (tool == Tool::Resolve && field.id == "account")
                || transfer_option(panel.group, field.id)
                || identity(field.id)
                || (panel.group == Group::Files && field.id == "request-id");
            if advanced && !panel.confirmation {
                if !options_shown {
                    let rtl = self.lang.is_rtl();
                    let expanded = panel.show_transfer_options;
                    fields = fields.child(
                        div()
                            .flex()
                            .when(rtl, |row| row.flex_row_reverse())
                            .pt_2()
                            .border_t_1()
                            .border_color(color(BORDER))
                            .child(
                                Button::new("transfer-options")
                                    .ghost()
                                    .cursor_pointer()
                                    .toggled(expanded)
                                    .disabled(busy)
                                    .icon(if expanded {
                                        Glyph::ChevronDown
                                    } else if rtl {
                                        Glyph::ChevronLeft
                                    } else {
                                        Glyph::ChevronRight
                                    })
                                    .label(if tool == Tool::Resolve {
                                        tool_label(self.lang, field.label_key()).to_owned()
                                    } else {
                                        copy(
                                            self.lang,
                                            if expanded {
                                                "forms-gui-hide-transfer-options"
                                            } else {
                                                "forms-gui-transfer-options"
                                            },
                                        )
                                    })
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.tools.show_transfer_options = !expanded;
                                        if !expanded
                                            && let Some(input) = this.tools.inputs.get(index)
                                        {
                                            input.focus(window, cx);
                                        }
                                        cx.notify();
                                    })),
                            ),
                    );
                    options_shown = true;
                }
                if !panel.show_transfer_options {
                    continue;
                }
            }
            if field.id == "request-id"
                && tool.fields().len() > 1
                && (!panel.confirmation || tool == Tool::SaveResolved)
            {
                fields = fields.child(self.request_id_toggle(index, field, busy, cx));
                if !panel.show_request_id {
                    continue;
                }
            }
            if field.id == "family" && !field.choices.is_empty() {
                // A closed choice has one editable surface. Keep the canonical
                // underlying value so submitting uses the same contract as CLI.
                fields = fields.child(
                    div()
                        .text_color(color(TEXT_SECONDARY))
                        .text_size(px(13.))
                        .child(tool_label(self.lang, field.label_key())),
                );
            } else {
                fields = fields.child(self.tool_input(field, input, busy, cx));
            }
            fields = self.field_choices(fields, tool, index, busy, cx);
        }

        fields
    }

    fn transfer_heading(&self, reply: &Reply, title: String) -> AnyElement {
        use liquid_protocol::{
            file_transfers::{FileState, FileTransferReply},
            torrents::{TorrentReply, TorrentState},
        };
        let (icon, tint, progress) = match reply {
            Reply::FileTransfer(FileTransferReply::Job(job)) => match job.state {
                FileState::Completed => (Glyph::CircleCheck, SUCCESS_TEXT, None),
                FileState::Paused | FileState::Interrupted => (Glyph::Pause, WARNING_TEXT, None),
                FileState::Failed => (Glyph::CircleAlert, ERROR_TEXT, None),
                _ => (Glyph::ArrowDownToLine, PRIMARY, None),
            },
            Reply::Torrent(TorrentReply::Job(job)) => {
                let (icon, tint) = match job.summary.state {
                    TorrentState::Completed => (Glyph::CircleCheck, SUCCESS_TEXT),
                    TorrentState::Paused => (Glyph::Pause, WARNING_TEXT),
                    TorrentState::Failed => (Glyph::CircleAlert, ERROR_TEXT),
                    TorrentState::Ready => (Glyph::Files, PRIMARY),
                    TorrentState::Checking => (Glyph::ShieldCheck, PRIMARY),
                    TorrentState::Seeding => (Glyph::ArrowUp, PRIMARY),
                    _ => (Glyph::ArrowDownToLine, PRIMARY),
                };
                (
                    icon,
                    tint,
                    (job.summary.wanted > 0).then_some((job.summary.received, job.summary.wanted)),
                )
            }
            _ => (Glyph::Info, PRIMARY, None),
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .min_w_0()
            .child(
                div()
                    .id("transfer-phase")
                    .role(Role::Status)
                    .aria_label(title.clone())
                    .flex()
                    .items_center()
                    .gap_3()
                    .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                    .text_color(color(tint))
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(Icon::new(icon).size_5().flex_shrink_0())
                    .child(div().min_w_0().whitespace_normal().child(title)),
            )
            .when_some(progress, |header, (received, wanted)| {
                header.child(transfer_view::byte_track(received, Some(wanted), tint))
            })
            .into_any_element()
    }

    fn operation_heading(&self, tool: Tool) -> AnyElement {
        if let Some(reply) = self.tools.transfer()
            && let Some(phase) = liquid_i18n::transfer_phase(reply, self.lang)
        {
            return self.transfer_heading(reply, phase);
        }
        let title = tool_label(self.lang, tool.label_key());
        div()
            .id("profile-operation-heading")
            .aria_label(title)
            .role(Role::Heading)
            .aria_level(3)
            .when(self.lang.is_rtl(), |heading| heading.text_right())
            .text_size(px(20.))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_normal()
            .child(title)
            .into_any_element()
    }

    // Keep the primary action and the route back reachable in a short window
    // even on long forms with choices, references and a confirmation step.
    fn tool_actions(&self, tool: Tool, busy: bool, cx: &mut Context<Self>) -> Div {
        let en = self.lang;
        let rtl = en.is_rtl();
        let panel = &self.tools;
        if panel.saved_file() {
            return div().flex().pt_3().child(
                Button::new("show-saved-file")
                    .primary()
                    .cursor_pointer()
                    .icon(Glyph::ListOrdered)
                    .label(ftext(en, "forms-gui-show-downloads"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.tools.clear();
                        this.compact_form_open = false;
                        this.show_inspector = false;
                        this.visit_section(Section::Downloads, window, cx);
                        this.refresh_catalog(cx);
                    })),
            );
        }
        let action = if panel.confirmation {
            copy(en, "forms-gui-tools-confirm")
        } else if tool.requires_confirmation() {
            copy(en, "forms-gui-tools-review")
        } else if matches!(panel.group, Group::Files | Group::Torrents)
            && tool.id() == "list"
            && panel.receipt.is_some()
        {
            tool_label(en, "tools-torrents-refresh").to_owned()
        } else {
            tool_label(en, tool.label_key()).to_owned()
        };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .flex_wrap()
            .gap_2()
            .w_full()
            .max_w(px(780.))
            .pt_3()
            .border_t_1()
            .border_color(color(DIVIDER))
            .when(rtl, |row| row.flex_row_reverse())
            .child(
                Button::new("profile-tools-run")
                    .primary()
                    .h(px(36.))
                    .px_4()
                    .min_w_0()
                    .cursor_pointer()
                    .icon(if panel.confirmation {
                        Glyph::Check
                    } else {
                        operation_icon(tool, panel.group)
                    })
                    .disabled(busy)
                    .tooltip(format!("{action} · Ctrl+Enter"))
                    .accessibility_label(action.clone())
                    .child(div().min_w_0().truncate().child(action))
                    .on_click(cx.listener(|this, _, window, cx| this.run_tool(window, cx))),
            )
            .when(panel.confirmation, |row| {
                row.child(
                    Button::new("profile-tools-edit")
                        .ghost()
                        .label(copy(en, "links-gui-edit"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.tools.confirmation = false;
                            this.tools.lines.clear();
                            cx.notify();
                        })),
                )
            })
    }

    fn tool_response(&self, mut body: Div, busy: bool, cx: &mut Context<Self>) -> Div {
        let en = self.lang;
        let panel = &self.tools;
        if busy {
            body = body.child(accessible_note(
                "profile-tools-busy",
                copy(en, "forms-gui-tools-wait"),
            ));
        }
        if panel.form_error.is_none()
            && panel.notice_key.is_none()
            && let Some((reply, _, _)) = &panel.receipt
            && (matches!(reply,
                Reply::Torrent(liquid_protocol::torrents::TorrentReply::Jobs(jobs)) if !jobs.is_empty())
                || matches!(reply, Reply::FileTransfer(liquid_protocol::file_transfers::FileTransferReply::Jobs(jobs)) if !jobs.is_empty()))
        {
            return self.protocol_jobs(reply, body, cx);
        }
        let problem =
            panel.form_error.is_some() || matches!(&panel.receipt, Some((Reply::Error(_), _, _)));
        let transfer = panel.transfer();
        if let Some(reply) = transfer {
            body = body.child(self.transfer_summary(reply, cx));
        }
        if !panel.lines.is_empty()
            && (transfer.is_none() || panel.show_technical || history::transfer_failed(transfer))
        {
            let mut feedback = div().flex().flex_col().flex_shrink_0().gap_2().min_w_0();
            if problem || panel.confirmation || panel.transfer().is_some() {
                feedback = feedback.p_4().rounded(px(12.)).bg(color(PANEL));
            }
            // The first line is the localized recovery step. Keep the raw
            // daemon diagnostic and stable code available on demand.
            let diagnostic = panel.lines.len() > 1
                && matches!(
                    &panel.receipt,
                    Some((
                        Reply::Error(_)
                            | Reply::Provider(
                                liquid_protocol::providers::ProviderReply::Resolution { .. }
                            ),
                        _,
                        _
                    ))
                );
            let catalog = panel.tool == Some(Tool::Catalog);
            for (i, line) in panel.lines.iter().enumerate() {
                if i > 0 && diagnostic && !panel.show_technical {
                    break;
                }
                let title = i == 0 && (problem || panel.confirmation);
                let detail = (problem && i > 0) || (panel.transfer().is_some() && i == 0);
                let tint = if problem { ERROR_TEXT } else { PRIMARY };
                feedback = feedback.child(
                    div()
                        .id(("profile-tool-line", i))
                        .flex()
                        .items_start()
                        .gap_2()
                        .min_w_0()
                        .when(en.is_rtl(), |row| row.flex_row_reverse())
                        .when(title, |row| {
                            row.child(
                                Icon::new(if problem {
                                    Glyph::CircleAlert
                                } else {
                                    Glyph::Info
                                })
                                .size_5()
                                .flex_shrink_0()
                                .text_color(color(tint)),
                            )
                        })
                        .when(catalog && i == 0, |r| {
                            r.pb_2()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(16.))
                        })
                        .when(catalog && i > 0, |r| {
                            r.px_4().py_3().rounded(px(10.)).bg(color(PANEL))
                        })
                        .role(if catalog { Role::Label } else { Role::Status })
                        .aria_label(line.clone())
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .whitespace_normal()
                                .when(en.is_rtl(), |text| text.text_right())
                                .when(title, |text| {
                                    text.text_color(color(tint)).font_weight(FontWeight::MEDIUM)
                                })
                                .when(detail, |text| {
                                    text.text_size(px(13.)).text_color(color(TEXT_SECONDARY))
                                })
                                .child(line.clone()),
                        ),
                );
            }
            if diagnostic {
                feedback = feedback.child(self.technical_disclosure(cx));
            }
            body = body.child(feedback);
        }
        if panel
            .receipt
            .as_ref()
            .is_some_and(|(r, t, _)| tool_forms::copyable_link(r, *t).is_some())
        {
            body = body.child(
                Button::new("copy-reviewed-link")
                    .label(tool_label(en, "tools-copy-link"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some((reply, tool, _)) = &this.tools.receipt
                            && let Some(url) = tool_forms::copyable_link(reply, *tool)
                        {
                            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                url.to_owned(),
                            ));
                            this.tools.notice_key = Some("tools-link-copied");
                            this.tools.localize(this.lang);
                            cx.notify();
                        }
                    })),
            );
        }
        let mut inline = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_wrap()
            .min_w_0()
            .when(en.is_rtl(), |d| d.flex_row_reverse());
        let resolution = match &panel.receipt {
            Some((
                Reply::Provider(liquid_protocol::providers::ProviderReply::Resolution { items }),
                _,
                _,
            )) => Some(items.as_slice()),
            _ => None,
        };
        let mut files = resolution.unwrap_or_default().iter();
        let mut results = div().flex().flex_col().gap_1().min_w_0();
        for (index, action) in panel.actions.iter().enumerate() {
            if panel.torrent_picker.is_some() && action.tool.id() == "start" {
                // A second action prefilled with every index would silently
                // ignore a partial selection made using the checkboxes.
                continue;
            }
            let label = action.label.clone();
            let button = Button::new(("profile-tool-action", index))
                .when(transfer.is_some(), |b| {
                    b.h(px(36.))
                        .px_3()
                        .when(matches!(action.tool.id(), "resume" | "pause"), |b| {
                            b.primary()
                        })
                        .when(action.tool.id() == "retire", |b| {
                            b.ghost().text_color(color(ERROR_TEXT))
                        })
                })
                .min_w_0()
                .cursor_pointer()
                .disabled(busy)
                .when(en.is_rtl(), |b| b.flex_row_reverse())
                .accessibility_label(label.clone())
                .tooltip(label.clone())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.follow_tool_action(index, window, cx)
                }));
            if resolution.is_some() && action.tool == Tool::Renew {
                // Renewal is paired with its file in the same row.
                continue;
            }
            if resolution.is_some()
                && matches!(action.tool, Tool::SaveResolved | Tool::Inspect)
                && let Some(item) = files.next()
            {
                let name = liquid_i18n::display_value(&item.name);
                let file = button
                    .ghost()
                    .flex_1()
                    .h(px(52.))
                    .px_2()
                    .rounded(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .min_w_0()
                            .w_full()
                            .when(en.is_rtl(), |r| r.flex_row_reverse())
                            .child(super::transfer_view::file_tile(&name))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .when(en.is_rtl(), |r| r.text_right())
                                    .child(name),
                            )
                            .when_some(item.bytes, |r, size| {
                                r.child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(color(TEXT_SECONDARY))
                                        .child(liquid_i18n::compact_bytes(en, size)),
                                )
                            })
                            .child(
                                Icon::new(operation_icon(action.tool, panel.group))
                                    .size_4()
                                    .text_color(color(PRIMARY)),
                            ),
                    );
                let mut row = div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .gap_1()
                    .bg(color(PANEL))
                    .rounded(px(11.))
                    .pr_2()
                    .when(en.is_rtl(), |r| r.flex_row_reverse())
                    .child(file);
                if let Some(renew) = panel
                    .actions
                    .get(index + 1)
                    .filter(|next| next.tool == Tool::Renew)
                {
                    row = row.child(
                        Button::new(("profile-tool-action", index + 1))
                            .ghost()
                            .small()
                            .cursor_pointer()
                            .disabled(busy)
                            .text_color(color(MUTED))
                            .icon(Glyph::RefreshCw)
                            .accessibility_label(renew.label.clone())
                            .tooltip(renew.label.clone())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.follow_tool_action(index + 1, window, cx)
                            })),
                    );
                }
                results = results.child(row);
                continue;
            }
            let button = button
                .icon(operation_icon(action.tool, panel.group))
                .child(div().min_w_0().truncate().child(label));
            if transfer.is_some() {
                inline = inline.child(button);
            } else {
                body = body.child(button);
            }
        }
        if transfer.is_some() {
            body = body.child(inline);
        }
        if resolution.is_some() {
            body = body.child(results);
        }
        body
    }

    fn follow_tool_action(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(action) = self.tools.actions.get(index) {
            let read_job = matches!(action.tool, Tool::Domain(op) if matches!(
                (op.group, op.id),
                (Group::Files, "status") | (Group::Torrents, "inspect")
            )) && !action.tool.requires_confirmation();
            let origin = self.tools.origin;
            self.select_tool(action.tool, action.values.clone(), window, cx);
            self.tools.origin = origin;
            if read_job {
                self.run_tool(window, cx);
            }
        }
    }

    fn torrent_choices(&self, mut body: Div, cx: &mut Context<Self>) -> Div {
        let en = self.lang;
        let panel = &self.tools;
        if let Some(picker) = &panel.torrent_picker {
            let count = picker.items.len();
            let all = panel.torrent_marked.len() == count;
            body = body.child(
                div()
                    .text_color(color(TEXT_SECONDARY))
                    .font_weight(FontWeight::MEDIUM)
                    .child(format!(
                        "{} · {} / {count}",
                        dtext(en, "activity-selected-files"),
                        panel.torrent_marked.len()
                    )),
            );
            body = body.child(
                Checkbox::new("all-torrent-files")
                    .label(tool_label(en, "tools-torrents-select-all"))
                    .checked(all)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tools.torrent_marked.clear();
                        if !all {
                            this.tools.torrent_marked.extend(0..count);
                        }
                        cx.notify();
                    })),
            );
            for (index, (_, label)) in picker.items.iter().enumerate() {
                body = body.child(
                    Checkbox::new(("torrent-file", index))
                        .label(label.clone())
                        .checked(panel.torrent_marked.contains(&index))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.tools.torrent_marked.insert(index) {
                                this.tools.torrent_marked.remove(&index);
                            }
                            cx.notify();
                        })),
                );
            }
            body = body.child(
                Button::new("review-torrent-files")
                    .primary()
                    .h(px(36.))
                    .icon(Glyph::ArrowDownToLine)
                    .label(tool_label(en, "tools-review-torrent-files"))
                    .disabled(panel.torrent_marked.is_empty())
                    .on_click(cx.listener(|this, _, window, cx| {
                        if let Some(picker) = &this.tools.torrent_picker
                            && let Some(values) =
                                picker.draft(this.tools.torrent_marked.iter().copied())
                        {
                            this.select_tool(picker.tool, values, window, cx);
                        }
                    })),
            );
        }
        body
    }

    fn track_choices(&self, mut body: Div, cx: &mut Context<Self>) -> Div {
        let en = self.lang;
        let panel = &self.tools;
        for (index, (_, label, selected)) in panel.tracks.iter().enumerate() {
            body = body.child(
                Checkbox::new(("profile-tool-track", index))
                    .checked(*selected)
                    .label(label.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some((_, _, value)) = this.tools.tracks.get_mut(index) {
                            *value = !*value;
                            cx.notify();
                        }
                    })),
            );
        }
        if let Some((url, account)) = &panel.media_source
            && !panel.tracks.is_empty()
        {
            let tracks = panel
                .tracks
                .iter()
                .filter(|(_, _, sel)| *sel)
                .map(|(id, _, _)| id.as_str())
                .collect::<Vec<_>>()
                .join(",");
            let draft =
                Tool::Start.values(&[("url", url), ("tracks", &tracks), ("account", account)]);
            body = body.child(
                Button::new("profile-tools-review-tracks")
                    .label(copy(en, "forms-gui-tools-review-tracks"))
                    .disabled(tracks.is_empty())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select_tool(Tool::Start, draft.clone(), window, cx)
                    })),
            );
        }
        body
    }

    fn link_choices(&self, mut body: Div, cx: &mut Context<Self>) -> Div {
        let en = self.lang;
        let panel = &self.tools;
        for (index, (url, selected)) in panel.discovered.iter().enumerate() {
            let public = tool_forms::public_candidate(url);
            let text = format!("{} · {}", index + 1, liquid_i18n::display_value(&public));
            body = body.child(
                Checkbox::new(("profile-tool-candidate", index))
                    .checked(*selected)
                    .label(text)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some((_, value)) = this.tools.discovered.get_mut(index) {
                            *value = !*value;
                            cx.notify();
                        }
                    })),
            );
        }
        if !panel.discovered.is_empty() {
            body = body.child(
                Button::new("profile-tools-append")
                    .label(copy(en, "forms-gui-tools-review-links"))
                    .disabled(!panel.discovered.iter().any(|(_, v)| *v))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let items = this
                            .tools
                            .discovered
                            .iter()
                            .filter(|(_, picked)| *picked)
                            .map(|(url, _)| url.clone())
                            .collect();
                        let offer = ExternalLinkDrop::Links(items);
                        let result = this.links.update(cx, |links, cx| {
                            links.prepare_external_links(&offer, false, window, cx)
                        });
                        match result {
                            Ok(()) => this.visit_section(Section::Links, window, cx),
                            Err(issue) => {
                                this.tools.lines = vec![issue.message(this.lang)];
                                cx.notify();
                            }
                        }
                    })),
            );
        }
        body
    }
    pub(super) fn tool_panel(&self, layout: Layout, cx: &mut Context<Self>) -> AnyElement {
        let en = self.lang;
        let busy = self.tools.worker.busy() || self.tools.picker.busy();
        let panel = &self.tools;
        let group = tool_label(en, panel.group.label_key());
        let rtl = en.is_rtl();
        let body = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .max_w(px(if panel.tool.is_some() { 780. } else { 1160. }))
            .gap_3()
            .py_3();
        let body = match panel.tool {
            Some(tool) => body.child(self.operation_heading(tool)),
            None => self.tool_catalog(body, layout, cx),
        };
        let body = self.tool_response(body, busy, cx);
        let body = self.torrent_choices(body, cx);
        let body = self.track_choices(body, cx);
        let body = self.link_choices(body, cx);
        let body = body.when_some(
            panel.tool.filter(|_| {
                !panel.inputs.is_empty()
                    && panel.transfer().is_none()
                    && !panel.reading_transfer()
                    && !panel.saved_file()
            }),
            |body, tool| body.child(self.tool_fields(tool, busy, cx)),
        );
        div()
            .id("profile-tools-content")
            .key_context("LiquidProfileTools")
            .on_action(
                cx.listener(|this, _: &SubmitProfileTool, window, cx| this.run_tool(window, cx)),
            )
            .role(Role::Region)
            .aria_label(group)
            .flex()
            .flex_col()
            .when(rtl, |panel| panel.items_end())
            .px(if layout.small { px(14.) } else { px(24.) })
            .py_3()
            .min_h_0()
            .min_w_0()
            .flex_1()
            .child(self.tool_header(cx))
            .child(
                div()
                    .id("profile-tools-scroll")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .when(rtl, |col| col.items_end())
                    .overflow_y_scroll()
                    .track_scroll(&panel.scroll)
                    .child(body)
                    .vertical_scrollbar(&panel.scroll),
            )
            .when_some(
                panel
                    .tool
                    .filter(|_| panel.transfer().is_none() && !panel.reading_transfer()),
                |column, tool| column.child(self.tool_actions(tool, busy, cx)),
            )
            .into_any_element()
    }
}
