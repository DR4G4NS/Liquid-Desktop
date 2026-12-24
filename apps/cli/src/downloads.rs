//! Human download projections; machine-readable replies bypass this module.
use crate::{Language, configuration, queues};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::Job;

pub fn locale(language: Language) -> Locale {
    language
}
pub fn tr(language: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(language), key)
}
fn fmt(language: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(locale(language), key, args)
}
pub fn field(language: Language, label: &'static str, value: &str) -> String {
    let label = tr(language, label);
    let value = liquid_i18n::display_value(value);
    fmt(
        language,
        "downloads-cli-field",
        &[
            ("label", Arg::Message(&label)),
            ("value", Arg::Message(&value)),
        ],
    )
}
pub fn page_lines(page: &liquid_protocol::catalog::JobPage, language: Language) -> Vec<String> {
    use liquid_protocol::catalog::JobFilter;
    let filter = match &page.query.filter {
        JobFilter::All => tr(language, "downloads-cli-all"),
        JobFilter::State(state) => liquid_i18n::job_state(locale(language), state),
    };
    let queue = page
        .query
        .queue_id
        .map(|id| id.to_string())
        .unwrap_or_else(|| tr(language, "downloads-cli-all"));
    let shown = page.entries.len().to_string();
    let total = page.total.to_string();
    let mut lines = vec![fmt(
        language,
        "downloads-cli-catalog",
        &[
            ("shown", Arg::Text(&shown)),
            ("total", Arg::Text(&total)),
            ("filter", Arg::Message(&filter)),
            ("queue", Arg::Message(&queue)),
        ],
    )];
    if !page.query.search.is_empty() {
        lines.push(field(language, "downloads-cli-search", &page.query.search));
    }
    for entry in &page.entries {
        let id = entry.job.id.to_string();
        let revision = entry.job.revision.to_string();
        let state = liquid_i18n::job_state(locale(language), &entry.job.state);
        let name = liquid_i18n::display_value(&entry.job.name);
        lines.push(fmt(
            language,
            "downloads-cli-catalog-row",
            &[
                ("id", Arg::Text(&id)),
                ("revision", Arg::Text(&revision)),
                ("state", Arg::Message(&state)),
                ("name", Arg::Message(&name)),
            ],
        ));
    }
    for (label, cursor) in [
        ("downloads-cli-older", &page.older),
        ("downloads-cli-newer", &page.newer),
    ] {
        if let Some(cursor) = cursor {
            let label = tr(language, label);
            let cursor = serde_json::to_string(cursor).expect("bounded cursor serializes");
            // A cursor is generated canonical JSON, not localized or abbreviated.
            lines.push(fmt(
                language,
                "downloads-cli-field",
                &[
                    ("label", Arg::Message(&label)),
                    ("value", Arg::Message(&cursor)),
                ],
            ));
        }
    }
    lines
}
pub fn localize_help(mut command: clap::Command, language: Language) -> clap::Command {
    for (name, key) in [
        ("add", "downloads-cli-help-add"),
        ("list", "downloads-cli-help-list"),
        ("inspect", "downloads-cli-help-inspect"),
        ("start", "downloads-cli-help-start"),
        ("pause", "downloads-cli-help-pause"),
        ("resume", "downloads-cli-help-resume"),
        ("retry", "downloads-cli-help-retry"),
        ("cancel", "downloads-cli-help-cancel"),
    ] {
        command = command.mut_subcommand(name, |command| command.about(tr(language, key)));
    }
    command = command
        .about(tr(language, "downloads-help-root"))
        .after_help(tr(language, "downloads-help-exits"));
    for name in ["add", "policy"] {
        command = command.mut_subcommand(name, |sub| {
            sub.mut_args(|arg| {
                let key = match arg.get_id().as_str() {
                    "mode" => "queues-cli-help-mode",
                    "max_streams" => "queues-cli-help-streams",
                    "rate" => "queues-cli-help-rate",
                    "inherit_mode" => "downloads-help-inherit-mode",
                    "inherit_streams" => "downloads-help-inherit-streams",
                    "inherit_rate" => "downloads-help-inherit-rate",
                    "url" => "downloads-help-url",
                    "output" => "downloads-help-output",
                    "queue" => "downloads-help-queue",
                    "queue_revision" => "downloads-help-queue-revision",
                    "inherit_name" => "downloads-help-filename",
                    "priority" => "queues-cli-help-priority",
                    "sha256" => "downloads-help-sha",
                    "idempotency_key" => "queues-cli-help-key",
                    "hold" => "downloads-help-hold",
                    "wait" => "downloads-help-wait",
                    "timeout" => "downloads-help-timeout",
                    _ => return arg,
                };
                arg.help(tr(language, key))
            })
        });
    }
    command.mut_subcommand("jobs", |command| {
        command
            .about(tr(language, "downloads-cli-help-jobs"))
            .mut_subcommand("list", |command| {
                command.about(tr(language, "downloads-cli-help-jobs-list"))
            })
    })
}
pub fn job_lines(job: &Job, language: Language, detail: bool) -> Vec<String> {
    let id = job.id.to_string();
    let state = liquid_i18n::job_state(locale(language), &job.state);
    let received = liquid_i18n::exact_bytes(locale(language), job.received);
    let total = job
        .total
        .map(|n| liquid_i18n::exact_bytes(locale(language), n))
        .unwrap_or_else(|| tr(language, "downloads-cli-unknown"));
    let name = liquid_i18n::display_value(&job.name);
    let mut lines = vec![fmt(
        language,
        "downloads-cli-row",
        &[
            ("id", Arg::Text(&id)),
            ("state", Arg::Message(&state)),
            ("received", Arg::Text(&received)),
            ("total", Arg::Message(&total)),
            ("name", Arg::Message(&name)),
        ],
    )];
    if !detail {
        return lines;
    }
    let priority = liquid_i18n::priority(locale(language), job.placement.priority);
    lines.push(field(
        language,
        "downloads-cli-queue-priority",
        &format!("{} / {priority}", job.placement.queue_id),
    ));
    lines.push(field(
        language,
        "downloads-cli-applied-policy",
        &queues::origin_text(job.placement.policy_origin, language),
    ));
    lines.push(field(
        language,
        "downloads-cli-applied-directory",
        &queues::origin_text(job.placement.directory_origin, language),
    ));
    if let Some(origins) = &job.placement.policy_origins {
        lines.extend(configuration::source_lines(origins, language));
    }
    for (key, value) in [
        (
            "downloads-cli-destination",
            job.destination.to_string_lossy().into_owned(),
        ),
        ("downloads-cli-origin", job.source.clone()),
        (
            "downloads-cli-durable-bytes",
            liquid_i18n::exact_bytes(locale(language), job.durable_bytes),
        ),
        ("downloads-cli-generation", job.generation.to_string()),
    ] {
        lines.push(field(language, key, &value));
    }
    lines.push(liquid_i18n::resume_description(locale(language), job));
    let mode = liquid_i18n::transfer_mode(locale(language), job.policy.mode);
    let cap = job.policy.max_streams.to_string();
    let rate = job
        .policy
        .bytes_per_second
        .map(|n| liquid_i18n::exact_rate(locale(language), n))
        .unwrap_or_else(|| tr(language, "downloads-cli-unlimited"));
    lines.push(fmt(
        language,
        "downloads-cli-policy",
        &[
            ("mode", Arg::Message(&mode)),
            ("streams", Arg::Text(&cap)),
            ("rate", Arg::Message(&rate)),
        ],
    ));
    let rate = liquid_i18n::exact_rate(locale(language), job.metrics.useful_bytes_per_second);
    let streams = job.metrics.active_streams.to_string();
    let eta = job
        .metrics
        .eta_seconds
        .map(|eta| liquid_i18n::duration(locale(language), eta))
        .unwrap_or_else(|| tr(language, "downloads-cli-unknown"));
    lines.push(fmt(
        language,
        "downloads-cli-metrics",
        &[
            ("rate", Arg::Text(&rate)),
            ("streams", Arg::Text(&streams)),
            ("eta", Arg::Message(&eta)),
        ],
    ));
    if !job.metrics.reason.is_empty() {
        lines.push(field(
            language,
            "downloads-cli-engine-decision",
            &liquid_i18n::segment_reason(locale(language), &job.metrics.reason),
        ));
    }
    if !job.mirror_origins.is_empty() {
        lines.push(field(
            language,
            "downloads-cli-mirrors",
            &job.mirror_origins.join(", "),
        ));
    }
    lines.push(field(
        language,
        "downloads-cli-verification",
        &liquid_i18n::verification(locale(language), &job.verification),
    ));
    if let Some(reference) = &job.expected_sha256 {
        lines.push(field(language, "downloads-cli-reference", reference));
    }
    if let Some(hash) = &job.local_sha256 {
        lines.push(field(language, "downloads-cli-calculated", hash));
        if job.expected_sha256.is_none() {
            lines.push(tr(language, "downloads-cli-fingerprint-only"));
        }
    }
    if job.expected_sha256.is_some() {
        lines.push(tr(language, "downloads-cli-no-authenticity"));
    }
    if let Some(problem) = &job.problem {
        lines.push(liquid_i18n::problem(locale(language), problem));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, FromArgMatches};
    fn fixture() -> Job {
        serde_json::from_value(serde_json::json!({
            "id":liquid_protocol::Uuid::nil(), "revision":u64::MAX, "generation":u64::MAX,
            "name":"archivo 秘.bin", "source":"https://example.invalid",
            "destination":"C:/destino/archivo 秘.bin", "state":"held",
            "received":u64::MAX, "total":u64::MAX, "local_sha256":"a".repeat(64), "problem":null
        }))
        .unwrap()
    }
    #[test]
    fn localized_job_views_keep_exact_large_values_json_and_fingerprint_semantics() {
        let job = fixture();
        let original = serde_json::to_string(&job).unwrap();
        for language in [Language::Es, Language::En] {
            let lines = job_lines(&job, language, true).join("\n");
            assert!(lines.contains("18446744073709551615"));
            assert!(lines.contains("archivo 秘.bin"));
            assert!(!lines.contains("[downloads-"));
            assert!(lines.contains(if language.english() {
                "without a reference comparison"
            } else {
                "sin comparación con una referencia"
            }));
            assert!(lines.contains(if language.english() {
                "Saved in queue"
            } else {
                "Guardado en cola"
            }));
            assert_eq!(serde_json::to_string(&job).unwrap(), original);
        }
    }
    #[test]
    fn long_display_fields_and_typed_problem_guidance_do_not_drop_into_catalogue_ids() {
        let mut job = fixture();
        let destination = "秘".repeat(4096);
        job.destination = destination.clone().into();
        job.problem = Some(liquid_protocol::Problem::new(
            "revision_conflict",
            "RAW_PRIVATE",
            "RAW_ACTION",
        ));
        let lines = job_lines(&job, Language::En, true).join("\n");
        assert!(lines.contains("..."));
        assert!(lines.contains("Refresh its detail"));
        assert!(lines.contains("revision_conflict"));
        assert!(!lines.contains("RAW_PRIVATE"));
        assert!(!lines.contains("[downloads-"));
        assert_eq!(job.destination.to_string_lossy(), destination);
    }
    #[test]
    fn wait_deadline_rejects_unrepresentable_durations_before_accepting_the_job() {
        for language in [Language::Es, Language::En] {
            for (seconds, accepted) in [
                ("0", false),
                ("1", true),
                ("31536000", true),
                ("31536001", false),
                ("18446744073709551615", false),
            ] {
                let result =
                    localize_help(crate::Args::command(), language).try_get_matches_from([
                        "liquid",
                        "add",
                        "https://example.invalid/a",
                        "--output",
                        "a",
                        "--wait",
                        "--timeout",
                        seconds,
                    ]);
                assert_eq!(result.is_ok(), accepted);
            }
        }
    }
    #[test]
    fn primary_help_is_localized_while_action_and_uuid_arguments_remain_canonical() {
        for (language, tag, advice) in [
            (Language::Es, "es", "barrera de escrituras"),
            (Language::En, "en", "write barrier"),
        ] {
            let help = localize_help(crate::Args::command(), language)
                .try_get_matches_from(["liquid", "--lang", tag, "pause", "--help"])
                .unwrap_err();
            assert_eq!(help.kind(), clap::error::ErrorKind::DisplayHelp);
            assert!(help.to_string().contains(advice));
            let id = liquid_protocol::Uuid::nil().to_string();
            let matches = localize_help(crate::Args::command(), language)
                .try_get_matches_from(["liquid", "--lang", tag, "inspect", &id])
                .unwrap();
            let args = crate::Args::from_arg_matches(&matches).unwrap();
            assert!(
                matches!(args.command,crate::Action::Inspect{id} if id==liquid_protocol::Uuid::nil())
            );
        }
    }
}
