use clap::{
    Error,
    error::{ContextKind, ErrorKind},
};
use liquid_i18n::{Arg, Locale, format, text};

/// Clap's control-flow errors also carry successful help and version output.
/// Keep those streams intact, as well as the existing diagnostic for scripts.
pub(super) fn exit(error: Error, locale: Locale, machine: bool) -> ! {
    if !machine && let Some(message) = diagnostic(&error, locale) {
        eprintln!("{message}");
        std::process::exit(error.exit_code());
    }
    error.exit()
}

fn diagnostic(error: &Error, locale: Locale) -> Option<String> {
    use ErrorKind::*;
    let key = match error.kind() {
        UnknownArgument => "cli-parse-unknown-option",
        InvalidSubcommand => "cli-parse-unknown-command",
        MissingSubcommand => "cli-parse-command-required",
        MissingRequiredArgument => "cli-parse-required",
        ArgumentConflict => "cli-parse-conflict",
        InvalidValue | ValueValidation | NoEquals | TooManyValues | TooFewValues
        | WrongNumberOfValues | InvalidUtf8 => "cli-parse-value",
        _ => return None,
    };
    let mut lines = vec![text(locale, key)];
    // These contexts come from the command schema, except UnknownArgument,
    // for which Clap can return an arbitrary positional value, including a URL.
    if let Some(argument) = error.get(ContextKind::InvalidArg) {
        let arg = argument.to_string();
        let flag_name = arg.starts_with('-')
            && arg.len() <= 80
            && arg
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b));
        if error.kind() != UnknownArgument || flag_name {
            lines.push(arg);
        }
    }
    if let Some(other) = error.get(ContextKind::PriorArg) {
        lines.push(other.to_string());
    }
    if let Some(values) = error.get(ContextKind::ValidValue) {
        lines.push(format(
            locale,
            "cli-shell-choices",
            &[("values", Arg::Text(&values.to_string()))],
        ));
    }
    let suggested = error
        .get(ContextKind::SuggestedArg)
        .or_else(|| error.get(ContextKind::SuggestedSubcommand));
    if let Some(suggested) = suggested {
        lines.push(format(
            locale,
            "cli-parse-suggestion",
            &[("option", Arg::Text(&suggested.to_string()))],
        ));
    }
    if let Some(usage) = error.get(ContextKind::Usage) {
        let usage = usage.to_string();
        // Clap's heading is fixed in its structured Usage context. Command and
        // option names following the heading are part of the stable CLI syntax.
        lines.push(format!(
            "{} {}",
            text(locale, "cli-shell-usage"),
            usage.strip_prefix("Usage: ").unwrap_or(&usage)
        ));
    }
    lines.push(text(locale, "cli-parse-help"));
    Some(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{Arg as ClapArg, Command};

    #[test]
    fn diagnostics_use_clap_context_without_echoing_rejected_private_input() {
        for language in Locale::ALL {
            let cmd = Command::new("liquid").arg(
                ClapArg::new("mode")
                    .long("mode")
                    .value_parser(["auto", "manual"]),
            );
            let rejection = cmd
                .clone()
                .try_get_matches_from(["liquid", "--mode", "private-value"])
                .unwrap_err();
            let result = diagnostic(&rejection, language).unwrap();
            assert!(result.contains(&text(language, "cli-parse-value")));
            assert!(
                result.contains("--mode") && result.contains("manual") && result.contains("--help")
            );
            assert!(!result.contains("private-value"));
            let unknown = cmd
                .clone()
                .try_get_matches_from(["liquid", "https://example.test/?token=private-value"])
                .unwrap_err();
            assert!(
                !diagnostic(&unknown, language)
                    .unwrap()
                    .contains("private-value")
            );
            let help = cmd.try_get_matches_from(["liquid", "--help"]).unwrap_err();
            assert!(diagnostic(&help, language).is_none());
        }
    }
}
