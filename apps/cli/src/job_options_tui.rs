//! Revision-guarded application of selected fields to a stopped job.
use super::{Field, Theme, configuration};
use crate::{Language, absolute_output, safe_text};
use configuration::{PresentationError, msg, tr};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use liquid_protocol::{
    Command, Job, Snapshot, Uuid,
    client::OptionsOutcome,
    controls::ControlFailure,
    options::{JobOptionsPatch, OptionsPreview, PolicyPatch},
    queues::QueueDestination,
};
use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Paragraph, Wrap},
};
#[allow(
    clippy::large_enum_variant,
    reason = "Commands are bounded control-plane values; keep them inline without another allocation per command"
)]
pub(super) enum Action {
    None,
    Send(Command),
    Back,
    Exit,
}

#[derive(Clone, Copy)]
enum Pending {
    Preview { request_id: Uuid, after: u64 },
    Apply,
}
pub(super) struct Screen {
    refresh_after: Option<(u64, std::time::Instant)>,
    refresh_retired: bool,
    id: Uuid,
    revision: u64,
    name: String,
    fields: Vec<Field>,
    focus: usize,
    pending: Option<Pending>,
    preview: Option<(JobOptionsPatch, Box<OptionsPreview>)>,
    error: Option<PresentationError>,
    scroll: u16,
    done: bool,
}
impl Screen {
    pub fn new(job: &Job) -> Self {
        Self {
            refresh_after: None,
            refresh_retired: false,
            id: job.id,
            revision: job.revision,
            name: job.name.clone(),
            fields: vec!["keep", "keep", "keep", "keep"]
                .into_iter()
                .map(|v| configuration::field(v.into()))
                .collect(),
            focus: 0,
            pending: None,
            preview: None,
            error: None,
            scroll: 0,
            done: false,
        }
    }
    fn patch(&self) -> Result<JobOptionsPatch, ()> {
        let raw: [&str; 3] = [
            &self.fields[0].value,
            &self.fields[1].value,
            &self.fields[2].value,
        ];
        let values = configuration::parse_policy(raw.map(|v| {
            if v.trim() == "keep" {
                "inherit"
            } else {
                v.trim()
            }
        }))?;
        let policy = PolicyPatch {
            mode: (raw[0].trim() != "keep").then_some(values.mode),
            max_streams: (raw[1].trim() != "keep").then_some(values.max_streams),
            bytes_per_second: (raw[2].trim() != "keep").then_some(values.bytes_per_second),
        };
        let destination = self.fields[3].value.trim();
        let directory = match destination {
            "keep" => None,
            value if value.starts_with("inherit:") => Some(QueueDestination::Inherited {
                name: value[8..].into(),
            }),
            value => Some(QueueDestination::Explicit {
                path: absolute_output(value.into()).map_err(|_| ())?,
            }),
        };
        Ok(JobOptionsPatch { policy, directory })
    }
    pub fn reconcile(&mut self, options: Option<&OptionsOutcome>) {
        match self.pending {
            Some(Pending::Preview { request_id, after }) => {
                if let Some(value) = options
                    && value.request_id == request_id
                    && value.completed_command > after
                {
                    self.pending = None;
                    match &value.result {
                        Ok(value)
                            if value.job_id == Some(self.id)
                                && value.job_revision == Some(self.revision)
                                && value.request_id == request_id
                                && value.batch_id.is_none()
                                && value.batch_revision.is_none() =>
                        {
                            if let Ok(patch) = self.patch() {
                                self.preview = Some((patch, Box::new(value.clone())));
                                self.error = None;
                                self.scroll = 0;
                            }
                        }
                        Ok(_) => {
                            self.error = Some(PresentationError::Local(
                                "configuration-tui-preview-identity",
                            ))
                        }
                        Err(e) => self.error = Some(PresentationError::Failure(e.clone())),
                    }
                }
            }
            // The application's PendingControl owns all mutation ACKs, including
            // the exact patch and configuration stamp. This is only an editor lock.
            Some(Pending::Apply) => {}
            None => {}
        }
    }
    pub fn done(&self) -> bool {
        self.done
    }
    pub fn refresh_failed(&mut self, error: String) -> bool {
        if self.refresh_after.take().is_none() {
            return false;
        }
        self.error = Some(PresentationError::Technical(error));
        true
    }
    pub fn reconcile_inspection(
        &mut self,
        outcome: Option<&liquid_protocol::client::InspectionOutcome>,
    ) {
        let Some((after, started)) = self.refresh_after else {
            return;
        };
        if started.elapsed() >= std::time::Duration::from_secs(30) {
            self.refresh_after = None;
            self.error = Some(PresentationError::Local(
                "configuration-tui-refresh-timeout",
            ));
            return;
        }
        let Some(outcome) = outcome.filter(|outcome| {
            outcome.id == self.id && after.checked_add(1) == Some(outcome.completed_command)
        }) else {
            return;
        };
        self.refresh_after = None;
        match &outcome.result {
            Ok(liquid_protocol::inspection::InspectionRecord::Job(job))
                if job.id == self.id && job.revision >= self.revision =>
            {
                self.revision = job.revision;
                self.name = job.name.clone();
                self.preview = None;
                self.refresh_retired = false;
                self.error = None;
            }
            Ok(liquid_protocol::inspection::InspectionRecord::Retired(receipt))
                if receipt.matches(self.id, receipt.previous_revision)
                    && receipt.previous_revision >= self.revision =>
            {
                self.refresh_retired = true;
                self.error = Some(PresentationError::Local("configuration-tui-retired"));
            }
            Ok(_) => {
                self.error = Some(PresentationError::Local(
                    "configuration-tui-refresh-identity",
                ))
            }
            Err(error) => self.error = Some(PresentationError::Failure(error.clone())),
        }
    }
    pub fn owns_control(&self, id: Uuid) -> bool {
        id == self.id && matches!(self.pending, Some(Pending::Apply))
    }
    pub fn finish_control(
        &mut self,
        id: Uuid,
        error: Option<ControlFailure>,
        reconciled: bool,
        observed: Option<&Job>,
    ) {
        if !self.owns_control(id) {
            return;
        }
        self.pending = None;
        if let Some(error) = error {
            self.error = Some(PresentationError::Failure(error));
        } else if reconciled {
            if let Some(job) = observed.filter(|job| job.id == id) {
                self.revision = job.revision;
            }
            self.preview = None;
            self.error = Some(PresentationError::Local(
                "configuration-tui-acceptance-unproven",
            ));
        } else {
            self.done = true;
            self.error = None;
        }
    }
    pub fn failed_send(&mut self, error: String) {
        self.pending = None;
        self.refresh_after = None;
        self.error = Some(PresentationError::Failure(ControlFailure::local(
            error, false,
        )));
    }
    pub fn handle(&mut self, event: Event, _snapshot: &Snapshot, issued: u64) -> Action {
        let Event::Key(key) = event else {
            if let Event::Paste(value) = event
                && self.pending.is_none()
                && self.refresh_after.is_none()
                && self.preview.is_none()
                && let Some(field) = self.fields.get_mut(self.focus)
                && !field.insert(value.trim_end_matches(['\r', '\n']))
            {
                self.error = Some(PresentationError::Local("configuration-tui-input-invalid"));
            }
            return Action::None;
        };
        if key.kind == KeyEventKind::Release {
            return Action::None;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Action::Exit;
        }
        if self.pending.is_some() || self.refresh_after.is_some() {
            if key.code == KeyCode::Char('q') {
                return Action::Exit;
            }
            return Action::None;
        }
        if self.preview.is_some() {
            match key.code {
                KeyCode::Esc => {
                    self.preview = None;
                }
                KeyCode::Down | KeyCode::PageDown => self.scroll = self.scroll.saturating_add(1),
                KeyCode::Up | KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Char('a') if key.modifiers.is_empty() => {
                    if self.refresh_retired {
                        return Action::None;
                    }
                    let (patch, preview) = self.preview.as_ref().unwrap();
                    self.pending = Some(Pending::Apply);
                    return Action::Send(Command::ApplyJobOptions {
                        id: self.id,
                        expected_revision: self.revision,
                        patch: patch.clone(),
                        stamp: preview.resolved.stamp.clone(),
                    });
                }
                _ => {}
            }
            return Action::None;
        }
        match key.code {
            KeyCode::Esc => return Action::Back,
            KeyCode::Tab => self.focus = (self.focus + 1) % 6,
            KeyCode::BackTab => self.focus = (self.focus + 5) % 6,
            KeyCode::Enter if self.focus < 4 => self.focus += 1,
            KeyCode::Enter if self.focus == 5 => {
                self.refresh_after = Some((issued, std::time::Instant::now()));
                return Action::Send(Command::Inspect { id: self.id });
            }
            KeyCode::Enter => {
                if self.refresh_retired {
                    return Action::None;
                }
                let patch = match self.patch() {
                    Ok(v) => v,
                    Err(()) => {
                        self.error =
                            Some(PresentationError::Local("configuration-tui-patch-invalid"));
                        return Action::None;
                    }
                };
                let request_id = Uuid::new_v4();
                self.pending = Some(Pending::Preview {
                    request_id,
                    after: issued,
                });
                return Action::Send(Command::PreviewJobOptions {
                    request_id,
                    id: self.id,
                    expected_revision: self.revision,
                    patch,
                });
            }
            _ => {
                if let Some(field) = self.fields.get_mut(self.focus) {
                    field.key(key);
                }
            }
        }
        Action::None
    }
    pub fn help(&self, lang: Language) -> String {
        if self.preview.is_some() {
            tr(lang, "configuration-tui-a-apply-preview-esc-edit-up-down")
        } else {
            tr(
                lang,
                "configuration-tui-tab-fields-preview-revision-enter-choose-keep",
            )
        }
    }
    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        language: Language,
        theme: Theme,
        ascii: bool,
    ) {
        let clean = |v: &str| {
            safe_text(v)
                .chars()
                .filter(|c| !ascii || !matches!(c, '\u{2066}'..='\u{2069}'))
                .map(|c| crate::tui::terminal_char(c, ascii))
                .collect::<String>()
        };
        let identity = Rect::new(area.x, area.y, area.width, 2.min(area.height));
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(clean(&liquid_i18n::display_value(&self.name))),
                Line::from(clean(&msg(
                    language,
                    "configuration-tui-record-revision",
                    &[
                        ("id", liquid_i18n::Arg::Text(&self.id.to_string())),
                        (
                            "revision",
                            liquid_i18n::Arg::Text(&self.revision.to_string()),
                        ),
                    ],
                ))),
            ]),
            identity,
        );
        let body = Rect::new(
            area.x,
            identity.bottom(),
            area.width,
            area.height.saturating_sub(identity.height + 2),
        );
        if let Some((_, preview)) = &self.preview {
            let value = &preview.resolved;
            let mut lines = vec![tr(language, "configuration-tui-apply-selected-fields-only")];
            lines.extend(liquid_i18n::resolved_lines(
                crate::downloads::locale(language),
                value,
            ));
            if let Some(destination) = &preview.destination {
                lines.push(msg(
                    language,
                    "configuration-tui-preview-destination",
                    &[(
                        "destination",
                        liquid_i18n::Arg::Message(&liquid_i18n::display_value(
                            &destination.to_string_lossy(),
                        )),
                    )],
                ));
            }
            let content = lines
                .into_iter()
                .map(|v| Line::from(clean(&v)))
                .collect::<Vec<_>>();
            let max = configuration::scroll_limit(&content, body.width, body.height);
            let paragraph = Paragraph::new(content).wrap(Wrap { trim: true });
            frame.render_widget(paragraph.scroll((self.scroll.min(max), 0)), body);
        } else {
            let labels = [
                "configuration-tui-patch-mode",
                "configuration-tui-patch-streams",
                "configuration-tui-patch-rate",
                "configuration-tui-patch-directory",
                "configuration-tui-preview-fields",
                "configuration-tui-refresh-revision-keep-fields",
            ]
            .map(|key| tr(language, key));
            let labels = labels.iter().map(String::as_str).collect::<Vec<_>>();
            configuration::field_rows(
                frame,
                body,
                &self.fields,
                &labels,
                self.focus,
                (
                    theme,
                    ascii,
                    self.pending.is_some() || self.refresh_after.is_some(),
                ),
            );
        }
        let message = self.error.as_ref().map_or_else(
            || {
                tr(
                    language,
                    if self.pending.is_some() || self.refresh_after.is_some() {
                        "configuration-tui-waiting"
                    } else {
                        "configuration-tui-job-options-scope"
                    },
                )
            },
            |error| error.render(language),
        );
        frame.render_widget(
            Paragraph::new(clean(&message))
                .style(if self.error.is_some() {
                    theme.error
                } else {
                    theme.muted
                })
                .wrap(Wrap { trim: true }),
            Rect::new(
                area.x,
                body.bottom(),
                area.width,
                area.height.saturating_sub(body.bottom() - area.y),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use liquid_protocol::{
        JobState,
        options::{ConfigurationStamp, Override, PolicyOrigins, ResolvedOptions},
        queues::{OptionOrigin, QueueSelection},
    };
    use ratatui::{Terminal, backend::TestBackend};
    fn raw_error(screen: &Screen) -> Option<&str> {
        match screen.error.as_ref()? {
            PresentationError::Failure(failure) => Some(&failure.message),
            PresentationError::Technical(detail) => Some(detail),
            PresentationError::Local(_) => None,
        }
    }
    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }
    fn preview(job: &Job, request_id: Uuid) -> OptionsPreview {
        OptionsPreview {
            request_id,
            job_id: Some(job.id),
            job_revision: Some(job.revision),
            batch_id: None,
            batch_revision: None,
            destination: Some(job.destination.clone()),
            resolved: ResolvedOptions {
                policy: job.policy.clone(),
                origins: PolicyOrigins {
                    mode: OptionOrigin::GlobalRevision { revision: 3 },
                    max_streams: OptionOrigin::Profile {
                        id: Uuid::new_v4(),
                        revision: 2,
                    },
                    bytes_per_second: OptionOrigin::Explicit,
                },
                directory: job.destination.parent().map(|p| p.into()),
                directory_origin: job.placement.directory_origin,
                stamp: ConfigurationStamp {
                    global_revision: 3,
                    queue: QueueSelection {
                        queue_id: job.placement.queue_id,
                        expected_revision: 7,
                    },
                    profile: None,
                },
            },
        }
    }

    #[test]
    fn options_locales_keep_typed_failures_large_cas_exact_patch_stamp_and_technical_inspection() {
        let mut job = super::super::tests::job("Vídeos-文件.bin", JobState::Held);
        job.revision = 9_007_199_254_740_993;
        let state = Snapshot::default();
        let mut screen = Screen::new(&job);
        screen.fields[2] = configuration::field("0".into());
        screen.focus = 4;
        let Action::Send(Command::PreviewJobOptions {
            request_id,
            expected_revision,
            patch,
            ..
        }) = screen.handle(key(KeyCode::Enter), &state, 3)
        else {
            panic!("preview")
        };
        assert_eq!(expected_revision, job.revision);
        assert_eq!(patch.policy.mode, None);
        assert_eq!(patch.policy.max_streams, None);
        assert_eq!(patch.policy.bytes_per_second, Some(Override::Set(None)));
        let problem = liquid_protocol::Problem::new(
            "configuration_conflict",
            "PUBLIC_PREVIEW_MESSAGE",
            "PUBLIC_PREVIEW_ACTION",
        );
        screen.reconcile(Some(&OptionsOutcome {
            request_id: Uuid::new_v4(),
            completed_command: 4,
            result: Err(ControlFailure::from_problem(problem.clone(), false)),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&OptionsOutcome {
            request_id,
            completed_command: 4,
            result: Err(ControlFailure::from_problem(problem.clone(), false)),
        }));
        assert!(
            matches!(&screen.error, Some(PresentationError::Failure(failure)) if failure.problem.as_ref() == Some(&problem))
        );
        for (lang, ascii) in [(Language::Es, false), (Language::En, true)] {
            for (width, height) in [(40, 14), (120, 30)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        screen.draw(frame, frame.area(), lang, Theme::detect(true), ascii)
                    })
                    .unwrap();
                let rendered = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert!(rendered.contains(if lang.english() {
                    "Refresh"
                } else {
                    "Actualiza"
                }));
                assert!(!rendered.contains("configuration-tui-"));
                if ascii {
                    assert!(rendered.is_ascii());
                }
            }
        }
        let Action::Send(Command::PreviewJobOptions {
            request_id: next_request,
            patch: retry_patch,
            expected_revision,
            ..
        }) = screen.handle(key(KeyCode::Enter), &state, 4)
        else {
            panic!("explicit preview")
        };
        assert_ne!(request_id, next_request);
        assert_eq!(retry_patch, patch);
        assert_eq!(expected_revision, job.revision);
        let accepted = preview(&job, next_request);
        screen.reconcile(Some(&OptionsOutcome {
            request_id: next_request,
            completed_command: 5,
            result: Ok(accepted.clone()),
        }));
        let before_patch = serde_json::to_value(screen.patch().unwrap()).unwrap();
        for (lang, ascii) in [(Language::Es, false), (Language::En, true)] {
            for (width, height) in [(40, 14), (120, 30)] {
                for scroll in [0, 3, 10] {
                    screen.scroll = scroll;
                    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                    terminal
                        .draw(|frame| {
                            screen.draw(frame, frame.area(), lang, Theme::detect(true), ascii)
                        })
                        .unwrap();
                    let rendered = terminal
                        .backend()
                        .buffer()
                        .content
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>();
                    assert!(!rendered.contains("configuration-tui-"));
                    if ascii {
                        assert!(rendered.is_ascii());
                    }
                }
            }
            assert_eq!(
                serde_json::to_value(screen.patch().unwrap()).unwrap(),
                before_patch
            );
            assert_eq!(screen.revision, job.revision);
            assert_eq!(screen.focus, 4);
            assert_eq!(
                screen.preview.as_ref().unwrap().1.resolved.stamp,
                accepted.resolved.stamp
            );
        }
        let Action::Send(Command::ApplyJobOptions {
            id,
            expected_revision,
            patch: applied,
            stamp,
        }) = screen.handle(key(KeyCode::Char('a')), &state, 5)
        else {
            panic!("explicit apply")
        };
        assert_eq!(
            (id, expected_revision, applied, stamp),
            (job.id, job.revision, patch, accepted.resolved.stamp)
        );
        screen.finish_control(
            job.id,
            Some(ControlFailure::from_problem(problem, false)),
            false,
            None,
        );
        assert!(screen.preview.is_some());
        assert_eq!(screen.fields[2].value, "0");
        screen.handle(key(KeyCode::Esc), &state, 6);
        screen.focus = 5;
        screen.handle(key(KeyCode::Enter), &state, 6);
        screen.reconcile_inspection(Some(&liquid_protocol::client::InspectionOutcome {
            id: job.id,
            completed_command: 7,
            result: Err(ControlFailure::transport("configuration_conflict")),
        }));
        assert!(
            matches!(&screen.error, Some(PresentationError::Failure(failure)) if failure.message == "configuration_conflict" && failure.problem.is_none() && failure.indeterminate)
        );
        assert!(
            screen
                .error
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("Technical detail")
        );
        assert!(
            screen
                .error
                .as_ref()
                .unwrap()
                .render(Language::Es)
                .contains("Detalle técnico")
        );
        assert_eq!(screen.revision, job.revision);
        assert_eq!(screen.fields[2].value, "0");
    }
    #[test]
    fn job_patch_omission_preserves_applied_values_and_reset_is_not_unlimited() {
        let job = super::super::tests::job("asset.bin", JobState::Held);
        let mut screen = Screen::new(&job);
        assert_eq!(screen.patch().unwrap(), JobOptionsPatch::default());
        screen.fields[0] = configuration::field("inherit".into());
        screen.fields[2] = configuration::field("0".into());
        let patch = screen.patch().unwrap();
        assert_eq!(patch.policy.mode, Some(Override::Inherit));
        assert_eq!(patch.policy.max_streams, None);
        assert_eq!(patch.policy.bytes_per_second, Some(Override::Set(None)));
        assert!(patch.directory.is_none());
    }
    #[test]
    fn job_preview_and_apply_match_request_revision_and_sequence_and_preserve_conflict() {
        let job = super::super::tests::job("asset.bin", JobState::Held);
        let state = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            jobs: vec![job.clone()],
            ..Snapshot::default()
        };
        let mut screen = Screen::new(&job);
        screen.fields[2] = configuration::field("0".into());
        screen.focus = 4;
        let Action::Send(Command::PreviewJobOptions {
            request_id,
            id,
            expected_revision,
            patch,
        }) = screen.handle(key(KeyCode::Enter), &state, 6)
        else {
            panic!("preview")
        };
        assert_eq!((id, expected_revision), (job.id, job.revision));
        assert!(patch.policy.mode.is_none());
        let value = preview(&job, request_id);
        screen.reconcile(Some(&OptionsOutcome {
            completed_command: 7,
            request_id: Uuid::new_v4(),
            result: Ok(value.clone()),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&OptionsOutcome {
            completed_command: 6,
            request_id,
            result: Ok(value.clone()),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&OptionsOutcome {
            completed_command: 7,
            request_id,
            result: Ok(value.clone()),
        }));
        assert!(screen.preview.is_some());
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &state, 7),
            Action::None
        ));
        assert!(matches!(
            screen.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL)),
                &state,
                7
            ),
            Action::None
        ));
        let Action::Send(Command::ApplyJobOptions {
            stamp, patch: sent, ..
        }) = screen.handle(key(KeyCode::Char('a')), &state, 7)
        else {
            panic!("apply preview")
        };
        assert_eq!(stamp, value.resolved.stamp);
        assert_eq!(sent, patch);
        screen.finish_control(
            Uuid::new_v4(),
            Some(ControlFailure::local("foreign", false)),
            false,
            None,
        );
        assert!(screen.pending.is_some());
        screen.finish_control(
            job.id,
            Some(ControlFailure::local("configuration_stamp_conflict", false)),
            false,
            None,
        );
        assert!(!screen.done());
        assert!(screen.preview.is_some());
        assert_eq!(screen.fields[2].value, "0");
        screen.handle(key(KeyCode::Esc), &state, 8);
        screen.focus = 5;
        let mut changed = job.clone();
        changed.revision += 1;
        let cold = Snapshot::default();
        assert!(
            matches!(screen.handle(key(KeyCode::Enter), &cold, 8), Action::Send(Command::Inspect { id }) if id == job.id)
        );
        assert_eq!(screen.revision, job.revision);
        assert_eq!(raw_error(&screen), Some("configuration_stamp_conflict"));
        for (id, sequence) in [(Uuid::new_v4(), 9), (job.id, 8), (job.id, 10)] {
            screen.reconcile_inspection(Some(&liquid_protocol::client::InspectionOutcome {
                id,
                completed_command: sequence,
                result: Ok(liquid_protocol::inspection::InspectionRecord::Job(
                    Box::new(changed.clone()),
                )),
            }));
            assert!(screen.refresh_after.is_some());
            assert_eq!(raw_error(&screen), Some("configuration_stamp_conflict"));
        }
        screen.reconcile_inspection(Some(&liquid_protocol::client::InspectionOutcome {
            id: job.id,
            completed_command: 9,
            result: Ok(liquid_protocol::inspection::InspectionRecord::Job(
                Box::new(changed),
            )),
        }));
        assert_eq!(screen.revision, job.revision + 1);
        assert_eq!(screen.fields[2].value, "0");
        assert!(screen.preview.is_none());
        assert!(screen.error.is_none());
    }
    #[test]
    fn cold_options_refresh_timeout_failure_and_retirement_keep_patch_and_disable_apply() {
        use liquid_protocol::{
            client::InspectionOutcome, inspection::InspectionRecord, library::RetiredRecord,
        };
        let job = super::super::tests::job("cold.bin", JobState::Paused);
        let cold = Snapshot::default();
        let mut screen = Screen::new(&job);
        screen.fields[1] = configuration::field("7".into());
        screen.focus = 5;
        screen.handle(key(KeyCode::Enter), &cold, 4);
        assert!(screen.refresh_failed("read failed".into()));
        assert!(!screen.refresh_failed("unowned".into()));
        assert_eq!(raw_error(&screen), Some("read failed"));
        screen.handle(key(KeyCode::Enter), &cold, 4);
        screen.refresh_after.as_mut().unwrap().1 =
            std::time::Instant::now() - std::time::Duration::from_secs(31);
        screen.reconcile_inspection(None);
        assert!(screen.refresh_after.is_none());
        assert!(
            screen
                .error
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("timed out")
        );
        screen.handle(key(KeyCode::Enter), &cold, 5);
        screen.reconcile_inspection(Some(&InspectionOutcome {
            id: job.id,
            completed_command: 6,
            result: Ok(InspectionRecord::Retired(RetiredRecord {
                id: job.id,
                previous_revision: job.revision,
                revision: job.revision + 1,
                sequence: 4,
            })),
        }));
        screen.focus = 4;
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &cold, 6),
            Action::None
        ));
        assert_eq!(screen.fields[1].value, "7");
        assert!(screen.pending.is_none());
        assert!(screen.refresh_retired);
    }
    #[test]
    fn job_preview_keeps_identity_and_sources_readable_at_40x14_ascii() {
        let job = super::super::tests::job("Vídeos.bin", JobState::Held);
        let mut screen = Screen::new(&job);
        screen.preview = Some((
            JobOptionsPatch::default(),
            Box::new(preview(&job, Uuid::new_v4())),
        ));
        let mut terminal = Terminal::new(TestBackend::new(40, 10)).unwrap();
        terminal
            .draw(|f| screen.draw(f, f.area(), Language::En, Theme::detect(true), true))
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(rendered.is_ascii());
        assert!(rendered.contains(&job.id.to_string()));
        assert!(rendered.contains("Global r3"));
        for _ in 0..8 {
            screen.handle(key(KeyCode::Down), &Snapshot::default(), 0);
        }
        terminal
            .draw(|f| screen.draw(f, f.area(), Language::En, Theme::detect(true), true))
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(rendered.contains("Directory"));
        assert!(screen.help(Language::En).contains("a Apply preview"));
    }
}
