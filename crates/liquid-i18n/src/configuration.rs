//! Configuration guidance is presentation, never preview acceptance or resolution.
use crate::{Arg, Locale, control_failure, format, problem, resource_problem};
use liquid_protocol::{Problem, controls::ControlFailure};

pub fn configuration_problem(locale: Locale, value: &Problem) -> String {
    let key = match value.code.as_str() {
        "revision_conflict" | "configuration_conflict" => "configuration-common-conflict",
        "options_preview_required" => "configuration-common-preview-required",
        "transfer_profile_not_found" | "transfer_profile_removed" => {
            "configuration-common-profile-unavailable"
        }
        "transfer_profile_in_use" => "configuration-common-profile-in-use",
        "transfer_profile_capacity" | "transfer_profile_history_capacity" => {
            "configuration-common-profile-capacity"
        }
        "invalid_transfer_profile" => "configuration-common-invalid-profile",
        "invalid_transfer_directory" | "queue_directory_missing" => {
            "configuration-common-directory"
        }
        "global_cannot_inherit" => "configuration-common-no-parent",
        "job_options_busy" => "configuration-common-job-busy",
        "destination_already_started" => "configuration-common-destination-started",
        "invalid_limits" => return resource_problem(locale, value),
        _ => return problem(locale, value),
    };
    format(locale, key, &[("code", Arg::Text(&value.code))])
}
pub fn configuration_failure(locale: Locale, value: &ControlFailure) -> String {
    match &value.problem {
        Some(problem) => configuration_problem(locale, problem),
        None => control_failure(locale, value),
    }
}
