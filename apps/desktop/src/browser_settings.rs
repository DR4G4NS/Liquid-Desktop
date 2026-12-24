//! Local browser integration in Settings, including review before installation or removal.
use super::*;
use liquid_protocol::browser_integration::setup::{Operation, Outcome, Setup, SetupError};
use liquid_protocol::browser_integration::{BrowserStatus, DiagnosticError, DiagnosticWorker};

#[derive(Default)]
pub(super) struct BrowserSettings {
    worker: DiagnosticWorker,
    setup: Setup,
    refresh_after_setup: bool,
    intake: Option<Entity<InputState>>,
    outcome: Option<Outcome>,
    setup_error: Option<SetupError>,
    scroll: ScrollHandle,
    last: Option<BrowserStatus>,
    error: Option<DiagnosticError>,
}

impl BrowserSettings {
    fn refresh(&mut self, profile: &str) {
        if !self.worker.is_busy() {
            self.scroll.set_offset(Point::default());
            self.error = self.worker.start(profile).err();
        }
    }

    fn setup(&mut self, profile: &str, operation: Operation) {
        if self.setup.busy() {
            return;
        }
        self.scroll.set_offset(Point::default());
        self.intake = None;
        self.outcome = None;
        self.setup_error = self.setup.start(profile, operation).err();
    }

    pub(super) fn poll(&mut self, profile: &str) -> bool {
        let mut changed = false;
        if let Some(result) = self.setup.poll() {
            changed = true;
            match result {
                Ok(outcome) => {
                    if matches!(outcome, Outcome::Installed | Outcome::Removed) {
                        self.refresh_after_setup = true;
                    }
                    self.outcome = Some(outcome);
                    self.setup_error = None;
                }
                Err(e) => self.setup_error = Some(e),
            }
        }
        if let Some(result) = self.worker.take_result() {
            match result {
                Ok(status) => {
                    self.last = Some(status);
                    self.error = None;
                }
                Err(error) => self.error = Some(error),
            }
            changed = true;
        }
        if self.refresh_after_setup && !self.worker.is_busy() {
            self.refresh_after_setup = false;
            self.refresh(profile);
            changed = true;
        }
        changed
    }

    fn lines(&self, lang: Language) -> Vec<String> {
        let locale = display_locale(lang);
        let mut lines = Vec::new();
        if self.worker.is_busy() {
            lines.push(ftext(lang, "browser-status-loading"));
        } else if let Some(error) = self.error {
            lines.push(liquid_i18n::browser_diagnostic_error(locale, error));
        }
        if let Some(status) = &self.last {
            if !lines.is_empty() {
                lines.push(ftext(lang, "browser-status-last"));
            }
            lines.extend(liquid_i18n::browser_status_lines(locale, status));
        } else if lines.is_empty() {
            lines.push(ftext(lang, "browser-status-idle"));
        }
        let mut setup_lines = Vec::new();
        if self.setup.busy() {
            setup_lines.push(ftext(lang, "browser-status-loading"));
        }
        if let Some(error) = self.setup_error.as_ref() {
            setup_lines.push(liquid_i18n::setup_error(locale, *error));
        }
        if let Some(outcome) = &self.outcome {
            setup_lines.extend(liquid_i18n::setup_lines(locale, outcome));
        }
        setup_lines.extend(lines);
        setup_lines
    }
}

impl Downloads {
    /// Opening setup only reads status. Installation still needs a reviewed plan.
    pub(super) fn open_browser_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.navigation.section != Section::Settings || !self.navigation.home() {
            self.visit_section(Section::Settings, window, cx);
        }
        self.open_subview(Subview::BrowserIntegration, window, cx);
        self.refresh_browser_status(cx);
    }

    pub(super) fn refresh_browser_status(&mut self, cx: &mut Context<Self>) {
        self.browser_settings.refresh(&self.profile);
        cx.notify();
    }

    pub(super) fn scroll_browser_status(&self, down: bool, cx: &mut Context<Self>) {
        let scroll = &self.browser_settings.scroll;
        let mut pos = scroll.offset();
        let page = scroll.bounds().size.height;
        let target = if down { pos.y - page } else { pos.y + page };
        pos.y = target.clamp(-scroll.max_offset().y, px(0.));
        scroll.set_offset(pos);
        cx.notify();
    }

    pub(super) fn back_from_browser_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.back_subview(window, cx);
        // The button gets a fresh handle after a frame off screen. Restore its
        // persistent card, then enter the first tab stop in the painted card.
        self.saved_focus[self.navigation.focus_slot()] = Some(self.browser_card_focus.downgrade());
        cx.notify();
    }

    fn edit_browser_intake(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.browser_settings.setup.busy() {
            return;
        }
        let label = ftext(self.lang, "browser-setup-intake");
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(label)
                .validate(|s, _| s.len() <= 4096 && !s.chars().any(char::is_control))
        });
        input.read(cx).focus_handle(cx).focus(window, cx);
        self.browser_settings.intake = Some(input);
        self.browser_settings.outcome = None;
        self.browser_settings.setup_error = None;
        self.browser_settings.scroll.set_offset(Point::default());
        cx.notify();
    }

    fn setup_controls(&self, cx: &mut Context<Self>) -> AnyElement {
        let setup = &self.browser_settings;
        let row = div()
            .id("browser-setup-actions")
            .flex()
            .flex_wrap()
            .gap_2()
            .flex_shrink_0();
        let cancel = Button::new("browser-setup-cancel")
            .ghost()
            .label(ftext(self.lang, "browser-setup-cancel"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.browser_settings.intake = None;
                this.browser_settings.outcome = None;
                this.browser_settings.setup_error = None;
                cx.notify();
            }));
        if let Some(input) = &setup.intake {
            let label = ftext(self.lang, "browser-setup-intake");
            return div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_shrink_0()
                .child(accessible_note("browser-setup-intake-label", label.clone()))
                .child(field_input(input).aria_label(label))
                .child(
                    row.child(
                        Button::new("browser-plan-submit")
                            .label(ftext(self.lang, "browser-setup-plan"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(input) = &this.browser_settings.intake {
                                    let intake =
                                        std::path::PathBuf::from(input.read(cx).value().as_ref());
                                    this.browser_settings
                                        .setup(&this.profile, Operation::Plan { intake });
                                    cx.notify();
                                }
                            })),
                    )
                    .child(cancel),
                )
                .into_any_element();
        }
        match &setup.outcome {
            Some(Outcome::Plan(plan)) => row
                .child(
                    Button::new("browser-install-confirm")
                        .label(ftext(self.lang, "browser-setup-apply"))
                        .disabled(!plan.applicable || setup.setup.busy())
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(Outcome::Plan(plan)) = &this.browser_settings.outcome
                                && plan.applicable
                            {
                                let op = Operation::Apply(plan.clone());
                                this.browser_settings.setup(&this.profile, op);
                                cx.notify();
                            }
                        })),
                )
                .child(cancel)
                .into_any_element(),
            Some(Outcome::Removal { .. }) => row
                .child(
                    Button::new("browser-remove-confirm")
                        .label(ftext(self.lang, "browser-setup-remove"))
                        .disabled(setup.setup.busy())
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(Outcome::Removal { installation_id }) =
                                &this.browser_settings.outcome
                            {
                                let op = Operation::Remove {
                                    installation_id: *installation_id,
                                };
                                this.browser_settings.setup(&this.profile, op);
                                cx.notify();
                            }
                        })),
                )
                .child(cancel)
                .into_any_element(),
            _ => row
                .child(
                    Button::new("browser-setup-edit")
                        .label(ftext(self.lang, "browser-setup-plan"))
                        .disabled(setup.setup.busy())
                        .on_click(cx.listener(|this, _, w, cx| this.edit_browser_intake(w, cx))),
                )
                .child(
                    Button::new("browser-review-removal")
                        .label(ftext(self.lang, "browser-setup-review-removal"))
                        .disabled(setup.setup.busy())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.browser_settings
                                .setup(&this.profile, Operation::ReviewRemoval);
                            cx.notify();
                        })),
                )
                .into_any_element(),
        }
    }

    pub(super) fn browser_settings_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let title = ftext(self.lang, "browser-settings-title");
        let lines = self.browser_settings.lines(self.lang);
        let failed = self.browser_settings.error.is_some();
        let previous = self.browser_settings.last.is_some()
            && (failed || self.browser_settings.worker.is_busy());
        div()
            .id("browser-integration")
            .role(Role::Region)
            .aria_label(title.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .p_4()
            .gap_3()
            .child(
                div()
                    .id("browser-integration-heading")
                    .flex_shrink_0()
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(title.clone())
                    .whitespace_normal()
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_shrink_0()
                    .gap_2()
                    .child(
                        Button::new("browser-integration-back")
                            .ghost()
                            .label(ftext(self.lang, "configuration-gui-back"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.back_from_browser_settings(window, cx);
                            })),
                    )
                    .child(
                        Button::new("browser-integration-refresh")
                            .label(ftext(self.lang, "browser-status-refresh"))
                            .disabled(self.browser_settings.worker.is_busy())
                            .on_click(
                                cx.listener(|this, _, _, cx| this.refresh_browser_status(cx)),
                            ),
                    ),
            )
            .child(self.setup_controls(cx))
            .child(
                div()
                    .id("browser-integration-status")
                    .role(Role::Status)
                    .aria_label(lines.join("\n"))
                    .track_scroll(&self.browser_settings.scroll)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .min_w(px(0.))
                    .overflow_y_scroll()
                    .gap_2()
                    .whitespace_normal()
                    .children(lines.into_iter().enumerate().map(|(index, line)| {
                        div()
                            .flex_shrink_0()
                            .when(index == 0 && failed, |line| {
                                line.text_color(color(ERROR_TEXT))
                            })
                            .when(index == 1 && previous, |line| {
                                line.font_weight(FontWeight::SEMIBOLD)
                            })
                            .child(line)
                    })),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{BrowserSettings, BrowserStatus, DiagnosticError, Language, display_locale, ftext};
    use liquid_protocol::browser_integration::InstallPhase;

    #[test]
    fn failed_refresh_exposes_the_failure_before_the_previous_observation() {
        for language in [Language::Es, Language::En] {
            let mut panel = BrowserSettings::default();
            assert_eq!(
                panel.lines(language),
                [ftext(language, "browser-status-idle")]
            );
            panel.last = Some(BrowserStatus {
                phase: InstallPhase::Absent,
                artifacts: vec![],
                profile_matches: None,
                environment_matches: None,
            });
            let previous = panel.lines(language);
            panel.refresh("invalid/profile");
            assert!(!panel.poll("invalid/profile"));
            let with_error = panel.lines(language);
            assert_eq!(&with_error[2..], previous.as_slice());
            assert_eq!(
                with_error[0],
                liquid_i18n::browser_diagnostic_error(
                    display_locale(language),
                    DiagnosticError::InvalidProfile
                )
            );
            assert_eq!(with_error[1], ftext(language, "browser-status-last"));
        }
    }
}
