//! Native profile controls; the shared SDK owns receipt/barrier semantics.
use crate::{locale::Language, theme::*};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    Command, ProfileControl, ProfileControlAction, ProfileControlPhase, Uuid,
    client::ClientView,
    controls::{ControlFailure, PendingProfileControl},
};

fn locale(lang: Language) -> Locale {
    lang
}

enum ProfileError {
    Busy,
    Failure(ControlFailure),
}
impl ProfileError {
    fn text(&self, lang: Language) -> String {
        match self {
            Self::Busy => liquid_i18n::text(
                locale(lang),
                "forms-gui-wait-for-the-current-operation-before-changing-profile-control",
            ),
            Self::Failure(value) => liquid_i18n::profile_failure(locale(lang), value),
        }
    }
}

#[derive(Clone)]
pub enum ProfileControlEvent {
    Send(Box<Command>),
    OpenSchedule,
}

pub struct ProfileControlView {
    lang: Language,
    latest: Option<ProfileControl>,
    connected: bool,
    current: bool,
    blocked: bool,
    pending: Option<PendingProfileControl>,
    read_sequence: Option<u64>,
    error: Option<ProfileError>,
    expanded: bool,
    schedule_needs_review: bool,
    scheduled_pause: bool,
}
impl EventEmitter<ProfileControlEvent> for ProfileControlView {}

impl ProfileControlView {
    pub fn new(lang: Language) -> Self {
        Self {
            lang,
            latest: None,
            connected: false,
            current: false,
            blocked: false,
            pending: None,
            read_sequence: None,
            error: None,
            expanded: false,
            schedule_needs_review: false,
            scheduled_pause: false,
        }
    }
    pub fn sync(&mut self, view: &ClientView, blocked: bool, cx: &mut Context<Self>) {
        if self.observe(view, blocked) {
            cx.notify();
        }
    }

    fn observe(&mut self, view: &ClientView, blocked: bool) -> bool {
        let observed = view
            .profile_control
            .as_ref()
            .filter(|value| value.validate().is_ok());
        let current =
            observed.is_some() && view.snapshot_current() && view.profile_control_error.is_none();
        let mut changed =
            self.connected != view.connected || self.current != current || self.blocked != blocked;
        // A replacement worker can have no observation. Keep the last state
        // visible, but never use it as a fresh mutation precondition.
        if current && self.latest.as_ref() != observed {
            self.latest = observed.cloned();
            changed = true;
        }
        let review = view.snapshot_current()
            && view.schedule_error.is_none()
            && view.schedule.as_ref().is_some_and(|schedule| {
                schedule.enabled
                    && schedule.last_result == liquid_protocol::ScheduleResult::NeedsReview
            });
        changed |= self.schedule_needs_review != review;
        self.schedule_needs_review = review;
        let scheduled_pause = current
            && view.schedule_error.is_none()
            && view
                .schedule
                .as_ref()
                .zip(observed)
                .is_some_and(|(schedule, control)| schedule.owns_profile_pause(control));
        changed |= self.scheduled_pause != scheduled_pause;
        self.scheduled_pause = scheduled_pause;
        self.connected = view.connected;
        self.current = current;
        self.blocked = blocked;
        if let Some(pending) = &mut self.pending {
            changed |= pending.reconcile(view);
        }
        if let Some(read) = view
            .last_profile_control_read
            .as_ref()
            .filter(|read| Some(read.completed_command) == self.read_sequence)
        {
            self.read_sequence = None;
            self.error = read
                .result
                .as_ref()
                .err()
                .cloned()
                .map(ProfileError::Failure);
            changed = true;
        }
        changed
    }
    pub fn queued(&mut self, command: &Command, after: u64, cx: &mut Context<Self>) {
        if matches!(command, Command::GetProfileControl) {
            self.read_sequence = Some(after.wrapping_add(1));
        } else {
            self.pending = PendingProfileControl::new(command, after);
        }
        self.error = None;
        cx.notify();
    }
    pub fn busy(&mut self, cx: &mut Context<Self>) {
        self.error = Some(ProfileError::Busy);
        cx.notify();
    }
    pub fn failed(&mut self, error: String, cx: &mut Context<Self>) {
        self.error = Some(ProfileError::Failure(ControlFailure::local(error, false)));
        cx.notify();
    }
    pub fn reconnected(&mut self, cx: &mut Context<Self>) {
        self.connected = false;
        self.current = false;
        self.scheduled_pause = false;
        self.read_sequence = None;
        if let Some(pending) = &mut self.pending
            && !pending.is_finished()
        {
            pending.connection_replaced(0);
        }
        cx.notify();
    }
    pub fn set_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        self.lang = lang;
        cx.notify();
    }
    /// Keep routine controls in the status bar. Pending barriers, recovery
    /// and explicit details need the full width, including in small windows.
    pub(crate) fn docked(&self) -> bool {
        self.current
            && self.connected
            && !self.expanded
            && !self.schedule_needs_review
            && !self.scheduled_pause
            && self.error.is_none()
            && self.latest.as_ref().is_some_and(|p| !p.admission_paused)
            && self
                .pending
                .as_ref()
                .is_none_or(|p| p.is_finished() && p.failure().is_none())
    }

    fn can_mutate(&self) -> bool {
        self.current
            && self.connected
            && !self.blocked
            && self.read_sequence.is_none()
            && self
                .pending
                .as_ref()
                .is_none_or(|pending| pending.is_finished())
            && self.latest.is_some()
    }
    pub(crate) fn protects_drop(&self) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|pending| !pending.is_finished())
    }
    fn operation(&self, action: ProfileControlAction) -> Option<Command> {
        if !self.can_mutate() {
            return None;
        }
        let policy = self.latest.as_ref()?;
        match action {
            ProfileControlAction::Pause if !policy.admission_paused || self.scheduled_pause => {
                Some(Command::PauseProfile {
                    request_id: Uuid::new_v4(),
                    expected_revision: policy.revision,
                })
            }
            ProfileControlAction::Continue if policy.phase == ProfileControlPhase::Paused => {
                Some(Command::ContinueProfile {
                    request_id: Uuid::new_v4(),
                    expected_revision: policy.revision,
                })
            }
            _ => None,
        }
    }
    fn send(&mut self, action: ProfileControlAction, cx: &mut Context<Self>) {
        if let Some(command) = self.operation(action) {
            cx.emit(ProfileControlEvent::Send(Box::new(command)));
        }
    }
    // Bind the click to the displayed meaning (ordinary pause vs taking over a
    // schedule-owned pause) and revision. A repaint must never change consent.
    fn pause_choice(&self) -> Option<(u64, bool)> {
        let policy = self.latest.as_ref()?;
        (self.can_mutate() && (!policy.admission_paused || self.scheduled_pause))
            .then_some((policy.revision, self.scheduled_pause))
    }
    fn pause_from_displayed(&self, choice: Option<(u64, bool)>) -> Option<Command> {
        if choice.is_none() || self.pause_choice() != choice {
            return None;
        }
        self.operation(ProfileControlAction::Pause)
    }
    fn status(&self) -> String {
        let lang = locale(self.lang);
        let Some(value) = &self.latest else {
            return liquid_i18n::text(lang, "pc-gui-unobserved");
        };
        let phase = liquid_i18n::profile_phase(lang, value.phase);
        let status = liquid_i18n::format(
            lang,
            "pc-gui-profile-state",
            &[("phase", Arg::Message(&phase))],
        );
        if self.current {
            status
        } else {
            liquid_i18n::format(
                lang,
                "pc-gui-last-known",
                &[("status", Arg::Message(&status))],
            )
        }
    }

    fn receipt(&self, pending: &PendingProfileControl) -> String {
        let lang = locale(self.lang);
        let intent = pending.intent();
        liquid_i18n::format(
            lang,
            "pc-gui-receipt",
            &[
                (
                    "action",
                    Arg::Message(&liquid_i18n::profile_action(lang, intent.action)),
                ),
                (
                    "phase",
                    Arg::Message(&liquid_i18n::control_phase(lang, pending.phase())),
                ),
                ("request", Arg::Text(&intent.request_id.to_string())),
                ("revision", Arg::Text(&intent.expected_revision.to_string())),
            ],
        )
    }
    fn cohort(&self, value: &ProfileControl) -> String {
        liquid_i18n::format(
            locale(self.lang),
            "pc-gui-cohort",
            &[
                ("revision", Arg::Text(&value.revision.to_string())),
                ("included", Arg::Number(value.cohort_total)),
                ("pending", Arg::Number(value.pending)),
                ("paused", Arg::Number(value.paused)),
                ("skipped", Arg::Number(value.skipped)),
                ("continued", Arg::Number(value.continued)),
            ],
        )
    }
}

impl Render for ProfileControlView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = locale(self.lang);
        let tr = |key| liquid_i18n::text(lang, key);
        let status = self.status();
        let docked = self.docked();
        let pause_choice = self.pause_choice();
        let pause_label = if self.scheduled_pause {
            tr("pc-term-keep-paused")
        } else {
            liquid_i18n::profile_action(lang, ProfileControlAction::Pause)
        };
        let continue_disabled = !self.can_mutate()
            || self
                .latest
                .as_ref()
                .is_none_or(|policy| policy.phase != ProfileControlPhase::Paused);
        let unknown = self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.is_indeterminate());
        div()
            .id("profile-control")
            .role(Role::Group)
            .aria_label(tr("pc-gui-group"))
            .when(!docked, |bar| bar.px_5().py_2().border_t_1())
            .when(docked, |bar| bar.flex_shrink_0())
            .text_size(px(13.))
            .border_color(color(DIVIDER))
            .flex()
            .flex_col()
            .gap_2()
            .when(self.schedule_needs_review, |this| {
                this.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("schedule-needs-review-alert")
                                .flex_1()
                                .min_w(px(180.))
                                .role(Role::Alert)
                                .whitespace_normal()
                                .text_color(color(WARNING_TEXT))
                                .child(tr("pc-gui-schedule-review")),
                        )
                        .child(
                            Button::new("review-schedule")
                                .small()
                                .label(tr("pc-gui-review-schedule"))
                                .on_click(cx.listener(|_, _, _, cx| {
                                    cx.emit(ProfileControlEvent::OpenSchedule)
                                })),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("profile-control-state")
                            .role(Role::Status)
                            .aria_label(status.clone())
                            .when(docked, |d| d.absolute().size(px(1.)))
                            .when(!docked, |d| {
                                d.flex_1()
                                    .min_w(px(150.))
                                    .whitespace_normal()
                                    .text_color(color(TEXT_SECONDARY))
                                    .child(status)
                            }),
                    )
                    .when(continue_disabled || self.scheduled_pause, |row| {
                        row.child(
                            Button::new("pause-profile")
                                .icon(Glyph::Pause)
                                .when(docked, |b| b.ghost().text_color(color(TEXT_SECONDARY)))
                                .small()
                                .label(pause_label.clone())
                                .accessibility_label(if self.scheduled_pause {
                                    pause_label
                                } else {
                                    tr("pc-gui-pause-label")
                                })
                                .disabled(pause_choice.is_none())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(command) = this.pause_from_displayed(pause_choice) {
                                        cx.emit(ProfileControlEvent::Send(Box::new(command)));
                                    }
                                })),
                        )
                    })
                    .when(!continue_disabled, |row| {
                        row.child(
                            Button::new("continue-profile")
                                .icon(Glyph::Play)
                                .small()
                                .label(liquid_i18n::profile_action(
                                    lang,
                                    ProfileControlAction::Continue,
                                ))
                                .accessibility_label(tr("pc-gui-continue-label"))
                                .disabled(continue_disabled)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.send(ProfileControlAction::Continue, cx)
                                })),
                        )
                    })
                    .when(!docked, |row| {
                        row.child(
                            Button::new("refresh-profile-control")
                                .icon(Glyph::RefreshCw)
                                .small()
                                .ghost()
                                .accessibility_label(tr("pc-gui-refresh"))
                                .tooltip(tr("pc-gui-refresh"))
                                .disabled(!self.connected || self.read_sequence.is_some())
                                .on_click(cx.listener(|_, _, _, cx| {
                                    cx.emit(ProfileControlEvent::Send(Box::new(
                                        Command::GetProfileControl,
                                    )))
                                })),
                        )
                    })
                    .child(
                        Button::new("profile-control-details")
                            .small()
                            .ghost()
                            .icon(Glyph::Info)
                            .toggled(self.expanded)
                            .accessibility_label(tr("pc-gui-scope"))
                            .tooltip(tr("pc-gui-scope"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.expanded = !this.expanded;
                                cx.notify();
                            })),
                    ),
            )
            .when(self.scheduled_pause, |this| {
                this.child(
                    div()
                        .id("profile-control-manual-takeover")
                        .role(Role::Status)
                        .whitespace_normal()
                        .text_color(color(TEXT_SECONDARY))
                        .child(tr("pc-term-keep-paused-scope")),
                )
            })
            .when(self.expanded, |this| {
                this.child(
                    div()
                        .text_size(px(12.))
                        .text_color(color(TEXT_SECONDARY))
                        .whitespace_normal()
                        .child(tr("pc-gui-scope-detail")),
                )
                .when_some(self.latest.as_ref(), |this, value| {
                    this.child(
                        div()
                            .text_size(px(12.))
                            .whitespace_normal()
                            .child(self.cohort(value)),
                    )
                })
            })
            .when_some(
                self.pending.as_ref().filter(|_| !docked),
                |this, pending| {
                    let message = self.receipt(pending);
                    this.child(
                        div()
                            .id("profile-control-receipt")
                            .role(Role::Status)
                            .aria_label(message.clone())
                            .text_size(px(12.))
                            .text_color(color(if unknown {
                                WARNING_TEXT
                            } else {
                                TEXT_SECONDARY
                            }))
                            .whitespace_normal()
                            .child(message),
                    )
                    .when_some(pending.failure(), |this, failure| {
                        this.child(
                            div()
                                .id("profile-control-failure")
                                .role(Role::Alert)
                                .whitespace_normal()
                                .text_color(color(ERROR_TEXT))
                                .child(liquid_i18n::profile_failure(lang, failure)),
                        )
                    })
                },
            )
            .when(unknown, |this| {
                this.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(200.))
                                .text_size(px(12.))
                                .whitespace_normal()
                                .child(tr("pc-gui-unknown-guidance")),
                        )
                        .child(
                            Button::new("discard-profile-control-tracking")
                                .small()
                                .ghost()
                                .label(tr("pc-gui-discard"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.pending = None;
                                    this.error = None;
                                    cx.notify();
                                })),
                        ),
                )
            })
            .when_some(self.error.as_ref(), |this, error| {
                this.child(
                    div()
                        .id("profile-control-error")
                        .role(Role::Alert)
                        .whitespace_normal()
                        .text_color(color(ERROR_TEXT))
                        .child(error.text(self.lang)),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Command, Language, PendingProfileControl, ProfileControl, ProfileControlAction,
        ProfileControlPhase, ProfileControlView, Uuid,
    };
    use liquid_protocol::{
        Problem, Reply,
        client::{ClientView, ProfileControlReadOutcome},
        controls::{ControlFailure, ProfileControlOutcome},
    };
    #[test]
    fn only_a_current_settled_schedule_owner_offers_the_manual_takeover() {
        use liquid_protocol::{
            FoldPolicy, GapPolicy, MisfirePolicy, ScheduleAction, ScheduleEdgeKind, SchedulePause,
            ScheduleRequest, ScheduleResult, ScheduleState, ScheduleTransition, WeeklySchedule,
        };
        let mut panel = ProfileControlView::new(Language::En);
        let nonce = Uuid::new_v4();
        let control = ProfileControl {
            revision: 4,
            epoch: 3,
            phase: ProfileControlPhase::Paused,
            admission_paused: true,
            request_id: Some(nonce),
            action: Some(ProfileControlAction::Pause),
            ..Default::default()
        };
        let schedule = ScheduleState {
            revision: 2,
            enabled: true,
            spec: Some(WeeklySchedule {
                days: 1,
                start_minute: 540,
                end_minute: 600,
                zone: "UTC".into(),
                gap: GapPolicy::SkipWindow,
                fold: FoldPolicy::Earlier,
                misfire: MisfirePolicy::ReconcileLatest,
            }),
            owned_pause: Some(SchedulePause {
                request_id: nonce,
                profile_revision: 4,
                epoch: 3,
            }),
            last_effect_request_id: Some(nonce),
            last_request: Some(ScheduleRequest {
                request_id: Uuid::new_v4(),
                action: ScheduleAction::Enable,
                expected_revision: 1,
                intent_digest: "a".repeat(64),
            }),
            last_result: ScheduleResult::Paused,
            watermark: Some(ScheduleTransition {
                at_ms: 0,
                kind: ScheduleEdgeKind::Close,
                local: "1970-01-01T00:00:00".into(),
                offset_seconds: 0,
            }),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            ..Default::default()
        };
        let mut worker = ClientView {
            connected: true,
            profile_control: Some(control),
            schedule: Some(schedule),
            ..Default::default()
        };
        panel.observe(&worker, false);
        let displayed = panel.pause_choice();
        assert_eq!(displayed, Some((4, true)));
        assert!(
            matches!(panel.pause_from_displayed(displayed), Some(Command::PauseProfile { request_id, expected_revision:4 }) if request_id != nonce)
        );
        worker.schedule_error = Some(ControlFailure::transport("test: stale schedule"));
        panel.observe(&worker, false);
        assert!(panel.pause_from_displayed(displayed).is_none());
        worker.schedule_error = None;
        worker.schedule.as_mut().unwrap().owned_pause = None;
        panel.observe(&worker, false);
        assert!(panel.pause_choice().is_none());
        worker.profile_control = Some(ProfileControl::default());
        panel.observe(&worker, false);
        assert_eq!(panel.pause_choice(), Some((0, false)));
        assert!(panel.pause_from_displayed(displayed).is_none());
    }

    #[test]
    fn retained_policy_is_stale_until_replacement_worker_has_a_valid_observation() {
        let mut panel = ProfileControlView::new(Language::Es);
        let mut worker = ClientView {
            connected: true,
            profile_control: Some(ProfileControl::default()),
            ..Default::default()
        };
        panel.observe(&worker, false);
        assert!(panel.operation(ProfileControlAction::Pause).is_some());
        worker.profile_control = None;
        assert!(panel.observe(&worker, false));
        assert_eq!(panel.latest, Some(ProfileControl::default()));
        assert!(panel.operation(ProfileControlAction::Pause).is_none());
        assert!(panel.status().contains("último estado conocido"));
        panel.lang = Language::En;
        assert!(panel.status().contains("last known state"));
        assert!(!panel.observe(&worker, false));
        worker.profile_control = Some(ProfileControl {
            pending: 1,
            ..Default::default()
        });
        assert!(!panel.observe(&worker, false));
        assert!(!panel.can_mutate());
        worker.profile_control = Some(ProfileControl::default());
        assert!(panel.observe(&worker, false));
        assert!(panel.can_mutate());
    }

    #[test]
    fn rejected_read_and_mutation_retranslate_without_losing_their_owner_or_cause() {
        let mut panel = ProfileControlView::new(Language::Es);
        let request = Uuid::new_v4();
        let revision = 9_007_199_254_740_993;
        let command = Command::PauseProfile {
            request_id: request,
            expected_revision: revision,
        };
        let problem = Problem::new(
            "revision_conflict",
            "diagnóstico de prueba",
            "acción de prueba",
        );
        panel.pending = PendingProfileControl::new(&command, 10);
        panel.read_sequence = Some(12);
        let mut worker = ClientView {
            connected: true,
            last_profile_control: ProfileControlOutcome::from_reply(
                &command,
                11,
                Ok(Reply::Error(problem.clone())),
            ),
            last_profile_control_read: Some(ProfileControlReadOutcome {
                completed_command: 9,
                result: Err(ControlFailure::from_problem(problem.clone(), false)),
            }),
            ..Default::default()
        };
        panel.observe(&worker, false);
        assert!(panel.error.is_none());
        worker
            .last_profile_control_read
            .as_mut()
            .unwrap()
            .completed_command = 12;
        panel.observe(&worker, false);
        let es_read = panel.error.as_ref().unwrap().text(panel.lang);
        let es_receipt = panel.receipt(panel.pending.as_ref().unwrap());
        panel.lang = Language::En;
        let pending = panel.pending.as_ref().unwrap();
        assert_eq!(pending.failure().unwrap().problem.as_ref(), Some(&problem));
        assert_ne!(es_read, panel.error.as_ref().unwrap().text(panel.lang));
        let en_receipt = panel.receipt(pending);
        assert_ne!(es_receipt, en_receipt);
        for receipt in [es_receipt, en_receipt] {
            assert!(receipt.contains(&request.to_string()));
            assert!(receipt.contains(&revision.to_string()));
        }
        assert_eq!(panel.read_sequence, None);
    }
    #[test]
    fn native_actions_require_observed_policy_and_do_not_continue_incomplete_barriers() {
        let mut view = ProfileControlView::new(Language::Es);
        assert!(view.operation(ProfileControlAction::Pause).is_none());
        view.connected = true;
        view.current = true;
        view.latest = Some(ProfileControl::default());
        let command = view.operation(ProfileControlAction::Pause).unwrap();
        assert!(matches!(
            command,
            Command::PauseProfile {
                expected_revision: 0,
                ..
            }
        ));
        view.pending = PendingProfileControl::new(&command, 0);
        assert!(view.operation(ProfileControlAction::Pause).is_none());
        view.pending = None;
        let policy = view.latest.as_mut().unwrap();
        policy.admission_paused = true;
        policy.phase = ProfileControlPhase::Pausing;
        policy.pending = 1;
        policy.cohort_total = 1;
        policy.revision = 1;
        policy.epoch = 1;
        policy.request_id = Some(Uuid::new_v4());
        policy.action = Some(ProfileControlAction::Pause);
        assert!(view.operation(ProfileControlAction::Continue).is_none());
        let policy = view.latest.as_mut().unwrap();
        policy.pending = 0;
        policy.paused = 1;
        policy.phase = ProfileControlPhase::Paused;
        assert!(matches!(
            view.operation(ProfileControlAction::Continue),
            Some(Command::ContinueProfile {
                expected_revision: 1,
                ..
            })
        ));
        view.current = false;
        assert!(view.operation(ProfileControlAction::Continue).is_none());
    }
}
