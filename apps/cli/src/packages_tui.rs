//! Package editing is separate from both the batch's submission selection and its queue.
use super::*;
use liquid_protocol::{
    batch::{Batch, BatchOperation},
    packages::{JobOriginDetail, PackageDetail, PackageEdit, PackageGroup},
};
use std::collections::BTreeSet;

#[derive(Default)]
enum Page {
    #[default]
    Groups,
    Name(Option<u64>),
    Review {
        edit: PackageEdit,
        revision: u64,
    },
    Submit(StartMode),
}
#[derive(Clone, Copy)]
enum Read {
    Batch,
    Detail,
}
struct Flight {
    command: Command,
    sequence: u64,
    interrupted: bool,
}
#[derive(Default)]
pub(super) struct Screen {
    pub(super) open: bool,
    batch: Option<Batch>,
    detail: Option<PackageDetail>,
    page: Page,
    name: Field,
    marks: BTreeSet<u16>,
    group: usize,
    row: usize,
    scroll: u16,
    read: Option<Read>,
    flight: Option<Flight>,
    current: bool,
    needs_read: bool,
    rereview: bool,
    invalid_edit_receipt: bool,
    error: Option<ControlFailure>,
    verifying: Option<PackageEdit>,
}
impl Screen {
    fn switch(&mut self, b: &Batch) {
        if self.batch.as_ref().is_none_or(|old| old.id != b.id) {
            *self = Self::default();
        }
        if self
            .batch
            .as_ref()
            .is_none_or(|old| old.revision <= b.revision)
        {
            self.batch = Some(b.clone());
        }
        self.open = true;
        self.scroll = 0;
    }
    pub(super) fn enter(&mut self, b: &Batch, issued: u64) -> Option<Command> {
        self.switch(b);
        if self.flight.is_some() {
            return None;
        }
        self.read = Some(Read::Detail);
        self.next_read(issued)
    }
    pub(super) fn begin_submission(&mut self, b: &Batch, mode: StartMode) {
        self.switch(b);
        self.page = Page::Submit(mode);
        self.read = Some(Read::Detail);
        self.needs_read = true;
    }
    pub(super) fn is_submission(&self) -> bool {
        matches!(self.page, Page::Submit(_))
    }
    pub(super) fn close_submission(&mut self) {
        self.open = false;
        self.page = Page::Groups;
    }
    pub(super) fn submit_key(&self, b: &Batch, mode: StartMode, k: &KeyEvent) -> bool {
        matches!(self.page,Page::Submit(m) if m==mode)
            && self.ready()
            && self.detail.as_ref().is_some_and(|d| d.matches_batch(b))
            && k.modifiers.is_empty()
            && k.code == KeyCode::Char(if mode == StartMode::Held { 'h' } else { 'i' })
    }
    fn ready(&self) -> bool {
        self.current
            && !self.needs_read
            && self.flight.is_none()
            && self.read.is_none()
            && self
                .batch
                .as_ref()
                .zip(self.detail.as_ref())
                .is_some_and(|(b, d)| d.matches_batch(b))
    }
    fn send(&mut self, c: Command, issued: u64) -> Command {
        self.flight = Some(Flight {
            command: c.clone(),
            sequence: issued.wrapping_add(1),
            interrupted: false,
        });
        c
    }
    pub(super) fn next_read(&mut self, issued: u64) -> Option<Command> {
        if self.flight.is_some() {
            return None;
        }
        let b = self.batch.as_ref()?;
        let cmd = match self.read.take()? {
            Read::Batch => Command::InspectBatch { id: b.id },
            Read::Detail => Command::InspectPackages {
                id: b.id,
                expected_revision: b.revision,
                request_id: Uuid::new_v4(),
            },
        };
        Some(self.send(cmd, issued))
    }
    pub(super) fn failed_send(&mut self, s: String) {
        self.flight = None;
        self.error = Some(ControlFailure::local(s, false));
    }
    fn complete_edit(&mut self) {
        let Some(edit) = self.verifying.take() else {
            return;
        };
        if let PackageEdit::Assign { rows, .. } = &edit {
            for row in rows {
                self.marks.remove(row);
            }
        }
        self.name = Field::default();
        self.page = Page::Groups;
        self.rereview = false;
        if let PackageEdit::Create { .. } = edit
            && let Some(d) = &self.detail
        {
            self.group = d
                .packages
                .iter()
                .position(|p| p.id == d.revision)
                .unwrap_or(0);
            self.row = 0;
        }
    }
    pub(super) fn observe(&mut self, v: &ClientView) -> Option<Batch> {
        self.current = v.snapshot_current()
            && !v.snapshot.catalog.recovering
            && self.batch.as_ref().is_some_and(|b| {
                v.snapshot
                    .batches
                    .iter()
                    .any(|s| s.id == b.id && s.revision == b.revision)
            });
        let f = self.flight.as_mut()?;
        if !v.connected {
            f.interrupted = true;
            self.needs_read = true;
            if matches!(f.command, Command::EditPackages { .. }) {
                self.rereview = true;
            }
        }
        if let Command::InspectBatch { id } = f.command {
            let out = v.last_batch.as_ref().filter(|o| {
                o.completed_command == f.sequence && o.operation == BatchOperation::Inspect { id }
            })?;
            self.flight = None;
            match &out.result {
                Ok(Some(b))
                    if b.id == id
                        && b.projections_valid()
                        && self
                            .batch
                            .as_ref()
                            .is_some_and(|old| old.id == id && old.revision <= b.revision) =>
                {
                    self.batch = Some(b.clone());
                    if self.detail.as_ref().is_some_and(|d| d.matches_batch(b)) {
                        self.needs_read = false;
                        self.complete_edit();
                    } else {
                        // A newer revision may legitimately supersede the receipt. Never
                        // join two projections with different row identities or replay an edit.
                        self.rereview |= self.verifying.take().is_some();
                        self.needs_read = true;
                        if self.detail.as_ref().is_none_or(|d| d.revision < b.revision) {
                            self.read = Some(Read::Detail);
                        } else {
                            self.detail = None;
                        }
                    }
                    return Some(b.clone());
                }
                Err(e) => self.error = Some(e.clone()),
                _ => self.needs_read = true,
            }
            return None;
        }
        let (id, request, revision, edit) = match &f.command {
            Command::InspectPackages {
                id,
                request_id,
                expected_revision,
            } => (*id, *request_id, *expected_revision, None),
            Command::EditPackages {
                id,
                request_id,
                expected_revision,
                edit,
            } => (*id, *request_id, *expected_revision, Some(edit.clone())),
            _ => return None,
        };
        let out = v.last_packages.as_ref().filter(|o| {
            o.sequence == f.sequence
                && o.request_id == request
                && o.batch_id == id
                && o.expected_revision == revision
        })?;
        let verified =
            out.result.as_ref().is_ok_and(|d| {
                d.matches_command(&f.command)
                    && (edit.is_none()
                        || self.detail.as_ref().zip(self.batch.as_ref()).is_some_and(
                            |(before, b)| {
                                before.matches_batch(b) && d.confirms_edit(before, &f.command)
                            },
                        ))
            });
        self.flight = None;
        match &out.result {
            Ok(d) if verified => {
                self.error = None;
                self.invalid_edit_receipt = false;
                let matches = self.batch.as_ref().is_some_and(|b| d.matches_batch(b));
                self.verifying = edit;
                self.detail = Some(d.clone());
                self.needs_read = !matches;
                if matches {
                    self.complete_edit();
                } else if self.batch.as_ref().is_some_and(|b| b.revision < d.revision) {
                    self.read = Some(Read::Batch);
                } else {
                    self.rereview |= self.verifying.take().is_some();
                    self.detail = None;
                }
            }
            Err(e) => {
                self.error = Some(e.clone());
                self.needs_read = true;
                self.rereview = edit.is_some();
            }
            _ => {
                self.needs_read = true;
                self.invalid_edit_receipt = edit.is_some();
                self.rereview |= self.invalid_edit_receipt;
                self.detail = None;
            }
        }
        None
    }
    fn groups(&self) -> Option<Vec<PackageGroup>> {
        self.detail.as_ref()?.groups(self.batch.as_ref()?)
    }
    fn focus(&self) -> Option<PackageGroup> {
        let groups = self.groups()?;
        groups
            .get(self.group.min(groups.len().saturating_sub(1)))
            .cloned()
    }
    fn editable_id(&self, g: &PackageGroup) -> Option<u64> {
        let p = g.package.as_ref()?;
        self.detail.as_ref()?.packages.contains(p).then_some(p.id)
    }
    fn scope(&self, e: &PackageEdit) -> Vec<u16> {
        match e {
            PackageEdit::Assign { rows, .. } => rows.clone(),
            PackageEdit::Rename { id, .. } | PackageEdit::Remove { id } => self
                .detail
                .as_ref()
                .into_iter()
                .flat_map(|d| &d.rows)
                .filter(|r| !r.accepted && r.package.as_ref().is_some_and(|p| p.id == *id))
                .map(|r| r.entry_id)
                .collect(),
            PackageEdit::Create { .. } => Vec::new(),
        }
    }
    fn prepare(&mut self, edit: PackageEdit) {
        if !self.ready() {
            return;
        }
        let d = self.detail.as_ref().unwrap();
        let conflict = match &edit {
            PackageEdit::Assign { rows, .. }
                if !rows
                    .iter()
                    .all(|id| d.rows.iter().any(|r| r.entry_id == *id && !r.accepted)) =>
            {
                Some("package_entry_accepted")
            }
            PackageEdit::Assign {
                package: Some(id), ..
            }
            | PackageEdit::Remove { id }
            | PackageEdit::Rename { id, .. }
                if !d.packages.iter().any(|p| p.id == *id) =>
            {
                Some("package_not_found")
            }
            PackageEdit::Remove { .. } if !self.scope(&edit).is_empty() => {
                Some("package_not_empty")
            }
            PackageEdit::Create { .. }
                if d.packages.len() >= liquid_protocol::packages::MAX_PACKAGES =>
            {
                Some("package_capacity")
            }
            _ => None,
        };
        if let Err(p) = edit.validate().and_then(|()| {
            conflict.map_or(Ok(()), |c| Err(liquid_protocol::Problem::new(c, "", "")))
        }) {
            self.error = Some(ControlFailure::from_problem(p, false));
        } else {
            self.page = Page::Review {
                edit,
                revision: d.revision,
            };
            self.error = None;
            self.rereview = false;
        }
        self.scroll = 0;
    }
    pub(super) fn handle(&mut self, event: Event, issued: u64) -> Effect {
        if let Event::Paste(value) = event {
            if matches!(self.page, Page::Name(_)) {
                self.name.insert(&value);
            }
            return Effect::None;
        }
        let Event::Key(k) = event else {
            return Effect::None;
        };
        if k.kind == KeyEventKind::Release {
            return Effect::None;
        }
        match k.code {
            KeyCode::PageUp => {
                self.scroll = self.scroll.saturating_sub(5);
                return Effect::None;
            }
            KeyCode::PageDown => {
                self.scroll = self.scroll.saturating_add(5);
                return Effect::None;
            }
            KeyCode::F(5) if self.flight.as_ref().is_none_or(|f| f.interrupted) => {
                self.flight = None;
                self.read = Some(Read::Batch);
                self.needs_read = true;
                return self.next_read(issued).map_or(Effect::None, Effect::Send);
            }
            KeyCode::Esc => {
                if self
                    .flight
                    .as_ref()
                    .is_some_and(|f| matches!(f.command, Command::EditPackages { .. }))
                {
                    return Effect::None;
                }
                if self.flight.is_some() || matches!(self.page, Page::Groups) {
                    self.open = false;
                } else {
                    self.page = Page::Groups;
                    self.scroll = 0;
                }
                return Effect::None;
            }
            _ => {}
        }
        if self.flight.is_some() {
            return Effect::None;
        }
        if let Page::Name(rename) = self.page {
            if k.code == KeyCode::Enter {
                let name = self.name.value.clone();
                self.prepare(rename.map_or_else(
                    || PackageEdit::Create { name: name.clone() },
                    |id| PackageEdit::Rename {
                        id,
                        name: name.clone(),
                    },
                ));
            } else {
                self.name.key(k);
            }
            return Effect::None;
        }
        if k.modifiers
            .intersects(KeyModifiers::ALT | KeyModifiers::CONTROL)
        {
            return Effect::None;
        }
        if let Page::Review { edit, revision } = &self.page {
            if k.code == KeyCode::Enter {
                self.prepare(edit.clone());
            } else if matches!(k.code, KeyCode::Char('y' | 'Y'))
                && k.kind == KeyEventKind::Press
                && !self.rereview
                && self.ready()
                && self.batch.as_ref().is_some_and(|b| b.revision == *revision)
            {
                let cmd = Command::EditPackages {
                    id: self.batch.as_ref().unwrap().id,
                    expected_revision: *revision,
                    request_id: Uuid::new_v4(),
                    edit: edit.clone(),
                };
                self.error = None;
                return Effect::Send(self.send(cmd, issued));
            }
            return Effect::None;
        }
        if self.is_submission() {
            return Effect::None;
        }
        let Some(groups) = self.groups() else {
            return Effect::None;
        };
        self.group = self.group.min(groups.len().saturating_sub(1));
        let Some(group) = groups.get(self.group) else {
            return Effect::None;
        };
        let editable = self.editable_id(group);
        match k.code {
            KeyCode::Left | KeyCode::Right => {
                self.group = (self.group
                    + if k.code == KeyCode::Left {
                        groups.len() - 1
                    } else {
                        1
                    })
                    % groups.len();
                self.row = 0;
                self.scroll = 0;
            }
            KeyCode::Up => {
                self.row = self.row.saturating_sub(1);
                self.scroll = 0;
            }
            KeyCode::Down => {
                self.row = (self.row + 1).min(group.rows.len().saturating_sub(1));
                self.scroll = 0;
            }
            KeyCode::Char(' ')
                if k.kind == KeyEventKind::Press
                    && let Some(id) = group.rows.get(self.row)
                    && !self.marks.remove(id)
                    && self.detail.as_ref().is_some_and(|d| {
                        d.rows.iter().any(|r| r.entry_id == *id && !r.accepted)
                    }) =>
            {
                self.marks.insert(*id);
            }
            KeyCode::Char('n' | 'N') if self.ready() => {
                self.page = Page::Name(None);
                self.scroll = 0;
            }
            KeyCode::Char('r' | 'R')
                if self.ready()
                    && let Some(id) = editable =>
            {
                let v = group.package.as_ref().unwrap().name.clone();
                self.name = Field {
                    cursor: v.len(),
                    value: v,
                };
                self.page = Page::Name(Some(id));
                self.scroll = 0;
            }
            KeyCode::Char('a' | 'A')
                if !group.legacy && (group.package.is_none() || editable.is_some()) =>
            {
                self.prepare(PackageEdit::Assign {
                    package: editable,
                    rows: self.marks.iter().copied().collect(),
                });
            }
            KeyCode::Char('d' | 'D') if let Some(id) = editable => {
                self.prepare(PackageEdit::Remove { id })
            }
            _ => {}
        }
        Effect::None
    }
}

#[derive(Default)]
pub(super) struct Origin {
    pub(super) open: bool,
    id: Option<Uuid>,
    request: Option<(Uuid, u64)>,
    result: Option<Result<JobOriginDetail, ControlFailure>>,
    scroll: u16,
}
impl Origin {
    pub(super) fn enter(&mut self, id: Uuid, issued: u64) -> Command {
        let request_id = Uuid::new_v4();
        self.open = true;
        self.id = Some(id);
        self.result = None;
        self.scroll = 0;
        self.request = Some((request_id, issued.wrapping_add(1)));
        Command::InspectBatchOrigin { request_id, id }
    }
    pub(super) fn observe(&mut self, view: &ClientView) {
        if let Some((req, seq)) = self.request
            && let Some(out) = view.last_batch_origin.as_ref()
            && out.sequence == seq
            && self.id == Some(out.id)
            && out.request_id == req
        {
            self.result = Some(out.result.clone());
            self.request = None;
        }
    }
    pub(super) fn failed_send(&mut self, detail: String) {
        self.request = None;
        self.result = Some(Err(ControlFailure::local(detail, false)));
    }
    pub(super) fn handle(&mut self, event: Event, issued: u64) -> Effect {
        if let Event::Key(k) = event
            && k.kind != KeyEventKind::Release
        {
            match k.code {
                KeyCode::Esc => self.open = false,
                KeyCode::F(5) if let Some(id) = self.id => {
                    return Effect::Send(self.enter(id, issued));
                }
                KeyCode::PageUp | KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::PageDown | KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
                _ => {}
            }
        }
        Effect::None
    }
}

impl App {
    fn package_error(&self, e: &ControlFailure) -> String {
        if let Some(p) = &e.problem {
            self.localized(&liquid_i18n::package_problem(self.locale(), p))
        } else {
            self.failure_text(e)
        }
    }
    pub(super) fn draw_batch_origin(&mut self, frame: &mut Frame, area: Rect) {
        let body = match &self.batch_origin.result {
            Some(Ok(d)) => self.localized(&liquid_i18n::package_origin(self.locale(), d)),
            Some(Err(e)) => self.package_error(e),
            None => self.tr("links-tui-waiting-esc-downloads-ctrl-c-quit"),
        };
        self.batch_origin.scroll = panel(
            frame,
            area,
            self.theme,
            self.tr("links-package-inspect-origin"),
            vec![body],
            self.tr("links-package-tui-origin-keys"),
            self.batch_origin.scroll,
        );
    }
    pub(super) fn draw_packages(&mut self, frame: &mut Frame, area: Rect) {
        let s = &self.packages;
        let locale = self.locale();
        let mut body = Vec::new();
        let mut keys = "links-package-tui-keys";
        if let Some(b) = &s.batch {
            body.push(self.msg(
                "links-package-heading",
                &[
                    ("batch", liquid_i18n::Arg::Text(&b.id.to_string())),
                    ("revision", liquid_i18n::Arg::Text(&b.revision.to_string())),
                ],
            ));
        }
        if s.flight
            .as_ref()
            .is_some_and(|f| f.interrupted && matches!(f.command, Command::EditPackages { .. }))
            || s.error.as_ref().is_some_and(|e| e.indeterminate)
            || s.invalid_edit_receipt
        {
            body.push(self.tr("links-package-unconfirmed"));
        }
        if let Some(e) = &s.error {
            body.push(self.package_error(e));
        }
        if s.read.is_some() || s.flight.is_some() {
            body.push(self.tr("links-tui-waiting-esc-downloads-ctrl-c-quit"));
        } else if !s.ready() {
            body.push(self.tr("links-package-cli-reread"));
        }
        match &s.page {
            Page::Groups => {
                if let Some(g) = s.focus() {
                    body.push(self.localized(&liquid_i18n::package_group_summary(locale, &g)));
                    let Some(d) = s.detail.as_ref() else { return };
                    if let Some(id) = g.rows.get(s.row.min(g.rows.len().saturating_sub(1)))
                        && let Some(r) = d.rows.iter().find(|r| r.entry_id == *id)
                        && let Some(e) = s
                            .batch
                            .as_ref()
                            .and_then(|b| b.entries.iter().find(|e| e.id == *id))
                    {
                        body.push(format!(
                            "{} {}",
                            if s.marks.contains(id) { "[x]" } else { "[ ]" },
                            self.localized(&liquid_i18n::package_row(locale, r))
                        ));
                        let name = self.data(&e.name);
                        let path = self.data(&e.destination.to_string_lossy());
                        body.push(format!("{name}  {path}"));
                        body.extend(
                            e.duplicates.iter().map(|dup| {
                                self.localized(&liquid_i18n::batch_duplicate(locale, dup))
                            }),
                        );
                        if let Some(p) = &e.problem {
                            body.push(self.localized(&liquid_i18n::package_problem(locale, p)));
                        }
                    }
                    if !s.marks.is_empty() {
                        body.push(format!("[x] {}", row_ids(s.marks.iter().copied())));
                    }
                }
            }
            Page::Name(rename) => {
                keys = "links-package-tui-name-keys";
                body.push(self.tr(if rename.is_some() {
                    "links-package-rename"
                } else {
                    "links-package-create"
                }));
                let (before, after) = s.name.value.split_at(s.name.cursor);
                body.push(format!("> {}|{}", self.data(before), self.data(after)));
            }
            Page::Review { edit, revision } => {
                keys = "links-package-tui-confirm-keys";
                let label = |id: u64| {
                    s.detail
                        .as_ref()
                        .and_then(|d| d.packages.iter().find(|p| p.id == id))
                        .map_or_else(
                            || format!("ID {id}"),
                            |p| self.localized(&liquid_i18n::package_label(locale, p)),
                        )
                };
                let action = match edit {
                    PackageEdit::Create { name } => {
                        format!("{}: {}", self.tr("links-package-create"), self.data(name))
                    }
                    PackageEdit::Rename { id, name } => format!(
                        "{}: {} -> {}",
                        self.tr("links-package-rename"),
                        label(*id),
                        self.data(name)
                    ),
                    PackageEdit::Assign { package, .. } => format!(
                        "{}: {}",
                        self.tr("links-package-assign"),
                        package.map_or_else(|| self.tr("links-package-none"), label)
                    ),
                    PackageEdit::Remove { id } => {
                        format!("{}: {}", self.tr("links-package-remove"), label(*id))
                    }
                };
                if let Some(b) = &s.batch {
                    body.push(self.msg(
                        "links-package-scope",
                        &[
                            ("action", liquid_i18n::Arg::Message(&action)),
                            ("batch", liquid_i18n::Arg::Text(&b.id.to_string())),
                            ("revision", liquid_i18n::Arg::Text(&revision.to_string())),
                            ("rows", liquid_i18n::Arg::Message(&row_ids(s.scope(edit)))),
                        ],
                    ));
                }
                if s.rereview || s.batch.as_ref().is_some_and(|b| b.revision != *revision) {
                    body.push(self.tr("links-package-cli-reread"));
                }
            }
            Page::Submit(mode) => {
                keys = if *mode == StartMode::Held {
                    "links-tui-h-confirm-save-esc-back"
                } else {
                    "links-tui-i-confirm-start-esc-back"
                };
                body.insert(
                    0,
                    self.tr(if *mode == StartMode::Held {
                        "links-tui-save-selected"
                    } else {
                        "links-tui-start-selected"
                    }),
                );
                // A retained projection can belong to the same revision but must not
                // appear as the current submission review while its read is pending.
                if s.ready()
                    && let Some(lines) = s
                        .batch
                        .as_ref()
                        .zip(s.detail.as_ref())
                        .and_then(|(b, d)| liquid_i18n::package_group_lines(locale, b, d))
                {
                    body.extend(lines.into_iter().skip(1).map(|l| self.localized(&l)));
                }
            }
        }
        let help = self.tr(keys);
        self.packages.scroll = panel(
            frame,
            area,
            self.theme,
            self.tr("links-package-title"),
            body,
            help,
            s.scroll,
        );
    }
}
fn row_ids(ids: impl IntoIterator<Item = u16>) -> String {
    format!(
        "[{}]",
        ids.into_iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn panel(
    frame: &mut Frame,
    area: Rect,
    theme: Theme,
    title: String,
    body: Vec<String>,
    help: String,
    scroll: u16,
) -> u16 {
    let keys = super::multiselect::wrapped(&[help], area.width);
    let [head, content, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(keys.len() as u16),
    ])
    .areas(area);
    let lines = super::multiselect::wrapped(&body, content.width);
    let offset = scroll.min(
        lines
            .len()
            .saturating_sub(usize::from(content.height))
            .min(u16::MAX as usize) as u16,
    );
    frame.render_widget(Paragraph::new(title).style(theme.accent), head);
    frame.render_widget(
        Paragraph::new(lines).style(theme.base).scroll((offset, 0)),
        content,
    );
    frame.render_widget(Paragraph::new(keys).style(theme.muted), foot);
    offset
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{
        Reply,
        batch::{BatchEntry, BatchSummary},
        client::BatchOutcome,
        packages::{BatchOrigin, OriginOutcome, PackageLabel, PackageOutcome, PackageRow},
    };
    fn batch() -> Batch {
        let rows = (1..=3)
            .map(|id| BatchEntry {
                metalink: None,
                id,
                name: format!("row{id}.bin"),
                source: "http://127.0.0.1".into(),
                destination: format!("row{id}.bin").into(),
                selected: id != 2,
                total: if id == 1 { None } else { Some(0) },
                current_job: None,
                retired_record: None,
                placement: Default::default(),
                directory_origin: Default::default(),
                job_id: (id == 3).then(Uuid::new_v4),
                problem: None,
                duplicates: vec![],
            })
            .collect();
        Batch {
            id: Uuid::new_v4(),
            name: "review".into(),
            revision: 7,
            directory: ".".into(),
            placement: None,
            directory_origin: Default::default(),
            entries: rows,
            last_submission: None,
        }
    }
    fn view(b: &Batch) -> ClientView {
        ClientView {
            connected: true,
            snapshot: Snapshot {
                batches: vec![BatchSummary {
                    id: b.id,
                    revision: b.revision,
                    name: b.name.clone(),
                    entries: 3,
                    selected: 2,
                    accepted: 1,
                }],
                ..Default::default()
            },
            ..Default::default()
        }
    }
    fn data(b: &Batch, req: Uuid) -> PackageDetail {
        let label = PackageLabel {
            id: 2,
            name: "Fotos".into(),
        };
        PackageDetail {
            request_id: req,
            batch_id: b.id,
            revision: b.revision,
            packages: vec![label.clone()],
            rows: b
                .entries
                .iter()
                .map(|e| PackageRow {
                    entry_id: e.id,
                    accepted: e.job_id.is_some(),
                    package: (e.id == 1 || e.id == 3).then(|| label.clone()),
                    legacy: false,
                })
                .collect(),
        }
    }
    fn key(c: KeyCode) -> Event {
        Event::Key(KeyEvent::new(c, KeyModifiers::NONE))
    }
    fn reviewed() -> (Screen, Batch, ClientView) {
        let b = batch();
        let mut s = Screen::default();
        let cmd = s.enter(&b, 0).unwrap();
        let Command::InspectPackages { request_id, .. } = cmd else {
            panic!("read")
        };
        let mut v = view(&b);
        v.last_packages =
            PackageOutcome::from_reply(&cmd, 1, &Ok(Reply::Packages(data(&b, request_id))));
        s.observe(&v);
        assert!(s.ready());
        (s, b, v)
    }
    #[test]
    fn grouping_marks_pending_ids_across_groups_and_never_selects_accepted_rows() {
        let (mut s, b, _) = reviewed();
        s.handle(key(KeyCode::Char(' ')), 1);
        s.handle(key(KeyCode::Down), 1);
        s.handle(key(KeyCode::Char(' ')), 1);
        assert_eq!(s.marks.iter().copied().collect::<Vec<_>>(), [1]);
        s.handle(key(KeyCode::Right), 1);
        s.handle(key(KeyCode::Char(' ')), 1);
        assert_eq!(s.marks.iter().copied().collect::<Vec<_>>(), [1, 2]);
        assert!(matches!(s.handle(key(KeyCode::Char('a')), 1), Effect::None));
        let Effect::Send(Command::EditPackages {
            id,
            expected_revision,
            edit: PackageEdit::Assign { package, rows },
            ..
        }) = s.handle(key(KeyCode::Char('y')), 1)
        else {
            panic!("one reviewed mutation")
        };
        assert_eq!(
            (id, expected_revision, package, rows),
            (b.id, b.revision, None, vec![1, 2])
        );
        assert!(matches!(s.handle(key(KeyCode::Char('y')), 1), Effect::None));
        assert!(!s.batch.as_ref().unwrap().entries[1].selected);
    }
    #[test]
    fn lost_ack_preserves_unicode_draft_and_requires_read_and_new_review() {
        let (mut s, b, mut v) = reviewed();
        s.handle(key(KeyCode::Char('n')), 1);
        s.handle(Event::Paste("🦀 Fotos".into()), 1);
        s.handle(key(KeyCode::Enter), 1);
        let Effect::Send(edit) = s.handle(key(KeyCode::Char('y')), 1) else {
            panic!("send")
        };
        let Command::EditPackages {
            request_id: first, ..
        } = edit
        else {
            panic!("edit")
        };
        let lost = PackageOutcome::from_reply(&edit, 2, &Err("lost reply".into())).unwrap();
        let mut foreign = lost.clone();
        foreign.request_id = Uuid::new_v4();
        v.last_packages = Some(foreign);
        s.observe(&v);
        assert!(s.flight.is_some());
        v.last_packages = Some(lost);
        s.observe(&v);
        assert!(s.rereview);
        assert!(matches!(s.handle(key(KeyCode::Char('y')), 2), Effect::None));
        let Effect::Send(Command::InspectBatch { id }) = s.handle(key(KeyCode::F(5)), 2) else {
            panic!("read only")
        };
        assert_eq!(id, b.id);
        let mut changed = b.clone();
        changed.revision = 8;
        let mut v = view(&changed);
        v.last_batch = Some(BatchOutcome {
            completed_command: 3,
            operation: BatchOperation::Inspect { id },
            result: Ok(Some(changed.clone())),
        });
        s.observe(&v);
        let read = s.next_read(3).unwrap();
        let Command::InspectPackages { request_id, .. } = read else {
            panic!("packages")
        };
        v.last_packages =
            PackageOutcome::from_reply(&read, 4, &Ok(Reply::Packages(data(&changed, request_id))));
        s.observe(&v);
        assert!(s.ready());
        assert!(matches!(s.handle(key(KeyCode::Char('y')), 4), Effect::None));
        s.handle(key(KeyCode::Enter), 4);
        let Effect::Send(Command::EditPackages {
            request_id: next,
            expected_revision: 8,
            edit: PackageEdit::Create { name },
            ..
        }) = s.handle(key(KeyCode::Char('y')), 4)
        else {
            panic!("reviewed again")
        };
        assert_ne!(first, next);
        assert_eq!(name, "🦀 Fotos");
    }
    #[test]
    fn edit_needs_matching_batch_before_new_id_is_used_and_malformed_detail_does_not_loop() {
        let (mut s, b, mut v) = reviewed();
        s.marks.insert(1);
        s.prepare(PackageEdit::Create {
            name: "Fotos".into(),
        });
        let Effect::Send(cmd) = s.handle(key(KeyCode::Char('y')), 1) else {
            panic!("create")
        };
        let Command::EditPackages { request_id, .. } = cmd else {
            panic!()
        };
        let mut bumped = b.clone();
        bumped.revision += 1;
        let mut d = data(&bumped, request_id);
        d.packages.push(PackageLabel {
            id: bumped.revision,
            name: "Fotos".into(),
        });
        v.last_packages = PackageOutcome::from_reply(&cmd, 2, &Ok(Reply::Packages(d)));
        s.observe(&v);
        assert!(matches!(s.page, Page::Review { .. }));
        assert!(!s.ready());
        assert!(matches!(s.next_read(2), Some(Command::InspectBatch { .. })));
        v = view(&bumped);
        v.last_batch = Some(BatchOutcome {
            completed_command: 3,
            operation: BatchOperation::Inspect { id: b.id },
            result: Ok(Some(bumped.clone())),
        });
        s.observe(&v);
        assert!(matches!(s.page, Page::Groups));
        assert_eq!(s.focus().unwrap().package.unwrap().id, 8);
        assert!(
            s.marks.contains(&1),
            "creating the target does not discard rows marked for assignment"
        );
        let read = s.enter(&bumped, 3).unwrap();
        let Command::InspectPackages { request_id, .. } = read else {
            panic!()
        };
        let mut wrong = data(&bumped, request_id);
        wrong.rows[2].accepted = false;
        v.last_packages = PackageOutcome::from_reply(&read, 4, &Ok(Reply::Packages(wrong)));
        s.observe(&v);
        assert!(!s.ready());
        assert!(s.next_read(4).is_none());
    }
    #[test]
    fn origin_read_matches_job_request_and_sequence_without_a_live_batch() {
        let mut origin = Origin::default();
        let id = Uuid::new_v4();
        let cmd = origin.enter(id, 8);
        let Command::InspectBatchOrigin { request_id, .. } = cmd else {
            panic!()
        };
        let detail = JobOriginDetail {
            request_id,
            id,
            origin: Some(BatchOrigin {
                batch_id: Uuid::new_v4(),
                entry_id: 1,
                package: None,
            }),
        };
        let good =
            OriginOutcome::from_reply(&cmd, 9, &Ok(Reply::BatchOrigin(detail.clone()))).unwrap();
        let mut other = good.clone();
        other.id = Uuid::new_v4();
        let mut view = ClientView {
            connected: true,
            last_batch_origin: Some(other),
            ..Default::default()
        };
        origin.observe(&view);
        assert!(origin.result.is_none());
        view.last_batch_origin = Some(good);
        origin.observe(&view);
        assert_eq!(origin.result, Some(Ok(detail)));
    }
    #[test]
    fn receipt_that_rewrites_an_accepted_row_is_unconfirmed_and_never_replayed() {
        let (mut s, mut b, mut v) = reviewed();
        s.prepare(PackageEdit::Rename {
            id: 2,
            name: "Viaje".into(),
        });
        let Effect::Send(edit) = s.handle(key(KeyCode::Char('y')), 1) else {
            panic!("reviewed rename")
        };
        let Command::EditPackages { request_id, .. } = edit else {
            panic!()
        };
        b.revision += 1;
        let mut altered = data(&b, request_id);
        altered.packages[0].name = "Viaje".into();
        altered.rows[0].package = Some(altered.packages[0].clone());
        // An accepted job's frozen capture cannot follow a later rename.
        altered.rows[2].package = Some(altered.packages[0].clone());
        assert!(altered.matches_command(&edit));
        assert!(!altered.confirms_edit(s.detail.as_ref().unwrap(), &edit));
        v.last_packages = PackageOutcome::from_reply(&edit, 2, &Ok(Reply::Packages(altered)));
        s.observe(&v);
        assert!(s.needs_read && s.rereview && s.invalid_edit_receipt && s.detail.is_none());
        assert!(matches!(s.page, Page::Review { .. }));
        assert!(s.next_read(2).is_none());
        assert!(matches!(s.handle(key(KeyCode::Char('y')), 2), Effect::None));
        assert!(matches!(
            s.handle(key(KeyCode::F(5)), 2),
            Effect::Send(Command::InspectBatch { .. })
        ));
    }

    #[test]
    fn incremental_submit_frame_shows_each_row_once_only_after_current_receipt() {
        use ratatui::{Terminal, backend::TestBackend};
        let (s, mut b, mut v) = reviewed();
        b.entries[0].destination =
            format!("C:/test-fixtures/{}/bundle.bin", "a".repeat(100)).into();
        let mut app = App::new(Language::En, true, false);
        app.packages = s;
        let mut t = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut frame = |app: &mut App| -> String {
            t.draw(|f| app.draw(f, &v.snapshot, true, None)).unwrap();
            t.backend()
                .buffer()
                .content
                .chunks(120)
                .map(|cells| {
                    cells
                        .iter()
                        .map(|c| c.symbol())
                        .collect::<String>()
                        .trim_end()
                        .to_owned()
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        frame(&mut app);
        app.packages.begin_submission(&b, StartMode::Held);
        let waiting = frame(&mut app);
        assert!(
            !waiting.contains("Selected across all packages"),
            "cached groups must not appear in a pending confirmation: {waiting}"
        );
        let cmd = app.packages.next_read(1).unwrap();
        let Command::InspectPackages { request_id, .. } = cmd else {
            panic!()
        };
        v.last_packages =
            PackageOutcome::from_reply(&cmd, 2, &Ok(Reply::Packages(data(&b, request_id))));
        app.packages.observe(&v);
        let ready = frame(&mut app);
        for row in [
            "Row 1 · Pending: Fotos (ID 2)",
            "Row 2 · Pending: No package",
            "Row 3 · Accepted: Fotos (ID 2)",
        ] {
            assert_eq!(ready.matches(row).count(), 1, "{ready}");
            assert!(ready.lines().any(|line| line == row), "{ready}");
        }
        assert_eq!(
            ready,
            frame(&mut app),
            "unchanged draw produced different cells"
        );
    }
}
