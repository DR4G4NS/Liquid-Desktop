//! Profile overview. A single coherent observation supplies all summaries.
//! Keep drafts and stale observations visible before offering a new edit.
use super::*;
use gpui_kit::component::Icon;

fn setting(
    id: &'static str,
    icon: Glyph,
    title: String,
    description: String,
    action: Button,
    rtl: bool,
) -> Stateful<Div> {
    let row = action
        .ghost()
        .cursor_pointer()
        .w_full()
        .h_auto()
        .min_h(px(64.))
        .justify_start()
        .gap_4()
        .rounded(px(0.))
        .when(rtl, |r| r.flex_row_reverse())
        .px_5()
        .py_2()
        .child(
            div()
                .size(px(38.))
                .rounded(px(10.))
                .bg(color(match icon {
                    Glyph::Gauge => SUCCESS_TEXT,
                    Glyph::Layers => SECONDARY,
                    Glyph::Globe => WARNING_TEXT,
                    _ => PRIMARY,
                })
                .opacity(0.12))
                .flex()
                .justify_center()
                .items_center()
                .flex_shrink_0()
                .child(Icon::new(icon).size_5().text_color(color(match icon {
                    Glyph::Gauge => SUCCESS_TEXT,
                    Glyph::Layers => 0xd9c7ff,
                    Glyph::Globe => WARNING_TEXT,
                    _ => PRIMARY,
                }))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .when(rtl, |d| d.text_right())
                .gap_1()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(15.))
                        .whitespace_normal()
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(color(TEXT_SECONDARY))
                        .whitespace_normal()
                        .child(description),
                ),
        )
        .child(
            Icon::new(if rtl {
                Glyph::ChevronLeft
            } else {
                Glyph::ChevronRight
            })
            .size_4()
            .text_color(color(MUTED)),
        );
    div().id(id).flex_shrink_0().bg(color(PANEL)).child(row)
}

fn section_action(id: &'static str, title: String, description: String) -> Button {
    Button::new(id)
        .accessibility_label(title)
        .tooltip(description)
}

impl Downloads {
    pub(super) fn settings_home(&self, layout: Layout, cx: &mut Context<Self>) -> AnyElement {
        let draft = self.configuration.read(cx).draft_label(cx);
        let has_draft = draft.is_some();
        let presentation = self.home_observation.presentation(self.lang);
        let rtl = self.lang.is_rtl();
        let label = |key| ftext(self.lang, key);
        let edit = |id, name, tip| section_action(id, label(name), label(tip));
        let locked = !self.controls_ready() || has_draft;
        let browser = label("browser-settings-title");
        div()
            .id("settings-home")
            .role(Role::Region)
            .aria_label(label("resources-home-title"))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .px(px(if layout.small { 14. } else { 24. }))
            .pb_5()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("settings-home-heading")
                            .role(Role::Heading)
                            .aria_level(2)
                            .aria_label(label("resources-home-title"))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(label("resources-home-title")),
                    )
                    .when(self.profile != "default", |row| {
                        row.child(
                            div()
                                .text_size(px(13.))
                                .text_color(color(TEXT_SECONDARY))
                                .child(liquid_i18n::technical_detail(&self.profile).to_string()),
                        )
                    }),
            )
            .child(
                div()
                    .id("settings-home-observation")
                    .role(Role::Status)
                    .aria_value(presentation.status.clone())
                    .when(self.home_observation.current, |d| d.absolute().size(px(1.)))
                    .when(!self.home_observation.current, |d| {
                        d.text_color(color(WARNING_TEXT))
                            .whitespace_normal()
                            .child(presentation.status)
                    }),
            )
            .when_some(draft, |home, name| {
                home.child(
                    div()
                        .id("settings-resume-draft")
                        .rounded_lg()
                        .p_4()
                        .bg(color(SELECTION))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(fformat(
                            self.lang,
                            "resources-home-draft",
                            &[("name", Arg::Message(&liquid_i18n::display_value(&name)))],
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    Button::new("settings-resume-configuration")
                                        .label(ftext(self.lang, "resources-home-resume"))
                                        .disabled(!self.controls_ready())
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.open_subview(Subview::Configuration, window, cx);
                                            this.configuration
                                                .update(cx, |view, cx| view.focus(window, cx));
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("settings-discard-configuration")
                                        .ghost()
                                        .label(ftext(self.lang, "resources-home-discard"))
                                        .disabled(!self.controls_ready())
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.configuration
                                                .update(cx, |view, cx| view.discard_saved(cx));
                                            cx.notify();
                                        })),
                                ),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .rounded(px(13.))
                    .overflow_hidden()
                    .bg(color(BORDER))
                    .gap(px(1.))
                    .child(setting(
                        "settings-transfer-card",
                        Glyph::SlidersHorizontal,
                        label("resources-home-transfer"),
                        label("resources-home-transfer-scope"),
                        edit(
                            "global-transfer-defaults",
                            "resources-home-edit-defaults",
                            "resources-home-transfer-scope",
                        )
                        .tooltip(presentation.defaults)
                        .disabled(locked)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_transfer_defaults(window, cx)
                        })),
                        rtl,
                    ))
                    .child(setting(
                        "settings-profiles-card",
                        Glyph::Layers,
                        label("resources-home-profiles"),
                        presentation.profiles,
                        edit(
                            "settings-profiles",
                            "resources-home-manage-profiles",
                            "resources-home-manage-profiles",
                        )
                        .disabled(locked)
                        .on_click(
                            cx.listener(|this, _, window, cx| this.open_profiles(window, cx)),
                        ),
                        rtl,
                    ))
                    .child(setting(
                        "settings-resources-card",
                        Glyph::Gauge,
                        label("resources-home-resources"),
                        label("resources-home-resources-scope"),
                        edit(
                            "settings-resources",
                            "resources-home-open-resources",
                            "resources-home-resources-scope",
                        )
                        .tooltip(presentation.limits)
                        .disabled(self.view.snapshot_current() && !self.controls_ready())
                        .on_click(cx.listener(|this, _, window, cx| this.open_limits(window, cx))),
                        rtl,
                    ))
                    .child(
                        setting(
                            "browser-settings-card",
                            Glyph::Globe,
                            browser.clone(),
                            label("browser-settings-description"),
                            Button::new("open-browser-settings")
                                .accessibility_label(browser.clone())
                                .tooltip(browser)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_browser_settings(window, cx);
                                })),
                            rtl,
                        )
                        .track_focus(&self.browser_card_focus),
                    ),
            )
            .child(self.appearance_settings(cx))
            .child(self.tool_launchers(&[Group::Providers, Group::Uploads, Group::Sharing], cx))
            .into_any_element()
    }
}
