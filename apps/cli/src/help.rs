use super::Language;
use clap::Command;
use liquid_i18n::{Locale, optional_text};

pub(super) fn headings(mut command: Command, locale: Locale) -> Command {
    let label = |id| liquid_i18n::text(locale, id);
    if command.get_name() == "help" {
        command = command.about(label("cli-shell-help-command"));
    }
    command
        .help_template(format!(
            "{{before-help}}{{about-with-newline}}\n{} {{usage}}\n\n{{all-args}}{{after-help}}",
            label("cli-shell-usage")
        ))
        .subcommand_help_heading(label("cli-shell-commands"))
        .mut_args(|mut arg| {
            let builtin = match arg.get_id().as_str() {
                "help" => Some("cli-shell-help"),
                "version" => Some("cli-shell-version"),
                _ => None,
            };
            if let Some(id) = builtin {
                arg = arg.help(label(id)).long_help(label(id));
            }
            if arg.get_action().takes_values() {
                arg = value_hints(arg, locale);
            }
            let section = if arg.is_positional() {
                "cli-shell-arguments"
            } else {
                "cli-shell-options"
            };
            arg.help_heading(label(section))
        })
        .mut_subcommands(|child| headings(child, locale))
}

fn value_hints(mut arg: clap::Arg, locale: Locale) -> clap::Arg {
    let mut hints = Vec::new();
    if !arg.is_hide_default_value_set() && !arg.get_default_values().is_empty() {
        let values = arg
            .get_default_values()
            .iter()
            .map(|v| {
                let text = v.to_string_lossy();
                if text.is_empty() {
                    "\"\"".to_owned()
                } else {
                    text.into_owned()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        hints.push(("cli-shell-default", values));
        arg = arg.hide_default_value(true);
    }
    let choices = arg.get_possible_values();
    if !arg.is_hide_possible_values_set() && choices.iter().all(|v| v.get_help().is_none()) {
        let values = choices
            .iter()
            .filter(|v| !v.is_hide_set())
            .map(|v| v.get_name())
            .collect::<Vec<_>>();
        if !values.is_empty() {
            hints.push(("cli-shell-choices", values.join(", ")));
            arg = arg.hide_possible_values(true);
        }
    }
    if !hints.is_empty() {
        let mut short = arg.get_help().map(ToString::to_string).unwrap_or_default();
        let mut long = arg.get_long_help().map(ToString::to_string);
        for (key, values) in hints {
            let suffix =
                liquid_i18n::format(locale, key, &[("values", liquid_i18n::Arg::Text(&values))]);
            short.push(' ');
            short.push_str(&suffix);
            if let Some(text) = &mut long {
                text.push(' ');
                text.push_str(&suffix);
            }
        }
        arg = arg.help(short);
        if let Some(long) = long {
            arg = arg.long_help(long);
        }
    }
    arg
}

/// Supply descriptions from the command tree's stable names. Existing
/// feature-specific help is applied afterwards, including its examples.
pub(super) fn localize(command: Command, language: Language) -> Command {
    visit(command, "", super::downloads::locale(language))
}

fn shared_argument(path: &str, name: &str) -> Option<&'static str> {
    if path == "links-create" && name == "queue-revision" {
        return Some("downloads-help-queue-revision");
    }
    Some(match name {
        "mode" => "queues-cli-help-mode",
        "max-streams" => "queues-cli-help-streams",
        "rate" => "queues-cli-help-rate",
        "inherit-mode" => "downloads-help-inherit-mode",
        "inherit-streams" => "downloads-help-inherit-streams",
        "inherit-rate" => "downloads-help-inherit-rate",
        "priority" => "queues-cli-help-priority",
        "no-directory" => "queues-cli-help-no-directory",
        "inherit-directory" => "queues-cli-help-inherit-directory",
        "idempotency-key" => "queues-cli-help-key",
        "queue-revision" => "queues-cli-help-queue-revision",
        _ => return None,
    })
}

fn visit(mut command: Command, path: &str, locale: Locale) -> Command {
    if !path.is_empty()
        && let Some(description) = optional_text(locale, &format!("cli-cmd-{path}"))
    {
        command = command.about(description);
    }
    command
        .mut_args(|arg| {
            let name = arg.get_id().as_str().replace('_', "-");
            let specific = format!("cli-arg-{path}-{name}");
            let common = format!("cli-arg-{name}");
            match optional_text(locale, &specific)
                .or_else(|| shared_argument(path, &name).map(|id| liquid_i18n::text(locale, id)))
                .or_else(|| optional_text(locale, &common))
            {
                Some(description) => arg.help(description),
                None => arg,
            }
        })
        .mut_subcommands(|child| {
            let child_path = if path.is_empty() {
                child.get_name().to_owned()
            } else {
                format!("{path}-{}", child.get_name())
            };
            visit(child, &child_path, locale)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn inventory(command: &Command, path: &str, entries: &mut BTreeMap<String, String>) {
        entries.insert(
            path.into(),
            command
                .get_about()
                .map(ToString::to_string)
                .unwrap_or_default(),
        );
        for arg in command.get_arguments() {
            entries.insert(
                format!("{path} {}", arg.get_id()),
                arg.get_help().map(ToString::to_string).unwrap_or_default(),
            );
        }
        for child in command.get_subcommands() {
            inventory(child, &format!("{path} {}", child.get_name()), entries);
        }
    }

    #[test]
    fn every_application_command_and_argument_has_help_in_both_languages() {
        let for_language = |language| {
            let mut entries = BTreeMap::new();
            inventory(&crate::cli_command(language), "liquid", &mut entries);
            entries
        };
        let spanish = for_language(Language::Es);
        let english = for_language(Language::En);
        assert!(spanish.keys().eq(english.keys()));
        let missing: Vec<_> = spanish
            .iter()
            .filter_map(|(key, es)| {
                let en = &english[key];
                (es.is_empty()
                    || en.is_empty()
                    || es == en
                    || es.starts_with('[')
                    || en.starts_with('['))
                .then_some(key)
            })
            .collect();
        assert!(
            missing.is_empty(),
            "Missing translated CLI help for {missing:?}"
        );
    }
}
