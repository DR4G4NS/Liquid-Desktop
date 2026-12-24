//! Monotonic wall time with at least one blocked range producer.
//! Concurrent waits and waits crossing a sampling boundary are counted once.
use std::{
    mem,
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct WriterPressure(Mutex<Clock>);

#[derive(Default)]
struct Clock {
    waiting: usize,
    occupied_since: Option<Instant>,
    sample: WaitSample,
}

#[derive(Default)]
pub(super) struct WaitSample {
    pub(super) blocked: Duration,
    pub(super) longest_completed: Duration,
    pub(super) started: u64,
}

impl WaitSample {
    /// Reserve one eighth of an observation window for transient writer stalls.
    /// The scheduler still needs two consecutive full pressure windows to back off.
    pub(super) fn sustained(&self, elapsed: Duration) -> bool {
        !elapsed.is_zero() && self.blocked >= elapsed / 8
    }
}

impl Clock {
    fn begin(&mut self, now: Instant) {
        if self.waiting == 0 {
            self.occupied_since = Some(now);
        }
        self.waiting += 1;
        self.sample.started += 1;
    }

    fn account_until(&mut self, now: Instant) {
        if let Some(since) = &mut self.occupied_since {
            self.sample.blocked += now.duration_since(*since);
            *since = now;
        }
    }

    fn end(&mut self, began: Instant, now: Instant) {
        self.waiting -= 1;
        self.sample.longest_completed =
            self.sample.longest_completed.max(now.duration_since(began));
        if self.waiting == 0 {
            self.account_until(now);
            self.occupied_since = None;
        }
    }

    fn sample(&mut self, now: Instant) -> WaitSample {
        self.account_until(now);
        mem::take(&mut self.sample)
    }
}

impl WriterPressure {
    pub(super) fn waiting(&self) -> WriterWait<'_> {
        let mut clock = self.0.lock().unwrap_or_else(|poison| poison.into_inner());
        let began = Instant::now();
        clock.begin(began);
        WriterWait {
            pressure: self,
            began,
        }
    }

    pub(super) fn sample(&self) -> (Instant, WaitSample) {
        let mut clock = self.0.lock().unwrap_or_else(|poison| poison.into_inner());
        let end = Instant::now();
        (end, clock.sample(end))
    }
}

pub(super) struct WriterWait<'a> {
    pressure: &'a WriterPressure,
    began: Instant,
}

impl Drop for WriterWait<'_> {
    fn drop(&mut self) {
        let mut clock = self
            .pressure
            .0
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        clock.end(self.began, Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_overlapping_stalls_across_a_boundary_are_only_charged_once() {
        let start = Instant::now();
        let ms = |n| start + Duration::from_millis(n);
        let mut clock = Clock::default();
        clock.begin(ms(1970));
        clock.begin(ms(1985));
        let first = clock.sample(ms(2000));
        assert_eq!(first.blocked, Duration::from_millis(30));
        assert_eq!(first.started, 2);
        assert!(!first.sustained(Duration::from_secs(2)));
        clock.end(ms(1970), ms(2010));
        clock.end(ms(1985), ms(2035));
        let second = clock.sample(ms(4000));
        assert_eq!(second.blocked, Duration::from_millis(35));
        assert_eq!(second.longest_completed, Duration::from_millis(50));
        assert!(!second.sustained(Duration::from_secs(2)));
    }

    #[test]
    fn uninterrupted_full_writer_queue_is_visible_in_each_window_before_the_send_finishes() {
        let start = Instant::now();
        let mut clock = Clock::default();
        clock.begin(start);
        for n in 1..=2 {
            let sample = clock.sample(start + Duration::from_secs(2 * n));
            assert_eq!(sample.blocked, Duration::from_secs(2));
            assert!(sample.sustained(Duration::from_secs(2)));
            assert_eq!(sample.longest_completed, Duration::ZERO);
        }
        clock.end(start, start + Duration::from_secs(4));
        assert_eq!(
            clock.sample(start + Duration::from_secs(6)).blocked,
            Duration::ZERO
        );
    }
}
