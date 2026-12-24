//! Optional, per-client capture. Clipboard text never goes to IPC here.
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[cfg(any(target_os = "macos", all(test, unix)))]
mod bounded_pipe;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(any(windows, target_os = "macos", test))]
mod sequence;
#[cfg(any(windows, test))]
mod unicode;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{PasteError, PasteRequest};
#[cfg(target_os = "linux")]
mod x11;

pub const MAX_LINK_BYTES: usize = crate::storage::MAX_HTTP_URL_BYTES;
const RETENTION: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WatchStatus {
    #[default]
    Off,
    Starting,
    Stopping,
    Watching,
    Candidate,
    Unavailable,
    Failed,
    Permission,
}

impl WatchStatus {
    pub fn enabled(self) -> bool {
        matches!(self, Self::Starting | Self::Watching | Self::Candidate)
    }
}

#[derive(Default)]
struct State {
    phase: WatchStatus,
    https_only: bool,
    candidate: Option<(Instant, String)>,
    last: Option<(Instant, [u8; 32])>,
}

impl State {
    fn expire(&mut self, now: Instant) {
        if self
            .candidate
            .as_ref()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) >= RETENTION)
        {
            self.candidate = None;
        }
        if self
            .last
            .as_ref()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) >= RETENTION)
        {
            self.last = None;
        }
    }

    fn offer(&mut self, bytes: &[u8], now: Instant) {
        use sha2::{Digest, Sha256};
        if self.phase != WatchStatus::Watching {
            return;
        }
        self.expire(now);
        let Some(link) = filtered_link(bytes, self.https_only) else {
            return;
        };
        let digest: [u8; 32] = Sha256::digest(link.as_bytes()).into();
        if self.last.as_ref().is_none_or(|(_, last)| *last != digest) {
            self.last = Some((now, digest));
            self.candidate = Some((now, link.to_owned()));
        }
    }
}

fn filtered_link(bytes: &[u8], https_only: bool) -> Option<&str> {
    if bytes.len() > MAX_LINK_BYTES {
        return None;
    }
    let link = std::str::from_utf8(bytes)
        .ok()?
        .trim_matches([' ', '\r', '\n']);
    let (scheme, rest) = link.split_once("://")?;
    if !(scheme.eq_ignore_ascii_case("https") || !https_only && scheme.eq_ignore_ascii_case("http"))
        || link.chars().any(|c| c.is_control() || c.is_whitespace())
        || link.contains(['?', '#', '\\'])
        || rest.split('/').next()?.contains('@')
    {
        return None;
    }
    let url = url::Url::parse(link).ok()?;
    (url.host().is_some() && !rest.starts_with('/')).then_some(link)
}

type Worker = fn(&Arc<Mutex<State>>) -> Result<(), Box<dyn std::error::Error>>;

fn remote_session() -> bool {
    ["SSH_CONNECTION", "SSH_TTY", "SSH_CLIENT"]
        .iter()
        .any(|key| std::env::var_os(key).is_some())
}

fn platform_watch() -> Option<Worker> {
    if remote_session() {
        return None;
    }
    #[cfg(target_os = "linux")]
    {
        x11::local_session().then_some(x11::watch)
    }
    #[cfg(windows)]
    {
        Some(windows::watch)
    }
    #[cfg(target_os = "macos")]
    {
        Some(mac::watch)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

#[derive(Default)]
pub struct ClipboardWatch {
    state: Arc<Mutex<State>>,
    worker: Option<JoinHandle<()>>,
}

impl ClipboardWatch {
    pub fn status(&self) -> WatchStatus {
        let mut state = self.state.lock().unwrap_or_else(|err| err.into_inner());
        state.expire(Instant::now());
        if state.candidate.is_some() {
            WatchStatus::Candidate
        } else if state.phase == WatchStatus::Off
            && self.worker.as_ref().is_some_and(|w| !w.is_finished())
        {
            WatchStatus::Stopping
        } else {
            state.phase
        }
    }

    pub fn https_only(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .https_only
    }

    pub fn change_filter(&self) {
        let mut state = self.state.lock().unwrap_or_else(|err| err.into_inner());
        state.https_only = !state.https_only;
        state.candidate = None;
        state.last = None;
    }

    /// Apply an already observed candidate to a local draft. Retain it on a
    /// busy editor or full draft. Never call IPC from this closure.
    pub fn review(&self, apply: impl FnOnce(&str) -> bool) -> bool {
        let candidate = {
            let mut state = self.state.lock().unwrap_or_else(|err| err.into_inner());
            state.expire(Instant::now());
            state.candidate.clone()
        };
        let Some((_, ref value)) = candidate else {
            return false;
        };
        if !apply(value) {
            return false;
        }
        let mut state = self.state.lock().unwrap_or_else(|err| err.into_inner());
        if state.candidate == candidate {
            state.candidate = None;
        }
        true
    }

    pub fn stop(&mut self) {
        let mut state = self.state.lock().unwrap_or_else(|err| err.into_inner());
        let https_only = state.https_only;
        *state = State {
            https_only,
            ..State::default()
        };
        drop(state);
        if let Some(worker) = &self.worker {
            worker.thread().unpark();
        }
    }

    pub fn start(&mut self) {
        if self.status().enabled() || self.worker.as_ref().is_some_and(|w| !w.is_finished()) {
            return;
        }
        let state = Arc::new(Mutex::new(State {
            phase: WatchStatus::Starting,
            https_only: self.https_only(),
            ..State::default()
        }));
        self.state = state.clone();
        if let Some(watch) = platform_watch() {
            let result = std::thread::Builder::new()
                .name("liquid-clipboard".into())
                .spawn(move || {
                    if let Err(error) = watch(&state) {
                        let mut state = state.lock().unwrap_or_else(|err| err.into_inner());
                        if state.phase != WatchStatus::Off {
                            state.candidate = None;
                            state.phase = if error
                                .downcast_ref::<std::io::Error>()
                                .is_some_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied)
                            {
                                WatchStatus::Permission
                            } else {
                                WatchStatus::Failed
                            };
                        }
                    }
                });
            if let Ok(worker) = result {
                self.worker = Some(worker);
            } else {
                self.state
                    .lock()
                    .unwrap_or_else(|err| err.into_inner())
                    .phase = WatchStatus::Failed;
            }
            return;
        }
        self.state
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .phase = WatchStatus::Unavailable;
    }
}

impl Drop for ClipboardWatch {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_privacy_and_literal_url() {
        for denied in [
            "https://u:p@host/a",
            "https://@host/a",
            "http://host?sig=x",
            "https://host/#id",
            "data:blob",
            "secret",
            "https://a/\nhttps://b/",
            "https://a/\tdata",
            "https://example.test/a b",
            "http:////example.test/a",
            "http://a\\@b/x",
            "ftp://host/path",
        ] {
            assert!(filtered_link(denied.as_bytes(), false).is_none());
        }
        assert!(filtered_link(&[b'a'; MAX_LINK_BYTES + 1], false).is_none());
        assert_eq!(
            filtered_link(b" HTTPS://example.test/A%2Fb\r\n", true),
            Some("HTTPS://example.test/A%2Fb")
        );
        assert!(filtered_link(b"http://127.0.0.1/a", true).is_none());
        assert_eq!(
            filtered_link(b"http://127.0.0.1/a", false),
            Some("http://127.0.0.1/a")
        );
    }

    #[test]
    fn one_slot_duplicate_expiry_and_suspension() {
        let mut watch = ClipboardWatch::default();
        let now = Instant::now();
        {
            let mut s = watch.state.lock().unwrap();
            s.offer(b"http://a/x", now);
            assert!(s.candidate.is_none());
            s.phase = WatchStatus::Watching;
            s.offer(b"http://a/x", now);
            s.offer(b"https://b/y", now);
        }
        assert!(!watch.review(|_| false));
        assert!(watch.review(|v| v == "https://b/y"));
        {
            let mut s = watch.state.lock().unwrap();
            s.offer(b"https://b/y", now);
            assert!(s.candidate.is_none());
            s.offer(b"https://b/z", now);
            s.expire(now + RETENTION);
            assert!(s.candidate.is_none());
            s.offer(b"https://b/z", now + RETENTION);
            assert!(s.candidate.is_some());
        }
        watch.change_filter();
        assert!(watch.https_only());
        watch.stop();
        assert_eq!(watch.status(), WatchStatus::Off);
    }
}
