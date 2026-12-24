//! Profile appearance only. The read path must not print the enclosing snapshot.
use crate::{Language, downloads, print_result, report_transport};
use clap::ValueEnum;
use liquid_protocol::{
    Appearance, Command, PROTOCOL_VERSION, Problem, Reply, Uuid, client::Client,
};

#[derive(Clone, Copy, ValueEnum)]
enum Switch {
    On,
    Off,
}

impl Switch {
    fn enabled(self) -> bool {
        matches!(self, Self::On)
    }
}

#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("change").multiple(true).args(["compact", "confirm_exit"])))]
pub(crate) struct Args {
    #[arg(long, value_enum)]
    compact: Option<Switch>,
    #[arg(long, value_enum)]
    confirm_exit: Option<Switch>,
    #[arg(long, requires = "change")]
    revision: Option<u64>,
}

impl Args {
    fn change(&self, observed: Appearance) -> Result<Option<Command>, Problem> {
        if self.compact.is_none() && self.confirm_exit.is_none() {
            return Ok(None);
        }
        // Never apply an omitted value observed at an older revision, even if
        // the caller supplied a future revision that could soon become valid.
        if self
            .revision
            .is_some_and(|value| value != observed.revision)
        {
            return Err(Problem::new(
                "revision_conflict",
                "Appearance revision differs from the current revision",
                "Read the current settings with liquid appearance",
            ));
        }
        Ok(Some(Command::SetAppearance {
            request_id: Uuid::new_v4(),
            expected_revision: observed.revision,
            compact: self.compact.map_or(observed.compact, Switch::enabled),
            confirm_exit: self
                .confirm_exit
                .map_or(observed.confirm_exit, Switch::enabled),
        }))
    }
}

pub(crate) fn print(appearance: Appearance, lang: Language) {
    println!(
        "{}",
        liquid_i18n::format(
            lang,
            "resources-common-revision",
            &[(
                "value",
                liquid_i18n::Arg::Text(&appearance.revision.to_string())
            )],
        )
    );
    for (label, enabled) in [
        ("appearance-compact", appearance.compact),
        ("appearance-confirm-exit", appearance.confirm_exit),
    ] {
        let key = if enabled {
            "appearance-on"
        } else {
            "appearance-off"
        };
        println!(
            "{}",
            downloads::field(lang, label, &downloads::tr(lang, key))
        );
    }
}

fn failure(problem: Problem, json: bool, language: Language) -> u8 {
    if json {
        return print_result(Ok(Reply::Error(problem)), true, language);
    }
    let message = if problem.code == "revision_conflict" {
        "cli-appearance-conflict"
    } else {
        "appearance-failed"
    };
    eprintln!(
        "{} [{}]",
        downloads::tr(language, message),
        crate::safe_text(&problem.code)
    );
    1
}

pub(crate) async fn execute(client: &Client, args: Args, json: bool, language: Language) -> u8 {
    let observed = match client.call(Command::List).await {
        Ok(Reply::Snapshot(snapshot)) => snapshot.appearance,
        error @ (Err(_) | Ok(Reply::Error(_))) => return print_result(error, json, language),
        _ => return report_transport("Unexpected daemon snapshot response", json),
    };
    let command = match args.change(observed) {
        Ok(Some(command)) => command,
        Ok(None) if json => {
            return u8::from(
                crate::emit_json(&serde_json::json!({
                    "schema_version": PROTOCOL_VERSION,
                    "reply": {"kind": "appearance", "data": {"appearance": observed}}
                }))
                .is_err(),
            );
        }
        Ok(None) => {
            print(observed, language);
            return 0;
        }
        Err(problem) => return failure(problem, json, language),
    };
    let Command::SetAppearance {
        request_id,
        expected_revision,
        compact,
        confirm_exit,
    } = command
    else {
        unreachable!("appearance edit")
    };
    match client.call(command).await {
        Ok(Reply::Appearance {
            request_id: id,
            appearance,
        }) if request_id == id
            && expected_revision.checked_add(1) == Some(appearance.revision)
            && compact == appearance.compact
            && confirm_exit == appearance.confirm_exit =>
        {
            print_result(
                Ok(Reply::Appearance {
                    request_id,
                    appearance,
                }),
                json,
                language,
            )
        }
        Ok(Reply::Error(problem)) => failure(problem, json, language),
        Err(error) => report_transport(&error, json),
        _ => report_transport(
            "Appearance acknowledgement did not match the submitted change",
            json,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(args: &[&str]) -> Result<Args, clap::Error> {
        let cli = crate::Args::try_parse_from(["liquid", "appearance"].iter().chain(args))?;
        let crate::Action::Appearance(input) = cli.command else {
            panic!("appearance command")
        };
        Ok(input)
    }

    #[test]
    fn read_edits_and_explicit_revisions_preserve_unmentioned_values() {
        let observed = Appearance {
            revision: 73,
            compact: true,
            confirm_exit: false,
        };
        assert!(parse(&[]).unwrap().change(observed).unwrap().is_none());
        assert!(parse(&["--revision", "73"]).is_err());
        assert!(parse(&["--compact", "maybe"]).is_err());
        for (args, desired) in [
            (&["--compact", "off"][..], (false, false)),
            (&["--confirm-exit", "on"], (true, true)),
            (
                &[
                    "--revision",
                    "73",
                    "--compact",
                    "off",
                    "--confirm-exit",
                    "on",
                ],
                (false, true),
            ),
        ] {
            let Some(Command::SetAppearance {
                request_id,
                expected_revision,
                compact,
                confirm_exit,
            }) = parse(args).unwrap().change(observed).unwrap()
            else {
                panic!("missing change")
            };
            assert!(!request_id.is_nil());
            assert_eq!(expected_revision, observed.revision);
            assert_eq!((compact, confirm_exit), desired);
        }
        for wrong in ["72", "74"] {
            let result = parse(&["--revision", wrong, "--compact", "off"])
                .unwrap()
                .change(observed);
            assert!(matches!(result,Err(problem) if problem.code == "revision_conflict"));
        }
    }
}
