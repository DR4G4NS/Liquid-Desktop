//! Human display only. Inputs, IPC values and receipts keep their exact integers.
use crate::{Arg, Locale, format};

const IEC: [(u64, &str); 7] = [
    (1 << 60, "EiB"),
    (1 << 50, "PiB"),
    (1 << 40, "TiB"),
    (1 << 30, "GiB"),
    (1 << 20, "MiB"),
    (1 << 10, "KiB"),
    (1, "B"),
];

fn size(locale: Locale, value: u64, compact: bool, rate: bool) -> String {
    let (divisor, unit) = if compact {
        IEC.into_iter()
            .find(|(size, _)| value >= *size)
            .unwrap_or((1, "B"))
    } else {
        (1, "B")
    };
    if divisor == 1 {
        return format(
            locale,
            if rate {
                "forms-common-rate"
            } else {
                "resources-gui-byte-value"
            },
            &[("value", Arg::Text(&value.to_string()))],
        );
    }
    let amount = {
        // Floor one decimal so an incomplete unit never rounds up to the next.
        // u64::MAX * 10 is representable in u128, including at the EiB boundary.
        let tenths = u128::from(value) * 10 / u128::from(divisor);
        let separator = match locale {
            Locale::Es | Locale::PtBr | Locale::Fr | Locale::De | Locale::It => ',',
            Locale::Ar => '٫',
            _ => '.',
        };
        format!("{}{separator}{}", tenths / 10, tenths % 10)
    };
    format(
        locale,
        if rate {
            "downloads-units-rate"
        } else {
            "downloads-units-size"
        },
        &[("amount", Arg::Text(&amount)), ("unit", Arg::Text(unit))],
    )
}

pub fn exact_bytes(locale: Locale, value: u64) -> String {
    size(locale, value, false, false)
}
pub fn compact_bytes(locale: Locale, value: u64) -> String {
    size(locale, value, true, false)
}
pub fn exact_rate(locale: Locale, bytes_per_second: u64) -> String {
    size(locale, bytes_per_second, false, true)
}
pub fn compact_rate(locale: Locale, bytes_per_second: u64) -> String {
    size(locale, bytes_per_second, true, true)
}

/// An already known duration in whole seconds: callers decide whether an ETA exists.
pub fn duration(locale: Locale, seconds: u64) -> String {
    let sec = (seconds % 60).to_string();
    let min = (seconds / 60 % 60).to_string();
    let hour = (seconds / 3600).to_string();
    let parts = [
        ("seconds", Arg::Text(&sec)),
        ("minutes", Arg::Text(&min)),
        ("hours", Arg::Text(&hour)),
    ];
    let (key, count) = match seconds {
        0..60 => ("downloads-units-seconds", 1),
        60..3600 => ("downloads-units-minutes", 2),
        _ => ("downloads-units-hours", 3),
    };
    format(locale, key, &parts[..count])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visible(value: String) -> String {
        value.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn compact_iec_boundaries_floor_without_overflow_or_unit_promotion() {
        for locale in [Locale::Es, Locale::En] {
            for (value, expected) in [
                (0, "0 B"),
                (1, "1 B"),
                (1023, "1023 B"),
                (1024, "1.0 KiB"),
                (1536, "1.5 KiB"),
                ((1 << 20) - 1, "1023.9 KiB"),
                (1 << 20, "1.0 MiB"),
                (1 << 30, "1.0 GiB"),
                (1 << 40, "1.0 TiB"),
                ((1 << 53) - 1, "7.9 PiB"),
                ((1 << 53) + 1, "8.0 PiB"),
                ((1 << 60) - 1, "1023.9 PiB"),
                (1 << 60, "1.0 EiB"),
                (u64::MAX, "15.9 EiB"),
            ] {
                let expected = match locale {
                    Locale::Es => expected.replace('.', ","),
                    _ => expected.to_owned(),
                };
                assert_eq!(visible(compact_bytes(locale, value)), expected);
                assert_eq!(
                    visible(compact_rate(locale, value)),
                    format!("{expected}/s")
                );
            }
        }
    }

    #[test]
    fn exact_metrics_keep_adjacent_large_values_distinct() {
        for locale in [Locale::Es, Locale::En] {
            for value in [0, 1023, 1024, (1 << 53) - 1, (1 << 53) + 1, u64::MAX] {
                assert_eq!(visible(exact_bytes(locale, value)), format!("{value} B"));
                assert_eq!(visible(exact_rate(locale, value)), format!("{value} B/s"));
            }
        }
    }

    #[test]
    fn durations_keep_every_second_at_minute_hour_and_integer_boundaries() {
        for locale in [Locale::Es, Locale::En] {
            for (seconds, expected) in [
                (0, "0 s"),
                (59, "59 s"),
                (60, "1 min 0 s"),
                (3599, "59 min 59 s"),
                (3600, "1 h 0 min 0 s"),
                (u64::MAX, "5124095576030431 h 0 min 15 s"),
            ] {
                assert_eq!(visible(duration(locale, seconds)), expected);
            }
        }
    }
}
