use crate::{
    Locale, display_value,
    tool_actions::{FormAction, domain_action},
};
use liquid_protocol::{
    Reply,
    automation::AutomationReply as A,
    tool_forms::{Group, Tool},
};
fn label(loc: Locale, id: &str) -> String {
    crate::text(
        loc,
        match id {
            "feeds" => "tools-automation-feeds",
            "feed-preview" => "tools-automation-feed-preview",
            "feed-save" => "tools-automation-feed-save",
            "feed-items" => "tools-automation-feed-items",
            "feed-poll" => "tools-automation-feed-poll",
            "feed-remove" => "tools-automation-feed-remove",
            "hooks" => "tools-automation-hooks",
            "hook-save" => "tools-automation-hook-save",
            "hook-remove" => "tools-automation-hook-remove",
            "deliveries" => "tools-automation-deliveries",
            "conditions" => "tools-automation-conditions",
            "set-conditions" => "tools-automation-set-conditions",
            "stats" => "tools-automation-stats",
            "retention" => "tools-automation-retention",
            "export" => "tools-automation-export",
            "clear-stats" => "tools-automation-clear-stats",
            "result-empty" => "tools-automation-result-empty",
            "result-enabled" => "tools-automation-result-enabled",
            "result-disabled" => "tools-automation-result-disabled",
            "result-unknown" => "tools-automation-result-unknown",
            "result-yes" => "tools-automation-result-yes",
            "result-no" => "tools-automation-result-no",
            "result-none" => "tools-automation-result-none",
            "result-battery" => "tools-automation-result-battery",
            "result-metered" => "tools-automation-result-metered",
            "result-volume" => "tools-automation-result-volume",
            "result-effective" => "tools-automation-result-effective",
            "result-interval" => "tools-automation-result-interval",
            "result-due" => "tools-automation-result-due",
            "result-history" => "tools-automation-result-history",
            "result-rates" => "tools-automation-result-rates",
            "result-coverage" => "tools-automation-result-coverage",
            "result-caps" => "tools-automation-result-caps",
            "result-slots" => "tools-automation-result-slots",
            "result-limit-changes" => "tools-automation-result-limit-changes",
            "result-errors" => "tools-automation-result-errors",
            "result-no-history-sample" => "tools-automation-result-no-history-sample",
            "result-unlimited" => "tools-automation-result-unlimited",
            "result-restore-volume" => "tools-automation-result-restore-volume",
            "result-retained" => "tools-automation-result-retained",
            "result-partial" => "tools-automation-result-partial",
            "result-count" => "tools-automation-result-count",
            "result-useful" => "tools-automation-result-useful",
            "result-durable" => "tools-automation-result-durable",
            "result-payload" => "tools-automation-result-payload",
            "result-retransmit" => "tools-automation-result-retransmit",
            "result-rss" => "tools-automation-result-rss",
            "result-cpu" => "tools-automation-result-cpu",
            "result-hrss" => "tools-automation-result-hrss",
            "result-hcpu" => "tools-automation-result-hcpu",
            "result-helpers" => "tools-automation-result-helpers",
            "result-queue" => "tools-automation-result-queue",
            "result-pending" => "tools-automation-result-pending",
            "result-last" => "tools-automation-result-last",
            "result-review" => "tools-automation-result-review",
            "result-attempts" => "tools-automation-result-attempts",
            "result-removed" => "tools-automation-result-removed",
            "result-exported" => "tools-automation-result-exported",
            "result-st-preview" => "tools-automation-result-st-preview",
            "result-st-review" => "tools-automation-result-st-review",
            "result-st-updated" => "tools-automation-result-st-updated",
            "result-st-pending" => "tools-automation-result-st-pending",
            "result-st-delivered" => "tools-automation-result-st-delivered",
            "result-st-failed" => "tools-automation-result-st-failed",
            "result-st-cancelled" => "tools-automation-result-st-cancelled",
            _ => "tools-automation-result-unknown",
        },
    )
}
pub fn rows(reply: &Reply, locale: crate::Locale) -> Option<Vec<String>> {
    let Reply::Automation(r) = reply else {
        return None;
    };
    let loc = locale;
    let t = |s: &str| label(loc, &format!("result-{s}"));
    let pair = |k: &str, v: String| format!("{} · {}", t(k), display_value(&v));
    let flag = |v| t(if v { "enabled" } else { "disabled" });
    let tri = |v| {
        t(match v {
            Some(true) => "yes",
            Some(false) => "no",
            None => "unknown",
        })
    };
    let status = |v: &str| t(&format!("st-{v}"));
    let number = |v: Option<u64>| v.map_or_else(|| t("unknown"), |n| n.to_string());
    let mut out = match r {
        A::Feeds(xs) => xs
            .iter()
            .map(|x| {
                format!(
                    "{} · {} · {} · {} · {} · {}{}",
                    display_value(&x.name),
                    x.id,
                    display_value(&x.origin),
                    flag(x.enabled),
                    pair("interval", x.interval_seconds.to_string()),
                    pair("due", x.due.to_string()),
                    x.last_error
                        .as_ref()
                        .map(|e| format!(" · {}", display_value(e)))
                        .unwrap_or_default()
                )
            })
            .collect(),
        A::Items(xs) => xs
            .iter()
            .map(|x| {
                format!(
                    "{} · {} · {}{}",
                    display_value(&x.title),
                    display_value(&x.origin),
                    status(&x.status),
                    x.batch_id
                        .map(|id| format!(" · {}", pair("review", id.to_string())))
                        .unwrap_or_default()
                )
            })
            .collect(),
        A::Hooks(xs) => xs
            .iter()
            .map(|x| {
                format!(
                    "{} · {} · {} · {}",
                    display_value(&x.name),
                    x.id,
                    display_value(&x.origin),
                    flag(x.enabled)
                )
            })
            .collect(),
        A::Deliveries(xs) => xs
            .iter()
            .map(|x| {
                format!(
                    "{} · {} · {} · {}{}",
                    x.event_id,
                    status(&x.status),
                    pair("attempts", x.attempts.to_string()),
                    pair("due", x.next_attempt.to_string()),
                    x.last_error
                        .as_ref()
                        .map(|e| format!(" · {}", display_value(e)))
                        .unwrap_or_default()
                )
            })
            .collect(),
        A::Conditions(c) => {
            let mut rows = vec![
                pair("battery", tri(c.on_battery)),
                pair("metered", tri(c.metered)),
                pair("volume", tri(Some(c.volume_available))),
                pair(
                    "effective",
                    c.effective_cap.map_or_else(|| t("none"), |b| b.to_string()),
                ),
            ];
            if c.policy.required_volume.is_some() && !c.volume_available {
                rows.push(t("restore-volume"));
            }
            rows
        }
        A::Stats(s) => {
            let fields = [
                ("retained", Some(u64::from(s.retention_days))),
                ("count", Some(s.published_files)),
                ("partial", Some(s.incomplete_http_durable_bytes)),
                ("useful", Some(s.useful_bytes)),
                ("durable", Some(s.durable_bytes)),
                ("payload", Some(s.session_network_payload_bytes)),
                ("retransmit", Some(s.session_retransmitted_range_bytes)),
                ("rss", s.daemon_rss_bytes),
                ("cpu", s.daemon_cpu_ms),
                ("hrss", s.helper_rss_bytes),
                ("hcpu", s.helper_cpu_ms),
                ("helpers", s.helper_count.map(u64::from)),
                ("queue", Some(s.queued_hooks.into())),
                ("pending", Some(s.pending_items.into())),
            ];
            let mut rows: Vec<_> = fields
                .into_iter()
                .map(|(k, v)| pair(k, number(v)))
                .collect();
            if let Some(code) = &s.last_background_error {
                rows.push(pair("last", code.clone()));
            }
            if !s.history.is_empty() {
                rows.push(t("history"));
            }
            for day in &s.history {
                let date = day
                    .unix_day
                    .checked_mul(86400)
                    .and_then(|ts| time::OffsetDateTime::from_unix_timestamp(ts).ok())
                    .map_or_else(|| day.unix_day.to_string(), |ts| ts.date().to_string());
                rows.push(format!("{date} · {} B", day.accounted_payload_bytes));
                let Some(observed) = &day.observation else {
                    rows.push(t("no-history-sample"));
                    continue;
                };
                rows.push(pair(
                    "rates",
                    format!(
                        "{} · {} · {}",
                        number(observed.mean_payload_bps),
                        number(observed.last_payload_bps),
                        number(observed.peak_payload_bps)
                    ),
                ));
                rows.push(pair(
                    "coverage",
                    format!(
                        "{} · {}",
                        observed.observed_payload_bytes, observed.observed_duration_ms
                    ),
                ));
                if let Some(limits) = &observed.last_limits {
                    let rate = |v: Option<u64>| v.map_or_else(|| t("unlimited"), |n| n.to_string());
                    rows.push(pair(
                        "caps",
                        format!(
                            "{} · {}",
                            rate(limits.global_bytes_per_second),
                            rate(limits.host_bytes_per_second)
                        ),
                    ));
                    rows.push(pair(
                        "slots",
                        format!(
                            "{} · {}/{} · {}",
                            limits.active_jobs,
                            limits.global_streams,
                            limits.host_streams,
                            limits.volume_writers
                        ),
                    ));
                    rows.push(pair("limit-changes", observed.limit_changes.to_string()));
                } else {
                    rows.push(pair("caps", t("unknown")));
                }
                rows.push(pair("errors", observed.automation_errors.to_string()));
            }
            rows
        }
        A::Removed { id } => vec![pair("removed", id.to_string())],
        A::Exported { path } => vec![pair("exported", path.to_string_lossy().into_owned())],
    };
    if out.is_empty() {
        out.push(t("empty"));
    }
    Some(out)
}
pub fn actions(
    reply: &Reply,
    _tool: Tool,
    _values: &[String],
    locale: crate::Locale,
) -> Vec<FormAction> {
    let Reply::Automation(r) = reply else {
        return vec![];
    };
    let loc = locale;
    let mut out = vec![];
    let mut add = |op: &str, title: &str, fields: &[(&str, &str)]| {
        out.push(domain_action(
            Group::Automation,
            op,
            format!("{} {title}", label(loc, op)),
            fields,
        ))
    };
    match r {
        A::Feeds(v) => {
            for f in v {
                for op in ["feed-items", "feed-poll", "feed-remove"] {
                    add(op, &display_value(&f.name), &[("id", &f.id.to_string())]);
                }
            }
        }
        A::Hooks(v) => {
            for h in v {
                add(
                    "hook-remove",
                    &display_value(&h.name),
                    &[("id", &h.id.to_string())],
                );
            }
        }
        A::Conditions(c) => {
            add(
                "set-conditions",
                "",
                &[
                    (
                        "battery-bps",
                        &c.policy
                            .battery_bytes_per_second
                            .map(|v| v.to_string())
                            .unwrap_or_default(),
                    ),
                    (
                        "metered-bps",
                        &c.policy
                            .metered_bytes_per_second
                            .map(|v| v.to_string())
                            .unwrap_or_default(),
                    ),
                    (
                        "volume",
                        &c.policy
                            .required_volume
                            .as_deref()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                    ),
                ],
            );
        }
        A::Stats(s) => {
            add("retention", "", &[("days", &s.retention_days.to_string())]);
            add("export", "", &[]);
        }
        _ => (),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::automation::{
        ConditionPolicy, Conditions, DayObservation, DayStats, LocalStats,
    };

    #[test]
    fn both_clients_render_observed_and_unknown_history_in_both_languages() {
        let stats = LocalStats {
            history: vec![
                DayStats {
                    unix_day: 1,
                    observation: Some(DayObservation {
                        last_payload_bps: Some(128),
                        mean_payload_bps: Some(64),
                        peak_payload_bps: Some(256),
                        last_limits: Some(Default::default()),
                        automation_errors: 2,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                DayStats::default(),
            ],
            ..Default::default()
        };
        let reply = Reply::Automation(A::Stats(stats));
        for (english, unknown, unlimited) in [
            (true, "No interval or limits measurement", "Unlimited"),
            (false, "Sin medición de intervalo o límites", "Sin límite"),
        ] {
            let lines = rows(&reply, english.into()).unwrap().join("\n");
            assert!(lines.contains("64 · 128 · 256") && lines.contains("1970-01-01"));
            assert!(lines.contains(unknown) && lines.contains(unlimited));
        }
    }

    #[test]
    fn a_missing_required_volume_explains_how_to_review_its_replacement() {
        let mut conditions = Conditions {
            policy: ConditionPolicy {
                required_volume: Some("test".into()),
                ..Default::default()
            },
            ..Default::default()
        };
        for english in [false, true] {
            let view = rows(
                &Reply::Automation(A::Conditions(conditions.clone())),
                english.into(),
            )
            .unwrap();
            let hint = if english {
                "Reconnect the original volume"
            } else {
                "Vuelve a conectar el volumen original"
            };
            assert!(view.iter().any(|line| line.contains(hint)));
        }
        conditions.volume_available = true;
        let view = rows(&Reply::Automation(A::Conditions(conditions)), true.into()).unwrap();
        assert!(!view.iter().any(|line| line.contains("Reconnect")));
    }
}
