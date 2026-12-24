//! A marked list is independent of the catalog cursor, filter and live job revisions.
use super::*;
use liquid_protocol::selection::{JobSelection, SelectionAction, SelectionReport};

const ACTIONS: [SelectionAction; 4] = [
    SelectionAction::Start,
    SelectionAction::Pause,
    SelectionAction::Resume,
    SelectionAction::Cancel,
];

#[derive(Default)]
enum Stage {
    #[default]
    Edit,
    Confirm(Uuid),
    Sent {
        id: Uuid,
        sequence: u64,
        at: Instant,
        receipt: Receipt,
    },
}
enum Receipt {
    Waiting,
    Unconfirmed,
    Received(Result<SelectionReport, ControlFailure>),
}
#[derive(Default)]
pub(super) struct Screen {
    pub(super) open: bool,
    marks: JobSelection,
    index: usize,
    stage: Stage,
    error: Option<ControlFailure>,
    available: bool,
    scroll: u16,
    page_height: u16,
}
impl Screen {
    pub(super) fn count(&self) -> usize {
        self.marks.targets().len()
    }
    pub(super) fn captured_revision(&self, id: Uuid) -> Option<u64> {
        self.marks
            .targets()
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.revision)
    }
    pub(super) fn marked_name(&self, id: Uuid, name: String) -> String {
        if self.marks.contains(id) {
            format!("[x] {name}")
        } else {
            name
        }
    }
    pub(super) fn toggle(&mut self, id: Uuid, revision: u64) {
        if !matches!(self.stage, Stage::Edit) {
            self.open = true;
            return;
        }
        self.error = self
            .marks
            .toggle(id, revision)
            .err()
            .map(|p| ControlFailure::from_problem(p, false));
        if self.error.is_some() {
            self.open = true;
            self.scroll = 0;
        }
    }
    pub(super) fn observe(&mut self, view: &ClientView) {
        self.available = view.snapshot_current() && !view.snapshot.catalog.recovering;
        if let Stage::Sent {
            id,
            sequence,
            at,
            receipt,
        } = &mut self.stage
            && !matches!(receipt, Receipt::Received(_))
        {
            if let Some(out) = &view.last_selection
                && out.sequence == *sequence
                && out.request_id == *id
                && out.action == ACTIONS[self.index]
                && out.targets == self.marks.targets()
            {
                // ClientView retains only a structurally verified receipt; the list, not
                // the observed snapshot or a command counter, identifies this operation.
                *receipt = Receipt::Received(out.result.clone());
                self.scroll = 0;
            } else if matches!(receipt, Receipt::Waiting)
                && (!view.connected || at.elapsed() >= Duration::from_secs(30))
            {
                *receipt = Receipt::Unconfirmed;
                self.scroll = 0;
            }
        }
    }
    pub(super) fn failed_send(&mut self, detail: String) {
        // Local queue did not accept this command. A fresh confirmation is required.
        self.stage = Stage::Edit;
        self.error = Some(ControlFailure::local(detail, false));
        self.scroll = 0;
    }
    pub(super) fn handle(&mut self, key: KeyEvent, issued: u64) -> Option<Command> {
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return None;
        }
        match key.code {
            KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(self.page_height.max(1)),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(self.page_height.max(1)),
            KeyCode::Home => self.scroll = 0,
            KeyCode::End => self.scroll = u16::MAX,
            _ if key.kind != KeyEventKind::Press => {}
            KeyCode::Esc if matches!(self.stage, Stage::Confirm(_)) => {
                self.stage = Stage::Edit;
                self.scroll = 0;
            }
            KeyCode::Esc => self.open = false,
            KeyCode::Left | KeyCode::Right if matches!(self.stage, Stage::Edit) => {
                self.index = (self.index
                    + if key.code == KeyCode::Left {
                        ACTIONS.len() - 1
                    } else {
                        1
                    })
                    % ACTIONS.len();
                self.scroll = 0;
            }
            KeyCode::Char('x' | 'X')
                if matches!(
                    self.stage,
                    Stage::Edit
                        | Stage::Sent {
                            receipt: Receipt::Unconfirmed | Receipt::Received(_),
                            ..
                        }
                ) =>
            {
                self.marks.clear();
                self.stage = Stage::Edit;
                self.error = None;
                self.scroll = 0;
            }
            KeyCode::Enter
                if matches!(self.stage, Stage::Edit) && !self.marks.targets().is_empty() =>
            {
                self.stage = Stage::Confirm(Uuid::new_v4());
                self.error = None;
                self.scroll = 0;
            }
            KeyCode::Char('y' | 'Y')
                if let Stage::Confirm(id) = self.stage
                    && self.available =>
            {
                match self.marks.command(ACTIONS[self.index], id) {
                    Ok(command) => {
                        self.stage = Stage::Sent {
                            id,
                            sequence: issued.wrapping_add(1),
                            at: Instant::now(),
                            receipt: Receipt::Waiting,
                        };
                        self.scroll = 0;
                        return Some(command);
                    }
                    Err(p) => {
                        self.failed_validation(p);
                    }
                }
            }
            _ => {}
        }
        None
    }
    fn failed_validation(&mut self, problem: liquid_protocol::Problem) {
        self.stage = Stage::Edit;
        self.error = Some(ControlFailure::from_problem(problem, false));
    }
}

impl App {
    pub(super) fn draw_selection(&mut self, frame: &mut Frame, area: Rect) {
        let screen = &self.multi;
        let locale = self.locale();
        let mut body = Vec::new();
        let (title, keys) = match &screen.stage {
            Stage::Edit => (
                "downloads-selection-review",
                "downloads-selection-tui-review-keys",
            ),
            Stage::Confirm(_) => (
                "downloads-selection-apply",
                if screen.available {
                    "downloads-selection-tui-confirm-keys"
                } else {
                    "downloads-selection-tui-pending-keys"
                },
            ),
            Stage::Sent {
                receipt: Receipt::Waiting,
                ..
            } => (
                "downloads-selection-waiting",
                "downloads-selection-tui-pending-keys",
            ),
            Stage::Sent { .. } => (
                "downloads-selection-result-title",
                "downloads-selection-tui-read-keys",
            ),
        };
        let action = ACTIONS[screen.index];
        if let Stage::Confirm(id) | Stage::Sent { id, .. } = &screen.stage {
            body.push(self.localized(&liquid_i18n::selection_operation(locale, action, *id)));
        } else {
            body.push(
                ACTIONS
                    .iter()
                    .map(|a| {
                        let name = self.localized(&liquid_i18n::selection_action(locale, *a));
                        if *a == action {
                            format!("[{name}]")
                        } else {
                            name
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("  "),
            );
        }
        body.push(self.localized(&liquid_i18n::selection_scope(
            locale,
            screen.marks.targets().len(),
        )));
        if let Some(err) = &screen.error {
            body.push(self.localized(&liquid_i18n::selection_failure(locale, err)));
        }
        let mut report = None;
        match &screen.stage {
            Stage::Sent {
                receipt: Receipt::Received(Ok(r)),
                ..
            } => report = Some(r),
            Stage::Sent {
                receipt: Receipt::Received(Err(f)),
                ..
            } => {
                if f.indeterminate {
                    body.push(self.tr("downloads-selection-unconfirmed"));
                }
                body.push(self.localized(&liquid_i18n::selection_failure(locale, f)));
            }
            Stage::Sent {
                receipt: Receipt::Unconfirmed,
                ..
            } => body.push(self.tr("downloads-selection-unconfirmed")),
            Stage::Sent { .. } => {}
            _ => {
                if screen.marks.targets().is_empty() {
                    body.push(self.tr("downloads-selection-tui-empty"));
                }
                if !screen.available {
                    body.push(self.tr("downloads-selection-tui-offline"));
                }
                if !screen.marks.targets().is_empty() {
                    body.push(self.tr("downloads-selection-notice"));
                }
            }
        }
        if let Some(report) = report {
            body.extend(
                report
                    .rows
                    .iter()
                    .map(|r| self.localized(&liquid_i18n::selection_row(locale, r))),
            );
        } else {
            body.extend(
                screen
                    .marks
                    .targets()
                    .iter()
                    .map(|t| self.localized(&liquid_i18n::selection_target(locale, t))),
            );
        }
        // Pre-wrap once per render so End reaches the final revision even after resizing.
        let keys = wrapped(&[self.tr(keys)], area.width);
        let [header, content, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(keys.len() as u16),
        ])
        .areas(area);
        let lines = wrapped(&body, content.width);
        self.multi.page_height = content.height;
        self.multi.scroll = self.multi.scroll.min(
            lines
                .len()
                .saturating_sub(usize::from(content.height))
                .min(u16::MAX as usize) as u16,
        );
        frame.render_widget(
            Paragraph::new(self.tr(title)).style(self.theme.accent),
            header,
        );
        frame.render_widget(
            Paragraph::new(lines)
                .style(self.theme.base)
                .scroll((self.multi.scroll, 0)),
            content,
        );
        frame.render_widget(Paragraph::new(keys).style(self.theme.muted), footer);
    }
}

// Wrap on word boundaries and keep each UUID in one piece at the minimum width.
// Even an unbroken diagnostic from a backend is scrollable, including wide graphemes.
pub(super) fn wrapped(input: &[String], width: u16) -> Vec<Line<'static>> {
    let width = usize::from(width.max(1));
    let mut out = Vec::new();
    for line in input.iter().flat_map(|s| s.split('\n')) {
        let mut run = String::new();
        let mut used = 0;
        // Keep significant spaces in file names, paths and aligned shortcuts.
        // Each token owns its following space, omitted only at the right edge.
        for word in line.split_inclusive(char::is_whitespace) {
            let span = Span::raw(word);
            if used != 0 && used + Span::raw(word.trim_end()).width() > width {
                out.push(Line::from(std::mem::take(&mut run)));
                used = 0;
            }
            for g in span.styled_graphemes(Style::default()) {
                let n = Span::raw(g.symbol).width();
                if used != 0 && used + n > width {
                    if g.symbol.trim().is_empty() {
                        continue;
                    }
                    out.push(Line::from(std::mem::take(&mut run)));
                    used = 0;
                }
                run.push_str(g.symbol);
                used += n;
            }
        }
        out.push(Line::from(run));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{
        Problem, Reply,
        selection::{SelectionAck, SelectionOutcome, SelectionRow},
    };

    fn press(screen: &mut Screen, key: KeyCode) -> Option<Command> {
        screen.handle(KeyEvent::new(key, KeyModifiers::NONE), 8)
    }
    #[test]
    fn unconfirmed_survives_reconnect_and_snapshot_then_accepts_only_matching_receipt() {
        let mut s = Screen::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        let first = Uuid::new_v4();
        s.toggle(first, 1);
        s.toggle(Uuid::new_v4(), 7);
        s.observe(&view);
        assert!(press(&mut s, KeyCode::Enter).is_none());
        let command = press(&mut s, KeyCode::Char('y')).unwrap();
        let Command::ControlSelection {
            request_id: id,
            action,
            ref targets,
        } = command
        else {
            panic!("selection")
        };
        assert!(press(&mut s, KeyCode::Char('x')).is_none());
        assert_eq!(s.marks.targets(), targets);
        view.connected = false;
        s.observe(&view);
        assert!(matches!(
            s.stage,
            Stage::Sent {
                receipt: Receipt::Unconfirmed,
                ..
            }
        ));
        view.connected = true;
        view.completed_commands = 90;
        let mut latest = crate::tui::tests::job("new.bin", JobState::Queued);
        latest.id = first;
        latest.revision = 8;
        view.snapshot.jobs.push(latest);
        s.observe(&view);
        for k in [KeyCode::Enter, KeyCode::Char('y')] {
            assert!(press(&mut s, k).is_none());
        }
        assert!(matches!(
            s.stage,
            Stage::Sent {
                receipt: Receipt::Unconfirmed,
                ..
            }
        ));
        let report = SelectionReport {
            request_id: id,
            action,
            rows: vec![
                SelectionRow {
                    target: targets[0],
                    result: Ok(SelectionAck {
                        state: JobState::Queued,
                        revision: 2,
                    }),
                },
                SelectionRow {
                    target: targets[1],
                    result: Err(Problem::new(
                        "revision_conflict",
                        "Updated earlier",
                        "Inspect this UUID",
                    )),
                },
            ],
        };
        let exact =
            SelectionOutcome::from_reply(&command, 9, &Ok(Reply::Selection(report.clone())))
                .unwrap();
        for field in 0..4 {
            let mut altered = exact.clone();
            match field {
                0 => altered.request_id = Uuid::new_v4(),
                1 => altered.sequence += 1,
                2 => altered.action = SelectionAction::Cancel,
                _ => altered.targets[0].revision += 1,
            }
            view.last_selection = Some(altered);
            s.observe(&view);
            assert!(matches!(
                s.stage,
                Stage::Sent {
                    receipt: Receipt::Unconfirmed,
                    ..
                }
            ));
        }
        view.last_selection = Some(exact);
        s.observe(&view);
        assert!(matches!(&s.stage,Stage::Sent{receipt:Receipt::Received(Ok(r)),..} if *r==report));
        assert!(press(&mut s, KeyCode::Char('y')).is_none());
        assert!(press(&mut s, KeyCode::Char('x')).is_none());
        assert!(s.marks.targets().is_empty());
    }

    #[test]
    fn confirmation_requires_current_snapshot_and_local_rejection_requires_new_review() {
        let mut s = Screen::default();
        s.toggle(Uuid::new_v4(), 1);
        assert!(press(&mut s, KeyCode::Enter).is_none());
        let Stage::Confirm(original) = s.stage else {
            panic!("review")
        };
        for view in [
            ClientView::default(),
            ClientView {
                connected: true,
                snapshot_error: Some("stale".into()),
                ..Default::default()
            },
            {
                let mut v = ClientView {
                    connected: true,
                    ..Default::default()
                };
                v.snapshot.catalog.recovering = true;
                v
            },
        ] {
            s.observe(&view);
            assert!(press(&mut s, KeyCode::Char('y')).is_none());
            assert!(matches!(s.stage,Stage::Confirm(id) if id==original));
        }
        s.observe(&ClientView {
            connected: true,
            ..Default::default()
        });
        assert!(press(&mut s, KeyCode::Char('y')).is_some());
        s.failed_send("worker queue full".into());
        assert!(press(&mut s, KeyCode::Char('y')).is_none());
        assert_eq!(s.marks.targets().len(), 1);
        press(&mut s, KeyCode::Enter);
        assert!(matches!(s.stage,Stage::Confirm(id) if id!=original));
        press(&mut s, KeyCode::Esc);
        assert!(matches!(s.stage, Stage::Edit));
    }
}
