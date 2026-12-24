//! Windows VT input only. Crossterm remains the sole renderer/raw-mode owner.
//!
//! Crossterm 0.29's Windows event reader drops bracketed paste boundaries. This
//! small transport feeds bounded UTF-8 into Termina's maintained VT parser. See
//! ADR 0005. No other reader consumes console input in this process.
use super::vt_input::BoundedParser;
use crossterm::event::Event;
use std::{
    io,
    os::windows::io::AsRawHandle,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{HANDLE, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        Console::{
            ENABLE_VIRTUAL_TERMINAL_INPUT, FlushConsoleInputBuffer, GetConsoleMode, INPUT_RECORD,
            KEY_EVENT, LEFT_ALT_PRESSED, RIGHT_ALT_PRESSED, ReadConsoleInputW, SetConsoleMode,
            WINDOW_BUFFER_SIZE_EVENT,
        },
        Threading::WaitForSingleObject,
    },
};

// VK_MENU is the Win32 virtual key for Alt. No keyboard-layout lookup is needed.
const VK_MENU: u16 = 0x12;
// ReadConsoleInputW returns the available records up to this count. A paste can
// generate more than one Win32 record per scalar. Keep the unconsumed suffix
// between UI events and never wait on the kernel while a record is buffered.
const BATCH: usize = 128;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum AltCycle {
    #[default]
    Idle,
    NoTextOnPress,
    TextOnPress,
}
impl AltCycle {
    /// Ordinary releases are never text. ConPTY can, however, emit one UTF-16
    /// surrogate on releasing Alt after a sequence of textless key presses.
    fn text_unit(
        &mut self,
        down: bool,
        vk: u16,
        control: u32,
        unit: u16,
        repeat: u16,
    ) -> Option<(u16, u16)> {
        let alt_pressed = control & (LEFT_ALT_PRESSED | RIGHT_ALT_PRESSED) != 0;
        if down {
            if vk == VK_MENU && alt_pressed && *self == Self::Idle {
                *self = Self::NoTextOnPress;
            }
            if unit != 0 {
                if *self != Self::Idle {
                    *self = Self::TextOnPress;
                }
                return Some((unit, repeat.max(1)));
            }
        } else if vk == VK_MENU {
            let prior = std::mem::take(self);
            if prior == Self::NoTextOnPress
                && !alt_pressed
                && repeat == 1
                && (0xd800..=0xdfff).contains(&unit)
            {
                return Some((unit, 1));
            }
        }
        None
    }
}

pub(super) struct WindowsInput {
    handle: HANDLE,
    original_mode: Option<u32>,
    records: [INPUT_RECORD; BATCH],
    unread: std::ops::Range<usize>,
    parser: BoundedParser,
    surrogate: Option<u16>,
    alt_cycle: AltCycle,
    repeated: u16,
    repeats_left: u16,
}
impl WindowsInput {
    pub(super) fn new() -> io::Result<Self> {
        let handle = io::stdin().as_raw_handle();
        let mut original_mode = 0;
        // SAFETY: stdin is a borrowed process-global handle; it remains open for
        // this reader's entire lifetime. The out-pointer is initialized storage.
        if unsafe { GetConsoleMode(handle, &mut original_mode) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: validated console handle; change only the documented VT bit.
        if unsafe { SetConsoleMode(handle, original_mode | ENABLE_VIRTUAL_TERMINAL_INPUT) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            handle,
            original_mode: Some(original_mode),
            records: [INPUT_RECORD::default(); BATCH],
            unread: 0..0,
            parser: BoundedParser::default(),
            surrogate: None,
            alt_cycle: AltCycle::default(),
            repeated: 0,
            repeats_left: 0,
        })
    }
    fn feed_unit(&mut self, unit: u16) -> io::Result<Option<Event>> {
        let value = if let Some(high) = self.surrogate.take() {
            if !(0xdc00..=0xdfff).contains(&unit) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid UTF-16 terminal input",
                ));
            }
            char::from_u32(0x10000 + (((high as u32 - 0xd800) << 10) | (unit as u32 - 0xdc00)))
        } else if (0xd800..=0xdbff).contains(&unit) {
            self.surrogate = Some(unit);
            return Ok(None);
        } else {
            char::from_u32(unit as u32)
        };
        let Some(value) = value else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid UTF-16 terminal input",
            ));
        };
        let mut utf8 = [0; 4];
        let mut result = None;
        for byte in value.encode_utf8(&mut utf8).bytes() {
            if let Some(event) = self.parser.feed(byte)? {
                result = Some(event);
            }
        }
        Ok(result)
    }
    pub(super) fn read(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        let deadline = Instant::now() + timeout;
        loop {
            self.parser.check_timeout(Instant::now())?;
            if self.repeats_left > 0 {
                self.repeats_left -= 1;
                if let Some(event) = self.feed_unit(self.repeated)? {
                    return Ok(Some(event));
                }
                continue;
            }
            if self.unread.is_empty() {
                let wait_deadline = self
                    .parser
                    .escape_deadline
                    .map_or(deadline, |escape| deadline.min(escape));
                let remaining = wait_deadline.saturating_duration_since(Instant::now());
                // SAFETY: the same borrowed, validated input handle; bounded wait.
                let wait = unsafe {
                    WaitForSingleObject(
                        self.handle,
                        remaining.as_millis().min(u32::MAX as u128 - 1) as u32,
                    )
                };
                match wait {
                    WAIT_TIMEOUT => return self.parser.flush(),
                    WAIT_FAILED => return Err(io::Error::last_os_error()),
                    WAIT_OBJECT_0 => {}
                    _ => return Err(io::Error::other("Unexpected console wait result")),
                }
                let mut count = 0;
                // SAFETY: nLength counts records, not bytes. The array owns that
                // many writable slots and is borrowed exclusively for the call.
                // This transport is the only reader of the validated handle.
                if unsafe {
                    ReadConsoleInputW(
                        self.handle,
                        self.records.as_mut_ptr(),
                        self.records.len() as u32,
                        &mut count,
                    )
                } == 0
                {
                    return Err(io::Error::last_os_error());
                }
                self.unread = 0..count as usize;
            }
            let Some(index) = self.unread.next() else {
                continue;
            };
            let record = self.records[index];
            if record.EventType as u32 == KEY_EVENT {
                // SAFETY: EventType identifies the active union member; W API
                // fills UnicodeChar. The filter handles only the documented key fields.
                let key = unsafe { record.Event.KeyEvent };
                let unit = unsafe { key.uChar.UnicodeChar };
                if let Some((unit, repeats)) = self.alt_cycle.text_unit(
                    key.bKeyDown != 0,
                    key.wVirtualKeyCode,
                    key.dwControlKeyState,
                    unit,
                    key.wRepeatCount,
                ) {
                    self.repeated = unit;
                    self.repeats_left = repeats;
                }
            } else if record.EventType as u32 == WINDOW_BUFFER_SIZE_EVENT {
                // SAFETY: discriminant checked above, initialized by Windows.
                let size = unsafe { record.Event.WindowBufferSizeEvent.dwSize };
                return Ok(Some(Event::Resize(
                    size.X.max(0) as u16,
                    size.Y.max(0) as u16,
                )));
            }
        }
    }
    pub(super) fn restore(&mut self) -> io::Result<()> {
        if let Some(mode) = self.original_mode {
            let protocol_result =
                crossterm::execute!(io::stdout(), crossterm::event::DisableBracketedPaste);
            // SAFETY: borrowed console still alive. Drop any unread test/paste
            // records, then restore the exact mode seen after Crossterm raw init.
            let flush_error = if unsafe { FlushConsoleInputBuffer(self.handle) } == 0 {
                Some(io::Error::last_os_error())
            } else {
                None
            };
            if unsafe { SetConsoleMode(self.handle, mode) } == 0 {
                return Err(io::Error::last_os_error());
            }
            self.original_mode = None;
            protocol_result?;
            if let Some(error) = flush_error {
                return Err(error);
            }
        }
        Ok(())
    }
}
impl Drop for WindowsInput {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyCode;
    use windows_sys::Win32::System::Console::{
        COORD, INPUT_RECORD_0, KEY_EVENT_RECORD, KEY_EVENT_RECORD_0, WINDOW_BUFFER_SIZE_RECORD,
    };

    #[test]
    fn buffered_records_preserve_repeats_resize_and_an_entire_unicode_paste() {
        let typed = |unit, repeat| INPUT_RECORD {
            EventType: KEY_EVENT as u16,
            Event: INPUT_RECORD_0 {
                KeyEvent: KEY_EVENT_RECORD {
                    bKeyDown: 1,
                    wRepeatCount: repeat,
                    uChar: KEY_EVENT_RECORD_0 { UnicodeChar: unit },
                    ..Default::default()
                },
            },
        };
        let mut records = [INPUT_RECORD::default(); BATCH];
        records[0] = typed(b'a' as u16, 2);
        records[1] = INPUT_RECORD {
            EventType: WINDOW_BUFFER_SIZE_EVENT as u16,
            Event: INPUT_RECORD_0 {
                WindowBufferSizeEvent: WINDOW_BUFFER_SIZE_RECORD {
                    dwSize: COORD { X: 40, Y: 14 },
                },
            },
        };
        let mut end = 2;
        for unit in "\x1b[200~é💧q\nc\x1b[201~j".encode_utf16() {
            records[end] = typed(unit, 1);
            end += 1;
        }
        let mut input = WindowsInput {
            handle: std::ptr::null_mut(),
            original_mode: None,
            records,
            unread: 0..end,
            parser: BoundedParser::default(),
            surrogate: None,
            alt_cycle: AltCycle::Idle,
            repeated: 0,
            repeats_left: 0,
        };
        let mut next = || input.read(Duration::ZERO).unwrap().unwrap();
        for _ in 0..2 {
            assert!(matches!(next(), Event::Key(k) if k.code == KeyCode::Char('a')));
        }
        assert_eq!(next(), Event::Resize(40, 14));
        assert_eq!(next(), Event::Paste("é💧q\nc".into()));
        assert!(matches!(next(), Event::Key(k) if k.code == KeyCode::Char('j')));
        assert!(input.unread.is_empty());
    }

    #[test]
    fn conpty_alt_release_surrogates_and_normal_key_pairs_decode_each_scalar_once() {
        let mut cycle = AltCycle::default();
        let mut units = Vec::new();
        let mut key = |down, vk, ctrl, unit| {
            if let Some((unit, repeats)) = cycle.text_unit(down, vk, ctrl, unit, 1) {
                assert_eq!(repeats, 1);
                units.push(unit);
            }
        };
        // Native down/up pairs carrying the same text.
        for unit in "é界💧".encode_utf16() {
            key(true, 0, 0, unit);
            key(false, 0, 0, unit);
        }
        // Two independent, observed Alt cycles, one per UTF-16 unit.
        for unit in "🦀".encode_utf16() {
            key(true, VK_MENU, LEFT_ALT_PRESSED, 0);
            for digit in [102, 99] {
                key(true, digit, LEFT_ALT_PRESSED, 0);
                key(false, digit, LEFT_ALT_PRESSED, 0);
            }
            key(false, VK_MENU, 0, unit);
        }
        // A host supplying this unit on both press and Alt release must not duplicate it.
        for unit in "🦀".encode_utf16() {
            key(true, VK_MENU, LEFT_ALT_PRESSED, 0);
            key(true, 0, LEFT_ALT_PRESSED, unit);
            key(false, 0, LEFT_ALT_PRESSED, unit);
            key(true, VK_MENU, LEFT_ALT_PRESSED, 0); // repeat cannot rearm the release
            key(false, VK_MENU, 0, unit);
        }
        // Ordinary releases, even command characters and empty Alt cycles, stay silent.
        for unit in [b'q' as u16, 13, 27] {
            key(false, 0, 0, unit);
            key(true, VK_MENU, LEFT_ALT_PRESSED, 0);
            key(false, VK_MENU, 0, unit);
        }
        // Orphan surrogate-bearing Alt releases have no matching textless cycle.
        key(false, VK_MENU, 0, 0xd83e);
        key(false, VK_MENU, 0, 0xdd80);
        assert_eq!(String::from_utf16(&units).unwrap(), "é界💧🦀🦀");
        assert_eq!(cycle.text_unit(true, 0, 0, 65, 3), Some((65, 3)));
    }
}
