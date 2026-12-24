//! Queue presentation describes configured intent; only the daemon resolves it.
use crate::{
    Arg, Locale, bandwidth_cap, configuration_problem, control_failure, display_value, format,
    priority, problem, text, transfer_mode,
};
use liquid_protocol::{
    Problem,
    controls::ControlFailure,
    options::Override,
    queues::{Queue, QueueSummary},
};

/// Canonical decimal text in editable fields (zero clears this particular cap).
pub fn queue_rate_input(rate: Option<u64>) -> String {
    rate.unwrap_or(0).to_string()
}

pub fn parse_queue_rate_input(input: &str) -> Result<Option<u64>, &'static str> {
    let raw = input.trim();
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err("queues-common-rate-entry-error");
    }
    let value = raw
        .parse::<u64>()
        .map_err(|_| "queues-common-rate-entry-error")?;
    let cap = (value != 0).then_some(value);
    liquid_protocol::valid_rate(cap)
        .then_some(cap)
        .ok_or("queues-common-rate-entry-error")
}

/// Refresh can advance the original revision without discarding edited text.
/// An untouched cap follows the new observed policy, so renaming cannot undo it.
pub fn refreshed_queue_rate_input(
    input: &str,
    before: Option<u64>,
    after: Option<u64>,
) -> Option<String> {
    (before != after && input == queue_rate_input(before)).then(|| queue_rate_input(after))
}
pub fn queue_aggregate_line(locale: Locale, cap: Option<u64>) -> String {
    let rate = cap.map_or_else(
        || text(locale, "queues-common-no-queue-cap"),
        |v| crate::exact_rate(locale, v),
    );
    format(
        locale,
        "queues-common-aggregate",
        &[("rate", Arg::Message(&rate))],
    )
}

pub fn queue_problem(locale: Locale, value: &Problem) -> String {
    let key = match value.code.as_str() {
        "revision_conflict" => "queues-common-conflict",
        "queue_not_found" | "queue_removed" => "queues-common-unavailable",
        "queue_protected" => "queues-common-protected",
        "queue_in_use" => "queues-common-in-use",
        "queue_capacity" => "queues-common-capacity",
        "queue_history_capacity" => "queues-common-history-capacity",
        "invalid_queue_aggregate_rate" => "queues-common-invalid-rate",
        "invalid_queue" => "queues-common-invalid",
        "invalid_queue_directory" | "queue_directory_missing" => "queues-common-directory",
        "idempotency_conflict" => "queues-common-intention-conflict",
        "ambiguous_transfer_overrides" => "queues-common-ambiguous",
        "configuration_conflict"
        | "options_preview_required"
        | "invalid_transfer_profile"
        | "transfer_profile_not_found"
        | "transfer_profile_removed"
        | "invalid_transfer_directory"
        | "job_options_busy"
        | "destination_already_started"
        | "invalid_limits" => {
            return configuration_problem(locale, value);
        }
        _ => return problem(locale, value),
    };
    format(locale, key, &[("code", Arg::Text(&value.code))])
}
pub fn queue_failure(locale: Locale, value: &ControlFailure) -> String {
    match &value.problem {
        Some(problem) => queue_problem(locale, problem),
        None => control_failure(locale, value),
    }
}
pub fn queue_problem_detail(locale: Locale, value: &Problem) -> String {
    format(
        locale,
        "queues-common-public-diagnostic",
        &[
            ("guidance", Arg::Message(&queue_problem(locale, value))),
            ("message", Arg::Message(&display_value(&value.message))),
            ("action", Arg::Message(&display_value(&value.action))),
            (
                "notice",
                Arg::Message(&if value.abbreviated {
                    text(locale, "links-common-diagnostic-abbreviated")
                } else {
                    String::new()
                }),
            ),
        ],
    )
}

pub fn queue_summary_line(locale: Locale, value: &QueueSummary) -> String {
    format(
        locale,
        "queues-common-summary",
        &[
            ("id", Arg::Text(&value.queue.id.to_string())),
            ("revision", Arg::Text(&value.queue.revision.to_string())),
            ("name", Arg::Text(&value.queue.config.name)),
            ("active", Arg::Number(value.active)),
            ("limit", Arg::Number(value.queue.config.active_jobs)),
            ("waiting", Arg::Number(value.waiting)),
            ("held", Arg::Number(value.held)),
            (
                "aggregate",
                Arg::Message(&queue_aggregate_line(
                    locale,
                    value.queue.config.aggregate_bytes_per_second,
                )),
            ),
        ],
    )
}

/// Project configured fields and legacy explicit values without calculating
/// inheritance, inventing a revision or mutating the serialized Queue.
pub fn queue_config_lines(locale: Locale, value: &Queue) -> Vec<String> {
    let config = &value.config;
    let inherited = || text(locale, "queues-common-inherit");
    let directory = match &config.overrides.directory {
        Override::Set(Some(path)) => display_value(&path.to_string_lossy()),
        Override::Set(None) => text(locale, "forms-common-no-directory"),
        Override::Inherit => config
            .directory
            .as_ref()
            .map(|p| display_value(&p.to_string_lossy()))
            .unwrap_or_else(inherited),
    };
    let (mode, streams, rate) = if let Some(policy) = &config.policy {
        (
            transfer_mode(locale, policy.mode),
            policy.max_streams.to_string(),
            bandwidth_cap(locale, policy.bytes_per_second),
        )
    } else {
        let fields = &config.overrides.policy;
        (
            match fields.mode {
                Override::Set(mode) => transfer_mode(locale, mode),
                Override::Inherit => inherited(),
            },
            match fields.max_streams {
                Override::Set(streams) => streams.to_string(),
                Override::Inherit => inherited(),
            },
            match fields.bytes_per_second {
                Override::Set(rate) => bandwidth_cap(locale, rate),
                Override::Inherit => inherited(),
            },
        )
    };
    vec![
        format(
            locale,
            "queues-common-heading",
            &[
                ("id", Arg::Text(&value.id.to_string())),
                ("revision", Arg::Text(&value.revision.to_string())),
                ("name", Arg::Text(&config.name)),
            ],
        ),
        format(
            locale,
            "queues-common-admission",
            &[
                ("priority", Arg::Message(&priority(locale, config.priority))),
                ("limit", Arg::Number(config.active_jobs)),
            ],
        ),
        format(
            locale,
            "queues-common-directory-intent",
            &[("directory", Arg::Message(&directory))],
        ),
        format(
            locale,
            "queues-common-profile",
            &[(
                "profile",
                Arg::Message(
                    &config
                        .profile
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| text(locale, "queues-common-global-base")),
                ),
            )],
        ),
        format(
            locale,
            "queues-common-policy-intent",
            &[
                ("mode", Arg::Message(&mode)),
                ("streams", Arg::Message(&streams)),
                ("rate", Arg::Message(&rate)),
            ],
        ),
        queue_aggregate_line(locale, config.aggregate_bytes_per_second),
        text(locale, "queues-common-consequences"),
    ]
}
