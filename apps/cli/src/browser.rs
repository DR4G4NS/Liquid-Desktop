//! Local browser installation diagnostics, independent of daemon startup and IPC.
use crate::{Language, downloads::locale, emit_json};
use clap::Subcommand;
use liquid_protocol::{
    PROTOCOL_VERSION,
    browser_integration::{DiagnosticError, inspect},
};
use std::io::{self, Write};

#[derive(Subcommand)]
pub(crate) enum Action {
    /// Revisar la instalación del navegador para este perfil.
    Status,
    Plan {
        #[arg(long, value_hint = clap::ValueHint::DirPath)]
        intake: std::path::PathBuf,
    },
    Apply {
        #[arg(long, value_hint = clap::ValueHint::DirPath)]
        intake: std::path::PathBuf,
        #[arg(long)]
        plan: String,
    },
    ReviewRemoval,
    Remove {
        #[arg(long)]
        installation_id: liquid_protocol::Uuid,
    },
}

pub(crate) fn run(action: Action, profile: &str, json: bool, language: Language) -> u8 {
    use liquid_protocol::browser_integration::setup::{Operation, Outcome, SetupError, execute};
    let result = match action {
        Action::Status => return status(profile, json, language),
        Action::Plan { intake } => execute(profile, Operation::Plan { intake }),
        Action::Apply { intake, plan } => {
            execute(profile, Operation::Plan { intake }).and_then(|preview| match preview {
                Outcome::Plan(review) if review.plan_id == plan => {
                    execute(profile, Operation::Apply(review))
                }
                _ => Err(SetupError::Changed),
            })
        }
        Action::ReviewRemoval => execute(profile, Operation::ReviewRemoval),
        Action::Remove { installation_id } => {
            execute(profile, Operation::Remove { installation_id })
        }
    };
    let loc = locale(language);
    match result {
        Ok(outcome) if json => u8::from(
            emit_json(&serde_json::json!({
                "schema_version": PROTOCOL_VERSION, "reply": outcome
            }))
            .is_err(),
        ),
        Ok(outcome) => {
            for line in liquid_i18n::setup_lines(loc, &outcome) {
                println!("{line}");
            }
            0
        }
        Err(error) => {
            if json {
                let _ = emit_json(
                    &serde_json::json!({"schema_version": PROTOCOL_VERSION,"error":{"code":error}}),
                );
            } else {
                eprintln!("{}", liquid_i18n::setup_error(loc, error));
            }
            if matches!(
                error,
                SetupError::InvalidProfile | SetupError::InvalidDirectory
            ) {
                2
            } else {
                1
            }
        }
    }
}

pub(crate) fn status(profile: &str, json: bool, language: Language) -> u8 {
    let locale = locale(language);
    match inspect(profile) {
        Ok(status) => {
            if json {
                let output = serde_json::json!({
                    "schema_version": PROTOCOL_VERSION,
                    "reply": {"kind": "browser_status", "data": status}
                });
                if emit_json(&output).is_err() {
                    return 1;
                }
            } else {
                let mut stdout = io::stdout().lock();
                for line in liquid_i18n::browser_status_lines(locale, &status) {
                    if writeln!(stdout, "{line}").is_err() {
                        return 1;
                    }
                }
            }
            0
        }
        Err(error) => {
            if json {
                let output = serde_json::json!({
                    "schema_version": PROTOCOL_VERSION,
                    "error": {"code": error}
                });
                if emit_json(&output).is_err() {
                    return 1;
                }
            } else {
                eprintln!("{}", liquid_i18n::browser_diagnostic_error(locale, error));
            }
            if error == DiagnosticError::InvalidProfile {
                2
            } else {
                1
            }
        }
    }
}

pub(crate) fn localize_help(command: clap::Command, language: Language) -> clap::Command {
    let tr = |key| liquid_i18n::text(locale(language), key);
    command.mut_subcommand("browser", |browser| {
        browser
            .about(tr("browser-settings-description"))
            .mut_subcommand("status", |status| {
                status.about(tr("browser-cli-help-status"))
            })
    })
}
