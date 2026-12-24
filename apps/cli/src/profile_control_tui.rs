//! Profile transfer control; it never owns download bytes or changes job state locally.
use crate::{
    Language,
    downloads::{locale, tr},
};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use liquid_i18n::Arg;
use liquid_protocol::{
    Command, ProfileControl, ProfileControlPhase, Uuid,
    client::ClientView,
    controls::{ControlFailure, ControlPhase, PendingProfileControl},
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, Paragraph, Wrap},
};

pub fn summary(control: &ProfileControl, language: Language) -> Vec<String> {
    let locale = locale(language);
    let fmt = |id, args: &[(&'static str, Arg<'_>)]| liquid_i18n::format(locale, id, args);
    let mut lines = vec![
        fmt(
            "pc-term-status",
            &[
                (
                    "phase",
                    Arg::Message(&liquid_i18n::profile_phase(locale, control.phase)),
                ),
                ("revision", Arg::Text(&control.revision.to_string())),
                ("epoch", Arg::Text(&control.epoch.to_string())),
            ],
        ),
        fmt(
            "pc-term-cohort",
            &[
                ("total", Arg::Number(control.cohort_total)),
                ("pending", Arg::Number(control.pending)),
                ("paused", Arg::Number(control.paused)),
            ],
        ),
        fmt(
            "pc-term-settled",
            &[
                ("continued", Arg::Number(control.continued)),
                ("skipped", Arg::Number(control.skipped)),
            ],
        ),
    ];
    if let (Some(id), Some(action)) = (control.request_id, control.action) {
        lines.push(fmt(
            "pc-term-intent",
            &[
                (
                    "action",
                    Arg::Message(&liquid_i18n::profile_action(locale, action)),
                ),
                ("id", Arg::Text(&id.to_string())),
            ],
        ));
    }
    lines
}

enum Notice {
    Key(&'static str),
    Phase(ProfileControlPhase),
    Failure(ControlFailure),
}
impl Notice {
    fn render(&self, language: Language) -> String {
        match self {
            Self::Key(key) => tr(language, key),
            Self::Phase(phase) => liquid_i18n::profile_phase(locale(language), *phase),
            Self::Failure(failure) => liquid_i18n::profile_failure(locale(language), failure),
        }
    }
}
fn terminal_text(value: &str, ascii: bool) -> String {
    value
        .chars()
        .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
        .map(|c| crate::tui::terminal_char(c, ascii))
        .collect()
}

#[derive(Default)]
pub struct Screen {
    pub open: bool,
    focus: usize,
    scroll: u16,
    current: Option<ProfileControl>,
    current_available: bool,
    pending: Option<PendingProfileControl>,
    refresh_after: Option<u64>,
    read_failure: Option<ControlFailure>,
    observation_failure: Option<ControlFailure>,
    message: Option<Notice>,
    schedule_blocked: bool,
    keep_paused: bool,
}

impl Screen {
    pub fn enter(&mut self) {
        self.open = true;
        self.focus = 2;
        self.scroll = 0;
    }

    pub fn pending(&self) -> bool {
        self.pending.is_some() || self.refresh_after.is_some()
    }

    fn install(&mut self, control: &ProfileControl) {
        if control.validate().is_ok()
            && self.current.as_ref().is_none_or(|old| {
                old.revision < control.revision || control.validate_progress_from(old).is_ok()
            })
        {
            self.current = Some(control.clone());
        }
    }

    pub fn observe(&mut self, view: &ClientView) {
        self.schedule_blocked = view.snapshot_current()
            && view.schedule_error.is_none()
            && view
                .schedule
                .as_ref()
                .is_some_and(crate::schedule::admission_blocked);
        self.observation_failure
            .clone_from(&view.profile_control_error);
        if let Some(control) = &view.profile_control {
            self.install(control);
        }
        if let (Some(after), Some(read)) = (self.refresh_after, &view.last_profile_control_read)
            && read.completed_command == after.wrapping_add(1)
        {
            self.refresh_after = None;
            match &read.result {
                Ok(control) => {
                    self.read_failure = None;
                    self.install(control);
                    if self.pending.is_none() {
                        self.message = Some(Notice::Key("pc-term-refreshed"));
                    }
                }
                Err(error) => self.read_failure = Some(error.clone()),
            }
        }
        if let Some(mut pending) = self.pending.take() {
            pending.reconcile(view);
            if let Some(control) = pending.record() {
                self.install(control);
            }
            if pending.is_finished() {
                self.message = Some(
                    pending
                        .failure()
                        .cloned()
                        .map_or(Notice::Key("pc-term-confirmed"), Notice::Failure),
                );
            } else {
                self.message = Some(Notice::Key(match pending.phase() {
                    ControlPhase::Indeterminate => "pc-term-indeterminate",
                    ControlPhase::AwaitingBarrier => "pc-term-await-barrier",
                    _ => "pc-term-await-receipt",
                }));
                self.pending = Some(pending);
            }
        }
        // Last-known data remains visible after worker replacement. Only the current
        // worker's validated observation may supply a new CAS precondition.
        self.current_available = view.snapshot_current()
            && view.profile_control_error.is_none()
            && self.read_failure.is_none()
            && view.profile_control.as_ref().is_some_and(|policy| {
                policy.validate().is_ok() && self.current.as_ref() == Some(policy)
            });
        self.keep_paused = self.current_available
            && view.schedule_error.is_none()
            && view
                .schedule
                .as_ref()
                .zip(self.current.as_ref())
                .is_some_and(|(schedule, policy)| schedule.owns_profile_pause(policy));
        if self.focus >= self.action_count() {
            self.focus = 2;
        }
    }

    pub fn failed_send(&mut self, message: String, mutation: bool) {
        // ClientWorker rejected the command before accepting it into its channel.
        if mutation {
            self.pending = None;
        }
        self.refresh_after = None;
        let failure = ControlFailure::local(message, false);
        if mutation {
            self.message = Some(Notice::Failure(failure));
        } else {
            self.read_failure = Some(failure);
            self.current_available = false;
        }
    }

    pub fn handle(&mut self, key: KeyEvent, after: u64) -> Option<Command> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        match key.code {
            KeyCode::Esc | KeyCode::F(6) => self.open = false,
            KeyCode::Tab | KeyCode::Down => self.focus = (self.focus + 1) % self.action_count(),
            KeyCode::BackTab | KeyCode::Up => {
                self.focus = (self.focus + self.action_count() - 1) % self.action_count()
            }
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(3),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(3),
            KeyCode::F(5) => return self.refresh(after),
            KeyCode::Enter if self.focus == 2 => return self.refresh(after),
            KeyCode::Enter if self.focus == 3 && self.action_count() == 4 => {
                self.pending = None;
                self.focus = 2;
                self.message = Some(Notice::Key("pc-term-discarded"));
            }
            KeyCode::Enter if self.focus < 2 => {
                if self.pending() || !self.current_available {
                    self.message = Some(Notice::Key("pc-term-refresh-first"));
                    self.scroll = 0;
                    return None;
                }
                let current = self.current.as_ref()?;
                if self.focus == 1 && current.pending > 0 {
                    self.message = Some(Notice::Key("pc-term-wait-barrier"));
                    return None;
                }
                if (self.focus == 0 && current.admission_paused && !self.keep_paused)
                    || (self.focus == 1 && current.phase != ProfileControlPhase::Paused)
                {
                    self.message = Some(Notice::Phase(current.phase));
                    return None;
                }
                let request_id = Uuid::new_v4();
                let expected_revision = current.revision;
                let command = if self.focus == 0 {
                    Command::PauseProfile {
                        request_id,
                        expected_revision,
                    }
                } else {
                    Command::ContinueProfile {
                        request_id,
                        expected_revision,
                    }
                };
                self.pending = PendingProfileControl::new(&command, after);
                self.message = Some(Notice::Key("pc-term-wait-ack"));
                self.scroll = 0;
                return Some(command);
            }
            _ => {}
        }
        None
    }

    fn action_count(&self) -> usize {
        if self
            .pending
            .as_ref()
            .is_some_and(PendingProfileControl::is_indeterminate)
        {
            4
        } else {
            3
        }
    }

    fn refresh(&mut self, after: u64) -> Option<Command> {
        if self.refresh_after.is_some() {
            return None;
        }
        self.refresh_after = Some(after);
        Some(Command::GetProfileControl)
    }

    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        language: Language,
        ascii: bool,
        base: Style,
        accent: Style,
    ) {
        let t = |id| terminal_text(&tr(language, id), ascii);
        let [header, info, actions, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(self.action_count() as u16),
            Constraint::Length(2),
        ])
        .areas(area);
        frame.render_widget(Block::default().style(base), area);
        frame.render_widget(Paragraph::new(t("pc-term-title")).style(accent), header);
        let mut lines: Vec<Line<'_>> = self.current.as_ref().map_or_else(
            || vec![Line::from(t("pc-term-unavailable"))],
            |control| {
                summary(control, language)
                    .into_iter()
                    .map(|value| Line::from(terminal_text(&value, ascii)))
                    .collect()
            },
        );
        if self.keep_paused {
            lines.insert(0, Line::from(t("pc-term-keep-paused-scope")));
        }
        if self.schedule_blocked {
            lines.insert(0, Line::from(t("pc-term-schedule-review")));
        }
        if !self.current_available {
            lines.push(Line::from(t("pc-term-stale")));
        }
        if let Some(message) = &self.message {
            lines.extend(
                terminal_text(&message.render(language), ascii)
                    .lines()
                    .map(|line| Line::from(line.to_owned())),
            );
        }
        let notice_failure = match &self.message {
            Some(Notice::Failure(f)) => Some(f),
            _ => None,
        };
        let mut shown = Vec::with_capacity(4);
        shown.extend(notice_failure);
        for failure in [
            self.read_failure.as_ref(),
            self.pending
                .as_ref()
                .and_then(PendingProfileControl::failure),
            self.observation_failure.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            if shown.contains(&failure) {
                continue;
            }
            shown.push(failure);
            lines.extend(
                terminal_text(
                    &liquid_i18n::profile_failure(locale(language), failure),
                    ascii,
                )
                .lines()
                .map(|line| Line::from(line.to_owned())),
            );
        }
        lines.push(Line::from(t("pc-term-held")));
        lines.push(Line::from(t("pc-term-may-skip")));
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .scroll((self.scroll, 0)),
            info,
        );
        let labels = [
            t(if self.keep_paused {
                "pc-term-keep-paused"
            } else {
                "pc-term-pause"
            }),
            t("pc-term-continue"),
            t("pc-term-refresh"),
            t("pc-term-discard"),
        ];
        let rows = labels
            .into_iter()
            .take(self.action_count())
            .enumerate()
            .map(|(index, label)| {
                Line::styled(
                    format!("{} {label}", if self.focus == index { ">" } else { " " }),
                    if self.focus == index {
                        accent.add_modifier(Modifier::BOLD)
                    } else {
                        base
                    },
                )
            })
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(rows), actions);
        frame.render_widget(Paragraph::new(t("pc-term-footer")), footer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;
    use liquid_protocol::ProfileControlAction;
    use ratatui::{Terminal, backend::TestBackend};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn view(control: ProfileControl) -> ClientView {
        ClientView {
            connected: true,
            profile_control: Some(control.clone()),
            snapshot: liquid_protocol::Snapshot {
                profile_control: control,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    fn pausing(request_id: Uuid) -> ProfileControl {
        ProfileControl {
            revision: 3,
            epoch: 2,
            admission_paused: true,
            phase: ProfileControlPhase::Pausing,
            cohort_total: 2,
            pending: 2,
            request_id: Some(request_id),
            action: Some(ProfileControlAction::Pause),
            ..Default::default()
        }
    }

    #[test]
    fn profile_actions_use_their_own_revision_and_keep_one_intention_across_close() {
        let mut screen = Screen::default();
        screen.observe(&view(ProfileControl::default()));
        screen.enter();
        assert!(screen.handle(key(KeyCode::Tab), u64::MAX).is_none());
        let command = screen.handle(key(KeyCode::Enter), u64::MAX).unwrap();
        let Command::PauseProfile {
            request_id,
            expected_revision,
        } = command
        else {
            panic!("pause profile")
        };
        assert!(!request_id.is_nil());
        assert_eq!(expected_revision, 0);
        assert!(screen.pending());
        assert!(screen.handle(key(KeyCode::Enter), 0).is_none());
        screen.handle(key(KeyCode::Esc), 0);
        assert!(!screen.open);
        assert!(
            screen.pending(),
            "Closing the panel never discards the shared operation guard"
        );
        screen.enter();
        assert!(screen.pending());
    }

    #[test]
    fn snapshots_do_not_acknowledge_an_unaccepted_profile_command() {
        let mut screen = Screen::default();
        screen.observe(&view(ProfileControl::default()));
        screen.enter();
        screen.handle(key(KeyCode::Tab), 8);
        let Command::PauseProfile { request_id, .. } =
            screen.handle(key(KeyCode::Enter), 8).unwrap()
        else {
            panic!("pause")
        };
        let mut current = pausing(request_id);
        current.revision = 1;
        current.epoch = 1;
        current.pending = 0;
        current.paused = 2;
        current.phase = ProfileControlPhase::Paused;
        screen.observe(&view(current));
        assert!(
            screen.pending(),
            "Only an exact typed ACK or explicit scoped read can confirm this operation"
        );
        screen.handle(key(KeyCode::F(5)), 9);
        screen.failed_send("Read queue full".into(), false);
        assert!(
            screen.pending(),
            "A rejected refresh cannot discard the earlier mutation guard"
        );
    }

    #[test]
    fn continue_waits_for_barriers_and_stale_observations_disable_mutation() {
        let mut screen = Screen::default();
        let mut observed = view(pausing(Uuid::new_v4()));
        screen.observe(&observed);
        screen.enter();
        screen.focus = 1;
        assert!(screen.handle(key(KeyCode::Enter), 0).is_none());
        assert!(
            screen
                .message
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("barriers")
        );
        observed.snapshot_error = Some("offline observation".into());
        screen.observe(&observed);
        screen.focus = 0;
        assert!(screen.handle(key(KeyCode::Enter), 0).is_none());
        assert!(!screen.pending());
        assert!(
            screen.current.is_some(),
            "The last valid observation stays visible"
        );
    }

    #[test]
    fn profile_panel_keeps_all_actions_visible_at_reduced_terminal_size() {
        for (width, height) in [(40, 14), (120, 30)] {
            let mut screen = Screen::default();
            screen.observe(&view(pausing(Uuid::new_v4())));
            screen.enter();
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| {
                    let area = frame.area();
                    screen.draw(
                        frame,
                        area,
                        Language::En,
                        true,
                        Style::default(),
                        Style::default(),
                    );
                })
                .unwrap();
            let text = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            for expected in [
                "Profile control",
                "Pausing",
                "Pause profile transfers",
                "Continue cohort and admission",
                "Refresh / reconcile",
                "Esc Back",
            ] {
                assert!(text.contains(expected), "{width}x{height}: {expected}");
            }
            assert!(
                !text.contains("Profile paused"),
                "Pending barriers cannot be displayed as paused"
            );
            assert!(text.is_ascii());
        }
    }
    #[test]
    fn lost_receipt_and_failed_refresh_retranslate_without_replacing_the_intention() {
        use liquid_protocol::{
            Problem, Reply, client::ProfileControlReadOutcome, controls::ProfileControlOutcome,
        };
        let mut screen = Screen::default();
        let mut observed = view(ProfileControl::default());
        screen.observe(&observed);
        screen.enter();
        screen.handle(key(KeyCode::Tab), 8);
        let command = screen.handle(key(KeyCode::Enter), 8).unwrap();
        let failure = Problem::new("profile_control_indeterminate", "body-α", "last-acción");
        observed.last_profile_control =
            ProfileControlOutcome::from_reply(&command, 9, Ok(Reply::Error(failure.clone())));
        screen.observe(&observed);
        let intent = screen.pending.as_ref().unwrap().intent().clone();
        assert!(matches!(
            screen.handle(key(KeyCode::F(5)), 9),
            Some(Command::GetProfileControl)
        ));
        observed.last_profile_control_read = Some(ProfileControlReadOutcome {
            completed_command: 10,
            result: Err(ControlFailure::transport("pipe-read-marker")),
        });
        screen.observe(&observed);
        for (language, ascii) in [
            (Language::En, false),
            (Language::Es, true),
            (Language::Es, false),
        ] {
            let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
            terminal
                .draw(|frame| {
                    screen.draw(
                        frame,
                        frame.area(),
                        language,
                        ascii,
                        Style::default(),
                        Style::default(),
                    )
                })
                .unwrap();
            let output: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(
                output.contains("profile_control_indeterminate")
                    && output.contains("pipe-read-marker"),
                "{output}"
            );
            assert!(output.contains(if language == Language::Es {
                "Control del perfil"
            } else {
                "Profile control"
            }));
            assert!(output.contains(if ascii { "last-acci?n" } else { "last-acción" }));
            assert!(!output.chars().any(|c| matches!(c, '\u{2066}'..='\u{2069}')));
            if ascii {
                assert!(output.is_ascii());
            }
            let pending = screen.pending.as_ref().unwrap();
            assert_eq!(pending.intent(), &intent);
            assert_eq!(pending.failure().unwrap().problem.as_ref(), Some(&failure));
            assert!(pending.is_indeterminate());
        }
    }
    #[test]
    fn stale_or_missing_worker_observation_and_failed_refresh_never_authorize_a_mutation() {
        use liquid_protocol::client::ProfileControlReadOutcome;
        let mut s = Screen::default();
        let policy = ProfileControl::default();
        let mut v = view(policy.clone());
        s.enter();
        s.observe(&v);
        assert!(s.current_available);
        v.profile_control = None;
        s.observe(&v);
        s.focus = 0;
        assert_eq!(s.current.as_ref(), Some(&policy));
        assert!(s.handle(key(KeyCode::Enter), 2).is_none());
        v.profile_control = Some(policy.clone());
        s.observe(&v);
        assert!(s.current_available);
        let read = |seq, result| {
            Some(ProfileControlReadOutcome {
                completed_command: seq,
                result,
            })
        };
        s.handle(key(KeyCode::F(5)), 2);
        v.last_profile_control_read = read(3, Err(ControlFailure::transport("read failed")));
        s.observe(&v);
        assert!(s.handle(key(KeyCode::Enter), 3).is_none());
        s.handle(key(KeyCode::F(5)), 3);
        v.last_profile_control_read = read(4, Ok(policy.clone()));
        v.snapshot_error = Some("failed list".into());
        s.observe(&v);
        assert!(s.handle(key(KeyCode::Enter), 4).is_none());
        v.snapshot_error = None;
        s.observe(&v);
        s.handle(key(KeyCode::F(5)), 4);
        s.failed_send("queue full".into(), false);
        assert!(s.handle(key(KeyCode::Enter), 4).is_none());
        s.observe(&v);
        assert!(s.handle(key(KeyCode::Enter), 4).is_none());
        s.handle(key(KeyCode::F(5)), 4);
        v.last_profile_control_read = read(5, Ok(policy));
        s.observe(&v);
        assert!(matches!(
            s.handle(key(KeyCode::Enter), 5),
            Some(Command::PauseProfile {
                expected_revision: 0,
                ..
            })
        ));
    }

    #[test]
    fn running_pausing_and_paused_emit_only_applicable_manual_actions() {
        let waiting = pausing(Uuid::new_v4());
        let paused = ProfileControl {
            phase: ProfileControlPhase::Paused,
            pending: 0,
            paused: waiting.cohort_total,
            ..waiting.clone()
        };
        for (policy, focus, allowed) in [
            (ProfileControl::default(), 1, false),
            (ProfileControl::default(), 0, true),
            (waiting.clone(), 0, false),
            (waiting, 1, false),
            (paused.clone(), 0, false),
            (paused, 1, true),
        ] {
            let mut screen = Screen::default();
            screen.enter();
            screen.observe(&view(policy.clone()));
            screen.focus = focus;
            let command = screen.handle(key(KeyCode::Enter), 0);
            match command {
                Some(Command::PauseProfile {
                    expected_revision, ..
                }) => assert!(allowed && focus == 0 && expected_revision == policy.revision),
                Some(Command::ContinueProfile {
                    expected_revision, ..
                }) => assert!(allowed && focus == 1 && expected_revision == policy.revision),
                None => assert!(!allowed),
                other => panic!("Unexpected command: {other:?}"),
            }
        }
    }
    #[test]
    fn taking_ownership_uses_fresh_matching_schedule_and_a_new_manual_nonce() {
        use liquid_protocol::{
            FoldPolicy, GapPolicy, MisfirePolicy, ScheduleAction, ScheduleEdgeKind, SchedulePause,
            ScheduleRequest, ScheduleResult, ScheduleState, ScheduleTransition, WeeklySchedule,
        };
        let id = Uuid::new_v4();
        let policy = ProfileControl {
            pending: 0,
            paused: 2,
            phase: ProfileControlPhase::Paused,
            ..pausing(id)
        };
        let schedule = ScheduleState {
            revision: 1,
            enabled: true,
            spec: Some(WeeklySchedule {
                days: 127,
                start_minute: 540,
                end_minute: 1020,
                zone: "Etc/UTC".into(),
                gap: GapPolicy::SkipWindow,
                fold: FoldPolicy::Earlier,
                misfire: MisfirePolicy::ReconcileLatest,
            }),
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            watermark: Some(ScheduleTransition {
                at_ms: 0,
                kind: ScheduleEdgeKind::Close,
                local: "17:00".into(),
                offset_seconds: 0,
            }),
            owned_pause: Some(SchedulePause {
                request_id: id,
                profile_revision: policy.revision,
                epoch: policy.epoch,
            }),
            last_request: Some(ScheduleRequest {
                request_id: Uuid::new_v4(),
                expected_revision: 0,
                intent_digest: "b".repeat(64),
                action: ScheduleAction::Enable,
            }),
            last_effect_request_id: Some(id),
            last_result: ScheduleResult::Paused,
            ..Default::default()
        };
        schedule.validate_structural().unwrap();
        let mut v = view(policy.clone());
        v.schedule = Some(schedule.clone());
        let mut s = Screen::default();
        s.enter();
        s.focus = 0;
        v.schedule_error = Some(ControlFailure::transport("failed schedule read"));
        s.observe(&v);
        assert!(s.handle(key(KeyCode::Enter), 11).is_none());
        v.schedule_error = None;
        v.profile_control = Some(pausing(id));
        s.observe(&v);
        assert!(s.handle(key(KeyCode::Enter), 11).is_none());
        v.profile_control = Some(policy.clone());
        s.observe(&v);
        assert!(s.keep_paused);
        for language in [Language::En, Language::Es] {
            let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
            term.draw(|frame| {
                s.draw(
                    frame,
                    frame.area(),
                    language,
                    false,
                    Style::default(),
                    Style::default(),
                )
            })
            .unwrap();
            let output: String = term
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(output.contains(&tr(language, "pc-term-keep-paused")));
            assert!(output.contains(&tr(language, "pc-term-keep-paused-scope")));
        }
        assert!(
            matches!(s.handle(key(KeyCode::Enter),11),Some(Command::PauseProfile{request_id,expected_revision}) if request_id!=id && expected_revision==policy.revision)
        );
    }
}
