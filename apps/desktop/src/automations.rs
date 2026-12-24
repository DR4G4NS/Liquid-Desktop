//! Native weekly scheduling over the daemon's calendar and typed SDK receipts.
use crate::{
    automations_model::{Draft, Field, Model, ModelError},
    locale::Language,
    theme::*,
};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    Disableable, Icon,
    button::{Button, ButtonVariants},
    input::{InputEvent, InputState},
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    Command, ScheduleChange, ScheduleEdgeKind, ScheduleResult,
    client::ClientView,
    controls::{ControlFailure, ControlPhase},
};
use std::time::Instant;

actions!(
    liquid_automations,
    [SaveAutomation, PreviewAutomation, RefreshAutomation]
);
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(
            "ctrl-enter",
            SaveAutomation,
            Some("LiquidAutomationsEditor"),
        ),
        KeyBinding::new(
            "ctrl-shift-p",
            PreviewAutomation,
            Some("LiquidAutomationsEditor"),
        ),
        KeyBinding::new("f5", RefreshAutomation, Some("LiquidAutomations")),
    ]);
}
#[derive(Clone)]
pub enum AutomationsEvent {
    Send(Box<Command>),
    Back,
}
pub struct AutomationsView {
    model: Model,
    lang: Language,
    fields: [Entity<InputState>; 3],
    editor_focus: FocusHandle,
    preview_focus: FocusHandle,
    days_focus: FocusHandle,
    actions_focus: FocusHandle,
    editor_scroll: ScrollHandle,
    preview_scroll: ScrollHandle,
    saved_editor_focus: Option<WeakFocusHandle>,
    active: bool,
    blocked: bool,
    syncing_fields: bool,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<AutomationsEvent> for AutomationsView {}
impl AutomationsView {
    pub fn new(lang: Language, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let draft = Draft::default();
        let values = [draft.start.clone(), draft.end.clone(), draft.zone.clone()];
        let fields = std::array::from_fn(|index| {
            cx.new(|cx| {
                let maximum = if index == 2 { 64 } else { 5 };
                let mut state = InputState::new(window, cx)
                    .placeholder(if index == 2 {
                        "America/Mexico_City"
                    } else {
                        "HH:MM"
                    })
                    .validate(move |text, _| text.len() <= maximum && text.is_ascii());
                state.set_value(values[index].clone(), window, cx);
                state
            })
        });
        let editor_focus = cx.focus_handle();
        let preview_focus = cx.focus_handle();
        let days_focus = cx.focus_handle();
        let actions_focus = cx.focus_handle();
        let mut subscriptions = Vec::with_capacity(8);
        for field in &fields {
            subscriptions.push(cx.subscribe(field, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) && !this.syncing_fields {
                    this.inputs_changed(cx);
                }
            }));
        }
        for (index, field) in fields.iter().enumerate() {
            let focus = field.read(cx).focus_handle(cx);
            subscriptions.push(cx.on_focus_in(&focus, window, move |this, _, cx| {
                this.editor_scroll
                    .scroll_to_item(if index == 2 { 6 } else { 5 });
                cx.notify();
            }));
        }
        subscriptions.push(cx.on_focus_in(&days_focus, window, |this, _, cx| {
            this.editor_scroll.scroll_to_item(4);
            cx.notify();
        }));
        subscriptions.push(cx.on_focus_in(&actions_focus, window, |this, _, cx| {
            this.editor_scroll.scroll_to_item(7);
            cx.notify();
        }));
        Self {
            model: Model::default(),
            lang,
            fields,
            editor_focus,
            preview_focus,
            days_focus,
            actions_focus,
            editor_scroll: ScrollHandle::new(),
            preview_scroll: ScrollHandle::new(),
            saved_editor_focus: None,
            active: false,
            blocked: false,
            syncing_fields: false,
            _subscriptions: subscriptions,
        }
    }
    fn inputs_changed(&mut self, cx: &mut Context<Self>) {
        self.model.edit(Draft {
            days: self.model.draft.days,
            start: self.fields[0].read(cx).value().to_string(),
            end: self.fields[1].read(cx).value().to_string(),
            zone: self.fields[2].read(cx).value().to_string(),
        });
        cx.notify();
    }
    fn install_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.syncing_fields = true;
        let values = [
            self.model.draft.start.clone(),
            self.model.draft.end.clone(),
            self.model.draft.zone.clone(),
        ];
        for (field, value) in self.fields.iter().zip(values) {
            if field.read(cx).value().as_ref() != value {
                field.update(cx, |state, cx| state.set_value(value, window, cx));
            }
        }
        self.syncing_fields = false;
    }
    pub fn sync(
        &mut self,
        view: &ClientView,
        blocked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old_draft = self.model.draft.clone();
        let old_blocked = self.blocked;
        let was_preview = self.model.showing_preview;
        self.blocked = blocked;
        let changed = self.model.observe(view, Instant::now());
        if self.model.draft != old_draft {
            self.install_fields(window, cx);
        }
        if was_preview && !self.model.showing_preview {
            self.restore_editor_focus(true, window, cx);
        }
        if changed || blocked != old_blocked {
            cx.notify();
        }
    }
    pub fn set_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        self.lang = lang;
        cx.notify();
    }
    pub fn set_active(&mut self, active: bool, cx: &mut Context<Self>) {
        self.active = active;
        cx.notify();
    }
    pub fn focus_target(&self) -> FocusHandle {
        if self.model.showing_preview {
            self.preview_focus.clone()
        } else {
            self.editor_focus.clone()
        }
    }
    pub fn operation_pending(&self) -> bool {
        self.model.operation_pending()
    }
    pub(crate) fn protects_drop(&self) -> bool {
        self.model.dirty || self.model.showing_preview || self.model.mutation_blocked()
    }
    pub fn open(&mut self, cx: &mut Context<Self>) {
        self.active = true;
        self.refresh(cx);
    }
    pub fn queued(&mut self, command: &Command, after: u64, cx: &mut Context<Self>) {
        self.model.queued(command, after);
        cx.notify();
    }
    pub fn failed(&mut self, command: &Command, error: String, cx: &mut Context<Self>) {
        self.model.failed(command, error);
        cx.notify();
    }
    pub fn reconnected(&mut self, cx: &mut Context<Self>) {
        self.model.reconnected();
        cx.notify();
    }
    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.showing_preview {
            self.model.showing_preview = false;
            self.restore_editor_focus(false, window, cx);
            cx.notify();
        } else {
            self.active = false;
            cx.emit(AutomationsEvent::Back);
        }
    }
    fn restore_editor_focus(
        &self,
        review_status: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.on_next_frame(window, move |this, window, cx| {
            if this.active && !this.model.showing_preview {
                let target = if review_status {
                    this.editor_scroll.scroll_to_item(0);
                    this.editor_focus.clone()
                } else {
                    this.saved_editor_focus
                        .as_ref()
                        .and_then(WeakFocusHandle::upgrade)
                        .filter(|target| this.editor_focus.contains(target, window))
                        .unwrap_or_else(|| this.fields[0].read(cx).focus_handle(cx))
                };
                target.focus(window, cx);
            }
        });
    }
    fn emit(&mut self, command: Option<Command>, cx: &mut Context<Self>) {
        if let Some(command) = command {
            cx.emit(AutomationsEvent::Send(Box::new(command)));
        }
        cx.notify();
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let command = self.model.read();
        self.emit(command, cx);
    }
    fn focus_invalid(&self, window: &mut Window, cx: &mut Context<Self>) {
        match self.model.invalid_field {
            Some(Field::Days) => {
                self.editor_scroll.scroll_to_item(4);
                self.days_focus.focus(window, cx);
            }
            Some(field) => {
                let index = match field {
                    Field::Start => 0,
                    Field::End => 1,
                    _ => 2,
                };
                self.editor_scroll
                    .scroll_to_item(if index == 2 { 6 } else { 5 });
                self.fields[index]
                    .read(cx)
                    .focus_handle(cx)
                    .focus(window, cx);
            }
            None => {}
        }
    }
    fn preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.blocked {
            return;
        }
        self.saved_editor_focus = window.focused(cx).map(|focus| focus.downgrade());
        let command = self.model.request_preview(Instant::now());
        if command.is_some() {
            self.preview_focus.focus(window, cx);
        } else {
            self.focus_invalid(window, cx);
        }
        self.emit(command, cx);
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.blocked {
            return;
        }
        let spec = match self.model.draft.spec() {
            Ok(spec) => spec,
            Err(field) => {
                self.model.invalid_field = Some(field);
                self.focus_invalid(window, cx);
                cx.notify();
                return;
            }
        };
        let command = self.model.change(ScheduleChange::Save { spec });
        self.emit(command, cx);
    }
    fn change(&mut self, change: ScheduleChange, cx: &mut Context<Self>) {
        if !self.blocked {
            let command = self.model.change(change);
            self.emit(command, cx);
        }
    }
    fn enable(&mut self, cx: &mut Context<Self>) {
        if let Some(change) = self.model.enable_change(Instant::now()) {
            self.change(change, cx);
        }
    }
    fn field(
        &self,
        index: usize,
        id: &'static str,
        label: String,
        placeholder: &'static str,
    ) -> AnyElement {
        let accessible = liquid_i18n::format(
            locale(self.lang),
            "schedule-gui-field-aria",
            &[
                ("label", Arg::Text(&label)),
                ("example", Arg::Text(placeholder)),
            ],
        );
        div()
            .id(id)
            .flex()
            .flex_col()
            .gap_2()
            .min_w(px(170.))
            .flex_1()
            .child(div().text_color(color(TEXT_SECONDARY)).child(label))
            .child(
                field_input(&self.fields[index])
                    .prefix(
                        Icon::new(if index == 2 {
                            Glyph::Globe
                        } else {
                            Glyph::Calendar
                        })
                        .size_4()
                        .text_color(color(MUTED)),
                    )
                    .aria_label(accessible)
                    .disabled(self.model.mutation_blocked()),
            )
            .into_any_element()
    }
    fn status(&self) -> AnyElement {
        let mut status = div()
            .id("schedule-status")
            .role(Role::Status)
            .flex()
            .flex_col()
            .gap_2()
            .whitespace_normal();
        if let Some(field) = self.model.invalid_field {
            status = status.child(note(field_error(field, self.lang), ERROR_TEXT));
        }
        if let Some(error) = &self.model.error {
            let error = error_text(error, self.lang);
            status = status.child(
                div()
                    .id("schedule-error")
                    .role(Role::Alert)
                    .aria_label(error.clone())
                    .text_color(color(ERROR_TEXT))
                    .child(error),
            );
        }
        if let Some(pending) = &self.model.pending {
            let value = if let Some(failure) = pending.failure() {
                pending_failure_text(failure, pending.phase(), self.lang)
            } else {
                phase_label(pending.phase(), self.lang)
            };
            status = status.child(note(
                value,
                if pending.is_indeterminate() {
                    WARNING_TEXT
                } else {
                    TEXT_SECONDARY
                },
            ));
        }
        if let Some(notice) = self.model.notice.filter(|notice| {
            *notice != "refreshed"
                || self
                    .model
                    .observed
                    .as_ref()
                    .is_some_and(|s| s.spec.is_some())
        }) {
            status = status.child(note(
                match notice {
                    "confirmed" => tr(self.lang, "schedule-gui-notice-confirmed"),
                    "discarded" => tr(self.lang, "schedule-gui-notice-discarded"),
                    _ => tr(self.lang, "schedule-gui-notice-refreshed"),
                },
                TEXT_SECONDARY,
            ));
        }
        if !self.model.current() {
            status = status.child(note(tr(self.lang, "schedule-gui-last-known"), WARNING_TEXT));
        } else if self.model.stale_revision() {
            status = status.child(note(
                tr(self.lang, "schedule-gui-stale-revision"),
                WARNING_TEXT,
            ));
        }
        if self.model.operation_pending() {
            status = status.child(note(
                tr(self.lang, "schedule-gui-waiting-response"),
                TEXT_SECONDARY,
            ));
        }
        status.into_any_element()
    }
    fn summary(&self) -> AnyElement {
        let Some(state) = &self.model.observed else {
            return note(tr(self.lang, "schedule-gui-unobserved"), TEXT_SECONDARY)
                .into_any_element();
        };
        let mut summary = div()
            .id("schedule-observation")
            .flex()
            .flex_col()
            .gap_2()
            .whitespace_normal()
            .child(note(
                if state.spec.is_none() {
                    tr(self.lang, "schedule-gui-draft-only")
                } else if state.enabled {
                    tr(self.lang, "schedule-gui-enabled-description")
                } else {
                    tr(self.lang, "schedule-gui-disabled-description")
                },
                TEXT,
            ));
        if state.last_result != ScheduleResult::Idle {
            summary = summary.child(note(
                result_label(state.last_result, self.lang),
                if matches!(
                    state.last_result,
                    ScheduleResult::DeferredQuota
                        | ScheduleResult::NeedsReview
                        | ScheduleResult::ClockBehind
                ) {
                    WARNING_TEXT
                } else {
                    TEXT_SECONDARY
                },
            ));
        }
        if let Some(until) = state.override_until_ms {
            let until = liquid_i18n::timestamp(locale(self.lang), until);
            summary = summary.child(note(
                liquid_i18n::format(
                    locale(self.lang),
                    "schedule-gui-manual-until",
                    &[("until", Arg::Text(&until))],
                ),
                TEXT_SECONDARY,
            ));
        }
        if state.owned_pause.is_some() {
            summary = summary.child(note(
                tr(self.lang, "schedule-gui-owns-pause"),
                TEXT_SECONDARY,
            ));
        }
        if let Some(edge) = &state.watermark {
            let time = liquid_i18n::transition_time(locale(self.lang), edge);
            summary = summary.child(note(
                liquid_i18n::format(
                    locale(self.lang),
                    "schedule-gui-last-transition",
                    &[("time", Arg::Text(&time))],
                ),
                TEXT_SECONDARY,
            ));
        }
        summary.into_any_element()
    }
}

fn locale(lang: Language) -> Locale {
    lang
}
fn tr(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(lang), key)
}
fn failure_text(failure: &ControlFailure, lang: Language) -> String {
    if let Some(problem) = &failure.problem {
        liquid_i18n::problem(locale(lang), problem)
    } else {
        liquid_i18n::format(
            locale(lang),
            "schedule-gui-technical-failure",
            &[(
                "details",
                Arg::Text(liquid_i18n::technical_detail(&failure.message)),
            )],
        )
    }
}
fn pending_failure_text(failure: &ControlFailure, phase: ControlPhase, lang: Language) -> String {
    let phase = phase_label(phase, lang);
    let details = failure_text(failure, lang);
    liquid_i18n::format(
        locale(lang),
        "schedule-gui-pending-failure",
        &[
            ("phase", Arg::Message(&phase)),
            ("details", Arg::Message(&details)),
        ],
    )
}
fn error_text(error: &ModelError, lang: Language) -> String {
    match error {
        ModelError::Failure(failure) => failure_text(failure, lang),
        ModelError::PreviewChanged => tr(lang, "schedule-gui-error-preview-changed"),
        ModelError::ReadTimedOut => tr(lang, "schedule-gui-error-read-timed-out"),
    }
}
fn phase_label(phase: ControlPhase, lang: Language) -> String {
    tr(
        lang,
        match phase {
            ControlPhase::AwaitingAck => "schedule-gui-phase-awaiting-ack",
            ControlPhase::AwaitingBarrier => "schedule-gui-phase-awaiting-barrier",
            ControlPhase::Settled => "schedule-gui-phase-settled",
            ControlPhase::Rejected => "schedule-gui-phase-rejected",
            ControlPhase::Indeterminate => "schedule-gui-phase-indeterminate",
            ControlPhase::Reconciled => "schedule-gui-phase-reconciled",
        },
    )
}

fn note(value: impl Into<SharedString>, tone: u32) -> Div {
    div()
        .text_size(px(12.))
        .text_color(color(tone))
        .whitespace_normal()
        .child(value.into())
}
fn field_error(field: Field, lang: Language) -> String {
    match field {
        Field::Days => tr(lang, "schedule-gui-field-days-error"),
        Field::Start => tr(lang, "schedule-gui-field-start-error"),
        Field::End => tr(lang, "schedule-gui-field-end-error"),
        Field::Zone => tr(lang, "schedule-gui-field-zone-error"),
    }
}
fn result_label(result: ScheduleResult, lang: Language) -> String {
    match result {
        ScheduleResult::Idle => tr(lang, "schedule-result-idle"),
        ScheduleResult::Saved => tr(lang, "schedule-result-saved"),
        ScheduleResult::Disabled => tr(lang, "schedule-result-disabled"),
        ScheduleResult::Removed => tr(lang, "schedule-result-removed"),
        ScheduleResult::Paused => tr(lang, "schedule-result-paused"),
        ScheduleResult::Continued => tr(lang, "schedule-result-continued"),
        ScheduleResult::SkippedManual => tr(lang, "schedule-result-skipped-manual"),
        ScheduleResult::WaitingBarrier => tr(lang, "schedule-result-waiting-barrier"),
        ScheduleResult::DeferredQuota => tr(lang, "schedule-result-deferred-quota"),
        ScheduleResult::ManualOverride => tr(lang, "schedule-result-manual-override"),
        ScheduleResult::ClockBehind => tr(lang, "schedule-result-clock-behind"),
        ScheduleResult::NeedsReview => tr(lang, "schedule-result-needs-review"),
    }
}

impl Render for AutomationsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.model.mutation_blocked();
        let unavailable =
            self.blocked || busy || !self.model.current() || self.model.stale_revision();
        let can_enable = !self.blocked && self.model.enable_change(Instant::now()).is_some();
        let has_spec = self
            .model
            .observed
            .as_ref()
            .is_some_and(|state| state.spec.is_some());
        let unknown = self
            .model
            .pending
            .as_ref()
            .is_some_and(|pending| pending.is_indeterminate());
        let title = tr(self.lang, "schedule-gui-title");
        let shell = div()
            .id("automations")
            .key_context("LiquidAutomations")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .on_action(cx.listener(|this, _: &RefreshAutomation, _, cx| this.refresh(cx)));
        if self.model.showing_preview {
            let mut preview = div()
                .id("schedule-preview")
                .role(Role::Region)
                .aria_label(tr(self.lang, "schedule-gui-preview-title"))
                .track_focus(&self.preview_focus)
                .track_scroll(&self.preview_scroll)
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .min_w(px(0.))
                .overflow_y_scroll()
                .p_5()
                .gap_3()
                .child(
                    div()
                        .id("schedule-preview-heading")
                        .role(Role::Heading)
                        .aria_label(tr(self.lang, "schedule-gui-preview-title"))
                        .aria_level(2)
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(tr(self.lang, "schedule-gui-preview-title")),
                )
                .child(
                    Button::new("schedule-preview-back")
                        .ghost()
                        .label(tr(self.lang, "schedule-gui-back"))
                        .on_click(cx.listener(|this, _, window, cx| this.back(window, cx))),
                )
                .child(self.status())
                .child(self.summary());
            if let Some(lease) = &self.model.preview {
                let value = &lease.value;
                let scope = if value.current.allowed {
                    tr(self.lang, "schedule-gui-preview-open-effect")
                } else {
                    tr(self.lang, "schedule-gui-preview-closed-effect")
                };
                preview = preview.child(note(scope, TEXT));
                if !self.model.preview_usable(Instant::now()) {
                    preview = preview.child(note(
                        tr(self.lang, "schedule-gui-preview-expired"),
                        WARNING_TEXT,
                    ));
                }
                let computed = liquid_i18n::timestamp(locale(self.lang), value.computed_at_ms);
                preview = preview.child(note(
                    liquid_i18n::format(
                        locale(self.lang),
                        "schedule-gui-preview-meta",
                        &[
                            ("version", Arg::Text(&value.tzdb_version)),
                            ("computed", Arg::Text(&computed)),
                        ],
                    ),
                    TEXT_SECONDARY,
                ));
                for (index, edge) in value.next.iter().enumerate() {
                    let edge_label = match edge.kind {
                        ScheduleEdgeKind::Open => tr(self.lang, "schedule-gui-edge-open"),
                        ScheduleEdgeKind::Close => tr(self.lang, "schedule-gui-edge-close"),
                    };
                    let time = liquid_i18n::transition_time(locale(self.lang), edge);
                    preview = preview.child(
                        div()
                            .id(("schedule-preview-edge", index))
                            .border_t_1()
                            .border_color(color(BORDER))
                            .py_3()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(liquid_i18n::format(
                                locale(self.lang),
                                "schedule-gui-preview-edge",
                                &[("kind", Arg::Text(&edge_label)), ("time", Arg::Text(&time))],
                            )),
                    );
                }
                preview = preview.child(note(
                    liquid_i18n::format(
                        locale(self.lang),
                        "schedule-gui-omitted",
                        &[("count", Arg::Number(value.omitted_windows))],
                    ),
                    TEXT_SECONDARY,
                ));
            } else {
                preview = preview.child(note(
                    tr(self.lang, "schedule-gui-preview-pending"),
                    TEXT_SECONDARY,
                ));
            }
            preview = preview
                .child(note(
                    tr(self.lang, "schedule-gui-activation-requirements"),
                    TEXT_SECONDARY,
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            Button::new("schedule-preview-enable")
                                .primary()
                                .label(tr(self.lang, "schedule-gui-enable"))
                                .disabled(!can_enable)
                                .on_click(cx.listener(|this, _, _, cx| this.enable(cx))),
                        )
                        .child(
                            Button::new("schedule-preview-read")
                                .ghost()
                                .label(tr(self.lang, "schedule-gui-refresh-state"))
                                .disabled(!self.model.can_read())
                                .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                        )
                        .child(
                            Button::new("schedule-preview-refresh")
                                .label(tr(self.lang, "schedule-gui-refresh-preview"))
                                .disabled(unavailable)
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.preview(window, cx)),
                                ),
                        ),
                );
            return shell.child(preview).into_any_element();
        }
        let day_names = [
            tr(self.lang, "schedule-day-mon"),
            tr(self.lang, "schedule-day-tue"),
            tr(self.lang, "schedule-day-wed"),
            tr(self.lang, "schedule-day-thu"),
            tr(self.lang, "schedule-day-fri"),
            tr(self.lang, "schedule-day-sat"),
            tr(self.lang, "schedule-day-sun"),
        ];
        let mut days = div()
            .id("schedule-days")
            .track_focus(&self.days_focus)
            .role(Role::Group)
            .aria_label(tr(self.lang, "schedule-gui-start-days"))
            .flex()
            .flex_wrap()
            .gap_2();
        for (index, name) in day_names.into_iter().enumerate() {
            let selected = self.model.draft.days & (1 << index) != 0;
            let accessible = liquid_i18n::format(
                locale(self.lang),
                if selected {
                    "schedule-gui-day-selected"
                } else {
                    "schedule-gui-day-unselected"
                },
                &[("day", Arg::Text(&name))],
            );
            days = days.child(
                Button::new(("schedule-day", index))
                    .h(px(36.))
                    .px_3()
                    .cursor_pointer()
                    .map(|button| choice(button, selected))
                    .when(selected, |b| b.icon(Glyph::Check))
                    .when(!selected, |b| b.bg(color(RAISED)))
                    .label(name)
                    .accessibility_label(accessible)
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let mut draft = this.model.draft.clone();
                        draft.days ^= 1 << index;
                        this.model.edit(draft);
                        cx.notify();
                    })),
            );
        }
        let mut feedback = div()
            .id("schedule-feedback")
            .flex()
            .flex_col()
            .gap_2()
            .child(self.status());
        if unknown {
            feedback = feedback
                .child(note(
                    tr(self.lang, "schedule-gui-unknown-help"),
                    WARNING_TEXT,
                ))
                .child(
                    Button::new("schedule-discard-tracking")
                        .ghost()
                        .label(tr(self.lang, "schedule-gui-discard-tracking"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.discard_tracking();
                            cx.notify();
                        })),
                );
        }
        let actions = div()
            .id("schedule-actions")
            .track_focus(&self.actions_focus)
            .flex()
            .flex_wrap()
            .gap_2()
            .child(
                Button::new("schedule-preview-request")
                    .icon(Glyph::Calendar)
                    .h(px(34.))
                    .label(tr(self.lang, "schedule-gui-preview-action"))
                    .tooltip(tr(self.lang, "schedule-gui-editor-policy"))
                    .disabled(unavailable)
                    .on_click(cx.listener(|this, _, window, cx| this.preview(window, cx))),
            )
            .child(
                Button::new("schedule-save")
                    .primary()
                    .icon(Glyph::Check)
                    .h(px(34.))
                    .label(tr(self.lang, "schedule-gui-save"))
                    .disabled(unavailable)
                    .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
            )
            .when(has_spec, |a| {
                a.child(
                    Button::new("schedule-enable")
                        .label(tr(self.lang, "schedule-gui-enable"))
                        .disabled(!can_enable)
                        .on_click(cx.listener(|this, _, _, cx| this.enable(cx))),
                )
            })
            .child(
                Button::new("schedule-read")
                    .ghost()
                    .icon(Glyph::RefreshCw)
                    .tooltip(tr(self.lang, "schedule-gui-refresh-state"))
                    .accessibility_label(tr(self.lang, "schedule-gui-refresh-state"))
                    .disabled(!self.model.can_read())
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
            )
            .when(has_spec, |a| {
                a.child(
                    Button::new("schedule-disable")
                        .label(tr(self.lang, "schedule-gui-disable"))
                        .disabled(unavailable || !has_spec)
                        .on_click(
                            cx.listener(|this, _, _, cx| this.change(ScheduleChange::Disable, cx)),
                        ),
                )
                .child(
                    Button::new("schedule-remove")
                        .ghost()
                        .text_color(color(ERROR_TEXT))
                        .icon(Glyph::Trash)
                        .label(tr(self.lang, "schedule-gui-remove"))
                        .disabled(unavailable || !has_spec)
                        .on_click(
                            cx.listener(|this, _, _, cx| this.change(ScheduleChange::Remove, cx)),
                        ),
                )
            });
        let overnight = self
            .model
            .draft
            .spec()
            .is_ok_and(|spec| spec.end_minute < spec.start_minute);
        let editor = div()
            .id("schedule-editor")
            .role(Role::Region)
            .aria_label(title.clone())
            .key_context("LiquidAutomationsEditor")
            .track_focus(&self.editor_focus)
            .track_scroll(&self.editor_scroll)
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .overflow_y_scroll()
            .px_6()
            .py_4()
            .gap_3()
            .on_action(cx.listener(|this, _: &SaveAutomation, window, cx| this.save(window, cx)))
            .on_action(
                cx.listener(|this, _: &PreviewAutomation, window, cx| this.preview(window, cx)),
            )
            .child(
                div()
                    .id("schedule-editor-heading")
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        Icon::new(Glyph::Calendar)
                            .size_5()
                            .text_color(color(PRIMARY)),
                    )
                    .role(Role::Heading)
                    .aria_label(title.clone())
                    .aria_level(2)
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(self.summary())
            .child(feedback)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .p_5()
                    .gap_4()
                    .rounded(px(14.))
                    .bg(color(PANEL))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr(self.lang, "schedule-gui-start-days")),
                    )
                    .child(days)
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_3()
                            .child(self.field(
                                0,
                                "schedule-start",
                                tr(self.lang, "schedule-gui-start-label"),
                                "09:00",
                            ))
                            .child(self.field(
                                1,
                                "schedule-end",
                                tr(self.lang, "schedule-gui-end-label"),
                                "18:00",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(self.field(
                                2,
                                "schedule-zone",
                                tr(self.lang, "schedule-gui-zone-label"),
                                "America/Mexico_City",
                            ))
                            .when(overnight, |this| {
                                this.child(note(
                                    tr(self.lang, "schedule-gui-overnight"),
                                    TEXT_SECONDARY,
                                ))
                            }),
                    )
                    .child(
                        div()
                            .pt_4()
                            .border_t_1()
                            .border_color(color(BORDER))
                            .child(actions),
                    ),
            )
            .child(note(
                tr(self.lang, "schedule-gui-operation-scope"),
                TEXT_SECONDARY,
            ));
        shell.child(editor).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{failure_text, pending_failure_text};
    use crate::locale::Language;
    use liquid_protocol::controls::{ControlFailure, ControlPhase};

    #[test]
    fn long_localized_pending_error_stays_actionable_and_raw_diagnostic_is_bounded() {
        let code = "x".repeat(180);
        let failure = ControlFailure::from_problem(
            liquid_protocol::Problem::new(&code, "diagnostic", "action"),
            true,
        );
        let details = failure_text(&failure, Language::En);
        assert!(details.len() > liquid_i18n::MAX_ARGUMENT_BYTES);
        let value = pending_failure_text(&failure, ControlPhase::Indeterminate, Language::En);
        assert!(value.contains("Technical error"));
        assert!(value.contains(&code));
        assert!(!value.contains("[schedule-"));
        let raw = "秘".repeat(512);
        let failure = ControlFailure::local(raw.clone(), true);
        let value = failure_text(&failure, Language::En);
        assert!(value.contains("possibly abbreviated"));
        assert!(!value.contains("[schedule-"));
        assert_eq!(failure.message, raw);
    }
}
