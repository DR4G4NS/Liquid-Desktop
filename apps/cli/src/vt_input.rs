//! Shared, bounded incremental VT decoder used by the Unix and Windows transports.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::{
    io,
    time::{Duration, Instant},
};
use termina::{
    Parser,
    event::{KeyCode as VtKey, KeyEventKind as VtKind, Modifiers},
};
const PASTE_START: &[u8; 6] = b"\x1b[200~";
const PASTE_END: &[u8; 6] = b"\x1b[201~";
const MAX_SEQUENCE: usize = super::MAX_PASTE_BYTES + PASTE_START.len() + PASTE_END.len();
const PASTE_TIMEOUT: Duration = Duration::from_secs(30);
const ESCAPE_GRACE: Duration = Duration::from_millis(250);

#[derive(Default)]
pub(super) struct BoundedParser {
    parser: Parser,
    pending: usize,
    tail: Vec<u8>,
    discarding_paste: bool,
    paste: Vec<u8>,
    paste_started: Option<Instant>,
    pub(super) escape_deadline: Option<Instant>,
}
impl BoundedParser {
    fn reset_sequence(&mut self) {
        self.pending = 0;
        self.tail.clear();
        self.paste_started = None;
        self.escape_deadline = None;
    }
    pub(super) fn check_timeout(&self, now: Instant) -> io::Result<()> {
        if self
            .paste_started
            .is_some_and(|start| now.duration_since(start) >= PASTE_TIMEOUT)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unterminated paste: client disconnected without executing pasted commands.",
            ));
        }
        Ok(())
    }
    pub(super) fn feed(&mut self, byte: u8) -> io::Result<Option<Event>> {
        self.feed_at(byte, Instant::now())
    }
    fn feed_at(&mut self, byte: u8, now: Instant) -> io::Result<Option<Event>> {
        if self.tail.len() == PASTE_END.len() {
            self.tail.remove(0);
        }
        self.tail.push(byte);
        if self.paste_started.is_some() {
            if !self.discarding_paste {
                self.pending += 1;
                if self.pending > MAX_SEQUENCE {
                    self.paste.clear();
                    self.discarding_paste = true;
                }
            }
            if self.tail == PASTE_END {
                let payload_bytes = self.pending - PASTE_START.len() - PASTE_END.len();
                let event = if !self.discarding_paste {
                    self.paste.truncate(payload_bytes);
                    String::from_utf8(std::mem::take(&mut self.paste))
                        .unwrap_or_else(|_| "\0".into())
                } else {
                    "\0".into()
                };
                self.discarding_paste = false;
                self.reset_sequence();
                return Ok(Some(Event::Paste(event)));
            }
            // Delimiter bytes at the end need not extend the payload buffer.
            // Its first MAX_PASTE_BYTES bytes suffice for any acceptable paste.
            if !self.discarding_paste && self.paste.len() < super::MAX_PASTE_BYTES {
                self.paste.push(byte);
            }
            return Ok(None);
        }
        // Termina can silently drop a malformed sequence. An intact bracketed
        // opener since the last event is an unambiguous boundary even when
        // our pending count still includes those discarded bytes. Only enter
        // paste mode after observing the complete opener.
        if self.tail == PASTE_START {
            self.parser = Parser::default();
            self.pending = PASTE_START.len();
            self.paste_started = Some(now);
            self.escape_deadline = None;
            return Ok(None);
        }
        // Termina may have discarded a malformed sequence internally; its
        // buffer is private. Protect a fresh ESC without assuming pending==0,
        // but never renew an outstanding grace period with later bytes.
        if byte == b'\x1b' && self.escape_deadline.is_none() {
            self.escape_deadline = Some(now + ESCAPE_GRACE);
        }
        self.pending += 1;
        if self.pending > MAX_SEQUENCE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Terminal control sequence exceeds the input limit.",
            ));
        }
        self.parser.parse(&[byte], true);
        self.take()
    }
    fn take(&mut self) -> io::Result<Option<Event>> {
        if let Some(event) = self.parser.pop() {
            self.reset_sequence();
            return Ok(convert(event));
        }
        Ok(None)
    }
    pub(super) fn flush(&mut self) -> io::Result<Option<Event>> {
        self.flush_at(Instant::now())
    }
    fn flush_at(&mut self, now: Instant) -> io::Result<Option<Event>> {
        self.check_timeout(now)?;
        if self.discarding_paste || self.paste_started.is_some() {
            return Ok(None);
        }
        if self.escape_deadline.is_some_and(|deadline| now < deadline) {
            return Ok(None);
        }
        // CSI/SS3 can remain incomplete even after parse(false). Disarm the
        // elapsed deadline so the next read does not poll zero indefinitely.
        self.escape_deadline = None;
        self.parser.parse(&[], false);
        self.take()
    }
}

fn convert(event: termina::Event) -> Option<Event> {
    match event {
        termina::Event::Paste(text) => Some(Event::Paste(text)),
        termina::Event::Key(key) => {
            let code = match key.code {
                VtKey::Char(c) => KeyCode::Char(c),
                VtKey::Enter => KeyCode::Enter,
                VtKey::Backspace => KeyCode::Backspace,
                VtKey::Tab => KeyCode::Tab,
                VtKey::Escape => KeyCode::Esc,
                VtKey::Left => KeyCode::Left,
                VtKey::Right => KeyCode::Right,
                VtKey::Up => KeyCode::Up,
                VtKey::Down => KeyCode::Down,
                VtKey::Home => KeyCode::Home,
                VtKey::End => KeyCode::End,
                VtKey::BackTab => KeyCode::BackTab,
                VtKey::PageUp => KeyCode::PageUp,
                VtKey::PageDown => KeyCode::PageDown,
                VtKey::Insert => KeyCode::Insert,
                VtKey::Delete => KeyCode::Delete,
                // Termina0.4 names F1–F35 Function(u8); its SS3, CSI tilde
                // and extended-key parsers share that representation.
                VtKey::Function(number) => KeyCode::F(number),
                _ => return None,
            };
            let mut modifiers = KeyModifiers::NONE;
            for (source, destination) in [
                (Modifiers::SHIFT, KeyModifiers::SHIFT),
                (Modifiers::CONTROL, KeyModifiers::CONTROL),
                (Modifiers::ALT, KeyModifiers::ALT),
                (Modifiers::SUPER, KeyModifiers::SUPER),
                (Modifiers::HYPER, KeyModifiers::HYPER),
                (Modifiers::META, KeyModifiers::META),
            ] {
                if key.modifiers.contains(source) {
                    modifiers.insert(destination);
                }
            }
            // On Unix we request CSI-u to distinguish Escape from a sequence
            // prefix. Keep legacy navigation aliases: a newly distinguished
            // Ctrl+I must not become a letter shortcut on a review screen.
            #[cfg(unix)]
            let (code, modifiers) = match (code, modifiers) {
                (KeyCode::Char('i'), KeyModifiers::CONTROL) => (KeyCode::Tab, KeyModifiers::NONE),
                (KeyCode::Char('m'), KeyModifiers::CONTROL) => (KeyCode::Enter, KeyModifiers::NONE),
                (KeyCode::Char('['), KeyModifiers::CONTROL) => (KeyCode::Esc, KeyModifiers::NONE),
                other => other,
            };
            let kind = match key.kind {
                VtKind::Press => KeyEventKind::Press,
                VtKind::Release => KeyEventKind::Release,
                VtKind::Repeat => KeyEventKind::Repeat,
            };
            Some(Event::Key(KeyEvent::new_with_kind(code, modifiers, kind)))
        }
        termina::Event::FocusIn => Some(Event::FocusGained),
        termina::Event::FocusOut => Some(Event::FocusLost),
        // Mouse is intentionally optional; protocol replies never become commands.
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn feed(parser: &mut BoundedParser, bytes: &[u8]) -> Vec<Event> {
        bytes
            .iter()
            .filter_map(|byte| parser.feed(*byte).unwrap())
            .collect()
    }
    #[test]
    fn fragmented_markers_and_utf8_form_one_literal_paste() {
        let mut parser = BoundedParser::default();
        assert!(feed(&mut parser, b"\x1b[20").is_empty());
        assert!(feed(&mut parser, b"0~").is_empty());
        assert!(feed(&mut parser, "é界\nq\nc".as_bytes()).is_empty());
        assert!(parser.flush().unwrap().is_none());
        assert!(feed(&mut parser, b"\x1b[20").is_empty());
        let events = feed(&mut parser, b"1~");
        assert_eq!(events, vec![Event::Paste("é界\nq\nc".into())]);
    }
    #[test]
    fn invalid_utf8_paste_is_rejected_whole_and_never_repaired() {
        let mut parser = BoundedParser::default();
        let events = feed(&mut parser, b"\x1b[200~q\xffc\x03\x1b[201~");
        assert_eq!(events, vec![Event::Paste("\0".into())]);
    }

    #[test]
    fn batch_sized_paste_is_literal_without_expanding_single_field_limits() {
        let mut parser = BoundedParser::default();
        let text = "q\nc\nhttps://example.test/a\n".repeat(500);
        assert!(
            text.len() > super::super::MAX_INPUT_BYTES
                && text.len() <= super::super::MAX_PASTE_BYTES
        );
        assert!(feed(&mut parser, PASTE_START).is_empty());
        assert!(feed(&mut parser, text.as_bytes()).is_empty());
        assert_eq!(feed(&mut parser, PASTE_END), vec![Event::Paste(text)]);
        let mut field = super::super::Field::default();
        assert!(!field.insert(&"x".repeat(super::super::MAX_INPUT_BYTES + 1)));
    }
    #[test]
    fn overflow_drains_until_end_without_dispatching_tail_commands() {
        let mut parser = BoundedParser::default();
        feed(&mut parser, PASTE_START);
        assert!(feed(&mut parser, &vec![b'x'; MAX_SEQUENCE + 2]).is_empty());
        assert!(parser.discarding_paste);
        assert!(parser.pending <= MAX_SEQUENCE + 1);
        assert!(feed(&mut parser, b"\nq\nc\n").is_empty());
        assert_eq!(
            feed(&mut parser, PASTE_END),
            vec![Event::Paste("\0".into())]
        );
        assert!(
            matches!(feed(&mut parser,b"a").as_slice(),[Event::Key(key)] if key.code == KeyCode::Char('a'))
        );
    }
    #[test]
    fn unterminated_paste_times_out_without_reinterpreting_its_payload() {
        let mut parser = BoundedParser::default();
        feed(&mut parser, PASTE_START);
        feed(&mut parser, b"q\nc");
        let started = parser.paste_started.unwrap();
        assert!(parser.check_timeout(started + PASTE_TIMEOUT).is_err());
        assert!(parser.parser.pop().is_none());
    }
    #[test]
    fn intact_start_after_malformed_ss3_times_out_and_drains_at_the_exact_budget() {
        // Termina has dropped an invalid SS3 internally, without producing an
        // event to signal that its buffer is now empty.
        let begin = Instant::now();
        let mut parser = BoundedParser::default();
        for &byte in b"\x1bOX".iter().chain(PASTE_START).chain(b"q\rc") {
            assert!(parser.feed_at(byte, begin).unwrap().is_none());
        }
        assert!(parser.flush_at(begin + PASTE_TIMEOUT).is_err());

        let mut parser = BoundedParser::default();
        assert!(feed(&mut parser, b"\x1bOX").is_empty());
        assert!(feed(&mut parser, PASTE_START).is_empty());
        let exact = "x".repeat(super::super::MAX_PASTE_BYTES);
        assert!(feed(&mut parser, exact.as_bytes()).is_empty());
        assert_eq!(feed(&mut parser, PASTE_END), vec![Event::Paste(exact)]);

        assert!(feed(&mut parser, b"\x1bOX").is_empty());
        assert!(feed(&mut parser, PASTE_START).is_empty());
        assert!(feed(&mut parser, &vec![b'x'; MAX_SEQUENCE + 2]).is_empty());
        assert!(parser.discarding_paste);
        assert!(feed(&mut parser, b"q\rc\r\x1bOQ").is_empty());
        assert_eq!(
            feed(&mut parser, PASTE_END),
            vec![Event::Paste("\0".into())]
        );
        assert_eq!(
            feed(&mut parser, b"q"),
            vec![Event::Key(KeyEvent::new(
                KeyCode::Char('q'),
                KeyModifiers::NONE
            ))]
        );
    }
    #[test]
    fn disambiguated_escape_completes_at_the_final_byte_while_legacy_prefix_waits() {
        let mut parser = BoundedParser::default();
        let start = Instant::now();
        for byte in b"\x1b[27" {
            assert!(parser.feed_at(*byte, start).unwrap().is_none());
        }
        let arrived = start + Duration::from_millis(42);
        assert!(parser.flush_at(arrived).unwrap().is_none());
        assert_eq!(
            parser.feed_at(b'u', arrived).unwrap(),
            Some(Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)))
        );
        assert!(parser.escape_deadline.is_none());
        assert!(parser.flush_at(arrived).unwrap().is_none());
        assert!(parser.feed_at(0x1b, arrived).unwrap().is_none());
        assert!(
            parser
                .flush_at(arrived + Duration::from_millis(49))
                .unwrap()
                .is_none()
        );
    }
    #[cfg(unix)]
    #[test]
    fn disambiguated_legacy_control_aliases_do_not_become_letter_shortcuts() {
        let mut parser = BoundedParser::default();
        for (sequence, code) in [
            (b"\x1b[105;5u".as_slice(), KeyCode::Tab),
            (b"\x1b[109;5u".as_slice(), KeyCode::Enter),
            (b"\x1b[91;5u".as_slice(), KeyCode::Esc),
        ] {
            assert_eq!(
                feed(&mut parser, sequence),
                vec![Event::Key(KeyEvent::new(code, KeyModifiers::NONE))]
            );
        }
        assert_eq!(
            feed(&mut parser, b"\x1b[105u"),
            vec![Event::Key(KeyEvent::new(
                KeyCode::Char('i'),
                KeyModifiers::NONE
            ))]
        );
    }

    #[test]
    fn escape_and_navigation_remain_operable() {
        let mut parser = BoundedParser::default();
        let start = Instant::now();
        assert!(parser.feed_at(b'\x1b', start).unwrap().is_none());
        assert!(
            parser
                .flush_at(start + Duration::from_millis(16))
                .unwrap()
                .is_none()
        );
        assert!(
            matches!(parser.flush_at(start + ESCAPE_GRACE).unwrap(),Some(Event::Key(key)) if key.code == KeyCode::Esc)
        );
        assert!(
            matches!(feed(&mut parser,b"\x1b[D").as_slice(),[Event::Key(key)] if key.code == KeyCode::Left)
        );
        assert!(
            matches!(feed(&mut parser,b"\x1b[Z").as_slice(),[Event::Key(key)] if key.code == KeyCode::BackTab)
        );
    }
    #[test]
    fn f2_ss3_and_csi_tilde_reach_the_ui_through_the_bounded_parser() {
        for (prefix, ending) in [
            (b"\x1bO".as_slice(), b"Q".as_slice()),
            (b"\x1b[12".as_slice(), b"~".as_slice()),
        ] {
            let mut parser = BoundedParser::default();
            assert!(feed(&mut parser, prefix).is_empty());
            assert_eq!(
                feed(&mut parser, ending),
                vec![Event::Key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))]
            );
            assert_eq!(parser.pending, 0);
            assert!(parser.flush().unwrap().is_none());
            assert_eq!(
                feed(&mut parser, b"a"),
                vec![Event::Key(KeyEvent::new(
                    KeyCode::Char('a'),
                    KeyModifiers::NONE
                ))]
            );
        }
    }
    #[test]
    fn supported_function_sequences_keep_their_number_modifiers_and_event_kind() {
        for (sequence, number) in [
            (b"\x1bOP".as_slice(), 1),
            (b"\x1bOR".as_slice(), 3),
            (b"\x1bOS".as_slice(), 4),
            (b"\x1b[11~".as_slice(), 1),
            (b"\x1b[15~".as_slice(), 5),
            (b"\x1b[17~".as_slice(), 6),
            (b"\x1b[24~".as_slice(), 12),
            // Pinned Termina0.4 currently parses 34~ as Function(17),
            // rather than the usual F20. Preserve its actual parsed identity;
            // this adapter does not claim a corrected F20 CSI mapping.
            (b"\x1b[34~".as_slice(), 17),
            (b"\x1b[57398u".as_slice(), 35),
        ] {
            assert_eq!(
                feed(&mut BoundedParser::default(), sequence),
                vec![Event::Key(KeyEvent::new(
                    KeyCode::F(number),
                    KeyModifiers::NONE
                ))],
                "{sequence:?}"
            );
        }
        assert_eq!(
            feed(&mut BoundedParser::default(), b"\x1b[12;5~"),
            vec![Event::Key(KeyEvent::new(
                KeyCode::F(2),
                KeyModifiers::CONTROL
            ))]
        );
        assert_eq!(
            feed(&mut BoundedParser::default(), b"\x1b[1;2Q"),
            vec![Event::Key(KeyEvent::new(
                KeyCode::F(2),
                KeyModifiers::SHIFT
            ))]
        );
        assert_eq!(
            feed(&mut BoundedParser::default(), b"\x1b[12;1:2~"),
            vec![Event::Key(KeyEvent::new_with_kind(
                KeyCode::F(2),
                KeyModifiers::NONE,
                KeyEventKind::Repeat
            ))]
        );
        assert_eq!(
            feed(&mut BoundedParser::default(), b"\x1b[12;1:3~"),
            vec![Event::Key(KeyEvent::new_with_kind(
                KeyCode::F(2),
                KeyModifiers::NONE,
                KeyEventKind::Release
            ))]
        );
    }
    #[test]
    fn ui_refreshes_do_not_split_fragmented_ss3_or_csi_function_keys() {
        for sequence in [b"\x1bOQ".as_slice(), b"\x1b[12~".as_slice()] {
            let start = Instant::now();
            let mut parser = BoundedParser::default();
            for (index, byte) in sequence.iter().enumerate() {
                let at = start + Duration::from_millis(40 * index as u64);
                let event = parser.feed_at(*byte, at).unwrap();
                if index + 1 == sequence.len() {
                    assert_eq!(
                        event,
                        Some(Event::Key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)))
                    );
                } else {
                    assert!(event.is_none());
                    assert!(
                        parser
                            .flush_at(at + Duration::from_millis(16))
                            .unwrap()
                            .is_none()
                    );
                }
            }
            assert!(parser.escape_deadline.is_none());
            assert_eq!(parser.pending, 0);
        }
    }

    #[test]
    fn escape_grace_is_bounded_and_not_renewed_by_partial_bytes() {
        let start = Instant::now();
        let mut parser = BoundedParser::default();
        assert!(parser.feed_at(b'\x1b', start).unwrap().is_none());
        assert!(
            parser
                .flush_at(start + Duration::from_millis(249))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            parser.flush_at(start + ESCAPE_GRACE).unwrap(),
            Some(Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)))
        );
        assert!(parser.escape_deadline.is_none());
        assert_eq!(
            parser
                .feed_at(b'a', start + Duration::from_millis(251))
                .unwrap(),
            Some(Event::Key(KeyEvent::new(
                KeyCode::Char('a'),
                KeyModifiers::NONE
            )))
        );

        let mut parser = BoundedParser::default();
        assert!(parser.feed_at(b'\x1b', start).unwrap().is_none());
        assert!(
            parser
                .feed_at(b'[', start + Duration::from_millis(200))
                .unwrap()
                .is_none()
        );
        assert!(parser.flush_at(start + ESCAPE_GRACE).unwrap().is_none());
        assert!(
            parser.escape_deadline.is_none(),
            "expired incomplete CSI must not force perpetual zero waits"
        );
        assert_eq!(
            parser
                .feed_at(b'A', start + Duration::from_millis(300))
                .unwrap(),
            Some(Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)))
        );
    }

    #[test]
    fn fresh_escape_after_malformed_sequence_gets_grace_without_assuming_parser_state() {
        let start = Instant::now();
        let mut parser = BoundedParser::default();
        for byte in b"\x1bOX" {
            assert!(parser.feed_at(*byte, start).unwrap().is_none());
        }
        assert!(parser.flush_at(start + ESCAPE_GRACE).unwrap().is_none());
        assert_ne!(parser.pending, 0); // Termina's private buffer discarded X.
        assert!(
            parser
                .feed_at(b'\x1b', start + Duration::from_millis(300))
                .unwrap()
                .is_none()
        );
        assert!(
            parser
                .flush_at(start + Duration::from_millis(316))
                .unwrap()
                .is_none()
        );
        assert!(
            parser
                .feed_at(b'O', start + Duration::from_millis(340))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            parser
                .feed_at(b'Q', start + Duration::from_millis(380))
                .unwrap(),
            Some(Event::Key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)))
        );
    }

    #[test]
    fn short_ui_waits_preserve_alt_utf8_and_paste_timeout() {
        let start = Instant::now();
        let mut parser = BoundedParser::default();
        assert!(parser.feed_at(b'\x1b', start).unwrap().is_none());
        assert!(
            parser
                .flush_at(start + Duration::from_millis(16))
                .unwrap()
                .is_none()
        );
        assert!(
            parser
                .feed_at(0xc3, start + Duration::from_millis(40))
                .unwrap()
                .is_none()
        );
        assert!(
            parser
                .flush_at(start + Duration::from_millis(56))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            parser
                .feed_at(0xa9, start + Duration::from_millis(80))
                .unwrap(),
            Some(Event::Key(KeyEvent::new(
                KeyCode::Char('é'),
                KeyModifiers::ALT
            )))
        );

        let mut parser = BoundedParser::default();
        for byte in PASTE_START {
            assert!(parser.feed_at(*byte, start).unwrap().is_none());
        }
        assert!(parser.escape_deadline.is_none());
        for byte in b"q\nc\n\x1bOQ" {
            assert!(
                parser
                    .feed_at(*byte, start + Duration::from_secs(1))
                    .unwrap()
                    .is_none()
            );
        }
        assert!(
            parser
                .flush_at(start + Duration::from_secs(2))
                .unwrap()
                .is_none()
        );
        assert!(parser.flush_at(start + PASTE_TIMEOUT).is_err());
        assert!(parser.parser.pop().is_none());
    }

    #[test]
    fn function_key_bytes_inside_bracketed_paste_remain_literal() {
        let mut parser = BoundedParser::default();
        assert!(feed(&mut parser, PASTE_START).is_empty());
        assert!(feed(&mut parser, b"\x1bOQ\x1b[12~").is_empty());
        assert_eq!(
            feed(&mut parser, PASTE_END),
            vec![Event::Paste("\x1bOQ\x1b[12~".into())]
        );
    }
}
