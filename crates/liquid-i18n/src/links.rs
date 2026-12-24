//! Link review presentation never changes captured URLs, selection or acceptance.
use crate::{
    Arg, Locale, configuration_problem, control_failure, display_value, format, problem, text,
};
use liquid_protocol::{
    Problem,
    batch::{BatchEntryStatus, DuplicateEvidence, DuplicateKind, DuplicateTarget},
    batch_input::{BatchInputError, BatchInputErrorKind},
    controls::ControlFailure,
};

pub fn batch_problem(locale: Locale, value: &Problem) -> String {
    let key = match value.code.as_str() {
        "revision_conflict" | "batch_revision_conflict" => "links-common-conflict",
        "invalid_link_xml" => "links-xml-invalid",
        "invalid_metalink" => "links-metalink-invalid",
        "invalid_batch" => "links-common-invalid-batch",
        "invalid_url" => "links-common-invalid-url",
        "invalid_batch_patch" | "invalid_batch_edit" | "invalid_package_edit" => {
            "links-common-invalid-edit"
        }
        "package_invalid_name" => "links-package-invalid-name",
        "package_capacity" => "links-package-capacity",
        "package_not_found" => "links-package-not-found",
        "package_invalid_rows" => "links-package-invalid-rows",
        "package_entry_accepted" => "links-package-entry-accepted",
        "package_not_empty" => "links-package-not-empty",
        "batch_not_found" | "batch_removed" => "links-common-unavailable",
        "batch_capacity" | "batch_history_capacity" => "links-common-capacity",
        "batch_entry_accepted" => "links-common-entry-accepted",
        "batch_empty_selection" => "links-common-empty-selection",
        "batch_destination_conflict" => "links-common-destination-conflict",
        "invalid_batch_references" | "batch_reference_missing" => "links-common-reference",
        "queue_not_found" | "queue_removed" => "links-common-queue-unavailable",
        "configuration_conflict"
        | "options_preview_required"
        | "queue_directory_missing"
        | "invalid_transfer_profile"
        | "transfer_profile_not_found"
        | "transfer_profile_removed"
        | "invalid_transfer_directory"
        | "invalid_limits" => {
            return configuration_problem(locale, value);
        }
        _ => return problem(locale, value),
    };
    format(locale, key, &[("code", Arg::Text(&value.code))])
}

pub fn metalink_summary(
    locale: Locale,
    reference: &liquid_protocol::batch::MetalinkReference,
) -> String {
    let mut summary = format(
        locale,
        "links-metalink-reference",
        &[
            ("hash", Arg::Text(&reference.sha256)),
            ("count", Arg::Number(reference.mirror_origins.len() as u16)),
        ],
    );
    for origin in &reference.mirror_origins {
        summary.push_str(" · ");
        summary.push_str(&crate::display_value(origin));
    }
    summary
}

pub fn batch_failure(locale: Locale, value: &ControlFailure) -> String {
    match &value.problem {
        Some(problem) => batch_problem(locale, problem),
        None => control_failure(locale, value),
    }
}

/// Expanded rows retain both public diagnostic fields, each bounded to512
/// bytes by the protocol. Sanitization only changes their presentation.
pub fn batch_problem_detail(locale: Locale, value: &Problem) -> String {
    format(
        locale,
        "links-common-public-diagnostic",
        &[
            ("guidance", Arg::Message(&batch_problem(locale, value))),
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

pub fn batch_input_error(locale: Locale, value: &BatchInputError) -> String {
    let message = text(
        locale,
        match value.kind {
            BatchInputErrorKind::MixedDocuments => "links-metalink-separate",
            BatchInputErrorKind::InvalidSelection => "links-common-input-selection",
            BatchInputErrorKind::PathTooLong => "links-common-input-path",
            BatchInputErrorKind::NotRegularFile => "links-common-input-regular",
            BatchInputErrorKind::TooLarge => "links-common-input-size",
            BatchInputErrorKind::InvalidUtf8 => "links-common-input-utf8",
            BatchInputErrorKind::UnsupportedControls => "links-common-input-controls",
            BatchInputErrorKind::TooManyEntries => "links-common-input-lines",
            BatchInputErrorKind::EmptyInput => "links-common-input-empty",
            BatchInputErrorKind::ReadFailed => "links-common-input-read",
            BatchInputErrorKind::Cancelled => "links-common-input-cancelled",
            BatchInputErrorKind::Busy => "links-common-input-busy",
        },
    );
    match value.file_index {
        Some(index) => format(
            locale,
            "links-common-input-file",
            &[
                ("index", Arg::Number(index.into())),
                ("message", Arg::Message(&message)),
            ],
        ),
        None => message,
    }
}

pub fn batch_entry_status(locale: Locale, value: BatchEntryStatus) -> String {
    text(
        locale,
        match value {
            BatchEntryStatus::Accepted => "links-common-status-accepted",
            BatchEntryStatus::Started => "links-common-status-started",
            BatchEntryStatus::AlreadyAccepted => "links-common-status-already-accepted",
            BatchEntryStatus::Rejected => "links-common-status-rejected",
        },
    )
}

/// Literal duplicate evidence is not proof that two sources contain equal bytes.
pub fn batch_duplicate(locale: Locale, value: &DuplicateEvidence) -> String {
    let kind = text(
        locale,
        match value.kind {
            DuplicateKind::SameInputUrl => "links-common-duplicate-url",
            DuplicateKind::SameDestination => "links-common-duplicate-destination",
        },
    );
    let target = match value.target {
        DuplicateTarget::Entry { entry_id } => format(
            locale,
            "links-common-duplicate-entry",
            &[("id", Arg::Number(entry_id))],
        ),
        DuplicateTarget::Job { job_id } => format(
            locale,
            "links-common-duplicate-job",
            &[("id", Arg::Text(&job_id.to_string()))],
        ),
    };
    format(
        locale,
        "links-common-duplicate",
        &[
            ("kind", Arg::Message(&kind)),
            ("target", Arg::Message(&target)),
        ],
    )
}
