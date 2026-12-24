//! Desktop presentation for explicit multi-job controls. Page/filter changes
//! never change the captured scope. Only the confirm button can send it.
use super::*;
use liquid_protocol::{
    Problem,
    selection::{
        JobSelection, SelectionAction, SelectionOutcome, SelectionReport, SelectionTarget,
    },
};
use std::time::Instant;

const RECEIPT_WAIT: Duration = Duration::from_secs(30);
const ROWS_PER_PAGE: usize = 3;

#[derive(Default)]
pub(super) struct MarkedJobs {
    marks: JobSelection,
    review: Option<Review>,
}

struct Review {
    action: SelectionAction,
    request: Uuid,
    targets: Vec<SelectionTarget>,
    page: usize,
    phase: Phase,
}
enum Phase {
    Draft,
    Waiting {
        sequence: u64,
        since: Instant,
    },
    Unknown {
        sequence: u64,
        error: Option<ControlFailure>,
    },
    Finished(Result<SelectionReport, ControlFailure>),
}

impl MarkedJobs {
    pub(super) fn reviewing(&self) -> bool {
        self.review.is_some()
    }
    pub(super) fn dismiss_review(&mut self) {
        if let Some(review) = &self.review {
            self.close(review.request);
        }
    }

    pub(super) fn revision(&self, id: Uuid) -> Option<u64> {
        self.marks
            .targets()
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.revision)
    }
    pub(super) fn waiting(&self) -> bool {
        matches!(
            self.review.as_ref().map(|r| &r.phase),
            Some(Phase::Waiting { .. })
        )
    }

    fn prepare(&mut self, action: SelectionAction, request: Uuid) -> Result<(), Problem> {
        if self.review.is_none()
            && let Command::ControlSelection { targets, .. } =
                self.marks.command(action, request)?
        {
            self.review = Some(Review {
                action,
                request,
                targets,
                page: 0,
                phase: Phase::Draft,
            });
        }
        Ok(())
    }

    fn command(&self, request: Uuid) -> Option<Command> {
        let r = self.review.as_ref()?;
        (matches!(r.phase, Phase::Draft) && r.request == request).then(|| {
            Command::ControlSelection {
                request_id: r.request,
                action: r.action,
                targets: r.targets.clone(),
            }
        })
    }

    fn sent(&mut self, sequence: u64) {
        if let Some(r) = &mut self.review
            && matches!(r.phase, Phase::Draft)
        {
            r.phase = Phase::Waiting {
                sequence,
                since: Instant::now(),
            };
        }
    }

    pub(super) fn observe(&mut self, outcome: Option<&SelectionOutcome>, connected: bool) -> bool {
        let Some(r) = &mut self.review else {
            return false;
        };
        let (sequence, expired, was_unknown) = match &r.phase {
            Phase::Waiting { sequence, since } => {
                (*sequence, since.elapsed() >= RECEIPT_WAIT, false)
            }
            Phase::Unknown { sequence, .. } => (*sequence, false, true),
            _ => return false,
        };
        if let Some(o) = outcome.filter(|o| {
            o.request_id == r.request
                && o.sequence == sequence
                && o.action == r.action
                && o.targets == r.targets
        }) {
            if let Err(e) = &o.result
                && e.indeterminate
            {
                if matches!(&r.phase, Phase::Unknown { error: Some(prev), .. } if prev == e) {
                    return false;
                }
                r.phase = Phase::Unknown {
                    sequence,
                    error: Some(e.clone()),
                };
            } else {
                r.phase = Phase::Finished(o.result.clone());
            }
            return true;
        }
        if !was_unknown && (!connected || expired) {
            r.phase = Phase::Unknown {
                sequence,
                error: None,
            };
            return true;
        }
        false
    }

    fn close(&mut self, request: Uuid) {
        let Some(r) = &self.review else {
            return;
        };
        if r.request != request || matches!(r.phase, Phase::Waiting { .. }) {
            return;
        }
        // Back preserves the draft marks. Closing an issued command discards
        // them: another operation must start from deliberately observed rows.
        if !matches!(r.phase, Phase::Draft) {
            self.marks.clear();
        }
        self.review = None;
    }
}

impl Downloads {
    pub(super) fn mark_row_label(&self, id: Uuid, label: String) -> String {
        if self.selection.marks.contains(id) {
            dfmt(
                self.lang,
                "downloads-selection-marked-row",
                &[("row", Arg::Message(&label))],
            )
        } else {
            label
        }
    }
    pub(super) fn toggle_mark(&mut self, id: Uuid, revision: u64, cx: &mut Context<Self>) {
        if self.selection.review.is_some() {
            return;
        }
        if let Err(error) = self.selection.marks.toggle(id, revision) {
            self.local_error = Some(ControlFailure::from_problem(error, false).into());
        }
        cx.notify();
    }

    pub(super) fn mark_button(&self, id: Uuid, revision: u64, cx: &mut Context<Self>) -> Button {
        let marked = self.selection.marks.contains(id);
        let key = if marked {
            "downloads-selection-unmark"
        } else {
            "downloads-selection-mark"
        };
        let label = dtext(self.lang, key);
        Button::new(SharedString::from(format!("mark-{id}")))
            .ghost()
            .small()
            .icon(if marked {
                Glyph::SquareCheck
            } else {
                Glyph::Square
            })
            .text_color(color(if marked { PRIMARY } else { MUTED }))
            .tooltip(label.clone())
            .accessibility_id(SharedString::from(format!("mark-{id}")))
            .accessibility_label(format!("{label} · {id}"))
            .tab_stop(false) // The list is one tab stop; Space acts on its active row.
            .toggled(marked)
            .disabled(self.selection.review.is_some())
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_mark(id, revision, cx);
            }))
    }

    pub(super) fn selection_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let locale = display_locale(self.lang);
        let scope = liquid_i18n::selection_scope(locale, self.selection.marks.targets().len());
        let mut panel = div()
            .id("marked-jobs-panel")
            .flex()
            .flex_col()
            .gap_1()
            .min_w(px(0.))
            .role(Role::Group)
            .aria_label(scope.clone());
        if self.selection.marks.targets().is_empty() {
            return panel.into_any_element();
        }
        let tr = |key| dtext(self.lang, key);
        panel = panel
            .px_3()
            .py_1()
            .border_b_1()
            .border_color(color(BORDER))
            .when(self.selection.review.is_some(), |panel| {
                panel.flex_1().h_full().min_h(px(0.))
            })
            .when(self.selection.review.is_none(), |panel| {
                panel.max_h(px(240.))
            })
            .overflow_y_scroll();
        let mut buttons = div().flex().flex_wrap().gap_2().items_center();
        let Some(r) = &self.selection.review else {
            buttons = buttons.child(scope).child(tr("downloads-selection-review"));
            for (idx, action) in [
                SelectionAction::Start,
                SelectionAction::Pause,
                SelectionAction::Resume,
                SelectionAction::Cancel,
            ]
            .into_iter()
            .enumerate()
            {
                buttons = buttons.child(
                    Button::new(SharedString::from(format!("mark-review-{idx}")))
                        .accessibility_id(SharedString::from(format!("mark-review-{idx}")))
                        .small()
                        .label(liquid_i18n::selection_action(locale, action))
                        .disabled(!self.controls_ready())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.controls_ready() {
                                return;
                            }
                            if let Err(e) = this.selection.prepare(action, Uuid::new_v4()) {
                                this.local_error =
                                    Some(ControlFailure::from_problem(e, false).into());
                            }
                            cx.notify();
                        })),
                );
            }
            return panel
                .child(
                    buttons.child(
                        Button::new("clear-marks")
                            .accessibility_id("clear-marks")
                            .small()
                            .ghost()
                            .label(tr("downloads-selection-clear"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.selection.review.is_none() {
                                    this.selection.marks.clear();
                                }
                                cx.notify();
                            })),
                    ),
                )
                .into_any_element();
        };
        let request = r.request;
        let operation = liquid_i18n::selection_operation(locale, r.action, request);
        panel = panel
            .child(accessible_note("marked-operation", operation))
            .child(accessible_note("marked-scope", scope));
        let (status, report, failure) = match &r.phase {
            Phase::Draft => ("downloads-selection-notice", None, None),
            Phase::Waiting { .. } => ("downloads-selection-waiting", None, None),
            Phase::Unknown { error, .. } => {
                ("downloads-selection-unconfirmed", None, error.as_ref())
            }
            Phase::Finished(Ok(report)) => ("downloads-selection-result-title", Some(report), None),
            Phase::Finished(Err(error)) => ("downloads-selection-result-title", None, Some(error)),
        };
        let status = tr(status);
        panel = panel.child(
            div()
                .id("marked-review-state")
                .accessibility_id("marked-review-state")
                .role(Role::Status)
                .aria_label(status.clone())
                .text_size(px(12.))
                .child(status),
        );
        if let Some(failure) = failure {
            panel = panel.child(accessible_note(
                "marked-failure",
                liquid_i18n::selection_failure(locale, failure),
            ));
        }
        for (index, t) in r
            .targets
            .iter()
            .enumerate()
            .skip(r.page * ROWS_PER_PAGE)
            .take(ROWS_PER_PAGE)
        {
            let text = match report {
                Some(report) => liquid_i18n::selection_row(locale, &report.rows[index]),
                None => liquid_i18n::selection_target(locale, t),
            };
            panel = panel.child(
                div()
                    .id(SharedString::from(format!("marked-target-{}", t.id)))
                    .role(Role::Label)
                    .aria_value(text.clone())
                    .text_size(px(12.))
                    .whitespace_normal()
                    .child(text),
            );
        }
        if r.targets.len() > ROWS_PER_PAGE {
            for (next, key, disabled) in [
                (false, "library-gui-previous", r.page == 0),
                (
                    true,
                    "library-gui-next",
                    (r.page + 1) * ROWS_PER_PAGE >= r.targets.len(),
                ),
            ] {
                buttons = buttons.child(
                    Button::new(key)
                        .ghost()
                        .small()
                        .label(tr(key))
                        .disabled(disabled)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(r) = &mut this.selection.review
                                && r.request == request
                            {
                                r.page = if next {
                                    (r.page + 1).min((r.targets.len() - 1) / ROWS_PER_PAGE)
                                } else {
                                    r.page.saturating_sub(1)
                                };
                            }
                            cx.notify();
                        })),
                );
            }
        }
        if matches!(r.phase, Phase::Draft) {
            buttons = buttons.child(
                Button::new("marked-confirm")
                    .accessibility_id("marked-confirm")
                    .primary()
                    .small()
                    .label(tr("downloads-selection-apply"))
                    .disabled(!self.controls_ready())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.controls_ready()
                            && let Some(cmd) = this.selection.command(request)
                        {
                            match this.send_command(cmd) {
                                Ok(()) => this.selection.sent(this.issued_commands),
                                Err(e) => this.local_error = Some(e.into()),
                            }
                        }
                        cx.notify();
                    })),
            );
        }
        if !matches!(r.phase, Phase::Waiting { .. }) {
            buttons = buttons.child(
                Button::new("marked-close")
                    .accessibility_id("marked-close")
                    .small()
                    .ghost()
                    .label(tr(if matches!(r.phase, Phase::Draft) {
                        "downloads-selection-back"
                    } else {
                        "downloads-selection-close"
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selection.close(request);
                        cx.notify();
                    })),
            );
        }
        panel.child(buttons).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{MarkedJobs, Phase};
    use liquid_protocol::{
        Command, JobState, Problem, Uuid,
        selection::{SelectionAction, SelectionOutcome, SelectionReport, SelectionTarget},
    };
    use liquid_protocol::{
        Reply,
        selection::{SelectionAck, SelectionRow},
    };

    #[test]
    fn staged_request_is_frozen_and_can_only_be_sent_once() {
        let mut ui = MarkedJobs::default();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let request = Uuid::new_v4();
        ui.marks.toggle(a, 4).unwrap();
        ui.marks.toggle(b, 9).unwrap();
        ui.prepare(SelectionAction::Cancel, request).unwrap();
        ui.prepare(SelectionAction::Start, Uuid::new_v4()).unwrap();
        assert!(ui.command(Uuid::new_v4()).is_none());
        let cmd = ui.command(request).unwrap();
        assert!(
            matches!(&cmd, Command::ControlSelection {action: SelectionAction::Cancel,targets,..}
            if targets == &[SelectionTarget {id:a,revision:4}, SelectionTarget{id:b,revision:9}])
        );
        ui.sent(7);
        ui.close(request);
        assert!(ui.waiting() && ui.command(request).is_none());
        let unrelated = SelectionOutcome::from_reply(&cmd, 8, &Err("foreign".into())).unwrap();
        assert!(!ui.observe(Some(&unrelated), true));
        assert!(ui.observe(None, false));
        assert!(!ui.waiting() && ui.command(request).is_none());
        let matching = SelectionOutcome::from_reply(&cmd, 7, &Err("lost receipt".into())).unwrap();
        assert!(ui.observe(Some(&matching), true));
        assert!(!ui.observe(Some(&matching), true));
        assert!(matches!(
            ui.review.as_ref().unwrap().phase,
            Phase::Unknown { error: Some(_), .. }
        ));
        ui.close(request);
        assert!(ui.review.is_none() && ui.marks.targets().is_empty());
    }

    #[test]
    fn late_exact_receipt_keeps_barrier_state_and_uncertain_row_separate() {
        let mut ui = MarkedJobs::default();
        let request = Uuid::new_v4();
        for revision in [1, 2] {
            ui.marks.toggle(Uuid::new_v4(), revision).unwrap();
        }
        ui.prepare(SelectionAction::Pause, request).unwrap();
        let cmd = ui.command(request).unwrap();
        ui.sent(10);
        assert!(ui.observe(None, false));
        let targets = ui.marks.targets();
        let report = SelectionReport {
            request_id: request,
            action: SelectionAction::Pause,
            rows: vec![
                SelectionRow {
                    target: targets[0],
                    result: Ok(SelectionAck {
                        state: JobState::Pausing,
                        revision: 2,
                    }),
                },
                SelectionRow {
                    target: targets[1],
                    result: Err(Problem::new(
                        "selection_row_uncertain",
                        "unknown",
                        "inspect",
                    )),
                },
            ],
        };
        let outcome =
            SelectionOutcome::from_reply(&cmd, 10, &Ok(Reply::Selection(report.clone()))).unwrap();
        let mut wrong_id = outcome.clone();
        wrong_id.request_id = Uuid::new_v4();
        let mut wrong_action = outcome.clone();
        wrong_action.action = SelectionAction::Start;
        let mut wrong_target = outcome.clone();
        wrong_target.targets.reverse();
        for foreign in [wrong_id, wrong_action, wrong_target] {
            assert!(!ui.observe(Some(&foreign), true));
        }
        assert!(ui.observe(Some(&outcome), true));
        assert!(
            matches!(&ui.review.as_ref().unwrap().phase,Phase::Finished(Ok(r)) if r == &report)
        );
        assert!(ui.command(request).is_none());
        ui.close(request);
        assert!(ui.marks.targets().is_empty());
    }
    #[test]
    fn leaving_review_before_confirm_preserves_marks_and_forgets_request() {
        let mut ui = MarkedJobs::default();
        let request = Uuid::new_v4();
        ui.marks.toggle(Uuid::new_v4(), 42).unwrap();
        ui.prepare(SelectionAction::Resume, request).unwrap();
        ui.close(Uuid::new_v4());
        assert!(ui.command(request).is_some());
        ui.close(request);
        assert!(ui.command(request).is_none());
        assert_eq!(ui.marks.targets()[0].revision, 42);
    }

    #[test]
    fn receipt_deadline_marks_uncertainty_without_resending_or_claiming_cancellation() {
        let mut ui = MarkedJobs::default();
        let request = Uuid::new_v4();
        ui.marks.toggle(Uuid::new_v4(), 17).unwrap();
        ui.prepare(SelectionAction::Cancel, request).unwrap();
        ui.sent(3);
        if let Phase::Waiting { since, .. } = &mut ui.review.as_mut().unwrap().phase {
            *since -= super::RECEIPT_WAIT;
        }
        assert!(ui.observe(None, true));
        assert!(!ui.observe(None, true));
        assert!(matches!(
            &ui.review.as_ref().unwrap().phase,
            Phase::Unknown { sequence: 3, .. }
        ));
        assert!(ui.command(request).is_none());
        assert_eq!(ui.marks.targets()[0].revision, 17);
    }
}
