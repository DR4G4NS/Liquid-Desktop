//! F8 reads one clipboard item directly. ConPTY may lose VT delimiters before
//! our reader sees them. Never guess where those delimiters might have been.
use super::{App, Effect, Event, KeyCode, KeyEventKind, Mode, Snapshot, Uuid};
use liquid_protocol::clipboard::{PasteError, PasteRequest};
use std::{
    sync::mpsc::{Receiver, TryRecvError, sync_channel},
    thread::Builder,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Target {
    Url(Uuid),
    Links(Uuid),
}

pub(super) struct Pending {
    reader: Receiver<Option<String>>,
    target: Option<Target>,
    deadline: Instant,
}

impl Pending {
    fn start(target: Target) -> Result<Self, PasteError> {
        let request = PasteRequest::begin()?;
        let (sender, reader) = sync_channel(1);
        Builder::new()
            .name("liquid-paste".into())
            .spawn(move || {
                let _ = sender.send(request.read());
            })
            .map_err(|_| PasteError::Unavailable)?;
        Ok(Self {
            reader,
            target: Some(target),
            deadline: Instant::now() + Duration::from_secs(3),
        })
    }
}

impl App {
    fn paste_target(&self) -> Option<Target> {
        if self.small
            || self.overlay.is_some()
            || self.tools.open
            || self.multi.open
            || self.profile_control.open
            || self.packages.open
            || self.batch_origin.open
        {
            return None;
        }
        match &self.mode {
            Mode::Add(form)
                if self.pending_add.is_none()
                    && self.retired_add.is_none()
                    && form.submitted.is_none()
                    && !form.sources_open
                    && !form.reference_open
                    && form.focus == 0 =>
            {
                Some(Target::Url(form.idempotency_key))
            }
            Mode::Links => self.links.paste_target().map(Target::Links),
            _ => None,
        }
    }

    pub(super) fn paste_pending(&self) -> bool {
        self.manual_paste
            .as_ref()
            .is_some_and(|p| p.target.is_some())
    }

    pub(super) fn paste_hint(&self) -> Option<String> {
        let target = self.paste_target()?;
        Some(self.tr(match target {
            _ if self.paste_pending() => "clipboard-tui-reading",
            Target::Url(_) => "clipboard-tui-paste",
            Target::Links(_) => "clipboard-tui-append",
        }))
    }

    pub(super) fn paste_key(&mut self, event: &Event) -> bool {
        self.paste_key_with(event, Pending::start)
    }

    fn paste_key_with(
        &mut self,
        event: &Event,
        start: impl FnOnce(Target) -> Result<Pending, PasteError>,
    ) -> bool {
        if let Event::Key(key) = event
            && key.code == KeyCode::F(8)
            && key.modifiers.is_empty()
            && let Some(target) = self.paste_target()
        {
            if key.kind != KeyEventKind::Press || self.paste_pending() {
                return true;
            }
            // A stalled producer may be servicing delayed rendering. Keep
            // exactly one worker, even after cancelling or timing it out.
            if self.manual_paste.is_some() {
                self.paste_failed(target, PasteError::Unavailable);
            } else {
                match start(target) {
                    Ok(pending) => self.manual_paste = Some(pending),
                    Err(error) => self.paste_failed(target, error),
                }
            }
            return true;
        }
        // Moving the caret, opening a modal or leaving the field and coming
        // back must never insert stale data. Other input proceeds normally.
        if let Some(pending) = &mut self.manual_paste
            && !matches!(event, Event::Key(k) if k.kind == KeyEventKind::Release)
        {
            pending.target = None;
        }
        false
    }

    fn paste_failed(&mut self, target: Target, error: PasteError) {
        let message = match error {
            PasteError::RemoteSession => "clipboard-tui-ssh",
            PasteError::Unavailable => "clipboard-tui-paste-failed",
        };
        match target {
            Target::Url(_) => self.error = Some(self.tr(message)),
            Target::Links(_) => self.links.paste_failed(message),
        }
    }

    pub(super) fn poll_paste(&mut self, now: Instant, snapshot: &Snapshot) {
        let Some(mut pending) = self.manual_paste.take() else {
            return;
        };
        if let Some(target) = pending.target {
            if self.paste_target() != Some(target) {
                pending.target = None;
            } else if now >= pending.deadline {
                pending.target = None;
                self.paste_failed(target, PasteError::Unavailable);
            }
        }
        let text = match pending.reader.try_recv() {
            Ok(text) => text,
            Err(TryRecvError::Disconnected) => None,
            Err(TryRecvError::Empty) => {
                self.manual_paste = Some(pending);
                return;
            }
        };
        let Some(target) = pending.target else { return };
        let Some(text) = text else {
            self.paste_failed(target, PasteError::Unavailable);
            return;
        };
        match target {
            Target::Links(_) => {
                // Append to the current capture, never replace it from the list.
                self.links.append_clipboard(&text, snapshot);
            }
            Target::Url(_) => {
                if text.trim_end_matches(['\r', '\n']).contains(['\r', '\n'])
                    && !self.links.accepts_new_capture()
                {
                    self.error = Some(self.tr("forms-tui-previous-capture-is-kept-review-links"));
                    return;
                }
                self.error = None;
                // The URL editor already implements field and batch limits.
                // One literal event only. No key dispatch or command submission.
                let effect = self.handle_event(Event::Paste(text), snapshot);
                debug_assert!(matches!(effect, Effect::None));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Language;
    use crossterm::event::{KeyEvent, KeyModifiers};
    use liquid_protocol::clipboard::WatchStatus;
    use std::sync::mpsc::SyncSender;

    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    // Use the actual asynchronous handoff without touching a user's clipboard.
    fn start(app: &mut App) -> SyncSender<Option<String>> {
        let (sender, reader) = sync_channel(1);
        let mut parser = super::super::vt_input::BoundedParser::default();
        let event = b"\x1b[19~"
            .iter()
            .find_map(|&b| parser.feed(b).unwrap())
            .unwrap();
        assert!(app.paste_key_with(&event, |target| Ok(Pending {
            reader,
            target: Some(target),
            deadline: Instant::now() + Duration::from_secs(3),
        })));
        assert!(app.paste_pending());
        sender
    }

    fn deliver(app: &mut App, text: &str, state: &Snapshot) {
        start(app).send(Some(text.into())).unwrap();
        app.poll_paste(Instant::now(), state);
        assert!(app.manual_paste.is_none());
        assert!(app.pending_add.is_none());
        assert_eq!(app.issued_commands, 0);
        assert_eq!(app.clipboard.status(), WatchStatus::Off);
    }

    #[test]
    fn manual_paste_routes_exactly_one_literal_event_to_a_local_draft() {
        let state = Snapshot::default();
        let mut app = App::new(Language::En, true, false);
        assert!(app.paste_target().is_none());
        app.open_add(&state);
        let url = "https://example.test/q?lang=é界💧&text=0~q1~";
        deliver(&mut app, url, &state);
        assert!(matches!(&app.mode,Mode::Add(form) if form.url.value == url));
        deliver(&mut app, &"x".repeat(super::super::MAX_INPUT_BYTES), &state);
        assert!(app.error.is_some());
        assert!(matches!(&app.mode,Mode::Add(form) if form.url.value == url));
        deliver(&mut app, &format!("{url}\r\nq\r\nc"), &state);
        assert!(matches!(app.mode, Mode::Links));
        assert_eq!(app.draft.as_ref().unwrap().url.value, url);
        deliver(&mut app, "https://example.test/append", &state);
        assert!(matches!(app.mode, Mode::Links));
        app.open_add(&state);
        deliver(&mut app, "https://example.test/other\nq", &state);
        assert!(matches!(&app.mode,Mode::Add(form) if form.url.value == url));
        assert!(app.error.unwrap().contains("Previous capture"));
    }

    #[test]
    fn stale_or_expired_reads_cannot_follow_focus_or_replace_another_draft() {
        let state = Snapshot::default();
        let mut app = App::new(Language::En, true, false);
        app.open_add(&state);
        let reader = start(&mut app);
        app.handle(key(KeyCode::Tab), &state);
        assert!(app.paste_target().is_none());
        app.handle(key(KeyCode::BackTab), &state);
        assert!(app.paste_target().is_some());
        reader.send(Some("stale".into())).unwrap();
        app.poll_paste(Instant::now(), &state);
        let reader = start(&mut app);
        app.open_add(&state);
        reader.send(Some("other draft".into())).unwrap();
        app.poll_paste(Instant::now(), &state);
        assert!(matches!(&app.mode,Mode::Add(form) if form.url.value.is_empty()));
        let reader = start(&mut app);
        app.poll_paste(Instant::now() + Duration::from_secs(4), &state);
        assert!(!app.paste_pending());
        // An unresponsive producer still occupies the only slot.
        assert!(app.paste_key_with(&key(KeyCode::F(8)), |_| panic!("second worker")));
        reader.send(Some("late".into())).unwrap();
        app.poll_paste(Instant::now(), &state);
        assert!(app.manual_paste.is_none());
        assert!(matches!(&app.mode,Mode::Add(form) if form.url.value.is_empty()));
        assert!(app.error.unwrap().contains("Paste failed"));
    }

    #[test]
    fn paste_is_unavailable_behind_modals_and_outside_url_or_links() {
        let state = Snapshot::default();
        let mut app = App::new(Language::En, true, false);
        app.open_add(&state);
        assert!(app.paste_target().is_some());
        app.small = true;
        assert!(app.paste_target().is_none());
        app.small = false;
        app.tools.open = true;
        assert!(app.paste_target().is_none());
        app.tools.open = false;
        app.pending_add = Some((Uuid::new_v4(), 0));
        assert!(app.paste_target().is_none());
        app.pending_add = None;
        app.handle(key(KeyCode::F(2)), &state);
        assert!(app.paste_target().is_none());
        app.mode = Mode::Links;
        assert!(app.paste_target().is_some());
        app.handle(key(KeyCode::Char('n')), &state);
        assert!(app.paste_target().is_some());
        app.handle(key(KeyCode::Tab), &state);
        assert!(app.paste_target().is_none());
    }
}
