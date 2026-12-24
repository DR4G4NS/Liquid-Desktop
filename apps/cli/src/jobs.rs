//! Explicit bounded queries over the full retained catalog, distinct from List.
use crate::{
    Language,
    downloads::{locale, tr},
    emit_json, print_result, report_transport,
};
use clap::{Subcommand, ValueEnum};
use liquid_i18n::{
    selection_action, selection_failure, selection_operation, selection_row, selection_scope,
    selection_target,
};
use liquid_protocol::{
    Command, JobState, PROTOCOL_VERSION, Problem, Reply, Uuid,
    catalog::{JobCursor, JobFilter, JobPage, JobQuery},
    client::Client,
    selection::{
        JobSelection, MAX_SELECTION_TARGETS, SelectionAction, SelectionOutcome, SelectionReport,
    },
};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub(super) enum Verb {
    Start,
    Pause,
    Resume,
    Cancel,
}
impl From<Verb> for SelectionAction {
    fn from(v: Verb) -> Self {
        match v {
            Verb::Start => Self::Start,
            Verb::Pause => Self::Pause,
            Verb::Resume => Self::Resume,
            Verb::Cancel => Self::Cancel,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
pub(super) enum State {
    #[default]
    All,
    Held,
    Queued,
    Transferring,
    Pausing,
    Paused,
    Cancelling,
    Finalizing,
    Completed,
    Cancelled,
    Failed,
    Interrupted,
}
impl From<State> for JobFilter {
    fn from(value: State) -> Self {
        Self::State(match value {
            State::All => return Self::All,
            State::Held => JobState::Held,
            State::Queued => JobState::Queued,
            State::Transferring => JobState::Transferring,
            State::Pausing => JobState::Pausing,
            State::Paused => JobState::Paused,
            State::Cancelling => JobState::Cancelling,
            State::Finalizing => JobState::Finalizing,
            State::Completed => JobState::Completed,
            State::Cancelled => JobState::Cancelled,
            State::Failed => JobState::Failed,
            State::Interrupted => JobState::Interrupted,
        })
    }
}

#[derive(Subcommand)]
pub(super) enum Action {
    Control {
        #[arg(value_enum)]
        action: Verb,
        #[arg(value_name="UUID@REV", required=true, num_args=1..=MAX_SELECTION_TARGETS)]
        targets: Vec<String>,
        #[arg(long)]
        apply: bool,
    },
    /// Consultar1–32 registros de cualquier estado; los cursores permiten recorrer ambos bordes.
    List {
        #[arg(long, value_enum, default_value_t=State::All)]
        state: State,
        #[arg(
            long,
            default_value = "",
            help = "Búsqueda literal de nombre o UUID, hasta256 bytes"
        )]
        search: String,
        #[arg(
            long,
            help = "Filtrar por UUID de cola; omitir incluye todas las colas"
        )]
        queue: Option<Uuid>,
        #[arg(long,default_value_t=32,value_parser=clap::value_parser!(u16).range(1..=32))]
        limit: u16,
        #[arg(long,value_parser=parse_cursor,help="Cursor JSON Older/Newer devuelto por la página; conserva el mismo filtro, búsqueda, cola y tamaño")]
        cursor: Option<JobCursor>,
    },
}

pub(super) fn localize_help(command: clap::Command, language: Language) -> clap::Command {
    command.mut_subcommand("jobs", |jobs| {
        jobs.mut_subcommand("control", |control| {
            control
                .about(tr(language, "downloads-selection-cli-help"))
                .mut_arg("targets", |arg| {
                    arg.help(tr(language, "downloads-selection-cli-targets"))
                })
                .mut_arg("apply", |arg| {
                    arg.help(tr(language, "downloads-selection-cli-apply"))
                })
        })
    })
}
fn prepare(targets: &[String]) -> Result<JobSelection, Problem> {
    let invalid = || {
        Problem::new(
            "invalid_selection",
            "Invalid selection",
            "Use 1–32 distinct UUID@REV entries with positive decimal revisions",
        )
    };
    if !(1..=MAX_SELECTION_TARGETS).contains(&targets.len()) {
        return Err(invalid());
    }
    let mut selection = JobSelection::default();
    for value in targets {
        let (id, revision) = value.split_once('@').ok_or_else(invalid)?;
        if id.len() != 36 || revision.len() > 20 || !revision.bytes().all(|b| b.is_ascii_digit()) {
            return Err(invalid());
        }
        let id = Uuid::parse_str(id).map_err(|_| invalid())?;
        let revision = revision.parse::<u64>().map_err(|_| invalid())?;
        if selection.contains(id) {
            return Err(Problem::new(
                "duplicate_selection_target",
                "Duplicate job UUID",
                "Include each UUID only once",
            ));
        }
        selection.toggle(id, revision)?;
    }
    Ok(selection)
}
fn review_json(action: SelectionAction, selection: &JobSelection) -> serde_json::Value {
    serde_json::json!({"schema_version":PROTOCOL_VERSION,"review":{"action":action,"targets":selection.targets()}})
}
pub(super) fn print_report(report: &SelectionReport, language: Language) {
    let loc = locale(language);
    println!("{}", tr(language, "downloads-selection-result-title"));
    println!(
        "{}",
        selection_operation(loc, report.action, report.request_id)
    );
    for row in &report.rows {
        println!("{}", selection_row(loc, row));
    }
}
pub(super) async fn control(
    profile: String,
    verb: Verb,
    targets: Vec<String>,
    apply: bool,
    json: bool,
    language: Language,
) -> u8 {
    let action = verb.into();
    let loc = locale(language);
    let selection = match prepare(&targets) {
        Ok(selection) => selection,
        Err(p) => {
            if json {
                let _ = print_result(Ok(Reply::Error(p)), true, language);
            } else {
                eprintln!("{}", liquid_i18n::problem(loc, &p));
            }
            return 2;
        }
    };
    if !apply {
        if json {
            return u8::from(emit_json(&review_json(action, &selection)).is_err());
        }
        println!(
            "{}: {} · {}",
            tr(language, "downloads-selection-review"),
            selection_action(loc, action),
            selection_scope(loc, selection.targets().len())
        );
        for target in selection.targets() {
            println!("{}", selection_target(loc, target));
        }
        println!("{}", tr(language, "downloads-selection-notice"));
        println!("{}", tr(language, "downloads-selection-cli-preview"));
        return 0;
    }
    let request_id = Uuid::new_v4();
    let command = match selection.command(action, request_id) {
        Ok(cmd) => cmd,
        Err(p) => return print_result(Ok(Reply::Error(p)), json, language),
    };
    let client = match Client::new(profile) {
        Ok(client) => client,
        Err(e) => return report_transport(&e, json),
    };
    if let Err(e) = client.ensure_daemon().await {
        return report_transport(&e, json);
    }
    let result = client.call(command.clone()).await;
    let Some(outcome) = SelectionOutcome::from_reply(&command, 0, &result) else {
        unreachable!("command built by JobSelection")
    };
    match outcome.result {
        Ok(report) => print_result(Ok(Reply::Selection(report)), json, language),
        Err(failure) => {
            if json {
                let error = failure.problem.as_ref().map_or_else(
                    || {
                        serde_json::json!({
                            "code": "selection_unconfirmed",
                            "message": "Inspect the selected jobs before deciding on another action"
                        })
                    },
                    |problem| serde_json::json!(problem),
                );
                let value = serde_json::json!({
                    "schema_version": PROTOCOL_VERSION, "error": error,
                    "indeterminate": failure.indeterminate, "request_id": request_id,
                    "action": action, "targets": selection.targets()
                });
                if emit_json(&value).is_err() {
                    return 1;
                }
            } else {
                eprintln!("{}", selection_operation(loc, action, request_id));
                eprintln!("{}", selection_failure(loc, &failure));
                if failure.indeterminate {
                    eprintln!("{}", tr(language, "downloads-selection-unconfirmed"));
                    for target in selection.targets() {
                        eprintln!("{}", selection_target(loc, target));
                    }
                }
            }
            if failure.indeterminate { 4 } else { 1 }
        }
    }
}
fn parse_cursor(value: &str) -> Result<JobCursor, String> {
    if value.len() > 2048 {
        return Err("Job cursor exceeds2048 bytes".into());
    }
    serde_json::from_str(value).map_err(|_| "Use a JSON cursor returned by jobs list".into())
}
pub(super) fn print_page(page: &JobPage, language: Language) {
    for line in crate::downloads::page_lines(page, language) {
        println!("{line}");
    }
}

pub(super) async fn execute(client: &Client, action: Action, json: bool, language: Language) -> u8 {
    let Action::List {
        state,
        search,
        queue,
        limit,
        cursor,
    } = action
    else {
        unreachable!("selection handled before opening a profile")
    };
    let query = JobQuery {
        filter: state.into(),
        search,
        queue_id: queue,
        limit,
        cursor,
    };
    if let Err(problem) = query.validate() {
        let _ = print_result(Ok(Reply::Error(problem)), json, language);
        return 2;
    }
    let request_id = Uuid::new_v4();
    match client
        .call(Command::ListJobs {
            request_id,
            query: query.clone(),
        })
        .await
    {
        Ok(Reply::Jobs(page)) if page.matches(request_id, &query) => {
            print_result(Ok(Reply::Jobs(page)), json, language)
        }
        result @ (Err(_) | Ok(Reply::Error(_))) => print_result(result, json, language),
        _ => report_transport("Catalog response did not match the requested scope", json),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    #[test]
    fn cli_selection_review_pins_verbs_order_and_unsigned_revisions_without_apply() {
        let ids = [Uuid::from_u128(1), Uuid::from_u128(2)];
        let inputs = [format!("{}@{}", ids[1], u64::MAX), format!("{}@7", ids[0])];
        for (name, action) in [
            ("start", SelectionAction::Start),
            ("pause", SelectionAction::Pause),
            ("resume", SelectionAction::Resume),
            ("cancel", SelectionAction::Cancel),
        ] {
            let args = crate::Args::try_parse_from([
                "liquid", "jobs", "control", name, &inputs[0], &inputs[1], "--json",
            ])
            .unwrap();
            let crate::Action::Jobs {
                action:
                    Action::Control {
                        action: verb,
                        targets,
                        apply,
                    },
            } = args.command
            else {
                panic!()
            };
            assert!(!apply);
            assert_eq!(SelectionAction::from(verb), action);
            let review = review_json(action, &prepare(&targets).unwrap());
            assert_eq!(review["review"]["action"], name);
            assert_eq!(review["review"]["targets"][0]["revision"], u64::MAX);
            assert_eq!(review["review"]["targets"][1]["id"], ids[0].to_string());
            assert!(review["review"].get("request_id").is_none());
        }
        let args = crate::Args::try_parse_from([
            "liquid", "jobs", "control", "pause", "--apply", &inputs[0],
        ])
        .unwrap();
        assert!(matches!(
            args.command,
            crate::Action::Jobs {
                action: Action::Control { apply: true, .. }
            }
        ));
    }
    #[test]
    fn cli_selection_rejects_duplicates_instead_of_toggling_and_bounds_input() {
        let id = Uuid::from_u128(1);
        let dup = prepare(&[format!("{id}@1"), format!("{id}@99")]).unwrap_err();
        assert_eq!(dup.code, "duplicate_selection_target");
        for invalid in [
            "",
            "1",
            "@1",
            "foo@1",
            &format!("{}@1", Uuid::nil()),
            &format!("{id}@0"),
            &format!("{id}@+8"),
            &format!("{id}@18446744073709551616"),
        ] {
            assert!(prepare(&[invalid.into()]).is_err());
        }
        let mut ids = (1..=32)
            .map(|id| format!("{}@1", Uuid::from_u128(id)))
            .collect::<Vec<_>>();
        assert_eq!(prepare(&ids).unwrap().targets().len(), 32);
        ids.push(format!("{}@1", Uuid::from_u128(33)));
        assert!(prepare(&ids).is_err());
    }
    #[tokio::test]
    async fn cli_selection_review_and_invalid_apply_do_not_open_even_an_invalid_profile() {
        let target = format!("{}@7", Uuid::from_u128(16));
        assert_eq!(
            control(
                "invalid/profile".into(),
                Verb::Pause,
                vec![target.clone()],
                false,
                true,
                Language::En
            )
            .await,
            0
        );
        assert_eq!(
            control(
                "invalid/profile".into(),
                Verb::Pause,
                vec![target.clone(), target],
                true,
                true,
                Language::En
            )
            .await,
            2
        );
    }
    #[test]
    fn cli_selection_partial_and_uncertain_rows_exit_unsuccessfully() {
        use liquid_protocol::selection::{SelectionAck, SelectionRow, SelectionTarget};
        let first = SelectionRow {
            target: SelectionTarget {
                id: Uuid::from_u128(1),
                revision: 2,
            },
            result: Ok(SelectionAck {
                state: JobState::Paused,
                revision: 3,
            }),
        };
        let mut report = SelectionReport {
            request_id: Uuid::from_u128(4),
            action: SelectionAction::Pause,
            rows: vec![first],
        };
        assert_eq!(
            print_result(Ok(Reply::Selection(report.clone())), true, Language::En),
            0
        );
        for (offset, code) in [
            "revision_conflict",
            "selection_row_uncertain",
            "selection_not_attempted",
        ]
        .into_iter()
        .enumerate()
        {
            report.rows.push(SelectionRow {
                target: SelectionTarget {
                    id: Uuid::from_u128(2 + offset as u128),
                    revision: 7,
                },
                result: Err(Problem::new(code, "message", "action")),
            });
            let targets: Vec<_> = report.rows.iter().map(|row| row.target).collect();
            assert!(report.matches(report.request_id, report.action, &targets));
            assert_eq!(
                print_result(Ok(Reply::Selection(report.clone())), true, Language::Es),
                1
            );
        }
    }
    #[test]
    fn cli_catalog_scope_distinguishes_all_states_queue_search_and_checked_cursor() {
        let queue = Uuid::new_v4().to_string();
        let args = crate::Args::try_parse_from([
            "liquid", "jobs", "list", "--state", "paused", "--search", "name, ñ", "--queue",
            &queue, "--limit", "1", "--json",
        ])
        .unwrap();
        let crate::Action::Jobs {
            action:
                Action::List {
                    state,
                    search,
                    queue: selected,
                    limit,
                    cursor,
                },
        } = args.command
        else {
            panic!("jobs list")
        };
        assert!(matches!(state, State::Paused));
        assert_eq!(search, "name, ñ");
        assert_eq!(selected.unwrap().to_string(), queue);
        assert_eq!(limit, 1);
        assert!(cursor.is_none());
        for state in [
            "all",
            "held",
            "queued",
            "transferring",
            "pausing",
            "paused",
            "cancelling",
            "finalizing",
            "completed",
            "cancelled",
            "failed",
            "interrupted",
        ] {
            assert!(
                crate::Args::try_parse_from(["liquid", "jobs", "list", "--state", state]).is_ok()
            );
        }
        for invalid in ["0", "33", "65536"] {
            assert!(
                crate::Args::try_parse_from(["liquid", "jobs", "list", "--limit", invalid])
                    .is_err()
            );
        }
        assert!(parse_cursor(&"x".repeat(2049)).is_err());
        assert!(
            crate::Args::try_parse_from(["liquid", "jobs", "list", "--state", "running"]).is_err()
        );
    }
}
