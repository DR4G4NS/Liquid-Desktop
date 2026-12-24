use super::{
    MAX_LINK_BYTES, State,
    sequence::{self, Read, Source},
    unicode,
};
use std::{
    ptr,
    sync::{Arc, Mutex},
};
use windows_sys::Win32::{
    Foundation::HGLOBAL,
    System::{
        DataExchange::{
            CloseClipboard, GetClipboardData, GetClipboardSequenceNumber,
            IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
        },
        Memory::{GlobalLock, GlobalSize, GlobalUnlock},
        Ole::CF_UNICODETEXT,
    },
};

struct ClipboardOpen;
impl Drop for ClipboardOpen {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
struct Locked(HGLOBAL);
impl Drop for Locked {
    fn drop(&mut self) {
        unsafe {
            GlobalUnlock(self.0);
        }
    }
}
struct WindowsSource {
    excluded: u32,
    selected: Option<u32>,
}

fn generation() -> u32 {
    // SAFETY: this only queries the current station's change counter.
    unsafe { GetClipboardSequenceNumber() }
}

impl WindowsSource {
    fn new(selected: Option<u32>) -> sequence::Result<Self> {
        let name: Vec<_> = "ExcludeClipboardContentFromMonitorProcessing\0"
            .encode_utf16()
            .collect();
        // SAFETY: the terminated UTF-16 name remains alive during the call.
        let excluded = unsafe { RegisterClipboardFormatW(name.as_ptr()) };
        if excluded == 0 {
            return Err("clipboard format unavailable".into());
        }
        Ok(Self { excluded, selected })
    }
}

impl Source for WindowsSource {
    fn generation(&self) -> sequence::Result<u64> {
        // An untouched clipboard can have a zero generation. Distinguish it
        // from an inaccessible station without requesting any text.
        let value = generation();
        if value == 0 {
            if unsafe { OpenClipboard(ptr::null_mut()) } == 0 {
                return Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied).into());
            }
            drop(ClipboardOpen);
        }
        Ok(value.into())
    }
    fn read(&self) -> sequence::Result<Read> {
        // A null owner opens for reading. Exclude entries explicitly marked
        // private by the publishing application before requesting text.
        if unsafe { OpenClipboard(ptr::null_mut()) } == 0 {
            return Ok(Read::Busy);
        }
        let _opened = ClipboardOpen;
        let format = u32::from(CF_UNICODETEXT);
        if self.selected.is_some_and(|id| id != generation())
            || unsafe { IsClipboardFormatAvailable(self.excluded) } != 0
            || unsafe { IsClipboardFormatAvailable(format) } == 0
        {
            return Ok(Read::Ignore);
        }
        let handle = unsafe { GetClipboardData(format) };
        if handle.is_null() {
            return Ok(Read::Ignore);
        }
        let bytes = unsafe { GlobalSize(handle) };
        if bytes < 2 || bytes % 2 != 0 {
            return Ok(Read::Ignore);
        }
        let address = unsafe { GlobalLock(handle) }.cast::<u16>();
        if address.is_null() {
            return Ok(Read::Ignore);
        }
        let _locked = Locked(handle);
        let limit = if self.selected.is_some() {
            crate::batch::MAX_BATCH_TEXT_BYTES
        } else {
            MAX_LINK_BYTES
        };
        // Windows owns this CF_UNICODETEXT global memory object. The
        // clipboard is open and the allocation is locked throughout the
        // bounded copy. Never free the producer's handle.
        let data = unsafe { std::slice::from_raw_parts(address, (bytes / 2).min(limit + 1)) };
        Ok(unicode::decode(data, limit).map_or(Read::Ignore, Read::Text))
    }
}
pub(super) fn watch(shared: &Arc<Mutex<State>>) -> sequence::Result<()> {
    sequence::watch(shared, WindowsSource::new(None)?)
}

/// One local, user-requested paste. No monitor, retries, persistence or IPC.
/// Capture the generation at the key press, before dispatching the worker.
pub struct PasteRequest(u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PasteError {
    RemoteSession,
    Unavailable,
}

impl PasteRequest {
    pub fn begin() -> Result<Self, PasteError> {
        if super::remote_session() {
            return Err(PasteError::RemoteSession);
        }
        let id = generation();
        (id != 0).then_some(Self(id)).ok_or(PasteError::Unavailable)
    }

    /// Run off the input/render thread. Windows may ask the producer to
    /// materialize delayed clipboard data. Never use a newer item instead.
    pub fn read(self) -> Option<String> {
        let source = WindowsSource::new(Some(self.0)).ok()?;
        read_once(&source, self.0.into())
    }
}

fn read_once(source: &impl Source, id: u64) -> Option<String> {
    if source.generation().ok()? != id {
        return None;
    }
    let Read::Text(bytes) = source.read().ok()? else {
        return None;
    };
    if source.generation().ok()? != id {
        return None;
    }
    let text = String::from_utf8(bytes).ok()?;
    if text.trim().is_empty()
        || text
            .chars()
            .any(|ch| ch.is_control() && !matches!(ch, '\r' | '\n'))
    {
        return None;
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Item {
        read: Cell<Option<Read>>,
        after: u64,
    }
    impl Source for Item {
        fn generation(&self) -> sequence::Result<u64> {
            let read = self.read.take();
            let generation = if read.is_some() { 7 } else { self.after };
            self.read.set(read);
            Ok(generation)
        }
        fn read(&self) -> sequence::Result<Read> {
            Ok(self
                .read
                .take()
                .expect("no retry on busy or ignored clipboard"))
        }
    }

    #[test]
    fn one_shot_rejects_stale_private_invalid_and_busy_without_retrying() {
        let item = |read, after| Item {
            read: Cell::new(Some(read)),
            after,
        };
        let sample = "https://example.test/q?lang=é界💧\r\nq\r\nc";
        let current = item(Read::Text(sample.as_bytes().to_vec()), 7);
        assert!(read_once(&current, 6).is_none());
        assert_eq!(read_once(&current, 7).as_deref(), Some(sample));
        assert!(read_once(&item(Read::Text(b"changed".to_vec()), 8), 7).is_none());
        for read in [
            Read::Busy,
            Read::Ignore,
            Read::Text(vec![0xff]),
            Read::Text(b"q\x1b[19~".to_vec()),
            Read::Text(b" \n".to_vec()),
        ] {
            assert!(read_once(&item(read, 7), 7).is_none());
        }
    }
}
