use super::*;
use liquid_protocol::packages::{PackageDetail, PackageEdit, PackageOutcome};
use std::time::{Duration, Instant};
#[derive(Default)]
pub(super) struct Panel {
    pub open: bool,
    pub submit: Option<StartMode>,
    pub staged: Option<Command>,
    pub pending: Option<Pending>,
    pub refresh: bool,
    batch: Option<Uuid>,
    detail: Option<PackageDetail>,
    uncertain: Option<(Command, Vec<u16>)>,
    choice: Option<u64>,
    marks: Vec<u16>,
    page: usize,
}
pub(super) struct Pending {
    command: Command,
    pub sequence: Option<u64>,
    at: Instant,
}
impl Panel {
    pub(super) fn protects_drop(&self) -> bool {
        self.open || self.staged.is_some() || self.uncertain.is_some() || self.refresh
    }
}
impl Pending {
    fn matches(&self, o: &PackageOutcome) -> bool {
        let (request, id, rev) = match &self.command {
            Command::InspectPackages {
                request_id,
                id,
                expected_revision,
            }
            | Command::EditPackages {
                request_id,
                id,
                expected_revision,
                ..
            } => (*request_id, *id, *expected_revision),
            _ => return false,
        };
        self.sequence == Some(o.sequence)
            && o.request_id == request
            && o.batch_id == id
            && o.expected_revision == rev
            && (o.result.is_err()
                || o.result
                    .as_ref()
                    .is_ok_and(|d| d.matches_command(&self.command)))
    }
}
impl Panel {
    pub fn ready(&self, b: &Batch) -> bool {
        self.pending.is_none() && self.detail.as_ref().is_some_and(|d| d.matches_batch(b))
    }
}
fn pending_scope(d: &PackageDetail, edit: &PackageEdit) -> Vec<u16> {
    match edit {
        PackageEdit::Assign { rows, .. } => rows.clone(),
        PackageEdit::Create { .. } => vec![],
        PackageEdit::Rename { id, .. } | PackageEdit::Remove { id } => d
            .rows
            .iter()
            .filter(|r| !r.accepted && r.package.as_ref().is_some_and(|p| p.id == *id))
            .map(|r| r.entry_id)
            .collect(),
    }
}
fn scope_text(
    lang: Language,
    id: Uuid,
    expected_revision: u64,
    edit: &PackageEdit,
    rows: &[u16],
) -> String {
    let scope = match edit {
        PackageEdit::Create { name } => liquid_i18n::display_value(name),
        PackageEdit::Rename { id, name } => {
            format!("#{id} → {}", liquid_i18n::display_value(name))
        }
        PackageEdit::Assign { package, rows } => format!(
            "{rows:?} → {}",
            package
                .map(|i| format!("#{i}"))
                .unwrap_or(ltext(lang, "links-package-none"))
        ),
        PackageEdit::Remove { id } => format!("#{id}"),
    };
    let rows = rows
        .iter()
        .map(u16::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let action = format!("{} · {scope}", ltext(lang, action_key(edit)));
    lformat(
        lang,
        "links-package-scope",
        &[
            ("batch", Arg::Text(&id.to_string())),
            ("revision", Arg::Text(&expected_revision.to_string())),
            ("action", Arg::Message(&action)),
            ("rows", Arg::Text(&rows)),
        ],
    )
}
fn action_key(edit: &PackageEdit) -> &'static str {
    match edit {
        PackageEdit::Create { .. } => "links-package-create",
        PackageEdit::Rename { .. } => "links-package-rename",
        PackageEdit::Assign { .. } => "links-package-assign",
        PackageEdit::Remove { .. } => "links-package-remove",
    }
}

impl LinksView {
    pub(super) fn open_packages(&mut self, submit: Option<StartMode>, cx: &mut Context<Self>) {
        let Some(b) = self.current.as_ref() else {
            return;
        };
        if self.operation_pending() || self.editor_dirty(cx) {
            return;
        }
        if self.packages.batch != Some(b.id) {
            self.packages = Panel {
                batch: Some(b.id),
                ..Default::default()
            };
        }
        self.packages.open = true;
        self.packages.submit = submit;
        self.packages.staged = None;
        self.packages.detail = None;
        self.package_query(cx);
    }
    fn package_query(&mut self, cx: &mut Context<Self>) {
        if !self.connected || self.operation_pending() {
            return;
        }
        if let Some(b) = &self.current {
            self.package_send(
                Command::InspectPackages {
                    request_id: Uuid::new_v4(),
                    id: b.id,
                    expected_revision: b.revision,
                },
                cx,
            );
        }
    }
    fn package_reload(&mut self, cx: &mut Context<Self>) {
        if self.operation_pending() || !self.connected {
            return;
        }
        if let Some(id) = self.packages.batch {
            self.packages.staged = None;
            self.packages.detail = None;
            self.packages.refresh = true;
            self.begin(Command::InspectBatch { id }, cx);
        }
    }
    fn package_send(&mut self, c: Command, cx: &mut Context<Self>) {
        if !self.connected || self.operation_pending() {
            return;
        }
        self.retry = None;
        self.error = None;
        self.packages.pending = Some(Pending {
            command: c.clone(),
            sequence: None,
            at: Instant::now(),
        });
        cx.emit(LinksEvent::Send(Box::new(c)));
        cx.notify();
    }
    pub(super) fn abandon_package_request(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = self.packages.pending.take() {
            let edited = if let Command::EditPackages { ref edit, .. } = p.command {
                let rows = self
                    .packages
                    .detail
                    .as_ref()
                    .map(|d| pending_scope(d, edit))
                    .unwrap_or_default();
                self.packages.uncertain = Some((p.command, rows));
                true
            } else {
                false
            };
            self.error = Some(LinksError::Local(if edited {
                "links-package-unconfirmed"
            } else {
                "links-package-detail-stale"
            }));
            self.packages.detail = None;
            self.packages.staged = None;
            cx.notify();
        }
        self.packages.refresh = false;
    }
    pub(super) fn sync_packages(&mut self, view: &ClientView, cx: &mut Context<Self>) {
        if !self.packages.open {
            return;
        }
        if let Some(p) = &self.packages.pending {
            if let Some(o) = view.last_packages.as_ref().filter(|o| p.matches(o)) {
                let edited = matches!(p.command, Command::EditPackages { .. });
                if edited
                    && let Ok(d) = &o.result
                    && !self
                        .packages
                        .detail
                        .as_ref()
                        .is_some_and(|before| d.confirms_edit(before, &p.command))
                {
                    self.abandon_package_request(cx);
                    return;
                }
                if edited
                    && let Err(e) = &o.result
                    && e.indeterminate
                {
                    self.abandon_package_request(cx);
                    self.error = Some(LinksError::Control(e.clone()));
                    return;
                }
                self.packages.pending = None;
                match &o.result {
                    Ok(d) => {
                        self.packages.detail = Some(d.clone());
                        if edited {
                            self.packages.marks.clear();
                            self.package_reload(cx);
                        }
                    }
                    Err(e) => {
                        self.packages.detail = None;
                        self.error = Some(LinksError::Control(e.clone()));
                    }
                }
                cx.notify();
            } else if !view.connected || p.at.elapsed() > Duration::from_secs(30) {
                self.abandon_package_request(cx);
            }
        }
        if self.packages.refresh && self.pending.is_none() && self.packages.pending.is_none() {
            self.packages.refresh = false;
            if self.error.is_none()
                && self.connected
                && self
                    .current
                    .as_ref()
                    .is_some_and(|b| Some(b.id) == self.packages.batch)
            {
                self.package_query(cx);
            }
        }
    }
    fn package_stage(&mut self, edit: PackageEdit, cx: &mut Context<Self>) {
        let Some(b) = &self.current else { return };
        if !self.mutable() || !self.packages.ready(b) || self.packages.submit.is_some() {
            return;
        }
        if let Err(p) = edit.validate() {
            self.error = Some(LinksError::Control(ControlFailure::from_problem(p, false)));
            cx.notify();
            return;
        }
        if let Some(d) = &self.packages.detail {
            let rows = pending_scope(d, &edit);
            if matches!(edit, PackageEdit::Remove { .. }) && !rows.is_empty() {
                self.error = Some(LinksError::Control(ControlFailure::from_problem(
                    liquid_protocol::Problem::new(
                        "package_not_empty",
                        "El paquete tiene filas pendientes",
                        "Mueve las filas pendientes antes de quitarlo",
                    ),
                    false,
                )));
                cx.notify();
                return;
            }
            if matches!(edit, PackageEdit::Assign { .. })
                && rows
                    .iter()
                    .any(|id| !d.rows.iter().any(|r| r.entry_id == *id && !r.accepted))
            {
                self.error = Some(LinksError::Local("links-package-detail-stale"));
                cx.notify();
                return;
            }
        }
        self.error = None;
        self.packages.uncertain = None;
        self.packages.staged = Some(Command::EditPackages {
            request_id: Uuid::new_v4(),
            id: b.id,
            expected_revision: b.revision,
            edit,
        });
        cx.notify();
    }
    fn package_confirm(&mut self, cx: &mut Context<Self>) {
        if self.operation_pending() || !self.mutable() {
            return;
        }
        if let Some(c @ Command::EditPackages { .. }) = &self.packages.staged
            && let Command::EditPackages {
                id,
                expected_revision,
                ..
            } = c
            && self.current.as_ref().is_some_and(|b| {
                b.id == *id && b.revision == *expected_revision && self.packages.ready(b)
            })
        {
            let c = c.clone();
            self.packages.staged = None;
            self.package_send(c, cx);
        }
    }
    pub(super) fn package_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let loc = locale(lang);
        let Some(b) = &self.current else {
            return div().into_any_element();
        };
        let ready = self.packages.ready(b) && self.mutable();
        let d = self.packages.detail.as_ref().filter(|d| d.matches_batch(b));
        let editing = self.packages.submit.is_none() && self.packages.staged.is_none();
        let label = |key| ltext(lang, key);
        let mut panel = div()
            .id("batch-packages")
            .role(Role::Region)
            .aria_label(label("links-package-title"))
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .gap_2()
            .p_4()
            .overflow_y_scroll()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label("links-package-title")),
            )
            .child(div().child(format!(
                "{} · r{} · {}",
                liquid_i18n::display_value(&b.name),
                b.revision,
                b.id
            )))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("packages-back")
                            .ghost()
                            .label(label("links-package-back"))
                            .disabled(self.operation_pending())
                            .on_click(cx.listener(|this, _, w, cx| this.back(w, cx))),
                    )
                    .child(
                        Button::new("packages-refresh")
                            .ghost()
                            .label(label("links-package-refresh"))
                            .disabled(self.operation_pending() || !self.connected)
                            .on_click(cx.listener(|this, _, _, cx| this.package_reload(cx))),
                    ),
            );
        if let Some((
            Command::EditPackages {
                request_id,
                id,
                expected_revision,
                edit,
            },
            rows,
        )) = &self.packages.uncertain
        {
            panel = panel.child(note(
                "packages-uncertain",
                format!(
                    "{} · {request_id} · {}",
                    label("links-package-unconfirmed"),
                    scope_text(lang, *id, *expected_revision, edit, rows)
                ),
            ));
        }
        if self.operation_pending() {
            panel = panel.child(note("packages-pending", label("links-package-pending")));
        } else if d.is_some() && self.stale() {
            panel = panel.child(note(
                "packages-newer-revision",
                label("links-package-detail-stale"),
            ));
        }
        let Some(d) = d else {
            return panel
                .when(!self.operation_pending(), |p| {
                    p.child(note("packages-stale", label("links-package-detail-stale")))
                })
                .into_any_element();
        };
        let groups = d.groups(b).unwrap_or_default();
        const PAGE: usize = 6;
        let pages = (groups.len() + b.entries.len()).div_ceil(PAGE).max(1);
        let page = self.packages.page.min(pages - 1);
        if self.packages.submit.is_some() {
            panel = panel.child(lformat(
                lang,
                "links-package-all-selected",
                &[(
                    "count",
                    Arg::Number(groups.iter().map(|g| g.selected).sum()),
                )],
            ));
        }
        // Format only the visible entries; a 128-row review can include long
        // Unicode destinations, diagnostics and literal duplicate evidence.
        let items = groups.iter().flat_map(|g| {
            std::iter::once((g, None)).chain(g.rows.iter().map(move |id| (g, Some(*id))))
        });
        for (group, id) in items.skip(page * PAGE).take(PAGE) {
            let (row, text) = if let Some(id) = id {
                let r = &d.rows[usize::from(id) - 1];
                let e = &b.entries[usize::from(id) - 1];
                let mut text = format!(
                    "{} · {} · {}",
                    liquid_i18n::package_row(loc, r),
                    liquid_i18n::display_value(&e.destination.to_string_lossy()),
                    if e.selected { "[x]" } else { "[ ]" }
                );
                if !e.duplicates.is_empty() {
                    text.push_str(" · ");
                    text.push_str(&duplicate_text(e, lang));
                }
                if let Some(problem) = entry_problem(e, lang) {
                    text.push_str(" · ");
                    text.push_str(&problem);
                }
                (Some((id, r.accepted)), text)
            } else {
                (None, liquid_i18n::package_group_summary(loc, group))
            };
            let mut line = div().child(text);
            if let Some((id, false)) = row
                && editing
            {
                let marked = self.packages.marks.contains(&id);
                line = line.child(
                    Button::new(SharedString::from(format!("package-row-{id}")))
                        .small()
                        .ghost()
                        .label(format!(
                            "{} #{} {}",
                            if marked { "[x]" } else { "[ ]" },
                            id,
                            label("links-package-mark-row")
                        ))
                        .disabled(!ready)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(i) = this.packages.marks.iter().position(|r| *r == id) {
                                this.packages.marks.remove(i);
                            } else {
                                this.packages.marks.push(id);
                            }
                            cx.notify();
                        })),
                );
            }
            panel = panel.child(line);
        }
        panel = panel.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new("packages-prev")
                        .small()
                        .label(label("links-package-prev"))
                        .disabled(page == 0)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.packages.page = page.saturating_sub(1);
                            cx.notify();
                        })),
                )
                .child(format!("{}/{}", page + 1, pages))
                .child(
                    Button::new("packages-next")
                        .small()
                        .label(label("links-package-next"))
                        .disabled(page + 1 >= pages)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.packages.page = page + 1;
                            cx.notify();
                        })),
                ),
        );
        if let Some(mode) = self.packages.submit {
            return panel
                .child(
                    Button::new("packages-confirm-submit")
                        .primary()
                        .label(label(if mode == StartMode::Held {
                            "links-gui-save-selected-in-queue"
                        } else {
                            "links-gui-add-and-start-selected"
                        }))
                        .disabled(!ready)
                        .on_click(cx.listener(move |this, _, _, cx| this.submit(mode, cx))),
                )
                .into_any_element();
        }
        if let Some(Command::EditPackages {
            id,
            expected_revision,
            edit,
            ..
        }) = &self.packages.staged
        {
            return panel
                .child(note(
                    "packages-frozen",
                    scope_text(lang, *id, *expected_revision, edit, &pending_scope(d, edit)),
                ))
                .child(
                    Button::new("packages-confirm")
                        .primary()
                        .label(label("links-package-confirm"))
                        .disabled(!ready)
                        .on_click(cx.listener(|this, _, _, cx| this.package_confirm(cx))),
                )
                .child(
                    Button::new("packages-edit-back")
                        .ghost()
                        .label(label("links-package-back"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.packages.staged = None;
                            cx.notify();
                        })),
                )
                .into_any_element();
        }
        let mut choices = div().flex().flex_wrap().gap_1();
        for (id, name) in
            std::iter::once((None, label("links-package-none"))).chain(d.packages.iter().map(|p| {
                (
                    Some(p.id),
                    format!("#{} {}", p.id, liquid_i18n::display_value(&p.name)),
                )
            }))
        {
            choices = choices.child(
                Button::new(SharedString::from(format!(
                    "package-choice-{}",
                    id.unwrap_or(0)
                )))
                .small()
                .ghost()
                .label(format!(
                    "{} {name}",
                    if self.packages.choice == id {
                        "[x]"
                    } else {
                        "[ ]"
                    }
                ))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.packages.choice = id;
                    cx.notify();
                })),
            );
        }
        let choice = self.packages.choice;
        let valid_choice = choice.is_none_or(|id| d.packages.iter().any(|p| p.id == id));
        panel
            .child(choices)
            .child(field(
                "package-label",
                label("links-package-name"),
                &self.package_label,
                !ready,
            ))
            .child(lformat(
                lang,
                "links-package-marks",
                &[(
                    "rows",
                    Arg::Text(
                        &self
                            .packages
                            .marks
                            .iter()
                            .map(u16::to_string)
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                )],
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("package-create")
                            .label(label("links-package-create"))
                            .disabled(!ready)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let name = this.package_label.read(cx).value().to_string();
                                this.package_stage(PackageEdit::Create { name }, cx);
                            })),
                    )
                    .child(
                        Button::new("package-rename")
                            .label(label("links-package-rename"))
                            .disabled(!ready || !valid_choice || choice.is_none())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(id) = choice {
                                    let name = this.package_label.read(cx).value().to_string();
                                    this.package_stage(PackageEdit::Rename { id, name }, cx);
                                }
                            })),
                    )
                    .child(
                        Button::new("package-assign")
                            .label(label("links-package-assign"))
                            .disabled(!ready || !valid_choice || self.packages.marks.is_empty())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.package_stage(
                                    PackageEdit::Assign {
                                        package: choice,
                                        rows: this.packages.marks.clone(),
                                    },
                                    cx,
                                )
                            })),
                    )
                    .child(
                        Button::new("package-remove")
                            .label(label("links-package-remove"))
                            .disabled(!ready || !valid_choice || choice.is_none())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(id) = choice {
                                    this.package_stage(PackageEdit::Remove { id }, cx);
                                }
                            })),
                    ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Pending, pending_scope};
    use liquid_protocol::{
        Command, Uuid,
        packages::{PackageDetail, PackageEdit, PackageLabel, PackageOutcome, PackageRow},
    };
    use std::time::Instant;
    #[test]
    fn rename_review_lists_pending_rows_only_and_assignment_keeps_literal_order() {
        let p = PackageLabel {
            id: 2,
            name: "old".into(),
        };
        let d = PackageDetail {
            request_id: Uuid::new_v4(),
            batch_id: Uuid::new_v4(),
            revision: 5,
            packages: vec![p.clone()],
            rows: (1..=3)
                .map(|id| PackageRow {
                    entry_id: id,
                    package: Some(p.clone()),
                    accepted: id == 2,
                    legacy: false,
                })
                .collect(),
        };
        assert_eq!(
            pending_scope(
                &d,
                &PackageEdit::Rename {
                    id: 2,
                    name: "new".into()
                }
            ),
            [1, 3]
        );
        assert_eq!(
            pending_scope(
                &d,
                &PackageEdit::Assign {
                    package: None,
                    rows: vec![3, 1]
                }
            ),
            [3, 1]
        );
    }
    #[test]
    fn old_read_or_mismatched_revision_does_not_confirm_desktop_edit() {
        let req = Uuid::new_v4();
        let id = Uuid::new_v4();
        let command = Command::EditPackages {
            request_id: req,
            id,
            expected_revision: 4,
            edit: PackageEdit::Create { name: "new".into() },
        };
        let p = Pending {
            sequence: Some(3),
            at: Instant::now(),
            command,
        };
        let d = PackageDetail {
            request_id: req,
            batch_id: id,
            revision: 5,
            packages: vec![PackageLabel {
                id: 5,
                name: "new".into(),
            }],
            rows: vec![PackageRow {
                entry_id: 1,
                package: None,
                accepted: false,
                legacy: false,
            }],
        };
        let mut o = PackageOutcome {
            request_id: req,
            batch_id: id,
            expected_revision: 4,
            sequence: 3,
            result: Ok(d),
        };
        assert!(p.matches(&o));
        o.sequence = 2;
        assert!(!p.matches(&o));
        o.sequence = 3;
        o.result.as_mut().unwrap().revision = 4;
        assert!(!p.matches(&o));
    }
}
