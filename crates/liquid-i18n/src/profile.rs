//! Human profile-control receipts; locale never changes a command or Problem.
use crate::{Arg, Locale, control_failure, display_value, format, problem, text};
use liquid_protocol::{
    Problem, ProfileControlAction, ProfileControlPhase, controls::ControlFailure,
};

pub fn profile_phase(locale: Locale, phase: ProfileControlPhase) -> String {
    text(
        locale,
        match phase {
            ProfileControlPhase::Running => "pc-phase-running",
            ProfileControlPhase::Pausing => "pc-phase-pausing",
            ProfileControlPhase::Paused => "pc-phase-paused",
        },
    )
}
pub fn profile_action(locale: Locale, action: ProfileControlAction) -> String {
    text(
        locale,
        match action {
            ProfileControlAction::Pause => "pc-action-pause",
            ProfileControlAction::Continue => "pc-action-continue",
        },
    )
}
pub fn profile_problem(locale: Locale, value: &Problem) -> String {
    let key = match value.code.as_str() {
        "profile_control_conflict" => Some("pc-conflict"),
        "profile_control_pending" | "profile_pause_pending" => Some("pc-barriers"),
        "profile_control_indeterminate" => Some("pc-indeterminate"),
        "invalid_profile_control"
        | "profile_control_progress_invalid"
        | "profile_control_invalid" => Some("pc-invalid"),
        _ => None,
    };
    let guidance = key.map_or_else(
        || problem(locale, value),
        |id| format(locale, id, &[("code", Arg::Text(&value.code))]),
    );
    format(
        locale,
        "library-common-public-diagnostic",
        &[
            ("guidance", Arg::Message(&guidance)),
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
pub fn profile_failure(locale: Locale, value: &ControlFailure) -> String {
    match &value.problem {
        Some(problem) => profile_problem(locale, problem),
        None => control_failure(locale, value),
    }
}
