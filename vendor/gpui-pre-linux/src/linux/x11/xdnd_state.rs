//! XDND v3–5 target negotiation (independent of a live server or toolkit).
use std::time::{Duration, Instant};

pub(crate) const WAIT: Duration = Duration::from_secs(2);

#[derive(Clone, Copy)]
pub(crate) struct Request {
    pub window: u32,
    pub time: u32,
    pub deadline: Instant,
}

#[derive(Clone, Copy)]
pub(crate) struct Gesture {
    pub source: u32,
    pub target: u32,
    pub version: u8,
    pub mime: u32,
    pub position: Option<((f32, f32), u32)>,
    pub request: Option<Request>,
}

impl Gesture {
    pub fn new(source: u32, target: u32, version: u8, mime: u32) -> Self {
        Self {
            source,
            target,
            version,
            mime,
            position: None,
            request: None,
        }
    }
    pub fn matches(self, source: u32, target: u32) -> bool {
        self.source == source && self.target == target
    }
    pub fn position(&mut self, pos: Option<(f32, f32)>, time: u32, copy: bool) -> bool {
        if self.request.is_some() {
            return false;
        }
        self.position = pos
            .filter(|_| (3..=5).contains(&self.version) && copy && self.mime != 0 && time != 0)
            .map(|pos| (pos, time));
        self.position.is_some()
    }
    pub fn can_request(self, time: u32) -> bool {
        self.request.is_none()
            && time != 0
            && self
                .position
                .is_some_and(|(_, last)| time.wrapping_sub(last) < (1 << 31))
    }
    pub fn notified(self, selection: u32, property: u32, received: [u32; 5]) -> bool {
        let [requestor, time, mime, offered_selection, offered_property] = received;
        self.request
            .is_some_and(|r| r.window == requestor && r.time == time)
            && mime == self.mime
            && offered_selection == selection
            && (offered_property == 0 || offered_property == property)
    }
}

pub(crate) fn property_complete(
    format: u8,
    kind: u32,
    expected: u32,
    remaining: u32,
    length: usize,
    cap: usize,
) -> bool {
    format == 8 && kind == expected && remaining == 0 && length <= cap
}

pub(crate) fn root_position(packed: u32) -> (i16, i16) {
    ((packed >> 16) as i16, packed as i16)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn position_is_an_offer_not_a_request_and_timestamps_wrap() {
        let mut g = Gesture::new(10, 20, 5, 42);
        assert!(!g.can_request(100));
        assert!(g.position(Some((-1., 2.)), u32::MAX - 1, true));
        assert!(g.can_request(1));
        assert!(!g.can_request(u32::MAX - 2));
        assert!(!g.can_request(0));
        assert!(g.request.is_none());
        assert!(!g.position(None, 1, true));
        assert!(!g.can_request(2));
        assert!(!g.position(Some((0., 0.)), 2, false));
        assert!(!Gesture::new(1, 2, 6, 42).position(Some((0., 0.)), 2, true));
        assert_eq!(root_position(0xfff0_fff8), (-16, -8));
    }
    #[test]
    fn a_conversion_cannot_consume_another_source_window_or_stale_selection() {
        let mut g = Gesture::new(10, 20, 5, 42);
        assert!(g.matches(10, 20));
        assert!(!g.matches(11, 20));
        assert!(!g.matches(10, 21));
        g.position(Some((1., 2.)), 100, true);
        g.request = Some(Request {
            window: 51,
            time: 100,
            deadline: Instant::now() + WAIT,
        });
        assert!(g.request.unwrap().deadline > Instant::now());
        assert!(!g.can_request(101));
        assert!(!g.position(Some((3., 4.)), 103, true));
        assert_eq!(g.position, Some(((1., 2.), 100)));
        assert!(g.notified(1, 2, [51, 100, 42, 1, 2]));
        assert!(g.notified(1, 2, [51, 100, 42, 1, 0]));
        for receipt in [
            [50, 100, 42, 1, 2],
            [51, 99, 42, 1, 2],
            [51, 100, 43, 1, 2],
            [51, 100, 42, 3, 2],
            [51, 100, 42, 1, 3],
        ] {
            assert!(!g.notified(1, 2, receipt));
        }
        assert!(!Gesture::new(10, 20, 5, 42).notified(1, 2, [51, 100, 42, 1, 2]));
    }
    #[test]
    fn truncated_or_incremental_conversion_never_commits_a_prefix() {
        assert!(property_complete(8, 42, 42, 0, 65536, 65536));
        for (format, kind, remaining, len) in [
            (32, 42, 0, 4),
            (32, 9, 0, 4),
            (8, 9, 0, 1),
            (8, 42, 1, 65536),
            (8, 42, 0, 65537),
        ] {
            assert!(!property_complete(format, kind, 42, remaining, len, 65536));
        }
    }
}
