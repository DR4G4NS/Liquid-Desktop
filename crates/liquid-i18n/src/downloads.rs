//! Shared values in the human download views. Wire enums remain canonical.
use crate::{Arg, Locale, format, text};
use liquid_protocol::{
    Job, JobState, TransferMode, Verification,
    controls::{ControlFailure, ControlKind, ControlPhase},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionLabel {
    Downloads,
    Links,
    Queues,
    Automations,
    Settings,
    Library,
}
pub fn section(locale: Locale, section: SectionLabel) -> String {
    text(
        locale,
        match section {
            SectionLabel::Downloads => "downloads-section-downloads",
            SectionLabel::Links => "downloads-section-links",
            SectionLabel::Queues => "downloads-section-queues",
            SectionLabel::Automations => "downloads-section-automations",
            SectionLabel::Settings => "downloads-section-settings",
            SectionLabel::Library => "downloads-section-library",
        },
    )
}
pub fn job_state(locale: Locale, state: &JobState) -> String {
    text(
        locale,
        match state {
            JobState::Held => "downloads-state-held",
            JobState::Queued => "downloads-state-queued",
            JobState::Transferring => "downloads-state-transferring",
            JobState::Pausing => "downloads-state-pausing",
            JobState::Paused => "downloads-state-paused",
            JobState::Cancelling => "downloads-state-cancelling",
            JobState::Finalizing => "downloads-state-finalizing",
            JobState::Completed => "downloads-state-completed",
            JobState::Cancelled => "downloads-state-cancelled",
            JobState::Failed => "downloads-state-failed",
            JobState::Interrupted => "downloads-state-interrupted",
        },
    )
}
pub fn control_kind(locale: Locale, kind: ControlKind) -> String {
    text(
        locale,
        match kind {
            ControlKind::Start => "downloads-control-start",
            ControlKind::Pause => "downloads-control-pause",
            ControlKind::Resume => "downloads-control-resume",
            ControlKind::Retry => "downloads-control-retry",
            ControlKind::Cancel => "downloads-control-cancel",
            ControlKind::RenewSource => "downloads-control-renew-source",
            ControlKind::ReplaceSource => "downloads-control-replace-source",
            ControlKind::SetPolicy => "downloads-control-set-policy",
            ControlKind::SetMirrors => "downloads-control-set-mirrors",
            ControlKind::SetJobQueue => "downloads-control-set-job-queue",
            ControlKind::ApplyJobOptions => "downloads-control-apply-job-options",
        },
    )
}
pub fn control_phase(locale: Locale, phase: ControlPhase) -> String {
    text(
        locale,
        match phase {
            ControlPhase::AwaitingAck => "downloads-phase-awaiting-ack",
            ControlPhase::AwaitingBarrier => "downloads-phase-awaiting-barrier",
            ControlPhase::Indeterminate => "downloads-phase-indeterminate",
            ControlPhase::Settled => "downloads-phase-settled",
            ControlPhase::Rejected => "downloads-phase-rejected",
            ControlPhase::Reconciled => "downloads-phase-reconciled",
        },
    )
}
pub fn transfer_mode(locale: Locale, mode: TransferMode) -> String {
    text(
        locale,
        match mode {
            TransferMode::Auto => "downloads-mode-auto",
            TransferMode::Sequential => "downloads-mode-sequential",
            TransferMode::Manual => "downloads-mode-manual",
        },
    )
}
pub fn verification(locale: Locale, value: &Verification) -> String {
    text(
        locale,
        match value {
            Verification::NotRequested => "downloads-verification-not-requested",
            Verification::Pending => "downloads-verification-pending",
            Verification::Matched => "downloads-verification-matched",
            Verification::Mismatch => "downloads-verification-mismatch",
        },
    )
}
pub fn segment_reason(locale: Locale, reason: &str) -> String {
    let key = if reason.ends_with(" [abbreviated]") {
        "downloads-reason-abbreviated"
    } else {
        match reason.split([' ', '{']).next().unwrap_or("") {
            "sequential" | "StartingSequential" => "downloads-reason-sequential",
            "SampleTooShort" | "MeasuringBaseline" => "downloads-reason-measuring",
            "Exploring" => "downloads-reason-exploring",
            "GainConfirmed" => "downloads-reason-gain-confirmed",
            "NoMeasuredGain" => "downloads-reason-no-gain",
            "Errors" => "downloads-reason-errors",
            "DiskBackpressure" => "downloads-reason-disk",
            "WriterPressureObserved" => "downloads-reason-writer-observed",
            "queue_payload_wait" => "downloads-reason-queue-wait",
            "payload_budget_wait" => "downloads-reason-budget-wait",
            "RateLimited" | "rate_limited" => "downloads-reason-rate",
            "ResourceLimit" => "downloads-reason-resource",
            "InsufficientRemaining" => "downloads-reason-remaining",
            "ManualCeiling" | "manual_ceiling" => "downloads-reason-manual",
            "CoolingDown" => "downloads-reason-cooling",
            _ => "downloads-reason-unknown",
        }
    };
    text(locale, key)
}
pub fn resume_description(locale: Locale, job: &Job) -> String {
    text(
        locale,
        if job.state == JobState::Held {
            "downloads-resume-held"
        } else if job.resumable {
            "downloads-resume-candidate"
        } else {
            "downloads-resume-unavailable"
        },
    )
}
pub fn control_failure(locale: Locale, failure: &ControlFailure) -> String {
    match &failure.problem {
        Some(problem) => crate::problem(locale, problem),
        None => format(
            locale,
            "downloads-error-technical",
            &[(
                "detail",
                Arg::Text(crate::technical_detail(&failure.message)),
            )],
        ),
    }
}

/// Display-only bounded UTF-8 view. The original path/name/URL in the DTO is
/// retained; callers use this only for human text, never commands or JSON.
pub fn display_value(value: &str) -> String {
    const MAX_DISPLAY: usize = 1024;
    let mut end = value.len().min(MAX_DISPLAY);
    if end < value.len() {
        end -= 3;
        while !value.is_char_boundary(end) {
            end -= 1;
        }
    }
    let mut output: String = value[..end]
        .chars()
        .filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if end < value.len() {
        output.push_str("...");
    }
    output
}
