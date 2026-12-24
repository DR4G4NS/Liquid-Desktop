//! Editor of a single add intention. Submission, validation and retries stay
//! in Downloads; the editor only clears fields acknowledged by the daemon.
use super::*;
use gpui_kit::component::{Icon, input::InputGroup};

// AT-SPI reads an editor's own TextRun. Keep the clear action beside
// the editor so it never becomes a child of the text node.
pub(crate) fn clearable_input(
    lang: Language,
    state: &Entity<InputState>,
    field: &str,
    input: Input,
    readonly: bool,
    cx: &App,
) -> InputGroup {
    clearable_input_with_action(lang, state, field, input, readonly, cx, |_, _, _| {})
}

// Only a deliberate activation of the clear button may also reset a query.
// An ordinary edit, undo or IME composition is still a draft.
pub(crate) fn clearable_input_with_action(
    lang: Language,
    state: &Entity<InputState>,
    field: &str,
    input: Input,
    readonly: bool,
    cx: &App,
    after_clear: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> InputGroup {
    let group = field_frame(state, input).readonly(readonly);
    let editor = state.read(cx);
    if readonly
        || editor.text().len() == 0
        || !editor.is_editable()
        || editor.presentation().is_loading()
    {
        return group;
    }
    let label = fformat(
        lang,
        "forms-gui-clear-field",
        &[("field", Arg::Text(field))],
    );
    let state = state.clone();
    group.addon(
        trailing_action("clear-action", lang.is_rtl()).child(
            Button::new("clear")
                .icon(Glyph::Close)
                .accessibility_label(label.clone())
                .tooltip(label)
                .ghost()
                .small()
                .cursor_pointer()
                .rounded_full()
                .text_color(color(MUTED))
                .tab_stop(false)
                .on_click(move |event, window, cx| {
                    let cleared = state.update(cx, |input, cx| {
                        if !input.is_editable() {
                            return false;
                        }
                        input.clean(window, cx);
                        input.focus(window, cx);
                        input.value().is_empty()
                    });
                    if cleared {
                        after_clear(event, window, cx);
                    }
                }),
        ),
    )
}

impl Downloads {
    pub(super) fn active_destination(&self) -> &Entity<InputState> {
        if self
            .queue_choice
            .as_ref()
            .is_some_and(|choice| choice.inherit_directory)
        {
            &self.queue_filename
        } else {
            &self.destination
        }
    }

    pub(super) fn clear_accepted_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(submitted) = &self.submission else {
            return;
        };
        // A second edit can be made while the first acknowledgment is in flight.
        // Keep that draft intact, including an invalid/incomplete new hash.
        let reference = self.expected_sha256.read(cx).value();
        let still_matches = self.url.read(cx).value().trim() == submitted.url
            && std::path::Path::new(self.active_destination().read(cx).value().as_ref())
                == submitted.destination
            && match &submitted.expected_sha256 {
                Some(hash) => normalize_sha256(reference.trim()).is_ok_and(|n| &n == hash),
                None => reference.trim().is_empty(),
            };
        if !still_matches {
            return;
        }
        for editor in [
            &self.url,
            &self.destination,
            &self.queue_filename,
            &self.expected_sha256,
        ] {
            editor.update(cx, |field, cx| field.set_value("", window, cx));
        }
        self.show_reference = false;
        self.show_policy = false;
    }

    fn editor_header(&self, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .when(self.lang.is_rtl(), |r| r.flex_row_reverse())
            .when(!compact, |r| {
                r.child(
                    div()
                        .size(px(38.))
                        .rounded(px(11.))
                        .bg(color(SELECTION))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Icon::new(Glyph::ArrowDownToLine)
                                .size_5()
                                .text_color(color(PRIMARY)),
                        ),
                )
            })
            .child(
                div()
                    .id("new-download-heading")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(ftext(self.lang, "forms-gui-new-download"))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(if compact { 16. } else { 20. }))
                    .child(ftext(self.lang, "forms-gui-new-download")),
            )
            .child(div().flex_1())
            .child(
                Button::new("show-download-list")
                    .icon(Glyph::Close)
                    .small()
                    .ghost()
                    .rounded_full()
                    .cursor_pointer()
                    .text_color(color(TEXT_SECONDARY))
                    .accessibility_label(ftext(self.lang, "forms-gui-show-downloads"))
                    .tooltip(format!(
                        "{} · Esc",
                        ftext(self.lang, "forms-gui-show-downloads")
                    ))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.compact_form_open = false;
                        this.list_focus.focus(window, cx);
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    /// The landing page and the expanded editor are mutually exclusive. They
    /// share one draft and the same multi-link review and paste handling.
    pub(super) fn link_input(
        &self,
        welcome: bool,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> InputGroup {
        let rtl = self.lang.is_rtl();
        let paste_target = cx.entity().downgrade();
        let empty = self.url.read(cx).value().is_empty();
        let icon =
            Icon::new(Glyph::Link2)
                .size_5()
                .text_color(color(if empty { MUTED } else { PRIMARY }));
        let input = Input::new(&self.url)
            .id("download-url")
            .accessibility_id("download-url")
            .aria_label("URL")
            .content_type(InputContentType::Url)
            .map(|input| {
                if rtl {
                    input.suffix(icon)
                } else {
                    input.prefix(icon)
                }
            })
            .on_paste(move |clipboard, window, cx| {
                let Some(text) = clipboard.text() else {
                    return false;
                };
                if !text.contains(['\r', '\n']) {
                    return false;
                }
                let _ = paste_target.update(cx, |this, cx| {
                    this.add_draft_edited = true;
                    this.visit_section(Section::Links, window, cx);
                    let queue = this.queue_choice.clone();
                    let policy = this.policy.values(cx);
                    this.links.update(cx, |links, cx| {
                        links.capture_text(text, queue, policy, window, cx)
                    });
                    cx.notify();
                });
                true
            });
        let mut group = clearable_input(self.lang, &self.url, "URL", input, false, cx)
            .when(compact, |g| {
                g.h(px(36.)).with_size(gpui_kit::component::Size::Medium)
            })
            .when(welcome, |g| {
                g.h(px(if compact { 48. } else { 60. }))
                    .px_1()
                    .bg(color(PANEL))
                    .rounded(px(16.))
                    .shadow_lg()
            });
        if welcome || empty {
            let label = if empty {
                dtext(self.lang, "downloads-gui-paste")
            } else {
                ftext(self.lang, "forms-gui-new-download")
            };
            let action = Button::new(if welcome {
                "paste-to-download"
            } else {
                "paste-in-editor"
            })
            .icon(if empty {
                Glyph::ClipboardPaste
            } else if rtl {
                Glyph::ArrowLeft
            } else {
                Glyph::ArrowRight
            })
            .cursor_pointer()
            .accessibility_label(label.clone())
            .tooltip(format!(
                "{label} · {}",
                if empty { "Ctrl+V" } else { "Enter" }
            ))
            .tab_stop(welcome)
            .when(welcome, |b| {
                b.primary()
                    .label(label)
                    .px_4()
                    .h(px(if compact { 34. } else { 42. }))
                    .rounded(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .when(!welcome, |b| b.ghost().small().text_color(color(PRIMARY)))
            .on_click(cx.listener(move |this, _, window, cx| this.open_add(empty, window, cx)));
            group = group.addon(trailing_action("link-action", rtl).child(action));
        }
        group
    }

    fn source_field(&self, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        let raw = self.url.read(cx).value();
        let provider = liquid_protocol::browser_capture::public_service(raw.trim());
        div()
            .flex()
            .flex_col()
            .when(!compact, |d| d.gap_2())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(self.lang.is_rtl(), |r| r.flex_row_reverse())
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(13.))
                    .text_color(color(TEXT_SECONDARY))
                    .child(ftext(self.lang, "forms-gui-link-label"))
                    .when_some(provider, |d, name| {
                        d.child(div().size(px(3.)).rounded_full().bg(color(MUTED)))
                            .child(div().text_color(color(PRIMARY)).child(name))
                    }),
            )
            .child(self.link_input(false, compact, cx))
            .into_any_element()
    }

    fn destination_field(&self, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        let rtl = self.lang.is_rtl();
        let inherited = self
            .queue_choice
            .as_ref()
            .is_some_and(|q| q.inherit_directory);
        let state = self.active_destination();
        let label = ftext(
            self.lang,
            if inherited {
                "forms-gui-file-name-within-queue-directory"
            } else {
                "forms-gui-save-as"
            },
        );
        let icon = Icon::new(if inherited {
            Glyph::File
        } else {
            Glyph::FolderOpen
        })
        .size_5()
        .text_color(color(MUTED));
        let input = Input::new(state)
            .map(|input| {
                if rtl {
                    input.suffix(icon)
                } else {
                    input.prefix(icon)
                }
            })
            .id("download-destination")
            .accessibility_id("download-destination")
            .aria_label(ftext(
                self.lang,
                if inherited {
                    "forms-gui-file-name-without-directories"
                } else {
                    "forms-gui-full-destination-file-path"
                },
            ));
        let mut frame = clearable_input(
            self.lang,
            state,
            &label,
            input,
            self.picking_destination,
            cx,
        )
        .when(compact, |g| {
            g.h(px(36.)).with_size(gpui_kit::component::Size::Medium)
        });
        if !inherited {
            let browse = Button::new("choose-destination")
                .ghost()
                .cursor_pointer()
                .text_color(color(PRIMARY))
                .font_weight(FontWeight::SEMIBOLD)
                .h(px(if compact { 30. } else { 36. }))
                .tooltip(ftext(
                    self.lang,
                    "forms-gui-choose-a-file-name-liquid-preserves-existing-files",
                ))
                .label(ftext(
                    self.lang,
                    if self.filename_lookup.is_some() {
                        "forms-gui-checking"
                    } else {
                        "forms-gui-browse"
                    },
                ))
                .accessibility_label(ftext(self.lang, "forms-gui-choose-destination-file"))
                .disabled(self.picking_destination)
                .on_click(
                    cx.listener(|this, _, window, cx| this.choose_destination(None, window, cx)),
                );
            // The path has a left-to-right editing direction. Keep Browse
            // after it in both the visual and keyboard traversal order.
            frame = frame.addon(trailing_action("destination-action", false).child(browse));
        }
        div()
            .flex()
            .flex_col()
            .when(!compact, |d| d.gap_2())
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(13.))
                    .when(rtl, |r| r.text_right())
                    .text_color(color(TEXT_SECONDARY))
                    .child(label),
            )
            .child(frame)
            .into_any_element()
    }

    fn start_actions(&self, compact_height: bool, cx: &mut Context<Self>) -> AnyElement {
        let rtl = self.lang.is_rtl();
        div()
            .id("add-download-actions")
            .role(Role::Group)
            .aria_label(ftext(self.lang, "forms-gui-add-download"))
            .flex()
            .flex_wrap()
            .when(rtl, |r| r.flex_row_reverse())
            .gap_2()
            .child(
                Button::new("add-download")
                    .icon(Glyph::Download)
                    .primary()
                    .tooltip("Enter")
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .h(px(if compact_height { 30. } else { 42. }))
                    .when(!compact_height, |b| b.px_5().text_size(px(14.)))
                    .label(ftext(self.lang, "forms-gui-add-and-start"))
                    .disabled(
                        self.picking_destination
                            || !self.controls_ready()
                            || self.retired_add.is_some(),
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.add(window, cx))),
            )
            .child(
                Button::new("hold-download")
                    .icon(Glyph::Layers)
                    .tooltip(ftext(
                        self.lang,
                        "forms-gui-save-in-queue-keeps-the-job-without-downloading-use-start",
                    ))
                    .cursor_pointer()
                    .h(px(if compact_height { 30. } else { 42. }))
                    .when(!compact_height, |b| b.px_4().text_size(px(14.)))
                    .label(ftext(self.lang, "forms-gui-save-in-queue"))
                    .disabled(
                        self.picking_destination
                            || !self.controls_ready()
                            || self.retired_add.is_some(),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.add_with_mode(StartMode::Held, window, cx)
                    })),
            )
            .into_any_element()
    }

    fn editor_options(&self, inherited_policy: bool, cx: &mut Context<Self>) -> AnyElement {
        let rtl = self.lang.is_rtl();
        let reference_label = if self.show_reference {
            ftext(self.lang, "forms-gui-hide-sha-256-reference")
        } else if self.expected_sha256.read(cx).value().trim().is_empty() {
            ftext(self.lang, "forms-gui-add-sha-256-reference-optional")
        } else {
            ftext(self.lang, "forms-gui-edit-sha-256-reference")
        };
        div()
            .flex()
            .flex_wrap()
            .when(rtl, |r| r.flex_row_reverse())
            .items_center()
            .gap_2()
            .when(
                self.show_policy
                    || self.show_reference
                    || !self.expected_sha256.read(cx).value().is_empty(),
                |row| {
                    row.child(
                        Button::new("toggle-sha256-reference")
                            .icon(Glyph::ShieldCheck)
                            .ghost()
                            .label("SHA-256")
                            .accessibility_label(reference_label.clone())
                            .tooltip(reference_label)
                            .toggled(self.show_reference)
                            .when(
                                self.show_reference
                                    || !self.expected_sha256.read(cx).value().is_empty(),
                                |b| b.text_color(color(PRIMARY)),
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_draft_edited = true;
                                this.show_reference = !this.show_reference;
                                if this.show_reference {
                                    this.expected_sha256
                                        .read(cx)
                                        .focus_handle(cx)
                                        .focus(window, cx);
                                }
                                cx.notify();
                            })),
                    )
                },
            )
            .when(
                self.show_policy
                    || self.queue_choice.as_ref().is_some_and(|choice| {
                        choice.has_custom_options()
                            || queues::choice_stale(choice, &self.view.snapshot.queues)
                    }),
                |row| {
                    row.child(
                        Button::new("choose-add-queue")
                            .ghost()
                            .icon(Glyph::Layers)
                            .label(ftext(self.lang, "forms-gui-queue-priority-and-inheritance"))
                            .disabled(!self.controls_ready())
                            .on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.choose_add_queue(window, cx)
                                }),
                            ),
                    )
                },
            )
            .child(
                Button::new("toggle-transfer-options")
                    .ghost()
                    .icon(Glyph::SlidersHorizontal)
                    .label(ftext(
                        self.lang,
                        if self.show_policy {
                            "forms-gui-hide-transfer-options"
                        } else {
                            "forms-gui-transfer-options-more"
                        },
                    ))
                    .toggled(self.show_policy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show_policy = !this.show_policy;
                        if this.show_policy && !inherited_policy {
                            this.add_draft_edited = true;
                            this.policy
                                .streams
                                .read(cx)
                                .focus_handle(cx)
                                .focus(window, cx);
                        }
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    fn reference_field(&self, cx: &App) -> AnyElement {
        let rtl = self.lang.is_rtl();
        let title = ftext(self.lang, "forms-gui-sha-256-reference-optional");
        let help = ftext(
            self.lang,
            "forms-gui-compared-when-the-download-finishes-before-publishing-the-file-leave",
        );
        let reference = Input::new(&self.expected_sha256)
            .id("download-expected-sha256")
            .accessibility_id("download-expected-sha256")
            .aria_label(ftext(
                self.lang,
                "forms-gui-optional-sha-256-reference-64-hexadecimal-characters",
            ));
        div()
            .id("sha256-reference-options")
            .role(Role::Group)
            .aria_label(ftext(self.lang, "forms-gui-optional-sha-256-comparison"))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("sha256-reference-label")
                    .role(Role::Label)
                    .aria_value(title.clone())
                    .text_size(px(12.))
                    .when(rtl, |r| r.text_right())
                    .text_color(color(TEXT_SECONDARY))
                    .child(title),
            )
            .child(clearable_input(
                self.lang,
                &self.expected_sha256,
                "SHA-256",
                reference,
                false,
                cx,
            ))
            .child(
                div()
                    .id("sha256-reference-help")
                    .role(Role::Label)
                    .aria_value(help.clone())
                    .text_size(px(12.))
                    .when(rtl, |r| r.text_right())
                    .text_color(color(MUTED))
                    .child(help),
            )
            .into_any_element()
    }

    fn add_receipt(
        &self,
        form: Stateful<Div>,
        receipt: RetiredRecord,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let text = fformat(
            self.lang,
            "forms-gui-retired-add-message",
            &[(
                "receipt",
                Arg::Message(&liquid_i18n::display_value(&library::receipt_message(
                    &receipt, self.lang,
                ))),
            )],
        );
        form.child(
            div()
                .id("add-retired-receipt")
                .role(Role::Status)
                .aria_value(text.clone())
                .whitespace_normal()
                .child(text),
        )
        .child(
            Button::new("inspect-add-receipt")
                .ghost()
                .label(ftext(self.lang, "forms-gui-view-receipt-in-library"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_receipt(receipt.clone(), window, cx)
                })),
        )
        .child(
            Button::new("prepare-new-download")
                .label(ftext(self.lang, "forms-gui-prepare-new-download"))
                .disabled(self.add_pending())
                .on_click(cx.listener(|this, _, _, cx| this.prepare_new_add(cx))),
        )
    }

    fn add_queue_summary(&self, form: Stateful<Div>, choice: &QueueChoice) -> Stateful<Div> {
        let rtl = self.lang.is_rtl();
        let directory = if choice.inherit_directory {
            fformat(
                self.lang,
                "forms-gui-inherited-directory-value",
                &[(
                    "path",
                    Arg::Message(&liquid_i18n::display_value(
                        &choice
                            .directory
                            .as_ref()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                    )),
                )],
            )
        } else {
            ftext(self.lang, "forms-gui-custom-destination")
        };
        let policy = if choice.inherit_policy {
            let rate = choice
                .effective_policy
                .bytes_per_second
                .map(|n| {
                    fformat(
                        self.lang,
                        "forms-gui-rate-value",
                        &[("rate", Arg::Text(&n.to_string()))],
                    )
                })
                .unwrap_or_else(|| ftext(self.lang, "forms-gui-no-own-cap"));
            fformat(
                self.lang,
                "forms-gui-inherited-policy",
                &[
                    (
                        "origin",
                        Arg::Message(&download_origin(choice.policy_origin, self.lang)),
                    ),
                    (
                        "mode",
                        Arg::Message(&options::mode_label(
                            choice.effective_policy.mode,
                            self.lang,
                        )),
                    ),
                    ("streams", Arg::Number(choice.effective_policy.max_streams)),
                    ("rate", Arg::Message(&rate)),
                ],
            )
        } else {
            ftext(self.lang, "forms-gui-custom-form-policy")
        };
        let summary = fformat(
            self.lang,
            "forms-gui-queue-summary",
            &[
                (
                    "name",
                    Arg::Message(&liquid_i18n::display_value(&choice.name)),
                ),
                (
                    "priority",
                    Arg::Message(&download_priority_label(choice.priority, self.lang)),
                ),
                ("directory", Arg::Message(&directory)),
                ("policy", Arg::Message(&policy)),
            ],
        );
        let stale = queues::choice_stale(choice, &self.view.snapshot.queues);
        form.when(stale || choice.has_custom_options(), |form| {
            form.child(
                div()
                    .text_size(px(13.))
                    .when(rtl, |r| r.text_right())
                    .text_color(color(TEXT_SECONDARY))
                    .whitespace_normal()
                    .child(summary),
            )
        })
        .when(stale, |form| {
            form.child(accessible_note(
                "queue-add-stale",
                ftext(
                    self.lang,
                    "forms-gui-queue-recipe-or-global-base-changed-review-a-new-preview",
                ),
            ))
        })
        .when_some(
            choice
                .resolved
                .as_ref()
                .filter(|_| self.show_policy && choice.has_custom_options()),
            |form, resolved| {
                form.child(
                    div()
                        .text_size(px(12.))
                        .when(rtl, |r| r.text_right())
                        .text_color(color(TEXT_SECONDARY))
                        .whitespace_normal()
                        .child(download_origins(&resolved.origins, self.lang)),
                )
            },
        )
    }

    pub(super) fn form(
        &self,
        compact_height: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let inherited_policy = self.queue_choice.as_ref().is_some_and(|q| q.inherit_policy);
        let form = div()
            .id("download-form")
            .flex()
            .flex_col()
            .flex_shrink_0()
            // On a short window keep the actions above the list and leave
            // the remaining options in the same scroll and focus order.
            .max_h(relative(if compact_height { 0.62 } else { 0.76 }))
            .overflow_y_scroll()
            .gap_5()
            .p_6()
            .mx_6()
            .mb_4()
            .when(!compact_height, |form| {
                form.max_w(px(744.)).w(relative(0.92)).mx_auto().shadow_md()
            })
            .when(compact_height, |form| {
                form.mx_3().mb_1().px_3().py_1().gap_1()
            })
            .bg(color(PANEL))
            .rounded(px(18.))
            .border_1()
            .border_color(color(BORDER))
            .child(self.editor_header(compact_height, cx))
            .child(self.source_field(compact_height, cx));
        if self.retired_add.is_none()
            && !self.add_pending()
            && liquid_protocol::browser_capture::public_collection(self.url.read(cx).value().trim())
                .is_some()
        {
            let label = liquid_i18n::tool_label(self.lang, "tools-op-resolve");
            let kind = liquid_i18n::tool_label(self.lang, "tools-family-collection");
            return form.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .when(self.lang.is_rtl(), |r| r.flex_row_reverse())
                    .child(
                        Button::new("resolve-collection")
                            .primary()
                            .icon(Glyph::ListOrdered)
                            .label(label)
                            .cursor_pointer()
                            .tooltip("Enter")
                            .h(px(if compact_height { 32. } else { 42. }))
                            .disabled(!self.controls_ready() || !self.can_review_collection())
                            .on_click(cx.listener(|this, _, window, cx| this.add(window, cx))),
                    )
                    .child(div().text_color(color(MUTED)).child(kind)),
            );
        }
        form.child(self.destination_field(compact_height, cx))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .items_center()
                    .justify_between()
                    .when(!compact_height, |r| {
                        r.pt_4().border_t_1().border_color(color(BORDER))
                    })
                    .when(self.lang.is_rtl(), |r| r.flex_row_reverse())
                    .child(self.start_actions(compact_height, cx))
                    .child(self.editor_options(inherited_policy, cx)),
            )
            .when(self.add_pending(), |this| {
                this.child(accessible_note(
                    "add-acceptance-pending",
                    ftext(
                        self.lang,
                        "forms-gui-waiting-for-daemon-acceptance-this-request-is-kept-to-avoid",
                    ),
                ))
            })
            .when_some(self.retired_add.clone(), |form, receipt| {
                self.add_receipt(form, receipt, cx)
            })
            .when(self.show_reference, |form| {
                form.child(self.reference_field(cx))
            })
            .when(self.show_policy && !inherited_policy, |form| {
                form.child(self.policy_fields(&self.policy, false, false, cx))
            })
            .when_some(self.queue_choice.as_ref(), |form, choice| {
                self.add_queue_summary(form, choice)
            })
    }
}
