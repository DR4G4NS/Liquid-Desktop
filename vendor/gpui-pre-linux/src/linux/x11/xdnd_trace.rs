//! Optional, process-bounded metadata for the private Xvfb fixture. No identifiers
//! or values supplied by the drag source are accepted by this interface.
use std::{
    io::{self, Write},
    sync::{
        OnceLock,
        atomic::{AtomicU16, Ordering},
    },
    time::Instant,
};

const LIMIT: u16 = 128;
const PREFIX: &str = "LIQUID_XDND_TRACE_V1";
#[derive(Debug, Clone, Copy)]
pub(super) enum Mark {
    Enter,
    PositionAccepted,
    PositionRejected,
    Leave,
    TargetCancelled,
    DropIneligible,
    DropOwnerUnavailable,
    RequestArmed,
    ConversionSent,
    RequestFailed,
    TimerExpired,
    ReaderComplete,
    ReaderStale,
    ReaderEventLimit,
    UiDrainUnconfirmed,
    OwnerUnavailableAtDelivery,
    NotifyWrongRequestor,
    NotifyWrongTime,
    NotifyWrongMime,
    NotifyWrongSelection,
    NotifyWrongProperty,
    NotifyMatched,
    DeadlineBeforeRead,
    OwnerUnavailableBeforeRead,
    PropertyAbsent,
    PropertyReadFailed,
    PropertyFormatMismatch,
    PropertyTypeMismatch,
    PropertyTruncated,
    PropertyOverBudget,
    PropertyComplete,
    ParsedLinks,
    ParsedFiles,
    ParsedRejected,
    OwnerUnavailableAfterRead,
    DeadlineAfterRead,
    TargetNotMapped,
    CallbackBlocked,
    CallbackAbsent,
    CallbackEntered,
    PropagatedDefault,
    PropagatedPrevented,
    StoppedDefault,
    StoppedPrevented,
    FinishedCopy,
    FinishedNone,
    TraceLimit,
}
struct Stream {
    start: Instant,
    count: AtomicU16,
}
impl Stream {
    fn next(&self, event: Mark) -> Option<(u16, Mark)> {
        let last = self
            .count
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                (n < LIMIT).then_some(n + 1)
            })
            .ok()?;
        let seq = last + 1;
        Some((
            seq,
            if seq == LIMIT {
                Mark::TraceLimit
            } else {
                event
            },
        ))
    }
}
pub(super) fn mark(event: Mark) {
    static STREAM: OnceLock<Option<Stream>> = OnceLock::new();
    let stream = STREAM.get_or_init(|| {
        (std::env::var_os("LIQUID_PRIVATE_XDND_FIXTURE").as_deref() == Some("1".as_ref())
            && std::env::var_os("LIQUID_XDND_DIAGNOSTIC").as_deref() == Some("1".as_ref()))
        .then(|| Stream {
            start: Instant::now(),
            count: AtomicU16::new(0),
        })
    });
    if let Some(s) = stream
        && let Some((seq, event)) = s.next(event)
    {
        let ms = s.start.elapsed().as_millis().min(i64::MAX as u128);
        let _ = writeln!(io::stderr().lock(), "{PREFIX} {seq} {ms} {event:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trace_has_a_terminal_budget_marker_and_drops_all_further_events() {
        let trace = Stream {
            start: Instant::now(),
            count: AtomicU16::new(0),
        };
        for seq in 1..LIMIT {
            assert!(
                matches!(trace.next(Mark::NotifyMatched), Some((s, Mark::NotifyMatched)) if s == seq)
            );
        }
        assert!(matches!(
            trace.next(Mark::NotifyMatched),
            Some((LIMIT, Mark::TraceLimit))
        ));
        assert!(trace.next(Mark::NotifyMatched).is_none());
    }
}
