//! Window chrome, navigation and the catalog's first-run state.
use super::*;
use crate::artwork::{LOGO, TRAY};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{Icon, input::Paste};

pub(super) const SECTIONS: [(Section, &str, Glyph); 6] = [
    (Section::Downloads, "navigate-downloads", Glyph::Download),
    (Section::Links, "navigate-links", Glyph::Link2),
    (Section::Queues, "navigate-queues", Glyph::Layers),
    (
        Section::Automations,
        "navigate-automations",
        Glyph::Workflow,
    ),
    (Section::Library, "navigate-library", Glyph::LibraryBig),
    (Section::Settings, "navigate-settings", Glyph::Settings),
];

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub wide: bool,
    pub short: bool,
    pub small: bool,
}

impl Layout {
    pub(super) fn new(window: &Window) -> Self {
        let size = window.viewport_size();
        Self {
            wide: size.width >= px(1040.),
            short: size.height <= px(620.),
            small: size.width < px(760.),
        }
    }
}

fn page_action(id: &'static str, title: String, icon: Glyph, wide: bool) -> Button {
    Button::new(id)
        .ghost()
        .h(px(44.))
        .rounded(px(10.))
        .cursor_pointer()
        .accessibility_label(title.clone())
        .when(!wide, |button| {
            button
                .w(px(40.))
                .tooltip(title.clone())
                .child(Icon::new(icon).size_5())
        })
        .when(wide, |button| {
            button
                .w_full()
                .justify_start()
                .gap_3()
                .px_3()
                .child(Icon::new(icon).size(px(18.)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_ellipsis()
                        .text_size(px(15.))
                        .child(title.clone()),
                )
        })
}

impl Downloads {
    pub(super) fn sidebar(&self, layout: Layout, cx: &mut Context<Self>) -> AnyElement {
        let wide = layout.wide;
        let connected = daemon_connection_status(&self.view, self.lang);
        let dot = if self.view.snapshot_current() {
            SUCCESS
        } else if self.view.connected {
            WARNING_TEXT
        } else if self.view.observation_error().is_some() {
            ERROR_TEXT
        } else {
            MUTED
        };
        let rtl = self.lang.is_rtl();
        let current = self.lang;
        let resources = self.navigation.showing(Subview::Resources);
        let view = cx.weak_entity();
        let mut bar = div()
            .id("main-navigation")
            .role(Role::Group)
            .aria_label(dtext(self.lang, "downloads-gui-sections"))
            .flex()
            .flex_col()
            .flex_shrink_0()
            .h_full()
            .w(px(if wide { 220. } else { 68. }))
            .px_3()
            .pb_3()
            .bg(color(SIDEBAR))
            .when(!rtl, |d| d.border_r_1())
            .when(rtl, |d| d.border_l_1())
            .border_color(color(DIVIDER))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .h(px(if layout.short { 56. } else { 80. }))
                    .gap_2()
                    .when(wide, |d| d.px_2())
                    .when(!wide, |d| d.justify_center())
                    .child(img(LOGO.clone()).size(px(if wide { 36. } else { 32. })))
                    .when(wide, |d| {
                        d.child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(23.))
                                .child("Liquid"),
                        )
                    }),
            );
        let mut nav = div()
            .id("section-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_1()
            .overflow_y_scroll();
        for (section, id, icon) in SECTIONS {
            let active = if resources {
                section == Section::Settings
            } else {
                self.navigation.section == section
            };
            let name = section.label(current);
            let control = page_action(id, name, icon, wide)
                .toggled(active)
                .when(active, |button| {
                    button
                        .bg(color(SELECTION))
                        .text_color(color(PRIMARY))
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .when(!active, |button| button.text_color(color(TEXT_SECONDARY)))
                .when(section == Section::Settings, |button| {
                    button.accessibility_label(dtext(current, "downloads-gui-settings-shortcut"))
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    if section == Section::Queues {
                        this.open_queues(window, cx);
                    } else {
                        this.visit_section(section, window, cx);
                    }
                }));
            if section == Section::Settings {
                let title = ftext(current, "forms-gui-actions");
                let accessible = format!("{title} · Ctrl+K");
                let commands = page_action("show-command-palette", title, Glyph::Command, wide)
                    .when(wide, |b| {
                        b.child(
                            div()
                                .px_2()
                                .py_1()
                                .rounded(px(5.))
                                .bg(color(RAISED))
                                .text_size(px(11.))
                                .text_color(color(TEXT_SECONDARY))
                                .child("Ctrl K"),
                        )
                    })
                    .text_color(color(TEXT_SECONDARY))
                    .accessibility_label(accessible.clone())
                    .tooltip(accessible)
                    .on_click(cx.listener(|this, _, window, cx| this.open_palette(window, cx)));
                bar = bar
                    .child(nav)
                    .child(div().h(px(1.)).mx_2().mb_2().bg(color(DIVIDER)))
                    .child(commands)
                    .child(control);
                break;
            }
            nav = nav.child(control);
        }
        bar.child(
            div()
                .id("connection-status")
                .accessibility_id("connection-status")
                .role(Role::Status)
                .aria_label(connected.clone())
                .when(self.view.snapshot_current(), |s| {
                    s.absolute().size(px(0.)).overflow_hidden()
                })
                .when(!self.view.snapshot_current(), |s| {
                    s.mt_2()
                        .pt_3()
                        .pb_1()
                        .border_t_1()
                        .border_color(color(DIVIDER))
                })
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(12.))
                .text_color(color(TEXT_SECONDARY))
                .when(wide, |row| row.px_3())
                .when(!wide, |row| row.justify_center())
                .child(div().size(px(8.)).rounded_full().bg(color(dot)))
                .when(wide, |row| {
                    row.child(div().min_w_0().text_ellipsis().child(connected))
                }),
        )
        .child(
            page_action(
                "language",
                current.native_name().to_owned(),
                Glyph::Globe,
                wide,
            )
            .accessibility_label(dtext(current, "downloads-gui-switch-language"))
            .text_color(color(TEXT_SECONDARY))
            .dropdown_caret(wide)
            .dropdown_menu(move |mut menu, _, _| {
                for locale in Locale::ALL {
                    let view = view.clone();
                    menu = menu.item(
                        PopupMenuItem::new(locale.native_name())
                            .checked(locale == current)
                            .on_click(move |_, window, cx| {
                                let _ = view
                                    .update(cx, |this, cx| this.set_language(locale, window, cx));
                            }),
                    );
                }
                menu
            }),
        )
        .into_any_element()
    }

    pub(super) fn open_add(&mut self, paste: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .settings
            .as_ref()
            .is_some_and(|editor| editor.pending_after.is_some())
            || self
                .source_change
                .as_ref()
                .is_some_and(|edit| edit.pending_after.is_some())
            || self.selection.reviewing()
        {
            return;
        }
        self.remember_focus(window, cx);
        self.search_requested = false;
        self.show_inspector = false;
        self.compact_form_open = true;
        self.navigation.visit(Section::Downloads);
        self.automations
            .update(cx, |view, cx| view.set_active(false, cx));
        let url = self.url.read(cx).focus_handle(cx);
        self.saved_focus[self.navigation.focus_slot()] = Some(url.downgrade());
        self.confirm_cancel = false;
        self.confirm_retry = None;
        url.focus(window, cx);
        if paste {
            // Use the same paste handler as the input (including batch review).
            // An existing URL is a draft, never overwrite it automatically.
            cx.on_next_frame(window, |this, window, cx| {
                let field = this.url.read(cx);
                if this.navigation.home()
                    && this.navigation.section == Section::Downloads
                    && this.compact_form_open
                    && field.focus_handle(cx).is_focused(window)
                    && field.value().is_empty()
                {
                    window.dispatch_action(Box::new(Paste), cx);
                }
            });
        }
        cx.notify();
    }

    pub(super) fn header(&self, layout: Layout, cx: &mut Context<Self>) -> AnyElement {
        let language = self.lang;
        let page = if self.navigation.showing(Subview::Resources) {
            dtext(language, "downloads-gui-resources")
        } else {
            self.navigation.section.label(language)
        };
        let downloads = self.navigation.home()
            && self.navigation.section == Section::Downloads
            && !self.selection.reviewing();
        let can_add = downloads && !self.compact_form_open && self.source_change.is_none();
        let active = self.view.snapshot.active_transfers();
        div()
            .flex()
            .items_center()
            .gap_3()
            .flex_shrink_0()
            .when(language.is_rtl(), |r| r.flex_row_reverse())
            .px(px(if layout.small { 16. } else { 24. }))
            .h(px(if layout.short { 56. } else { 80. }))
            .child(
                div()
                    .id("page-heading")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(page.clone())
                    .min_w_0()
                    .text_ellipsis()
                    .text_size(px(if layout.small { 22. } else { 28. }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(page),
            )
            .when(
                downloads && active > 0 && !layout.small && self.view.snapshot_current(),
                |d| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.))
                            .text_color(color(TEXT_SECONDARY))
                            .child(div().size(px(7.)).rounded_full().bg(color(PRIMARY)))
                            .child(dtext(language, "downloads-gui-active"))
                            .child(active.to_string()),
                    )
                },
            )
            .child(div().flex_1())
            .when(self.clipboard_in_header(), |row| {
                row.child(self.clipboard_bar(cx))
            })
            .when(can_add, |d| d.child(self.other_downloads(layout.small, cx)))
            .when(can_add, |d| {
                d.child(
                    Button::new("show-download-form")
                        .primary()
                        .icon(Glyph::Plus)
                        .h(px(if layout.short { 36. } else { 42. }))
                        .px_5()
                        .text_size(px(14.))
                        .rounded(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .tooltip("Ctrl+N")
                        .cursor_pointer()
                        .label(ftext(language, "forms-gui-new-download"))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.open_add(false, window, cx)),
                        ),
                )
            })
            .into_any_element()
    }

    pub(super) fn footer(
        &self,
        profile_status: String,
        help: String,
        layout: Layout,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let total_rate = self
            .view
            .snapshot
            .jobs
            .iter()
            .filter(|j| j.state == JobState::Transferring)
            .fold(0u64, |sum, j| {
                sum.saturating_add(j.metrics.useful_bytes_per_second)
            });
        let speed = if self.view.snapshot_current() {
            liquid_i18n::compact_rate(self.lang, total_rate)
        } else {
            "—".into()
        };
        let keys = dtext(self.lang, "downloads-gui-keys");
        let success = self
            .control_notice
            .as_ref()
            .filter(|_| self.notice_at.is_some());
        let docked = self.profile_control.read(cx).docked();
        let idle = self.view.snapshot_current() && self.view.snapshot.active_transfers() == 0;
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .border_t_1()
            .border_color(color(DIVIDER))
            .bg(color(SIDEBAR))
            .when(self.help_open, |footer| {
                footer.child(
                    div()
                        .id("keyboard-help")
                        .role(Role::Label)
                        .aria_value(help.clone())
                        .text_size(px(13.))
                        .text_color(color(TEXT_SECONDARY))
                        .px_5()
                        .py_3()
                        .whitespace_normal()
                        .child(help),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .h(px(if layout.short { 36. } else { 44. }))
                    .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                    .when(!idle, |row| {
                        row.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_color(color(PRIMARY))
                                .child(Icon::new(Glyph::ArrowDownToLine).size_4())
                                .child(
                                    div()
                                        .id("total-rate")
                                        .role(Role::Label)
                                        .aria_label(dtext(self.lang, "downloads-gui-global-speed"))
                                        .aria_value(speed.clone())
                                        .font_family(cx.theme().mono_font_family.clone())
                                        .text_size(px(12.))
                                        .text_color(color(TEXT))
                                        .child(speed),
                                ),
                        )
                    })
                    .when_some(success, |r, pending| {
                        let action = liquid_i18n::control_kind(self.lang, pending.intent().kind);
                        let receipt = control_status_message(pending, self.lang);
                        let name = pending
                            .job()
                            .map(|j| j.name.clone())
                            .unwrap_or_else(|| pending.intent().id.to_string());
                        r.child(
                            div()
                                .id("job-control-result")
                                .role(Role::Status)
                                .aria_label(receipt)
                                .min_w_0()
                                .flex_1()
                                .flex()
                                .gap_2()
                                .items_center()
                                .text_color(color(SUCCESS_TEXT))
                                .child(Icon::new(Glyph::CircleCheck).size_4().flex_shrink_0())
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(13.))
                                        .child(format!("{action} · {name}")),
                                ),
                        )
                    })
                    .when(success.is_none(), |r| {
                        r.child(
                            div()
                                .id("profile-summary")
                                .role(Role::Label)
                                .aria_value(profile_status.clone())
                                .text_size(px(12.))
                                .text_color(color(MUTED))
                                .min_w_0()
                                .flex_1()
                                .text_ellipsis()
                                .when(idle, |r| {
                                    r.flex()
                                        .gap_2()
                                        .items_center()
                                        .child(div().size(px(7.)).rounded_full().bg(color(SUCCESS)))
                                        .child(daemon_connection_status(&self.view, self.lang))
                                        .when(self.profile != "default", |d| {
                                            d.child(self.profile.clone())
                                        })
                                })
                                .when(!idle, |r| r.child(profile_status)),
                        )
                    })
                    .when(docked, |row| row.child(self.profile_control.clone()))
                    .child(
                        Button::new("toggle-keyboard-help")
                            .ghost()
                            .small()
                            .icon(Glyph::Keyboard)
                            .accessibility_label(keys.clone())
                            .tooltip(format!("{keys} · F1"))
                            .toggled(self.help_open)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.help_open = !this.help_open;
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn clear_catalog_scope_button(&self, cx: &mut Context<Self>) -> Button {
        Button::new("clear-catalog-scope")
            .ghost()
            .icon(Glyph::RotateCw)
            .mt_2()
            .label(dtext(self.lang, "downloads-gui-clear-search"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.catalog_filter = JobFilter::All;
                this.catalog_queue = None;
                this.catalog_search
                    .update(cx, |field, cx| field.set_value("", window, cx));
                this.apply_catalog_query(cx);
                this.list_focus.focus(window, cx);
            }))
    }

    pub(super) fn empty_state(&self, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        let query = self.catalog.query();
        let scoped =
            query.filter != JobFilter::All || !query.search.is_empty() || query.queue_id.is_some();
        let failed = !self.view.snapshot_current() && self.view.observation_error().is_some();
        let status = self.catalog.page_status(self.view.connected, failed);
        let ready = status == PageStatus::Current;
        if ready && !scoped && self.compact_form_open {
            return div().flex_1().min_h_0().into_any_element();
        }
        if ready
            && !self.compact_form_open
            && (!self.history.rows().is_empty() || self.history.unavailable())
        {
            return self.protocol_history(compact, true, cx);
        }
        let background = self.view.snapshot.background;
        let active = ready && !scoped && background.running().next().is_some();
        let status = if ready && !active && self.history.pending() {
            PageStatus::Loading
        } else {
            status
        };
        let welcome = status == PageStatus::Current && !scoped && !active;
        let (title, subtitle) = if active {
            (
                dtext(self.lang, "activity-title"),
                dtext(self.lang, "activity-open"),
            )
        } else if welcome {
            (
                dtext(self.lang, "downloads-gui-start-title"),
                dtext(self.lang, "downloads-gui-start-caption"),
            )
        } else {
            catalog_empty_copy(status, self.lang)
        };
        div()
            .id("empty-downloads")
            .role(Role::Group)
            .aria_label(dfmt(
                self.lang,
                "downloads-gui-empty-aria",
                &[
                    ("title", Arg::Message(&title)),
                    ("help", Arg::Message(&subtitle)),
                ],
            ))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                div()
                    .min_h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .px_4()
                    .py_2()
                    .when(welcome, |d| {
                        d.child(
                            img(TRAY.clone())
                                .w(px(if compact { 180. } else { 300. }))
                                .h(px(if compact { 108. } else { 180. })),
                        )
                    })
                    .when(
                        !welcome && !active && !compact && !self.compact_form_open,
                        |d| {
                            let (icon, tint) = match status {
                                PageStatus::Loading => (Glyph::RefreshCw, PRIMARY),
                                PageStatus::Unavailable => (Glyph::CircleAlert, WARNING_TEXT),
                                PageStatus::Current => (Glyph::Search, MUTED),
                            };
                            d.child(Icon::new(icon).size_8().text_color(color(tint)))
                        },
                    )
                    .child(
                        div()
                            .text_size(px(if compact { 19. } else { 25. }))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .when(!welcome && status != PageStatus::Loading, |d| {
                        d.child(
                            div()
                                .text_color(color(TEXT_SECONDARY))
                                .whitespace_normal()
                                .child(subtitle),
                        )
                    })
                    .when(active, |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_center()
                                .gap_2()
                                .mt_2()
                                .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
                                .children(background.running().map(|(group, count)| {
                                    self.running_tool_launcher(group, count, cx)
                                })),
                        )
                    })
                    .when(welcome, |d| {
                        d.child(
                            div()
                                .mt(px(if compact { 4. } else { 14. }))
                                .mb_2()
                                .w_full()
                                .max_w(px(556.))
                                .child(self.link_input(true, compact, cx)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap_2()
                                .when(self.lang.is_rtl(), |r| r.flex_row_reverse())
                                .child(
                                    Button::new("welcome-batch")
                                        .ghost()
                                        .icon(Glyph::Layers)
                                        .cursor_pointer()
                                        .text_color(color(TEXT_SECONDARY))
                                        .label(ftext(self.lang, "links-gui-prepare-a-batch"))
                                        .tooltip(dtext(self.lang, "downloads-gui-start-caption"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.visit_section(Section::Links, window, cx)
                                        })),
                                )
                                .child(div().w(px(1.)).h(px(14.)).bg(color(BORDER)))
                                .child(
                                    Button::new("welcome-browser")
                                        .ghost()
                                        .icon(Glyph::Globe)
                                        .cursor_pointer()
                                        .text_color(color(TEXT_SECONDARY))
                                        .label(ftext(self.lang, "browser-settings-title"))
                                        .tooltip(ftext(self.lang, "browser-settings-description"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.open_browser_settings(window, cx);
                                        })),
                                ),
                        )
                    })
                    .when(scoped && status == PageStatus::Current, |d| {
                        d.child(self.clear_catalog_scope_button(cx))
                    })
                    .when(
                        status == PageStatus::Unavailable && self.view.connected,
                        |d| {
                            d.child(
                                Button::new("reload-empty-catalog")
                                    .icon(Glyph::RotateCw)
                                    .label(dtext(self.lang, "downloads-gui-refresh"))
                                    .tooltip("Ctrl+R")
                                    .mt_2()
                                    .disabled(self.catalog.pending())
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.refresh_catalog(cx)),
                                    ),
                            )
                        },
                    ),
            )
            .into_any_element()
    }
}
