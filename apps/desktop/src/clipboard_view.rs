use super::*;
use liquid_protocol::clipboard::WatchStatus;

impl Downloads {
    pub(super) fn clipboard_links(&self) -> bool {
        self.navigation.home() && self.navigation.section == Section::Links
    }

    pub(super) fn clipboard_in_header(&self) -> bool {
        self.clipboard_links() && self.clipboard.status() == WatchStatus::Off
    }

    pub(super) fn clipboard_visible(&self) -> bool {
        let status = self.clipboard.status();
        self.clipboard_links() || status.enabled() || status == WatchStatus::Stopping
    }

    pub(super) fn toggle_clipboard(&mut self, cx: &mut Context<Self>) {
        if self.clipboard.status().enabled() {
            self.clipboard.stop();
        } else {
            self.clipboard.start();
        }
        self.clipboard_status = self.clipboard.status();
        cx.notify();
    }

    pub(super) fn review_clipboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let occupied = self.drop_route_occupied(window, cx);
        self.clipboard.review(|link| {
            self.links.update(cx, |links, cx| {
                links.append_clipboard(link, occupied, window, cx)
            })
        });
        cx.notify();
    }

    pub(super) fn clipboard_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let status = self.clipboard.status();
        let enabled = status.enabled();
        div()
            .id("clipboard-bar")
            .role(Role::Group)
            .aria_label(dtext(self.lang, "clipboard-title"))
            .when(!self.clipboard_in_header(), |row| row.px_4().pb_2())
            .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
            .gap_2()
            .flex()
            .items_center()
            .flex_wrap()
            .text_color(color(TEXT_SECONDARY))
            .child(
                Button::new("toggle-clipboard")
                    .icon(Glyph::ClipboardPaste)
                    .ghost()
                    .when(enabled, |b| {
                        b.text_color(color(PRIMARY)).bg(color(SELECTION))
                    })
                    .label(dtext(
                        self.lang,
                        if enabled {
                            "clipboard-suspend"
                        } else {
                            "clipboard-watch"
                        },
                    ))
                    .toggled(enabled)
                    .disabled(status == WatchStatus::Stopping)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_clipboard(cx))),
            )
            .when(status == WatchStatus::Unavailable, |row| {
                row.child(dtext(self.lang, "clipboard-unavailable"))
            })
            .when(status == WatchStatus::Permission, |row| {
                row.child(dtext(self.lang, "clipboard-permission"))
            })
            .when(status == WatchStatus::Failed, |row| {
                row.child(dtext(self.lang, "clipboard-failed"))
            })
            .when(status == WatchStatus::Stopping, |row| {
                row.child(dtext(self.lang, "clipboard-stopping"))
            })
            .when(status == WatchStatus::Starting, |row| {
                row.child(dtext(self.lang, "clipboard-starting"))
            })
            .when(
                self.clipboard_links()
                    && matches!(status, WatchStatus::Watching | WatchStatus::Candidate),
                |row| {
                    row.child(dtext(self.lang, "clipboard-rule"))
                        .child(
                            Button::new("clipboard-filter")
                                .small()
                                .ghost()
                                .toggled(self.clipboard.https_only())
                                .label(dtext(self.lang, "clipboard-https"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clipboard.change_filter();
                                    cx.notify();
                                })),
                        )
                        .when(status == WatchStatus::Candidate, |row| {
                            row.child(
                                Button::new("clipboard-review")
                                    .small()
                                    .label(dtext(self.lang, "clipboard-review"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.review_clipboard(window, cx)
                                    })),
                            )
                        })
                },
            )
    }
}
