use std::time::{Duration, Instant};

/// A failed surface acquisition did not present the scene. Retry presentation
/// on the existing visible-window timer; rebuilding the scene is unnecessary.
/// After five unsuccessful automatic attempts, only normal redraw/expose or
/// becoming visible again can wake it. No timer or callback owns this state.
#[derive(Default)]
pub(super) struct PresentationRetry(Option<Pending>);

struct Pending {
    attempts: usize,
    next: Instant,
}

// First retry: next visible tick. Gaps before the remaining four retries.
const GAPS_MS: [u64; 4] = [32, 128, 512, 1024];

impl PresentationRetry {
    pub(super) fn record(&mut self, presented: bool, now: Instant) {
        if presented {
            self.0 = None;
        } else if self.0.is_none() {
            self.0 = Some(Pending {
                attempts: 0,
                next: now,
            });
        }
    }

    pub(super) fn visible_again(&mut self, now: Instant) {
        if let Some(pending) = &mut self.0 {
            pending.attempts = 0;
            pending.next = now;
        }
    }

    pub(super) fn request(&mut self, visible_live_window: bool, now: Instant) -> bool {
        let Some(pending) = &mut self.0 else {
            return false;
        };
        if !visible_live_window || pending.attempts > GAPS_MS.len() || now < pending.next {
            return false;
        }
        if let Some(delay) = GAPS_MS.get(pending.attempts) {
            pending.next = now + Duration::from_millis(*delay);
        }
        pending.attempts += 1;
        true
    }
}
