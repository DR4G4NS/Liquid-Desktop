//! Profile display preferences and the close decision. Closing this window
//! never changes the daemon lifecycle or sends a transfer command.
use super::*;

#[derive(Clone, Copy)]
enum Preference {
    CompactList,
    ConfirmExit,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) prompt: bool,
    pending: Option<Uuid>,
    close_after_save: bool,
    failed: bool,
}

impl State {
    fn dismiss(&mut self) {
        self.prompt = false;
        // The request may already have committed. Esc cancels *only* the exit.
        self.close_after_save = false;
    }

    pub(super) fn observe(&mut self, view: &ClientView) -> bool {
        let Some(id) = self.pending else { return false };
        let Some(outcome) = view.last_appearance.as_ref().filter(|r| r.request_id == id) else {
            return false;
        };
        self.pending = None;
        self.failed = outcome.result.is_err();
        let closing = std::mem::take(&mut self.close_after_save);
        closing
            && self.prompt
            && outcome
                .result
                .as_ref()
                .is_ok_and(|saved| !saved.confirm_exit)
    }
}

impl Downloads {
    fn change_appearance(
        &mut self,
        compact: bool,
        confirm_exit: bool,
        close_after_save: bool,
        cx: &mut Context<Self>,
    ) {
        if self.appearance.pending.is_some() || !self.view.snapshot_current() {
            return;
        }
        let request_id = Uuid::new_v4();
        let command = Command::SetAppearance {
            request_id,
            expected_revision: self.view.snapshot.appearance.revision,
            compact,
            confirm_exit,
        };
        let failed = self.send_command(command).is_err();
        self.appearance.pending = (!failed).then_some(request_id);
        self.appearance.close_after_save = !failed && close_after_save;
        self.appearance.failed = failed;
        cx.notify();
    }

    fn preference_button(&self, setting: Preference, cx: &mut Context<Self>) -> Button {
        let appearance = self.view.snapshot.appearance;
        let (id, key, on) = match setting {
            Preference::CompactList => ("compact-list", "appearance-compact", appearance.compact),
            Preference::ConfirmExit => (
                "confirm-exit",
                "appearance-confirm-exit",
                appearance.confirm_exit,
            ),
        };
        let ready = self.view.snapshot_current();
        let name = ftext(self.lang, key);
        let value = if ready {
            ftext(
                self.lang,
                if on {
                    "appearance-on"
                } else {
                    "appearance-off"
                },
            )
        } else {
            "—".into()
        };
        let rtl = self.lang.is_rtl();
        Button::new(id)
            .ghost()
            .cursor_pointer()
            .accessibility_label(format!("{name} · {value}"))
            .disabled(!ready || self.appearance.pending.is_some())
            .toggled(ready && on)
            .w_full()
            .h_auto()
            .min_h(px(48.))
            .px_4()
            .py_2()
            .gap_3()
            .when(rtl, |row| row.flex_row_reverse())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .whitespace_normal()
                    .when(rtl, |d| d.text_right())
                    .child(name),
            )
            .child(
                div()
                    .w(px(32.))
                    .h(px(18.))
                    .rounded_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px(px(3.))
                    .bg(color(if ready && on { PRIMARY } else { BORDER }))
                    .when((ready && on) != rtl, |track| track.justify_end())
                    .child(div().size(px(12.)).rounded_full().bg(color(if ready && on {
                        BACKGROUND
                    } else {
                        TEXT
                    }))),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                // Do not turn a stale painted value into a fresh opposite edit.
                if this.view.snapshot.appearance != appearance {
                    this.appearance.failed = true;
                    cx.notify();
                    return;
                }
                let mut next = appearance;
                match setting {
                    Preference::CompactList => next.compact = !on,
                    Preference::ConfirmExit => next.confirm_exit = !on,
                }
                this.change_appearance(next.compact, next.confirm_exit, false, cx);
            }))
    }

    pub(super) fn appearance_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let title = ftext(self.lang, "appearance-title");
        let rtl = self.lang.is_rtl();
        let pending = self.appearance.pending.is_some();
        let hint = ftext(
            self.lang,
            if pending {
                "appearance-saving"
            } else if self.appearance.failed {
                "appearance-failed"
            } else {
                "appearance-hint"
            },
        );
        div()
            .id("appearance")
            .role(Role::Region)
            .aria_label(title.clone())
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_2()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .when(rtl, |d| d.text_right())
                    .child(title),
            )
            .child(
                div()
                    .rounded_lg()
                    .bg(color(PANEL))
                    .flex()
                    .flex_col()
                    .p_1()
                    .child(self.preference_button(Preference::CompactList, cx))
                    .child(self.preference_button(Preference::ConfirmExit, cx)),
            )
            .when(pending || self.appearance.failed, |section| {
                section.child(
                    div()
                        .id("appearance-status")
                        .role(Role::Status)
                        .aria_label(hint.clone())
                        .text_size(px(13.))
                        .text_color(color(if self.appearance.failed {
                            ERROR_TEXT
                        } else {
                            TEXT_SECONDARY
                        }))
                        .whitespace_normal()
                        .when(rtl, |d| d.text_right())
                        .child(hint),
                )
            })
            .into_any_element()
    }

    pub(super) fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.appearance.prompt {
            return false;
        }
        let snapshot = &self.view.snapshot;
        if !snapshot.appearance.confirm_exit || !snapshot.has_running_jobs() {
            return true;
        }
        self.appearance.prompt = true;
        self.appearance.failed = false;
        let owner = cx.weak_entity();
        let lang = self.lang;
        window.open_dialog(cx, move |dialog, window, cx| {
            let (pending, failed, ready) = owner
                .read_with(cx, |this, _| {
                    (
                        this.appearance.pending.is_some(),
                        this.appearance.failed,
                        this.view.snapshot_current(),
                    )
                })
                .unwrap_or((false, false, false));
            let dismissed = owner.clone();
            let stay = owner.clone();
            let save = owner.clone();
            let status = if pending {
                "appearance-saving"
            } else if failed {
                "appearance-failed"
            } else {
                "appearance-close-info"
            };
            let info = ftext(lang, status);
            let width = (window.viewport_size().width - px(40.)).min(px(496.));
            dialog
                .w(width)
                .title(ftext(lang, "appearance-close-title"))
                .overlay_closable(false)
                .on_ok(|_, _, _| false)
                .on_close(move |_, _, cx| {
                    let _ = dismissed.update(cx, |this, _| this.appearance.dismiss());
                })
                .child(
                    div()
                        .id("close-explanation")
                        .role(Role::Status)
                        .aria_label(info.clone())
                        .text_color(color(if failed { ERROR_TEXT } else { TEXT_SECONDARY }))
                        .whitespace_normal()
                        .when(lang.is_rtl(), |d| d.text_right())
                        .child(info),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_end()
                        .gap_2()
                        .when(lang.is_rtl(), |row| row.flex_row_reverse())
                        .child(
                            Button::new("close-stay")
                                .ghost()
                                .cursor_pointer()
                                .label(ftext(lang, "appearance-stay"))
                                .on_click(move |_, window, cx| {
                                    let _ = stay.update(cx, |this, _| this.appearance.dismiss());
                                    window.close_dialog(cx);
                                }),
                        )
                        .child(
                            Button::new("close-remember")
                                .cursor_pointer()
                                .label(ftext(lang, "appearance-close-remember"))
                                .disabled(!ready || pending)
                                .on_click(move |_, window, cx| {
                                    let _ = save.update(cx, |this, cx| {
                                        if this.appearance.prompt {
                                            this.change_appearance(
                                                this.view.snapshot.appearance.compact,
                                                false,
                                                true,
                                                cx,
                                            );
                                            window.refresh();
                                        }
                                    });
                                }),
                        )
                        .child(
                            Button::new("close-now")
                                .cursor_pointer()
                                .primary()
                                .label(ftext(lang, "appearance-close-now"))
                                .on_click(|_, window, _| window.remove_window()),
                        ),
                )
        });
        false
    }
}

#[cfg(test)]
mod tests {
    use super::State;
    use liquid_protocol::{
        Appearance, Uuid,
        client::{AppearanceOutcome, ClientView},
        controls::ControlFailure,
    };

    #[test]
    fn remembering_requires_matching_success_and_dismissal_cancels_exit() {
        let id = Uuid::new_v4();
        let pending = || State {
            pending: Some(id),
            close_after_save: true,
            prompt: true,
            failed: false,
        };
        let mut state = pending();
        let mut view = ClientView::default();
        assert!(!state.observe(&view));
        let receipt = |request_id| AppearanceOutcome {
            request_id,
            completed_command: 1,
            result: Ok(Appearance {
                revision: 1,
                compact: false,
                confirm_exit: false,
            }),
        };
        view.last_appearance = Some(receipt(Uuid::new_v4()));
        assert!(!state.observe(&view));
        view.last_appearance = Some(receipt(id));
        let mut cancelled = pending();
        cancelled.dismiss();
        assert!(!cancelled.observe(&view));
        assert!(state.observe(&view));
        assert!(!state.observe(&view));
        let mut failed = pending();
        view.last_appearance.as_mut().unwrap().result = Err(ControlFailure::transport("lost"));
        assert!(!failed.observe(&view));
        assert!(failed.failed && failed.prompt && failed.pending.is_none());
    }
}
