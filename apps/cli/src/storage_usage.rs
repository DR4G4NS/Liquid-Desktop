//! Presentation of the daemon's observed logical accounting, never disk usage
//! or a second implementation of Store accounting/quota policy.
use crate::Language;
use liquid_protocol::client::ClientView;
use liquid_protocol::storage::{
    MAX_JOB_IDENTITIES, MAX_RETAINED_JOBS, MetadataLimits, StorageBudget, StorageUsage,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Availability {
    Current,
    LastKnown,
    Unavailable,
}

/// One valid observation retained across network and connected poll failures.
/// Connectivity alone never makes the previous Snapshot current again.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(crate) enum StorageObservation {
    #[default]
    Never,
    Current(StorageSample),
    LastKnown(StorageSample),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StorageSample {
    usage: StorageUsage,
    limits: MetadataLimits,
    budget: StorageBudget,
}

impl StorageObservation {
    pub(crate) fn observe(&mut self, view: &ClientView) {
        if view.snapshot_current()
            && view.snapshot.storage.validate().is_ok()
            && view.snapshot.metadata_limits.validate().is_ok()
            && view
                .snapshot
                .storage_budget
                .validate(&view.snapshot.storage)
                .is_ok()
        {
            *self = Self::Current(StorageSample {
                usage: view.snapshot.storage.clone(),
                limits: view.snapshot.metadata_limits.clone(),
                budget: view.snapshot.storage_budget.clone(),
            });
        } else {
            *self = match std::mem::take(self) {
                Self::Current(usage) | Self::LastKnown(usage) => Self::LastKnown(usage),
                Self::Never => Self::Never,
            };
        }
    }
    pub(crate) fn summary(&self, lang: Language) -> String {
        let (usage, availability) = self.presented();
        summary(usage, availability, lang)
    }
    pub(crate) fn details(&self, lang: Language) -> Vec<String> {
        let (usage, availability) = self.presented();
        let mut lines = details(usage, availability, lang);
        let limits = match self {
            Self::Current(sample) | Self::LastKnown(sample) => Some(&sample.limits),
            Self::Never => None,
        };
        lines.extend(metadata_details(limits, lang));
        lines.extend(budget_details(
            self.sample().map(|s| (&s.usage, &s.budget)),
            lang,
        ));
        lines
    }
    pub(crate) fn budget(&self) -> Option<&StorageBudget> {
        self.sample().map(|sample| &sample.budget)
    }
    pub(crate) fn current_budget(&self) -> Option<&StorageBudget> {
        match self {
            Self::Current(sample) => Some(&sample.budget),
            _ => None,
        }
    }
    fn sample(&self) -> Option<&StorageSample> {
        match self {
            Self::Current(sample) | Self::LastKnown(sample) => Some(sample),
            Self::Never => None,
        }
    }
    fn presented(&self) -> (&StorageUsage, Availability) {
        const EMPTY: StorageUsage = StorageUsage {
            revision: 0,
            job_json_bytes: 0,
            metadata_bytes: 0,
            ledger_bytes: 0,
            event_bytes: 0,
            job_anchors: 0,
            accepted_requests: 0,
            retired_jobs: 0,
            ledger_blocks: 0,
            ledger_generations: 0,
            events: 0,
        };
        match self {
            Self::Never => (&EMPTY, Availability::Unavailable),
            Self::Current(sample) => (&sample.usage, Availability::Current),
            Self::LastKnown(sample) => (&sample.usage, Availability::LastKnown),
        }
    }
}

pub(crate) fn metadata_details(limits: Option<&MetadataLimits>, lang: Language) -> Vec<String> {
    let accepted = limits.filter(|limits| limits.validate().is_ok());
    let fields = [
        (
            "resources-tui-metadata-http-url",
            accepted.map(|v| v.http_url_bytes),
        ),
        (
            "resources-tui-metadata-strong-etag",
            accepted.map(|v| v.strong_etag_bytes),
        ),
        (
            "resources-tui-pool-job-json",
            accepted.map(|v| v.job_json_bytes),
        ),
        (
            "resources-tui-metadata-execution-base",
            accepted.map(|v| v.execution_base_json_bytes),
        ),
        (
            "resources-tui-metadata-legacy-record",
            accepted.map(|v| v.legacy_record_bytes),
        ),
        (
            "resources-tui-metadata-transition-growth",
            accepted.map(|v| v.transition_bytes),
        ),
        (
            "resources-tui-metadata-private-page",
            accepted.map(|v| v.private_page_bytes),
        ),
        (
            "resources-tui-metadata-public-job",
            accepted.map(|v| v.public_job_bytes),
        ),
        (
            "resources-tui-metadata-diagnostic-text",
            accepted.map(|v| v.diagnostic_text_bytes),
        ),
        (
            "resources-tui-metadata-diagnostic-code",
            accepted.map(|v| v.diagnostic_code_bytes),
        ),
        (
            "resources-tui-metadata-metric-reason",
            accepted.map(|v| v.metric_reason_bytes),
        ),
    ];
    let mut lines = vec![tr(lang, "resources-tui-individual-metadata-limits")];
    if limits.is_some() && accepted.is_none() {
        lines.push(tr(
            lang,
            "resources-tui-incompatible-limits-use-the-same-version",
        ));
    }
    lines.extend(
        fields
            .into_iter()
            .map(|(label, value)| labelled(lang, label, &bytes(lang, value))),
    );
    lines.push(tr(
        lang,
        "resources-tui-per-item-technical-limits-read-only-here",
    ));
    lines.push(tr(
        lang,
        "resources-tui-global-byte-quotas-and-reservations-apply-per",
    ));
    lines
}

pub(crate) fn budget_details(
    sample: Option<(&StorageUsage, &StorageBudget)>,
    lang: Language,
) -> Vec<String> {
    use liquid_i18n::Arg;
    let sample = sample.filter(|(usage, budget)| budget.validate(usage).is_ok());
    let mut lines = vec![tr(lang, "resources-tui-storage-quotas")];
    if let Some((usage, budget)) = sample {
        lines.push(labelled(
            lang,
            "resources-tui-quota-revision",
            &budget.revision.to_string(),
        ));
        let used = liquid_protocol::storage::StorageAmounts::from_usage(usage).values();
        let reserved = budget.reserved.values();
        let committed = budget.commitment(usage).expect("validated budget").values();
        let maximum = budget.quotas.amounts().values();
        let over = budget.over_quota(usage).expect("validated budget");
        for (index, label) in [
            "resources-tui-pool-job-json",
            "resources-tui-pool-metadata",
            "resources-tui-pool-ledger",
            "resources-tui-pool-events",
        ]
        .into_iter()
        .enumerate()
        {
            lines.push(msg(
                lang,
                "resources-tui-pool-commitment",
                &[
                    ("label", Arg::Message(&tr(lang, label))),
                    ("used", Arg::Text(&used[index].to_string())),
                    ("reserved", Arg::Text(&reserved[index].to_string())),
                    ("committed", Arg::Text(&committed[index].to_string())),
                    ("quota", Arg::Text(&maximum[index].to_string())),
                    (
                        "over",
                        Arg::Message(&if over[index] {
                            tr(lang, "resources-tui-over-quota")
                        } else {
                            String::new()
                        }),
                    ),
                ],
            ));
        }
        lines.push(msg(
            lang,
            "resources-tui-active-reservations-count",
            &[
                ("active", Arg::Text(&budget.active_reservations.to_string())),
                (
                    "pending",
                    Arg::Text(&budget.pending_acceptances.to_string()),
                ),
            ],
        ));
        lines.push(msg(
            lang,
            "resources-tui-legacy-reservations-count",
            &[
                (
                    "transitions",
                    Arg::Text(&budget.legacy_transition_records.to_string()),
                ),
                (
                    "intents",
                    Arg::Text(&budget.legacy_intent_reservations.to_string()),
                ),
            ],
        ));
    } else {
        lines.push(tr(lang, "resources-tui-na"));
    }
    lines.extend([
        tr(
            lang,
            "resources-tui-used-reserved-committed-quota-in-logical-bytes",
        ),
        tr(
            lang,
            "resources-tui-lowering-quotas-preserves-reservations-and-active-downloads",
        ),
        tr(
            lang,
            "resources-tui-new-acceptance-pre-reserves-up-to-540672",
        ),
        tr(lang, "resources-tui-events-are-pruned-by-bytes-and-a"),
        tr(
            lang,
            "resources-tui-retire-records-to-free-metadata-or-raise",
        ),
    ]);
    lines
}
fn valid(usage: &StorageUsage, availability: Availability) -> bool {
    availability != Availability::Unavailable && usage.validate().is_ok()
}

pub(crate) fn summary(usage: &StorageUsage, availability: Availability, lang: Language) -> String {
    let total = valid(usage, availability)
        .then(|| usage.total_bytes())
        .flatten();
    labelled(
        lang,
        "resources-tui-observed-logical-use",
        &bytes(lang, total),
    )
}

pub(crate) fn details(
    usage: &StorageUsage,
    availability: Availability,
    lang: Language,
) -> Vec<String> {
    use liquid_i18n::Arg;
    let known = valid(usage, availability);
    let number = |value: u64| {
        if known {
            value.to_string()
        } else {
            tr(lang, "resources-tui-na")
        }
    };
    let state = match availability {
        Availability::Current if known => "resources-tui-current-observation",
        Availability::LastKnown if known => "resources-tui-last-observation-refresh",
        Availability::Unavailable => "resources-tui-no-observation-connect-to-the-daemon",
        _ => "resources-tui-invalid-counters-refresh-the-connection",
    };
    let retained = if known {
        usage
            .retained_jobs()
            .map_or_else(|| tr(lang, "resources-tui-na"), |value| value.to_string())
    } else {
        tr(lang, "resources-tui-na")
    };
    let count = |label, value: &str, limit: usize| {
        msg(
            lang,
            "resources-tui-count-limit",
            &[
                ("label", Arg::Message(&tr(lang, label))),
                ("count", Arg::Text(value)),
                ("limit", Arg::Text(&limit.to_string())),
            ],
        )
    };
    vec![
        tr(lang, state),
        summary(usage, availability, lang),
        labelled(
            lang,
            "resources-tui-accounting-revision",
            &number(usage.revision),
        ),
        labelled(
            lang,
            "resources-tui-pool-job-json",
            &bytes(lang, known.then_some(usage.job_json_bytes)),
        ),
        labelled(
            lang,
            "resources-tui-other-metadata",
            &bytes(lang, known.then_some(usage.metadata_bytes)),
        ),
        labelled(
            lang,
            "resources-tui-pool-ledger",
            &bytes(lang, known.then_some(usage.ledger_bytes)),
        ),
        labelled(
            lang,
            "resources-tui-pool-events",
            &bytes(lang, known.then_some(usage.event_bytes)),
        ),
        count("resources-tui-retained-jobs", &retained, MAX_RETAINED_JOBS),
        count(
            "resources-tui-anchors",
            &number(usage.job_anchors),
            MAX_JOB_IDENTITIES,
        ),
        count(
            "resources-tui-accepted-requests",
            &number(usage.accepted_requests),
            MAX_JOB_IDENTITIES,
        ),
        labelled(
            lang,
            "resources-tui-retired-jobs",
            &number(usage.retired_jobs),
        ),
        labelled(
            lang,
            "resources-tui-ledger-blocks",
            &number(usage.ledger_blocks),
        ),
        labelled(
            lang,
            "resources-tui-ledger-generations",
            &number(usage.ledger_generations),
        ),
        labelled(lang, "resources-tui-event-count", &number(usage.events)),
        tr(lang, "resources-tui-text-utf-8-integer-8-logical-b"),
        tr(
            lang,
            "resources-tui-observed-logical-counts-quotas-and-reservations-are",
        ),
        tr(lang, "resources-tui-not-disk-size-db-wal-indexes-backups"),
        tr(
            lang,
            "resources-tui-downloaded-file-payload-bytes-are-outside-these",
        ),
    ]
}

fn bytes(lang: Language, value: Option<u64>) -> String {
    value.map_or_else(
        || tr(lang, "resources-tui-na"),
        |value| liquid_i18n::exact_bytes(crate::downloads::locale(lang), value),
    )
}
fn labelled(lang: Language, label: &'static str, value: &str) -> String {
    msg(
        lang,
        "resources-tui-labelled-value",
        &[
            ("label", liquid_i18n::Arg::Message(&tr(lang, label))),
            ("value", liquid_i18n::Arg::Message(value)),
        ],
    )
}

fn tr(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(crate::downloads::locale(lang), key)
}
fn msg(lang: Language, key: &'static str, args: &[(&'static str, liquid_i18n::Arg<'_>)]) -> String {
    liquid_i18n::format(crate::downloads::locale(lang), key, args)
}
#[cfg(test)]
mod tests {
    use super::*;

    // Human presentation oracles ignore only Fluent's four bidi scope controls.
    // Keep every visible value, unit, space, line break and character exact.
    fn human(value: impl AsRef<str>) -> String {
        value
            .as_ref()
            .chars()
            .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
            .collect()
    }
    fn summary(usage: &StorageUsage, availability: Availability, lang: Language) -> String {
        human(super::summary(usage, availability, lang))
    }

    #[test]
    fn switching_observation_language_preserves_exact_accounting_budget_and_stale_state() {
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = observed();
        let original = serde_json::to_value((
            &view.snapshot.storage,
            &view.snapshot.metadata_limits,
            &view.snapshot.storage_budget,
        ))
        .unwrap();
        let mut observation = StorageObservation::default();
        observation.observe(&view);
        let before = observation.clone();
        for lang in [Language::Es, Language::En, Language::Es] {
            let lines = human(observation.details(lang).join("\n"));
            assert!(lines.contains("1010"));
            assert!(lines.contains("65536"));
            assert!(!lines.contains("resources-tui-"));
            assert!(lines.contains(if lang.english() {
                "Current observation"
            } else {
                "Observación actual"
            }));
            assert_eq!(observation, before);
        }
        assert_eq!(
            serde_json::to_value((
                &view.snapshot.storage,
                &view.snapshot.metadata_limits,
                &view.snapshot.storage_budget
            ))
            .unwrap(),
            original
        );
        view.connected = false;
        observation.observe(&view);
        for lang in [Language::Es, Language::En] {
            let lines = human(observation.details(lang).join("\n"));
            assert!(lines.contains(if lang.english() {
                "Last observation; refresh"
            } else {
                "Última observación; actualiza"
            }));
            assert!(lines.contains("1010"));
            assert!(observation.current_budget().is_none());
            assert_eq!(observation.budget(), before.budget());
        }
    }

    #[test]
    fn budget_observation_is_atomic_and_reserved_credit_can_exceed_a_lowered_quota() {
        use liquid_protocol::storage::{StorageAmounts, StorageQuotas};
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = observed();
        view.snapshot.storage_budget = StorageBudget {
            quotas: StorageQuotas {
                job_json_bytes: 65536,
                ..Default::default()
            },
            reserved: StorageAmounts {
                job_json_bytes: 131072,
                ..Default::default()
            },
            active_reservations: 1,
            ..Default::default()
        };
        let mut reading = StorageObservation::default();
        reading.observe(&view);
        let before = reading.clone();
        let shown = human(reading.details(Language::En).join("\n"));
        assert!(shown.contains("101 + 131072 = 131173 / 65536 B"));
        assert!(shown.contains("OVER QUOTA"));
        assert!(shown.contains("Lowering quotas preserves reservations and active downloads"));
        assert!(shown.contains("540672 B of JSON and 65536 B of metadata"));
        view.snapshot.storage.job_json_bytes = 999;
        view.snapshot.storage_budget.reserved.job_json_bytes = u64::MAX;
        reading.observe(&view);
        let StorageObservation::Current(expected) = before else {
            panic!()
        };
        assert_eq!(reading, StorageObservation::LastKnown(expected));
        assert!(reading.current_budget().is_none());
        assert_eq!(reading.budget().unwrap().reserved.job_json_bytes, 131072);
        view.snapshot.storage_budget = reading.budget().unwrap().clone();
        view.snapshot.metadata_limits.http_url_bytes = 8191;
        reading.observe(&view);
        assert!(reading.current_budget().is_none());
        assert!(
            human(reading.details(Language::En).join("\n"))
                .contains("Observed logical use: 1010 B")
        );
    }

    pub(crate) fn observed() -> StorageUsage {
        StorageUsage {
            revision: 7,
            job_json_bytes: 101,
            metadata_bytes: 202,
            ledger_bytes: 303,
            event_bytes: 404,
            job_anchors: 11,
            accepted_requests: 12,
            retired_jobs: 2,
            ledger_blocks: 13,
            ledger_generations: 3,
            events: 4,
        }
    }

    #[test]
    fn four_logical_pools_and_counts_are_presented_without_physical_or_reservation_claims() {
        let lines = human(details(&observed(), Availability::Current, Language::En).join("\n"));
        for value in [
            "101 B",
            "202 B",
            "303 B",
            "404 B",
            "1010 B",
            "Accounting revision: 7",
            "Retained jobs: 9 / 16384",
            "Anchors: 11 / 32768",
            "Accepted requests: 12 / 32768",
            "Ledger blocks: 13",
            "Ledger generations: 3",
            "Event count: 4",
        ] {
            assert!(lines.contains(value), "{value}");
        }
        assert!(lines.contains("Not disk size, DB/WAL, indexes, backups or RSS."));
        assert!(lines.contains("quotas and reservations are enforced"));
        assert!(!lines.contains("Reserved: 0"));
    }

    #[test]
    fn zero_is_observed_only_after_a_snapshot_and_invalid_or_overflowing_counts_are_na() {
        let empty = StorageUsage::default();
        assert!(summary(&empty, Availability::Current, Language::En).ends_with("0 B"));
        assert!(summary(&empty, Availability::Unavailable, Language::En).ends_with("N/A"));
        let stale = human(details(&observed(), Availability::LastKnown, Language::En).join("\n"));
        assert!(stale.contains("Last observation; refresh"));
        assert!(stale.contains("1010 B"));
        for invalid in [
            StorageUsage {
                job_json_bytes: u64::MAX,
                metadata_bytes: 1,
                ..StorageUsage::default()
            },
            StorageUsage {
                retired_jobs: 1,
                ..StorageUsage::default()
            },
        ] {
            let shown = human(details(&invalid, Availability::Current, Language::En).join("\n"));
            assert!(shown.contains("Invalid counters"));
            assert!(shown.contains("Observed logical use: N/A"));
            assert!(shown.contains("Retained jobs: N/A"));
            assert!(!shown.contains("Job JSON: 0 B"));
        }
    }

    #[test]
    fn observed_over_policy_counts_are_not_rejected_or_clamped_to_existing_quantity_limits() {
        let usage = StorageUsage {
            job_anchors: 10000,
            accepted_requests: 11000,
            ..Default::default()
        };
        let shown = human(details(&usage, Availability::Current, Language::En).join("\n"));
        assert!(shown.contains("Retained jobs: 10000 / 16384"));
        assert!(shown.contains("Anchors: 10000 / 32768"));
        assert!(shown.contains("Accepted requests: 11000 / 32768"));
        assert!(!shown.contains("N/A"));
    }

    #[test]
    fn individual_metadata_limits_are_exact_and_separate_from_accounting_and_global_quotas() {
        let limits = MetadataLimits::default();
        let shown = human(metadata_details(Some(&limits), Language::En).join("\n"));
        for expected in [
            "HTTP URL: 8192 B",
            "Strong ETag: 8192 B",
            "Job JSON: 524288 B",
            "Execution base JSON: 393216 B",
            "Legacy private record: 8404992 B",
            "Transition growth: 16384 B",
            "Private page: 8404992 B",
            "Public Job DTO: 16384 B",
            "Diagnostic text: 512 B",
            "Diagnostic code: 64 B",
            "Metric reason: 256 B",
        ] {
            assert!(shown.contains(expected), "{expected}");
        }
        assert!(shown.contains(
            "Global byte quotas and reservations apply per pool, separate from these limits."
        ));
        assert!(summary(&observed(), Availability::Current, Language::En).ends_with("1010 B"));
        let unavailable = human(metadata_details(None, Language::En).join("\n"));
        assert!(unavailable.contains("HTTP URL: N/A"));
        assert!(!unavailable.contains("HTTP URL: 0 B"));
    }

    #[test]
    fn smaller_incompatible_limits_do_not_replace_the_last_observation_or_its_advertised_limits() {
        let mut observation = StorageObservation::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = observed();
        observation.observe(&view);
        view.snapshot.metadata_limits.http_url_bytes = 8191;
        view.snapshot.storage.job_json_bytes = 999;
        observation.observe(&view);
        let known = human(observation.details(Language::En).join("\n"));
        assert!(known.contains("Last observation; refresh"));
        assert!(known.contains("Observed logical use: 1010 B"));
        assert!(known.contains("HTTP URL: 8192 B"));
        assert!(!known.contains("Job JSON: 999 B"));
        let invalid =
            human(metadata_details(Some(&view.snapshot.metadata_limits), Language::En).join("\n"));
        assert!(invalid.contains("Incompatible limits"));
        assert!(invalid.contains("HTTP URL: N/A"));
        view.snapshot.metadata_limits = MetadataLimits::default();
        observation.observe(&view);
        let current = human(observation.details(Language::En).join("\n"));
        assert!(current.contains("Current observation"));
        assert!(current.contains("Observed logical use: 1908 B"));
    }
}
