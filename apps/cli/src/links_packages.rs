use crate::{
    Language,
    downloads::{locale, tr},
    emit_json, print_result, report_transport,
};
use clap::{Args, Subcommand};
use liquid_protocol::{
    Command, PROTOCOL_VERSION, Problem, Reply, Uuid,
    client::Client,
    controls::ControlFailure,
    packages::{OriginOutcome, PackageEdit, PackageOutcome},
};

#[derive(Args)]
pub(crate) struct Scope {
    #[arg(value_name = "BATCH_UUID")]
    batch: Uuid,
    #[arg(long,value_parser=clap::value_parser!(u64).range(1..))]
    revision: u64,
}
#[derive(Subcommand)]
pub(crate) enum Action {
    List {
        #[command(flatten)]
        scope: Scope,
    },
    Create {
        #[command(flatten)]
        scope: Scope,
        #[arg(long)]
        name: String,
    },
    Rename {
        #[command(flatten)]
        scope: Scope,
        #[arg(value_name = "PACKAGE_ID")]
        package: u64,
        #[arg(long)]
        name: String,
    },
    Assign {
        #[command(flatten)]
        scope: Scope,
        #[arg(long, required_unless_present = "none", conflicts_with = "none")]
        package: Option<u64>,
        #[arg(long, required_unless_present = "package", conflicts_with = "package")]
        none: bool,
        #[arg(long,required=true,num_args=1..=128,value_delimiter=',')]
        rows: Vec<u16>,
    },
    Remove {
        #[command(flatten)]
        scope: Scope,
        #[arg(value_name = "PACKAGE_ID")]
        package: u64,
    },
    Origin {
        #[arg(value_name = "JOB_UUID")]
        id: Uuid,
    },
}
pub(crate) fn localize_help(command: clap::Command, language: Language) -> clap::Command {
    command.mut_subcommand("links", |links| {
        links.mut_subcommand("packages", |pkgs| {
            let mut pkgs = pkgs.about(tr(language, "links-package-cli-help"));
            for (name, key) in [
                ("list", "links-package-cli-list"),
                ("create", "links-package-create"),
                ("rename", "links-package-rename"),
                ("assign", "links-package-assign"),
                ("remove", "links-package-remove"),
                ("origin", "links-package-cli-origin"),
            ] {
                pkgs = pkgs.mut_subcommand(name, |sub| {
                    sub.about(tr(language, key)).mut_args(|arg| {
                        let key = match arg.get_id().as_str() {
                            "name" => "links-package-cli-name",
                            "rows" => "links-package-cli-rows",
                            "revision" => "links-package-cli-revision",
                            "none" => "links-package-cli-none",
                            "package" => "links-package-cli-package",
                            _ => return arg,
                        };
                        arg.help(tr(language, key))
                    })
                });
            }
            pkgs
        })
    })
}
impl Action {
    fn command(self, request_id: Uuid) -> Result<Command, Problem> {
        let (scope, edit) = match self {
            Self::Origin { id } if !id.is_nil() => {
                return Ok(Command::InspectBatchOrigin { request_id, id });
            }
            Self::Origin { .. } => return Err(invalid_scope()),
            Self::List { scope } => (scope, None),
            Self::Create { scope, name } => (scope, Some(PackageEdit::Create { name })),
            Self::Rename {
                scope,
                package,
                name,
            } => (scope, Some(PackageEdit::Rename { id: package, name })),
            Self::Assign {
                scope,
                package,
                none,
                rows,
            } => {
                if none == package.is_some() {
                    return Err(invalid_scope());
                }
                (scope, Some(PackageEdit::Assign { package, rows }))
            }
            Self::Remove { scope, package } => (scope, Some(PackageEdit::Remove { id: package })),
        };
        if scope.batch.is_nil() || scope.revision == 0 {
            return Err(invalid_scope());
        }
        let id = scope.batch;
        let expected_revision = scope.revision;
        Ok(if let Some(edit) = edit {
            edit.validate()?;
            Command::EditPackages {
                request_id,
                id,
                expected_revision,
                edit,
            }
        } else {
            Command::InspectPackages {
                request_id,
                id,
                expected_revision,
            }
        })
    }
}
fn invalid_scope() -> Problem {
    Problem::new(
        "invalid_batch_edit",
        "Invalid package scope",
        "Specify the observed batch revision or job UUID",
    )
}
fn report_failure(
    failure: ControlFailure,
    request_id: Uuid,
    id: Uuid,
    rev: Option<u64>,
    json: bool,
    language: Language,
) -> u8 {
    let loc = locale(language);
    if failure.indeterminate {
        if json {
            let _ = emit_json(&serde_json::json!({
                "schema_version":PROTOCOL_VERSION,"error":failure.problem.map_or_else(||serde_json::json!({"code":"package_unconfirmed","message":"Inspect the batch before deciding on another edit"}),|p|serde_json::json!(p)),
                "indeterminate":true,"request_id":request_id,"batch_id":id,"expected_revision":rev,
            }));
        } else {
            eprintln!("{}", tr(language, "links-package-unconfirmed"));
            eprintln!("{id} @ {} · {request_id}", rev.unwrap_or_default());
            if let Some(p) = failure.problem {
                eprintln!("{}", liquid_i18n::package_problem(loc, &p));
            }
        }
        return 4;
    }
    if let Some(p) = failure.problem {
        if json {
            return print_result(Ok(Reply::Error(p)), true, language);
        }
        eprintln!("{}", liquid_i18n::package_problem(loc, &p));
        return 1;
    }
    if json {
        return report_transport(&failure.message, true);
    }
    eprintln!("{}", liquid_i18n::control_failure(loc, &failure));
    4
}
pub(super) async fn execute(client: &Client, action: Action, json: bool, language: Language) -> u8 {
    let request_id = Uuid::new_v4();
    let command = match action.command(request_id) {
        Ok(c) => c,
        Err(p) => {
            if json {
                let _ = print_result(Ok(Reply::Error(p)), true, language);
            } else {
                eprintln!("{}", liquid_i18n::package_problem(locale(language), &p));
            }
            return 2;
        }
    };
    let result = client.call(command.clone()).await;
    if let Some(outcome) = OriginOutcome::from_reply(&command, 0, &result) {
        return match outcome.result {
            Ok(detail) => print_result(Ok(Reply::BatchOrigin(detail)), json, language),
            Err(f) => report_failure(f, request_id, outcome.id, None, json, language),
        };
    }
    let Some(outcome) = PackageOutcome::from_reply(&command, 0, &result) else {
        unreachable!("package command")
    };
    let detail = match outcome.result {
        Ok(detail) => detail,
        Err(f) => {
            return report_failure(
                f,
                request_id,
                outcome.batch_id,
                Some(outcome.expected_revision),
                json,
                language,
            );
        }
    };
    if !json && matches!(command, Command::InspectPackages { .. }) {
        // Correlate both bounded reads. A race does not justify joining data
        // from two revisions, or fetching newer stamps and silently retrying.
        return match client
            .call(Command::InspectBatch {
                id: detail.batch_id,
            })
            .await
        {
            Ok(Reply::Batch(batch)) => {
                match liquid_i18n::package_group_lines(locale(language), &batch, &detail) {
                    Some(lines) => {
                        for line in lines {
                            println!("{line}");
                        }
                        0
                    }
                    None => {
                        eprintln!("{}", tr(language, "links-package-cli-reread"));
                        1
                    }
                }
            }
            Ok(Reply::Error(p)) => {
                eprintln!("{}", liquid_i18n::package_problem(locale(language), &p));
                1
            }
            Err(e) => report_transport(&e, false),
            _ => {
                eprintln!("{}", tr(language, "links-package-cli-reread"));
                4
            }
        };
    }
    print_result(Ok(Reply::Packages(detail)), json, language)
}
#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, Parser};
    fn parsed(tail: &[&str]) -> Result<Action, clap::Error> {
        let args = crate::Args::try_parse_from(
            ["liquid", "links", "packages"]
                .into_iter()
                .chain(tail.iter().copied()),
        )?;
        let crate::Action::Links {
            action: crate::links::Action::Packages { action },
        } = args.command
        else {
            panic!()
        };
        Ok(action)
    }
    #[test]
    fn packages_cli_requires_explicit_revision_rows_and_group_or_none() {
        let id = Uuid::from_u128(1).to_string();
        let command = parsed(&[
            "assign",
            &id,
            "--revision",
            "14",
            "--rows",
            "3,2",
            "--package",
            "9",
        ])
        .unwrap()
        .command(Uuid::from_u128(2))
        .unwrap();
        assert!(
            matches!(command,Command::EditPackages{expected_revision:14,edit:PackageEdit::Assign{package:Some(9),rows},..} if rows==[3,2])
        );
        let cmd = parsed(&[
            "assign",
            &id,
            "--revision",
            "14",
            "--rows",
            "3",
            "2",
            "--none",
        ])
        .unwrap()
        .command(Uuid::from_u128(2))
        .unwrap();
        assert!(
            matches!(cmd,Command::EditPackages{edit:PackageEdit::Assign{package:None,rows},..} if rows==[3,2])
        );
        for tail in [
            vec!["list", &id],
            vec!["remove", &id, "9"],
            vec!["assign", &id, "--revision", "1", "--rows", "2"],
            vec!["assign", &id, "--revision", "1", "--none"],
            vec![
                "assign",
                &id,
                "--revision",
                "1",
                "--rows",
                "2",
                "--none",
                "--package",
                "9",
            ],
            vec!["list", &id, "--revision", "0"],
        ] {
            assert!(parsed(&tail).is_err(), "{tail:?}");
        }
        for rows in ["2,2", "0", "129"] {
            let action =
                parsed(&["assign", &id, "--revision", "1", "--rows", rows, "--none"]).unwrap();
            assert_eq!(
                action.command(Uuid::new_v4()).unwrap_err().code,
                "package_invalid_rows"
            );
        }
        let invalid = parsed(&["create", &id, "--revision", "1", "--name", " bad"]).unwrap();
        assert_eq!(
            invalid.command(Uuid::new_v4()).unwrap_err().code,
            "package_invalid_name"
        );
    }
    #[test]
    fn packages_cli_help_and_origin_preserve_literal_job_id_in_either_locale() {
        let id = Uuid::from_u128(5);
        for (lang, part) in [
            (Language::En, "Explicit pending row IDs"),
            (Language::Es, "ID explícitos de filas"),
        ] {
            let mut app = localize_help(crate::Args::command(), lang);
            let text = app
                .find_subcommand_mut("links")
                .unwrap()
                .find_subcommand_mut("packages")
                .unwrap()
                .find_subcommand_mut("assign")
                .unwrap()
                .render_long_help()
                .to_string();
            assert!(text.contains(part), "{text}");
            let action = parsed(&["origin", &id.to_string()]).unwrap();
            let req = Uuid::from_u128(6);
            assert!(
                matches!(action.command(req),Ok(Command::InspectBatchOrigin{id:job,request_id}) if job==id&&request_id==req)
            );
        }
    }
}
