//! Pure weekly-calendar forecasts over a pinned IANA provider. No clocks,
//! timers, jobs, persistence or profile-control effects are owned here.
use jiff::{Span, Timestamp, civil::Date, civil::DateTime, tz::AmbiguousOffset, tz::TimeZone};
use liquid_protocol::{
    MAX_SCHEDULE_PREVIEW, MAX_SCHEDULE_TIMESTAMP_MS, MIN_SCHEDULE_TIMESTAMP_MS, Problem,
    ScheduleEdgeKind, SchedulePosition, SchedulePreview, ScheduleTransition, Uuid, WeeklySchedule,
};
use sha2::{Digest, Sha256};

mod tzdb;

const HORIZON_DAYS: i64 = 32;
const MAX_WINDOWS: usize = 65;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Interval {
    start: Timestamp,
    end: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Endpoint {
    At(Timestamp),
    Gap,
    OutsideRange,
}

/// Forecasts the effective union of selected weekly windows. Intervals are
/// half-open [start,end), so an exact closing instant is already disallowed.
/// The stamp is independent of request nonce, limit and wall-clock sampling;
/// it remains valid until an effective boundary or its spec/data changes.
pub fn preview(
    request_id: Uuid,
    spec: WeeklySchedule,
    now_ms: i64,
    limit: u8,
) -> Result<SchedulePreview, Problem> {
    spec.validate_structural()?;
    if request_id.is_nil() {
        return Err(Problem::new(
            "invalid_schedule_request",
            "La vista previa necesita una solicitud identificada",
            "Conserva el horario y solicita otra vista previa con un identificador nuevo",
        ));
    }
    if limit == 0 || usize::from(limit) > MAX_SCHEDULE_PREVIEW {
        return Err(Problem::new(
            "invalid_schedule_preview_limit",
            "La vista previa admite entre una y cuatro transiciones",
            "Solicita de una a cuatro transiciones sin cambiar el horario",
        ));
    }
    if !(MIN_SCHEDULE_TIMESTAMP_MS..=MAX_SCHEDULE_TIMESTAMP_MS).contains(&now_ms) {
        return Err(range_problem());
    }
    let now = Timestamp::from_millisecond(now_ms).map_err(|_| range_problem())?;
    let zone = tzdb::zone(&spec.zone)?;
    let today = zone.to_datetime(now).date();
    if !(1..=9999).contains(&today.year()) {
        return Err(range_problem());
    }

    let mut intervals = Vec::with_capacity(MAX_WINDOWS);
    let mut omitted_windows = 0u16;
    for offset in -HORIZON_DAYS..=HORIZON_DAYS {
        let Some(start_date) = shift_date(today, offset) else {
            continue;
        };
        let weekday = start_date.weekday().to_monday_zero_offset();
        if spec.days & (1u8 << weekday) == 0 {
            continue;
        }
        let end_date = if spec.end_minute < spec.start_minute {
            let Some(date) = shift_date(start_date, 1) else {
                continue;
            };
            date
        } else {
            start_date
        };
        // The structural validator has bounded both minute values. Date::at
        // therefore receives valid hour/minute values, including year edges.
        let start_local = minute_on(start_date, spec.start_minute);
        let end_local = minute_on(end_date, spec.end_minute);
        let (start, end) = match (endpoint(&zone, start_local), endpoint(&zone, end_local)) {
            // Skip the whole window if EITHER endpoint lies in a gap. Keeping
            // one endpoint would leave an unrelated week-long open interval.
            (Endpoint::Gap, _) | (_, Endpoint::Gap) => {
                omitted_windows += 1;
                continue;
            }
            (Endpoint::OutsideRange, _) | (_, Endpoint::OutsideRange) => continue,
            (Endpoint::At(start), Endpoint::At(end)) => (start, end),
        };
        if end <= start {
            return Err(Problem::new(
                "schedule_calendar_window_invalid",
                "La zona convierte esta franja en un intervalo no válido",
                "Revisa los extremos y la zona del horario antes de activarlo",
            ));
        }
        intervals.push(Interval { start, end });
    }

    let merged = merge_intervals(intervals);
    let mut current = None;
    let mut next = Vec::with_capacity(usize::from(limit));
    for interval in merged {
        for (at, kind) in [
            (interval.start, ScheduleEdgeKind::Open),
            (interval.end, ScheduleEdgeKind::Close),
        ] {
            let edge = transition(&zone, at, kind);
            if at <= now {
                current = Some(edge);
            } else if next.len() < usize::from(limit) {
                next.push(edge);
            }
        }
    }
    let Some(last_transition) = current else {
        return Err(horizon_problem());
    };
    if next.len() != usize::from(limit) {
        return Err(horizon_problem());
    }
    let spec_digest = spec.digest();
    let result = SchedulePreview {
        request_id,
        spec,
        stamp: stamp(&spec_digest, &last_transition),
        spec_digest,
        tzdb_version: tzdb::VERSION.to_owned(),
        tzdb_sha256: tzdb::DATA_SHA.to_owned(),
        computed_at_ms: now_ms,
        current: SchedulePosition {
            allowed: last_transition.kind == ScheduleEdgeKind::Open,
            last_transition,
        },
        next,
        omitted_windows,
    };
    result.validate_structural()?;
    Ok(result)
}

fn shift_date(date: Date, days: i64) -> Option<Date> {
    date.checked_add(Span::new().days(days))
        .ok()
        .filter(|date| (1..=9999).contains(&date.year()))
}

fn minute_on(date: Date, minute: u16) -> DateTime {
    date.at((minute / 60) as i8, (minute % 60) as i8, 0, 0)
}

fn endpoint(zone: &TimeZone, local: DateTime) -> Endpoint {
    let ambiguous = zone.to_ambiguous_timestamp(local);
    let timestamp = match ambiguous.offset() {
        AmbiguousOffset::Gap { .. } => return Endpoint::Gap,
        AmbiguousOffset::Fold { .. } => ambiguous.earlier(),
        AmbiguousOffset::Unambiguous { .. } => ambiguous.unambiguous(),
    };
    // In pinned Jiff0.2.38, earlier() only selects an offset and invokes
    // Offset::to_timestamp. unambiguous() does the same after its Gap/Fold
    // checks, already excluded by our dispatch. That conversion can fail only
    // outside Timestamp bounds; it is NOT a DST gap or an unknown-zone error.
    // Sources: jiff/src/tz/ambiguous.rs earlier()/unambiguous(), offset.rs
    // to_timestamp(); jiff-core0.1.1/src/tz/offset.rs to_timestamp() checks
    // UnixEpochSeconds. MAX is9999-12-30T22:00:00.999999999Z, deliberately
    // narrower than civil Date::MAX so every legal offset remains convertible.
    match timestamp {
        Ok(at) if timestamp_in_range(at) => Endpoint::At(at),
        Ok(_) | Err(_) => Endpoint::OutsideRange,
    }
}

fn timestamp_in_range(timestamp: Timestamp) -> bool {
    (MIN_SCHEDULE_TIMESTAMP_MS..=MAX_SCHEDULE_TIMESTAMP_MS).contains(&timestamp.as_millisecond())
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable_by_key(|interval| (interval.start, interval.end));
    let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());
    for interval in intervals {
        if let Some(previous) = merged.last_mut()
            && interval.start <= previous.end
        {
            previous.end = previous.end.max(interval.end);
        } else {
            merged.push(interval);
        }
    }
    merged
}

fn transition(zone: &TimeZone, at: Timestamp, kind: ScheduleEdgeKind) -> ScheduleTransition {
    ScheduleTransition {
        at_ms: at.as_millisecond(),
        kind,
        local: zone.to_datetime(at).to_string(),
        offset_seconds: zone.to_offset(at).seconds(),
    }
}

fn stamp(spec_digest: &str, latest: &ScheduleTransition) -> String {
    let mut digest = Sha256::new();
    digest.update(b"liquid-schedule-preview-stamp-v1\0");
    digest.update(spec_digest.as_bytes());
    digest.update(b"\0");
    digest.update(tzdb::DATA_SHA.as_bytes());
    digest.update(b"\0");
    digest.update(latest.at_ms.to_be_bytes());
    digest.update([match latest.kind {
        ScheduleEdgeKind::Open => 0u8,
        ScheduleEdgeKind::Close => 1u8,
    }]);
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn range_problem() -> Problem {
    Problem::new(
        "schedule_calendar_out_of_range",
        "La fecha del reloj o su conversión local excede el rango representable del calendario",
        "Revisa la fecha; tanto el instante UTC como las transiciones locales deben poder representarse antes de activar el horario",
    )
}

fn horizon_problem() -> Problem {
    Problem::new(
        "schedule_calendar_horizon",
        "No hay una transición anterior y suficientes futuras dentro del horizonte de 32 días",
        "Revisa la fecha y los extremos del horario; conserva el borrador sin activar efectos",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{FoldPolicy, GapPolicy, MisfirePolicy};

    fn spec(zone: &str, days: u8, start: u16, end: u16) -> WeeklySchedule {
        WeeklySchedule {
            days,
            start_minute: start,
            end_minute: end,
            zone: zone.to_owned(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        }
    }

    fn ms(utc: &str) -> i64 {
        utc.parse::<Timestamp>().unwrap().as_millisecond()
    }

    fn forecast(spec: WeeklySchedule, now: &str) -> SchedulePreview {
        preview(Uuid::new_v4(), spec, ms(now), 4).unwrap()
    }

    #[test]
    fn overnight_window_uses_its_selected_start_day() {
        let result = forecast(
            spec("Europe/London", 1, 22 * 60, 2 * 60),
            "2026-11-03T01:00:00Z",
        );
        assert!(result.current.allowed);
        assert_eq!(
            result.current.last_transition.at_ms,
            ms("2026-11-02T22:00:00Z")
        );
        assert_eq!(result.next[0].at_ms, ms("2026-11-03T02:00:00Z"));
        assert_eq!(result.next[0].kind, ScheduleEdgeKind::Close);
        assert_eq!(result.next[1].at_ms, ms("2026-11-09T22:00:00Z"));
        assert_eq!(result.omitted_windows, 0);
    }

    #[test]
    fn endpoints_are_half_open_and_future_is_strict() {
        let weekly = spec("Europe/London", 64, 9 * 60, 10 * 60);
        let opened = forecast(weekly.clone(), "2026-11-01T09:00:00Z");
        assert!(opened.current.allowed);
        assert_eq!(opened.current.last_transition.at_ms, opened.computed_at_ms);
        assert_eq!(opened.next[0].at_ms, ms("2026-11-01T10:00:00Z"));
        let closed = forecast(weekly, "2026-11-01T10:00:00Z");
        assert!(!closed.current.allowed);
        assert_eq!(closed.current.last_transition.at_ms, closed.computed_at_ms);
        assert!(
            closed
                .next
                .iter()
                .all(|edge| edge.at_ms > closed.computed_at_ms)
        );
    }

    #[test]
    fn either_gap_endpoint_omits_the_whole_london_window() {
        for (start, end, now) in [
            (90, 180, "2016-03-27T02:30:00Z"),
            (30, 90, "2016-03-27T00:45:00Z"),
        ] {
            let result = forecast(spec("Europe/London", 64, start, end), now);
            assert!(!result.current.allowed);
            assert_eq!(result.omitted_windows, 1);
            assert!(result.current.last_transition.at_ms < ms("2016-03-27T00:00:00Z"));
            assert!(result.next[0].at_ms > ms("2016-03-28T00:00:00Z"));
        }
    }

    #[test]
    fn both_london_fold_endpoints_choose_earlier_without_reopening() {
        let weekly = spec("Europe/London", 64, 75, 105);
        let first = forecast(weekly.clone(), "2016-10-30T00:30:00Z");
        assert!(first.current.allowed);
        assert_eq!(
            first.current.last_transition.at_ms,
            ms("2016-10-30T00:15:00Z")
        );
        assert_eq!(first.next[0].at_ms, ms("2016-10-30T00:45:00Z"));
        assert_eq!(first.next[0].local, "2016-10-30T01:45:00");
        assert_eq!(first.next[0].offset_seconds, 3600);
        let repeated_local = forecast(weekly, "2016-10-30T01:30:00Z");
        assert!(!repeated_local.current.allowed);
        assert_eq!(repeated_local.next[0].at_ms, ms("2016-11-06T01:15:00Z"));
    }

    #[test]
    fn lord_howe_uses_its_real_thirty_minute_gap_and_fold() {
        let gap = forecast(
            spec("Australia/Lord_Howe", 64, 135, 195),
            "2024-10-05T15:45:00Z",
        );
        assert!(!gap.current.allowed);
        assert_eq!(gap.omitted_windows, 1);
        assert_eq!(gap.next[0].at_ms, ms("2024-10-12T15:15:00Z"));
        let weekly = spec("Australia/Lord_Howe", 64, 95, 115);
        let fold = forecast(weekly.clone(), "2024-04-06T14:45:00Z");
        assert!(fold.current.allowed);
        assert_eq!(
            fold.current.last_transition.at_ms,
            ms("2024-04-06T14:35:00Z")
        );
        assert_eq!(fold.next[0].at_ms, ms("2024-04-06T14:55:00Z"));
        assert_eq!(fold.next[0].offset_seconds, 39600);
        assert!(!forecast(weekly, "2024-04-06T15:15:00Z").current.allowed);
    }

    #[test]
    fn cuba_2026f_has_no_cancelled_fallback_fold() {
        let weekly = spec("America/Havana", 64, 15, 45);
        let result = forecast(weekly.clone(), "2026-11-01T04:30:00Z");
        assert!(result.current.allowed);
        assert_eq!(
            result.current.last_transition.at_ms,
            ms("2026-11-01T04:15:00Z")
        );
        assert_eq!(result.next[0].at_ms, ms("2026-11-01T04:45:00Z"));
        assert_eq!(result.next[0].offset_seconds, -14400);
        assert_eq!(result.omitted_windows, 0);
        let later = forecast(weekly, "2026-11-01T05:30:00Z");
        assert!(!later.current.allowed);
        assert_eq!(later.next[0].at_ms, ms("2026-11-08T04:15:00Z"));
    }

    #[test]
    fn overnight_dst_duration_comes_from_civil_endpoints() {
        let result = forecast(
            spec("Europe/London", 127, 23 * 60, 3 * 60),
            "2016-03-27T01:30:00Z",
        );
        assert!(result.current.allowed);
        assert_eq!(
            result.current.last_transition.at_ms,
            ms("2016-03-26T23:00:00Z")
        );
        assert_eq!(result.next[0].at_ms, ms("2016-03-27T02:00:00Z"));
        assert_eq!(result.next[0].offset_seconds, 3600);
        assert_eq!(
            result.next[0].at_ms - result.current.last_transition.at_ms,
            3 * 60 * 60 * 1000
        );
        assert!(
            result
                .next
                .windows(2)
                .all(|edges| edges[0].at_ms < edges[1].at_ms)
        );
    }

    #[test]
    fn apia_skipped_day_omits_both_same_day_and_overnight_windows() {
        let friday = forecast(spec("Pacific/Apia", 16, 540, 600), "2011-12-30T12:00:00Z");
        assert!(!friday.current.allowed);
        assert_eq!(friday.omitted_windows, 1);
        assert_eq!(friday.next[0].at_ms, ms("2012-01-05T19:00:00Z"));
        let thursday_overnight = forecast(
            spec("Pacific/Apia", 8, 22 * 60, 2 * 60),
            "2011-12-30T09:00:00Z",
        );
        assert!(!thursday_overnight.current.allowed);
        assert_eq!(thursday_overnight.omitted_windows, 1);
        assert_eq!(thursday_overnight.next[0].at_ms, ms("2012-01-05T08:00:00Z"));
    }

    #[test]
    fn union_of_real_fold_ranges_retains_only_the_outer_utc_boundaries() {
        let zone = tzdb::zone("Europe/London").unwrap();
        let endpoint = |local: &str| match super::endpoint(&zone, local.parse().unwrap()) {
            Endpoint::At(at) => at,
            other => panic!("Known fold fixture endpoint must exist: {other:?}"),
        };
        // Independent UTC-side checks around the IANA transition: London is
        // already GMT after01:00Z, so civil02:30 maps to UTC02:30, not01:30.
        assert_eq!(
            zone.to_offset("2016-10-30T00:59:59Z".parse().unwrap())
                .seconds(),
            3600
        );
        assert_eq!(
            zone.to_offset("2016-10-30T01:00:00Z".parse().unwrap())
                .seconds(),
            0
        );
        assert_eq!(
            zone.to_datetime("2016-10-30T02:30:00Z".parse().unwrap())
                .to_string(),
            "2016-10-30T02:30:00"
        );
        let intervals = vec![
            Interval {
                start: endpoint("2016-10-30T01:15:00"),
                end: endpoint("2016-10-30T02:15:00"),
            },
            Interval {
                start: endpoint("2016-10-30T01:45:00"),
                end: endpoint("2016-10-30T02:30:00"),
            },
        ];
        let union = merge_intervals(intervals);
        assert_eq!(union.len(), 1);
        assert_eq!(union[0].start.as_millisecond(), ms("2016-10-30T00:15:00Z"));
        assert_eq!(union[0].end.as_millisecond(), ms("2016-10-30T02:30:00Z"));
    }

    #[test]
    fn union_merges_nested_overlapping_and_adjacent_intervals_without_flapping() {
        let timestamp = |value| Timestamp::from_millisecond(value).unwrap();
        let intervals = [(10, 20), (1, 5), (5, 8), (15, 30), (2, 3), (40, 45)]
            .into_iter()
            .map(|(start, end)| Interval {
                start: timestamp(start),
                end: timestamp(end),
            })
            .collect();
        let union = merge_intervals(intervals);
        let endpoints: Vec<_> = union
            .iter()
            .map(|i| (i.start.as_millisecond(), i.end.as_millisecond()))
            .collect();
        assert_eq!(endpoints, [(1, 8), (10, 30), (40, 45)]);
    }

    #[test]
    fn stamp_is_stable_until_an_effective_transition_even_across_sampling_limits() {
        let weekly = spec("Europe/London", 64, 9 * 60, 10 * 60);
        let first = forecast(weekly.clone(), "2026-11-01T09:00:00Z");
        let sampled = preview(
            Uuid::new_v4(),
            weekly.clone(),
            ms("2026-11-01T09:59:59Z"),
            1,
        )
        .unwrap();
        assert_eq!(first.stamp, sampled.stamp);
        assert_eq!(first.spec_digest, sampled.spec_digest);
        let closed = forecast(weekly.clone(), "2026-11-01T10:00:00Z");
        assert_ne!(first.stamp, closed.stamp);
        let changed = forecast(
            spec("Europe/London", 64, 9 * 60, 11 * 60),
            "2026-11-01T09:30:00Z",
        );
        assert_ne!(first.stamp, changed.stamp);
        assert_eq!(first.tzdb_version, "2026f");
        assert_eq!(first.tzdb_sha256, tzdb::DATA_SHA);
    }

    #[test]
    fn rejects_unknown_zone_invalid_spec_request_and_preview_bounds() {
        let now = ms("2026-11-01T09:30:00Z");
        for zone in ["Etc/DoesNotExist", "europe/london"] {
            assert!(preview(Uuid::new_v4(), spec(zone, 127, 540, 600), now, 4).is_err());
        }
        for limit in [0, 5, u8::MAX] {
            assert!(
                preview(
                    Uuid::new_v4(),
                    spec("Europe/London", 127, 540, 600),
                    now,
                    limit
                )
                .is_err()
            );
        }
        assert!(preview(Uuid::nil(), spec("Europe/London", 127, 540, 600), now, 4).is_err());
        assert!(preview(Uuid::new_v4(), spec("Europe/London", 0, 540, 600), now, 4).is_err());
        assert!(preview(Uuid::new_v4(), spec("Europe/London", 127, 540, 540), now, 4).is_err());
    }

    #[test]
    fn timestamp_year_edges_saturate_candidates_and_fail_without_a_full_horizon() {
        let weekly = spec("Europe/London", 127, 540, 600);
        for now in [
            MIN_SCHEDULE_TIMESTAMP_MS - 1,
            MAX_SCHEDULE_TIMESTAMP_MS + 1,
            i64::MIN,
            i64::MAX,
        ] {
            assert!(preview(Uuid::new_v4(), weekly.clone(), now, 4).is_err());
        }
        assert!(preview(Uuid::new_v4(), weekly.clone(), MAX_SCHEDULE_TIMESTAMP_MS, 4).is_err());
        for now in ["0001-01-15T12:00:00Z", "9999-12-15T12:00:00Z"] {
            let result = forecast(weekly.clone(), now);
            assert_eq!(result.next.len(), 4);
            assert!(
                result
                    .next
                    .iter()
                    .all(|edge| edge.at_ms <= MAX_SCHEDULE_TIMESTAMP_MS)
            );
            assert!(result.current.last_transition.at_ms >= MIN_SCHEDULE_TIMESTAMP_MS);
        }
    }

    #[test]
    fn offset_year_edges_skip_only_outside_candidates_and_never_count_them_as_dst_gaps() {
        for (zone, expected_next) in [
            ("America/New_York", "9999-12-16T04:00:00Z"),
            ("Etc/GMT-14", "9999-12-16T09:00:00Z"),
            ("Etc/GMT+12", "9999-12-16T11:00:00Z"),
        ] {
            let result = forecast(spec(zone, 127, 23 * 60, 1439), "9999-12-15T12:00:00Z");
            assert_eq!(result.next[0].at_ms, ms(expected_next));
            assert_eq!(result.next.len(), 4);
            assert_eq!(result.omitted_windows, 0);
        }
        for zone in ["Etc/GMT-14", "Etc/GMT+12"] {
            let weekly = spec(zone, 127, 23 * 60, 1439);
            let valid = forecast(weekly.clone(), "0001-01-15T12:00:00Z");
            assert_eq!(valid.next.len(), 4);
            assert_eq!(valid.omitted_windows, 0);
            for boundary in [
                MIN_SCHEDULE_TIMESTAMP_MS,
                MAX_SCHEDULE_TIMESTAMP_MS,
                Timestamp::MAX.as_millisecond(),
            ] {
                let error = preview(Uuid::new_v4(), weekly.clone(), boundary, 4).unwrap_err();
                assert!(matches!(
                    error.code.as_str(),
                    "schedule_calendar_out_of_range" | "schedule_calendar_horizon"
                ));
            }
        }
        let west = tzdb::zone("Etc/GMT+12").unwrap();
        assert_eq!(
            endpoint(&west, "9999-12-31T23:00:00".parse().unwrap()),
            Endpoint::OutsideRange
        );
        let east = tzdb::zone("Etc/GMT-14").unwrap();
        assert_eq!(
            endpoint(&east, "0001-01-01T09:00:00".parse().unwrap()),
            Endpoint::OutsideRange
        );
    }
}
