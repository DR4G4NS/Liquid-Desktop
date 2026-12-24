//! Local diagnostics use the same wording in the desktop app, CLI and TUI.
use crate::{Arg, Locale, format, text};
use liquid_protocol::browser_integration::{
    ArtifactRole, ArtifactState, BrowserStatus, DiagnosticError, InstallPhase,
    setup::{Outcome, SetupError},
};

pub fn setup_error(locale: Locale, error: SetupError) -> String {
    text(
        locale,
        match error {
            SetupError::Unsupported => "browser-setup-unsupported",
            SetupError::InvalidProfile => "browser-setup-invalid-profile",
            SetupError::InvalidDirectory => "browser-setup-invalid-directory",
            SetupError::HostMissing => "browser-setup-host-missing",
            SetupError::Busy => "browser-setup-busy",
            SetupError::Changed => "browser-setup-changed",
            SetupError::Unavailable => "browser-setup-unavailable",
        },
    )
}

pub fn setup_lines(locale: Locale, outcome: &Outcome) -> Vec<String> {
    match outcome {
        Outcome::Plan(review) => {
            let mut lines = vec![
                format(
                    locale,
                    "browser-setup-receive",
                    &[
                        ("profile", Arg::Text(&review.profile)),
                        ("path", Arg::Message(&review.intake.to_string_lossy())),
                    ],
                ),
                text(locale, "browser-setup-targets"),
            ];
            for path in &review.paths {
                lines.push(format(
                    locale,
                    "browser-setup-path",
                    &[("path", Arg::Message(&path.to_string_lossy()))],
                ));
            }
            lines.push(text(
                locale,
                if review.applicable {
                    "browser-setup-review-apply"
                } else {
                    "browser-setup-changed"
                },
            ));
            lines.push(format(
                locale,
                "browser-setup-plan-id",
                &[("id", Arg::Text(&review.plan_id))],
            ));
            lines
        }
        Outcome::Removal { installation_id } => vec![format(
            locale,
            "browser-setup-review-remove",
            &[("id", Arg::Text(&installation_id.to_string()))],
        )],
        Outcome::Installed => vec![text(locale, "browser-setup-installed")],
        Outcome::Removed => vec![text(locale, "browser-setup-removed")],
    }
}

pub fn browser_status_lines(locale: Locale, status: &BrowserStatus) -> Vec<String> {
    let (phase, next) = match status.phase {
        InstallPhase::Unsupported => ("browser-phase-unsupported", None),
        InstallPhase::Absent => ("browser-phase-absent", Some("browser-next-absent")),
        InstallPhase::Partial => ("browser-phase-partial", Some("browser-next-partial")),
        InstallPhase::Installed => ("browser-phase-installed", Some("browser-next-installed")),
        InstallPhase::Conflict => ("browser-phase-conflict", Some("browser-next-conflict")),
        InstallPhase::Removing => ("browser-phase-removing", Some("browser-next-removing")),
    };
    let mut lines = vec![text(locale, phase)];
    for artifact in &status.artifacts {
        let role = match artifact.role {
            ArtifactRole::Executable => "browser-role-executable",
            ArtifactRole::ChromiumManifest => "browser-role-chromium",
            ArtifactRole::FirefoxManifest => "browser-role-firefox",
            ArtifactRole::Binding => "browser-role-binding",
        };
        let state = match artifact.state {
            ArtifactState::Missing => "browser-state-missing",
            ArtifactState::Owned => "browser-state-owned",
            ArtifactState::Foreign => "browser-state-foreign",
            ArtifactState::Modified => "browser-state-modified",
        };
        lines.push(format(
            locale,
            "browser-artifact-line",
            &[
                ("role", Arg::Message(&text(locale, role))),
                ("state", Arg::Message(&text(locale, state))),
            ],
        ));
    }
    if let Some(matches) = status.profile_matches {
        lines.push(text(
            locale,
            if matches {
                "browser-profile-matches"
            } else {
                "browser-profile-differs"
            },
        ));
    }
    if let Some(matches) = status.environment_matches {
        lines.push(text(
            locale,
            if matches {
                "browser-environment-matches"
            } else {
                "browser-environment-differs"
            },
        ));
    }
    if let Some(next) = next {
        lines.push(text(locale, next));
    }
    lines
}

pub fn browser_diagnostic_error(locale: Locale, error: DiagnosticError) -> String {
    text(
        locale,
        match error {
            DiagnosticError::Busy => "browser-error-busy",
            DiagnosticError::InvalidProfile => "browser-error-profile",
            DiagnosticError::InvalidInstallation => "browser-error-installation",
            DiagnosticError::PermissionDenied => "browser-error-permission",
            DiagnosticError::Unavailable => "browser-error-unavailable",
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::browser_integration::BrowserArtifact;

    #[test]
    fn local_status_distinguishes_conflicting_files_and_another_profile_in_both_languages() {
        let sample = BrowserStatus {
            phase: InstallPhase::Conflict,
            artifacts: vec![BrowserArtifact {
                role: ArtifactRole::FirefoxManifest,
                state: ArtifactState::Modified,
            }],
            profile_matches: Some(false),
            environment_matches: None,
        };
        for (locale, role, state, profile) in [
            (
                Locale::Es,
                "Manifiesto de Firefox",
                "modificado",
                "otro perfil",
            ),
            (
                Locale::En,
                "Firefox manifest",
                "modified",
                "different profile",
            ),
        ] {
            let lines = browser_status_lines(locale, &sample);
            assert_eq!(lines.len(), 4);
            assert!(lines[1].contains(role) && lines[1].contains(state));
            assert!(lines[2].contains(profile));
            assert!(lines[3].contains("liquid-native-install doctor"));
        }
    }
}
