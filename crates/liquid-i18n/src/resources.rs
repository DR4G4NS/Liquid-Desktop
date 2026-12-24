//! Human resource presentation; the daemon retains policy and accounting.
use crate::{Arg, Locale, bandwidth_cap, control_failure, format, problem};
use liquid_protocol::{GlobalLimits, Problem, controls::ControlFailure, storage::StorageQuotas};

pub fn resource_problem(locale: Locale, value: &Problem) -> String {
    let key = match value.code.as_str() {
        "revision_conflict" => "resources-common-conflict",
        "invalid_limits" => "resources-common-invalid-limits",
        "invalid_storage_quotas" => "resources-common-invalid-quotas",
        "storage_quota_exceeded" => "resources-common-quota-exceeded",
        _ => return problem(locale, value),
    };
    format(locale, key, &[("code", Arg::Text(&value.code))])
}
pub fn resource_failure(locale: Locale, value: &ControlFailure) -> String {
    match &value.problem {
        Some(problem) => resource_problem(locale, problem),
        None => control_failure(locale, value),
    }
}

pub fn limits_lines(locale: Locale, value: &GlobalLimits, revision: u64) -> Vec<String> {
    let values = [
        ("resources-common-revision", revision.to_string()),
        ("resources-common-active", value.active_jobs.to_string()),
        (
            "resources-common-global-streams",
            value.global_streams.to_string(),
        ),
        (
            "resources-common-host-streams",
            value.host_streams.to_string(),
        ),
        ("resources-common-writers", value.volume_writers.to_string()),
        (
            "resources-common-global-rate",
            bandwidth_cap(locale, value.global_bytes_per_second),
        ),
        (
            "resources-common-host-rate",
            bandwidth_cap(locale, value.host_bytes_per_second),
        ),
    ];
    values
        .into_iter()
        .map(|(key, value)| format(locale, key, &[("value", Arg::Message(&value))]))
        .collect()
}
pub fn quota_lines(locale: Locale, value: &StorageQuotas, revision: u64) -> Vec<String> {
    let mut lines = vec![format(
        locale,
        "resources-common-quota-revision",
        &[("value", Arg::Text(&revision.to_string()))],
    )];
    for (key, value) in [
        "resources-common-job-json",
        "resources-common-metadata",
        "resources-common-ledger",
        "resources-common-events",
    ]
    .into_iter()
    .zip(value.amounts().values())
    {
        lines.push(format(
            locale,
            key,
            &[("value", Arg::Text(&value.to_string()))],
        ));
    }
    lines
}
