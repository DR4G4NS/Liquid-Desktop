//! Human Library views never turn a historical publication into current verification.
use crate::{Arg, Locale, control_failure, display_value, format, problem, text};
use liquid_protocol::{
    Problem,
    controls::ControlFailure,
    library::{
        FileAction, FileActionMode, FileActionResult, FileActionStatus, LibraryFilter,
        RetiredRecord,
    },
};

pub fn library_problem(locale: Locale, value: &Problem) -> String {
    let key = match value.code.as_str() {
        "library_cursor_stale" => "library-common-cursor-stale",
        "invalid_library_query" => "library-common-invalid-query",
        "revision_conflict" => "library-common-conflict",
        "record_retired" => "library-common-retired",
        "record_not_found" | "not_found" => "library-common-not-found",
        "record_not_retirable" => "library-common-not-retirable",
        "record_not_in_library" => "library-common-not-in-library",
        "invalid_artifact_path" => "library-common-invalid-path",
        "artifact_missing" => "library-common-missing",
        "artifact_access_denied" => "library-common-access-denied",
        "artifact_unavailable" => "library-common-artifact-unavailable",
        "artifact_type_changed" | "artifact_changed" | "artifact_path_alias_changed" => {
            "library-common-artifact-changed"
        }
        "artifact_not_published" => "library-common-not-published",
        "file_action_busy" => "library-common-local-busy",
        "file_action_unavailable" => "library-common-local-unavailable",
        "file_action_unsupported" => "library-common-local-unsupported",
        "file_action_rejected" => "library-common-local-rejected",
        "file_action_service_unavailable" => "library-common-local-service-unavailable",
        "file_action_cancelled" => "library-common-local-cancelled",
        "file_action_outcome_unknown" => "library-common-local-outcome-unknown",
        _ => return problem(locale, value),
    };
    format(locale, key, &[("code", Arg::Text(&value.code))])
}

pub fn library_failure(locale: Locale, value: &ControlFailure) -> String {
    match &value.problem {
        Some(value) => library_problem(locale, value),
        None => control_failure(locale, value),
    }
}

/// Render this block directly; nesting a multi-line message in a scalar argument
/// would sanitize its line breaks. The original Problem remains in the SDK.
pub fn library_problem_detail(locale: Locale, value: &Problem) -> String {
    format(
        locale,
        "library-common-public-diagnostic",
        &[
            ("guidance", Arg::Message(&library_problem(locale, value))),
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

pub fn library_filter(locale: Locale, value: LibraryFilter) -> String {
    text(
        locale,
        match value {
            LibraryFilter::Completed => "library-common-completed",
            LibraryFilter::History => "library-common-history",
        },
    )
}

/// The recorded timestamp is UTC metadata. Missing or out-of-range values never
/// acquire an invented date, local zone, or publication guarantee.
pub fn library_recorded_at(locale: Locale, milliseconds: Option<u64>) -> String {
    let Some(milliseconds) = milliseconds else {
        return text(locale, "library-common-date-not-recorded");
    };
    let Ok(date) =
        time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(milliseconds) * 1_000_000)
    else {
        return text(locale, "library-common-date-unavailable");
    };
    if !(1..=9999).contains(&date.year()) {
        return text(locale, "library-common-date-unavailable");
    }
    format(
        locale,
        "library-common-recorded-utc",
        &[("date", Arg::Message(&crate::human_date(locale, date)))],
    )
}

pub fn file_action(locale: Locale, value: FileAction) -> String {
    text(
        locale,
        match value {
            FileAction::OpenFile => "library-common-open-file",
            FileAction::RevealFile => "library-common-reveal-file",
            FileAction::OpenDirectory => "library-common-open-directory",
        },
    )
}
pub fn file_action_mode(locale: Locale, value: FileActionMode) -> String {
    text(
        locale,
        match value {
            FileActionMode::Probe => "library-common-probe",
            FileActionMode::Dispatch => "library-common-dispatch",
        },
    )
}
pub fn file_action_status(locale: Locale, value: FileActionStatus) -> String {
    text(
        locale,
        match value {
            FileActionStatus::Validated => "library-common-validated",
            FileActionStatus::Submitted => "library-common-submitted",
        },
    )
}
pub fn retired_record_lines(locale: Locale, receipt: &RetiredRecord) -> Vec<String> {
    vec![
        format(
            locale,
            "library-common-receipt",
            &[
                ("id", Arg::Text(&receipt.id.to_string())),
                (
                    "previous",
                    Arg::Text(&receipt.previous_revision.to_string()),
                ),
                ("revision", Arg::Text(&receipt.revision.to_string())),
                ("sequence", Arg::Text(&receipt.sequence.to_string())),
            ],
        ),
        text(locale, "library-common-receipt-scope"),
    ]
}
pub fn file_action_result_lines(locale: Locale, result: &FileActionResult) -> Vec<String> {
    vec![
        format(
            locale,
            "library-common-local-result",
            &[
                ("id", Arg::Text(&result.id.to_string())),
                ("revision", Arg::Text(&result.revision.to_string())),
                ("action", Arg::Message(&file_action(locale, result.action))),
                ("mode", Arg::Message(&file_action_mode(locale, result.mode))),
            ],
        ),
        file_action_status(locale, result.status),
    ]
}
