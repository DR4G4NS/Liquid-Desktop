//! Downloads entry points shared by recent activity and the protocol lists.
use super::*;
use liquid_protocol::{
    file_transfers::FileTransferReply, torrents::TorrentReply, transfer_history::RecentTransfer,
};

impl Downloads {
    pub(super) fn read_transfer(
        &mut self,
        group: Group,
        id: Option<Uuid>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tools.worker.busy() || self.tools.picker.busy() || !self.view.snapshot_current() {
            return;
        }
        let op = match (group, id) {
            (Group::Files | Group::Torrents, None) => "list",
            (Group::Files, Some(_)) => "status",
            (Group::Torrents, Some(_)) => "inspect",
            _ => return,
        };
        let Some(tool) = Tool::all(group)
            .iter()
            .copied()
            .find(|tool| tool.id() == op && !tool.requires_confirmation())
        else {
            return;
        };
        let values = id.map_or_else(
            || tool.values(&[]),
            |id| tool.values(&[("id", &id.to_string())]),
        );
        let from_history = !self.navigation.showing(Subview::ProfileTools);
        let origin = if from_history {
            self.open_subview(Subview::ProfileTools, window, cx);
            TransferOrigin::Downloads
        } else if self.tools.tool.is_some_and(|t| t.id() == "list") && id.is_some() {
            TransferOrigin::List {
                from_downloads: self.tools.origin == TransferOrigin::Downloads,
            }
        } else {
            TransferOrigin::Catalog
        };
        self.select_tool(tool, values, window, cx);
        self.tools.origin = origin;
        // Empty forms run as soon as selected. Only detail has an ID.
        if id.is_some() {
            self.run_tool(window, cx);
        }
    }

    fn history_link(
        &self,
        row: &RecentTransfer,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (group, id) = (row.group(), row.id());
        let title = liquid_i18n::recent_title(row, self.lang);
        let caption = liquid_i18n::recent_caption(row, self.lang);
        let (phase, size) = liquid_i18n::recent_parts(row, self.lang);
        let label = format!("{title} · {caption}");
        let rtl = self.lang.is_rtl();
        let (color_code, icon) = if row.failed() {
            (ERROR_TEXT, Glyph::CircleAlert)
        } else if row.complete() {
            (SUCCESS_TEXT, Glyph::CircleCheck)
        } else if row.active() {
            (PRIMARY, Glyph::ArrowDown)
        } else {
            (TEXT_SECONDARY, Glyph::CircleDashed)
        };
        let tile = if group == Group::Files {
            transfer_view::file_tile(&title).into_any_element()
        } else {
            div()
                .size(px(38.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .bg(color(SECONDARY).opacity(0.16))
                .child(
                    Icon::new(Glyph::Network)
                        .size_5()
                        .text_color(color(0xd9c7ff)),
                )
                .into_any_element()
        };
        let has_progress = row.active() && row.total().is_some();
        let content = div()
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .gap_3()
            .when(rtl, |d| d.flex_row_reverse())
            .when(!compact, |d| d.child(tile))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .when(rtl, |d| d.text_right())
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(color(TEXT))
                            .text_size(px(15.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.))
                            .text_color(color(TEXT_SECONDARY))
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(rtl, |d| d.flex_row_reverse())
                            .child(row.protocol)
                            .child("·")
                            .child(div().min_w_0().truncate().child(phase))
                            .when_some(size, |d, size| {
                                d.child("·").child(
                                    div()
                                        .flex_shrink_0()
                                        .child(liquid_i18n::display_value(&size)),
                                )
                            }),
                    )
                    .when(has_progress, |d| {
                        d.child(transfer_view::byte_track(
                            row.bytes(),
                            row.total(),
                            color_code,
                        ))
                    }),
            )
            .child(
                Icon::new(icon)
                    .size(px(18.))
                    .flex_shrink_0()
                    .text_color(color(color_code)),
            )
            .when(!compact, |d| {
                d.child(
                    Icon::new(if rtl {
                        Glyph::ChevronLeft
                    } else {
                        Glyph::ChevronRight
                    })
                    .size_4()
                    .text_color(color(MUTED)),
                )
            });
        Button::new(SharedString::from(format!("transfer-{}-{id}", group.id())))
            .ghost()
            .w_full()
            .min_w_0()
            .h(px(if has_progress { 80. } else { 68. }))
            .px_3()
            .cursor_pointer()
            .disabled(
                self.tools.worker.busy()
                    || self.tools.picker.busy()
                    || !self.view.snapshot_current(),
            )
            .accessibility_label(label.clone())
            .tooltip(label)
            .child(content)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.read_transfer(group, Some(id), window, cx)
            }))
            .into_any_element()
    }

    pub(in super::super) fn protocol_history(
        &self,
        compact: bool,
        empty: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let lang = self.lang;
        let query = self.catalog.query();
        let scoped =
            !query.search.is_empty() || query.filter != JobFilter::All || query.queue_id.is_some();
        let heading = dtext(lang, "activity-recent");
        let rtl = lang.is_rtl();
        let mut header = div()
            .flex()
            .items_center()
            .flex_wrap()
            .min_w_0()
            .gap_2()
            .when(rtl, |d| d.flex_row_reverse())
            .when(empty, |d| {
                d.child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_size(px(17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .when(rtl, |d| d.text_right())
                        .child(heading.clone()),
                )
            });
        for group in [Group::Files, Group::Torrents] {
            let count = self.history.count(group);
            if count == 0 {
                continue;
            }
            let title = if group == Group::Torrents {
                "BitTorrent"
            } else {
                "FTP / SFTP"
            };
            let action = dtext(lang, "activity-all");
            let label = if empty || compact {
                format!("{title} · {count}")
            } else {
                let name = self
                    .history
                    .rows()
                    .iter()
                    .find(|r| r.group() == group)
                    .map(|row| liquid_i18n::recent_title(row, lang))
                    .unwrap_or_default();
                format!("{title} · {count}   {name}")
            };
            header = header.child(
                Button::new(("history-list", group as usize))
                    .small()
                    .icon(group_icon(group))
                    .when(!empty, |b| b.flex_1())
                    .min_w_0()
                    .h(px(32.))
                    .cursor_pointer()
                    .disabled(self.tools.worker.busy() || self.tools.picker.busy())
                    .tooltip(format!("{action} · {label}"))
                    .accessibility_label(format!("{action} · {label}"))
                    .child(div().min_w_0().truncate().child(label))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.read_transfer(group, None, window, cx)
                    })),
            );
        }
        let mut body = div()
            .id("protocol-history")
            .role(Role::Group)
            .aria_label(heading)
            .flex()
            .flex_col()
            .min_w_0()
            .px(if compact { px(12.) } else { px(24.) })
            .when(empty, |b| {
                b.flex_1().min_h_0().overflow_y_scroll().py_4().gap_3()
            })
            .when(!empty, |b| {
                b.flex_shrink_0()
                    .py_2()
                    .border_b_1()
                    .border_color(color(DIVIDER))
            })
            .child(header);
        if self.history.unavailable() {
            body = body.child(
                div()
                    .text_color(color(WARNING_TEXT))
                    .child(dtext(lang, "activity-history-error")),
            );
        }
        if empty && scoped {
            body = body.child(
                div()
                    .flex()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(self.clear_catalog_scope_button(cx)),
            );
        }
        if empty {
            let rows = self
                .history
                .rows()
                .iter()
                .map(|r| self.history_link(r, compact, cx))
                .collect::<Vec<_>>();
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .min_w_0()
                    .children(rows),
            );
            let other = self
                .view
                .snapshot
                .background
                .running()
                .filter(|(group, _)| !scoped && self.history.count(*group) == 0)
                .map(|(group, count)| self.running_tool_launcher(group, count, cx))
                .collect::<Vec<_>>();
            if !other.is_empty() {
                body = body.child(div().flex().flex_wrap().gap_2().children(other));
            }
        }
        body.into_any_element()
    }

    pub(super) fn protocol_jobs(
        &self,
        receipt: &Reply,
        mut body: Div,
        cx: &mut Context<Self>,
    ) -> Div {
        let entries: Vec<_> = match receipt {
            Reply::FileTransfer(FileTransferReply::Jobs(jobs)) => {
                jobs.iter().map(RecentTransfer::from).collect()
            }
            Reply::Torrent(TorrentReply::Jobs(jobs)) => {
                jobs.iter().map(RecentTransfer::from).collect()
            }
            _ => return body,
        };
        for row in entries {
            body = body.child(self.history_link(&row, false, cx));
        }
        body
    }
}

pub(super) fn transfer_failed(reply: Option<&Reply>) -> bool {
    match reply {
        Some(Reply::FileTransfer(FileTransferReply::Job(job))) => job.error.is_some(),
        Some(Reply::Torrent(TorrentReply::Job(job))) => job.error.is_some(),
        _ => false,
    }
}

impl Downloads {
    pub(super) fn transfer_summary(&self, reply: &Reply, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.lang;
        let (row, note) = match reply {
            Reply::FileTransfer(FileTransferReply::Job(job)) => {
                let note = job.sha256.as_ref().map(|_| {
                    dtext(
                        lang,
                        if job.reference_verified {
                            "tools-files-verified"
                        } else {
                            "tools-files-calculated"
                        },
                    )
                });
                (RecentTransfer::from(job.as_ref()), note)
            }
            Reply::Torrent(TorrentReply::Job(job)) => {
                let selection = job.selection.as_ref().map(|files| {
                    format!(
                        "{} · {}    ·    {} {}",
                        dtext(lang, "activity-selected-files"),
                        files.files.len(),
                        job.status.pieces,
                        dtext(lang, "tools-torrents-pieces")
                    )
                });
                (RecentTransfer::from(job.as_ref()), selection)
            }
            _ => return div().into_any_element(),
        };
        let title = liquid_i18n::recent_title(&row, lang);
        let (_, size) = liquid_i18n::recent_parts(&row, lang);
        let mut facts = vec![row.protocol.to_owned()];
        if let Some(size) = size {
            facts.push(liquid_i18n::display_value(&size));
        }
        if let Some(note) = note {
            facts.push(note);
        }
        let detail = facts.join(" · ");
        let rtl = lang.is_rtl();
        let mut body = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .min_w_0()
            .gap_2()
            .py_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .min_w_0()
                    .when(rtl, |d| d.flex_row_reverse())
                    .child(transfer_view::file_tile(&title))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .when(rtl, |d| d.text_right())
                            .child(
                                div()
                                    .id("transfer-title")
                                    .role(Role::Heading)
                                    .aria_level(3)
                                    .aria_label(title.clone())
                                    .text_size(px(17.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .whitespace_normal()
                                    .child(title),
                            )
                            .child(
                                div()
                                    .id("transfer-summary")
                                    .role(Role::Status)
                                    .aria_label(detail.clone())
                                    .text_color(color(TEXT_SECONDARY))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .flex_wrap()
                                    .when(rtl, |d| d.flex_row_reverse())
                                    .children(
                                        facts
                                            .into_iter()
                                            .map(|part| div().whitespace_normal().child(part)),
                                    ),
                            ),
                    ),
            );
        if !transfer_failed(Some(reply)) {
            body = body.child(self.technical_disclosure(cx));
        }
        body.into_any_element()
    }

    pub(super) fn technical_disclosure(&self, cx: &mut Context<Self>) -> AnyElement {
        let rtl = self.lang.is_rtl();
        let expanded = self.tools.show_technical;
        div()
            .flex()
            .when(rtl, |d| d.flex_row_reverse())
            .child(
                Button::new("transfer-technical")
                    .small()
                    .ghost()
                    .cursor_pointer()
                    .icon(if expanded {
                        Glyph::ChevronDown
                    } else if rtl {
                        Glyph::ChevronLeft
                    } else {
                        Glyph::ChevronRight
                    })
                    .text_color(color(TEXT_SECONDARY))
                    .label(dtext(self.lang, "activity-technical"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.tools.show_technical = !this.tools.show_technical;
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
}
