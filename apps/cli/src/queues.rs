//! Noninteractive queue client. Inheritance is resolved by the daemon.
use crate::{Language, PolicyArgs, absolute_output, print_result, report_transport};
use clap::{Subcommand, ValueEnum};
use liquid_protocol::{
    Command, Problem, Reply, Snapshot, Uuid,
    client::Client,
    queues::{OptionOrigin, Priority, Queue, QueueConfig, QueueSelection},
};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
pub(crate) enum PriorityArg {
    Low,
    #[default]
    Normal,
    High,
}
impl From<PriorityArg> for Priority {
    fn from(value: PriorityArg) -> Self {
        match value {
            PriorityArg::Low => Self::Low,
            PriorityArg::Normal => Self::Normal,
            PriorityArg::High => Self::High,
        }
    }
}

pub(crate) fn localize_help(command: clap::Command, language: Language) -> clap::Command {
    let tr = |key| liquid_i18n::text(crate::downloads::locale(language), key);
    command.mut_subcommand("queues", |mut queue| {
        queue = queue
            .about(tr("queues-cli-help-about"))
            .after_help(tr("queues-common-consequences"));
        for (name, key) in [
            ("list", "queues-cli-help-list"),
            ("inspect", "queues-cli-help-inspect"),
            ("create", "queues-cli-help-create"),
            ("edit", "queues-cli-help-edit"),
            ("remove", "queues-cli-help-remove"),
            ("assign", "queues-cli-help-assign"),
        ] {
            queue = queue.mut_subcommand(name, |sub| {
                sub.about(tr(key)).mut_args(|arg| {
                    let key = match arg.get_id().as_str() {
                        "id" | "queue" => "queues-cli-help-id",
                        "name" => "queues-cli-help-name",
                        "revision" => "queues-cli-help-revision",
                        "queue_revision" => "queues-cli-help-queue-revision",
                        "priority" => "queues-cli-help-priority",
                        "active_jobs" => "queues-cli-help-active",
                        "aggregate_rate" => "queues-cli-help-aggregate-rate",
                        "directory" => "queues-cli-help-directory",
                        "profile_id" => "queues-cli-help-profile",
                        "idempotency_key" => "queues-cli-help-key",
                        "no_directory" => "queues-cli-help-no-directory",
                        "clear_directory" => "queues-cli-help-inherit-directory",
                        "clear_profile" => "queues-cli-help-global",
                        "inherit_policy" => "queues-cli-help-inherit-policy",
                        "mode" => "queues-cli-help-mode",
                        "max_streams" => "queues-cli-help-streams",
                        "rate" => "queues-cli-help-rate",
                        _ => return arg,
                    };
                    arg.help(tr(key))
                })
            });
        }
        queue
    })
}

#[derive(Subcommand)]
pub(crate) enum Action {
    List,
    Inspect {
        id: Uuid,
    },
    Create {
        name: String,
        #[arg(long, value_enum, default_value = "normal")]
        priority: PriorityArg,
        #[arg(long, value_parser=clap::value_parser!(u16).range(1..=64), default_value_t=4)]
        active_jobs: u16,
        #[arg(long,value_parser=clap::value_parser!(u64).range(0..=1_099_511_627_776))]
        aggregate_rate: Option<u64>,
        #[arg(long, value_hint = clap::ValueHint::DirPath)]
        directory: Option<PathBuf>,
        #[arg(long)]
        profile_id: Option<Uuid>,
        #[arg(long, conflicts_with = "directory")]
        no_directory: bool,
        #[command(flatten)]
        policy: PolicyArgs,
        #[arg(long)]
        idempotency_key: Option<Uuid>,
    },
    Edit {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        name: Option<String>,
        #[arg(long, value_enum)]
        priority: Option<PriorityArg>,
        #[arg(long, value_parser=clap::value_parser!(u16).range(1..=64))]
        active_jobs: Option<u16>,
        #[arg(long,value_parser=clap::value_parser!(u64).range(0..=1_099_511_627_776))]
        aggregate_rate: Option<u64>,
        #[arg(long, conflicts_with = "clear_directory", value_hint = clap::ValueHint::DirPath)]
        directory: Option<PathBuf>,
        #[arg(long)]
        clear_directory: bool,
        #[arg(long, conflicts_with = "clear_profile")]
        profile_id: Option<Uuid>,
        #[arg(long)]
        clear_profile: bool,
        #[arg(long, conflicts_with_all=["directory","clear_directory"])]
        no_directory: bool,
        #[command(flatten)]
        policy: PolicyArgs,
        #[arg(long, conflicts_with_all=["mode","max_streams","rate"])]
        inherit_policy: bool,
    },
    Remove {
        id: Uuid,
        #[arg(long)]
        revision: u64,
    },
    /// Cambiar pertenencia/prioridad de un trabajo detenido. Conserva el destino.
    Assign {
        id: Uuid,
        #[arg(long)]
        queue: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        queue_revision: u64,
        #[arg(long, value_enum, default_value = "normal")]
        priority: PriorityArg,
        #[arg(long)]
        inherit_policy: bool,
    },
}

pub(crate) fn origin_text(origin: OptionOrigin, language: Language) -> String {
    liquid_i18n::option_origin(crate::downloads::locale(language), origin)
}
pub(crate) fn print_queue(queue: &Queue, language: Language) {
    for line in liquid_i18n::queue_config_lines(crate::downloads::locale(language), queue) {
        println!("{line}");
    }
}
fn print_queue_result(result: Result<Reply, String>, json: bool, language: Language) -> u8 {
    if !json {
        match &result {
            Ok(Reply::Error(problem)) => {
                eprintln!(
                    "{}",
                    liquid_i18n::queue_problem_detail(crate::downloads::locale(language), problem)
                );
                return 1;
            }
            Err(detail) => {
                eprintln!(
                    "{}",
                    liquid_i18n::queue_failure(
                        crate::downloads::locale(language),
                        &liquid_protocol::controls::ControlFailure::transport(detail.clone())
                    )
                );
                return 4;
            }
            _ => {}
        }
    }
    print_result(result, json, language)
}
pub(crate) fn queue_input_error(
    json: bool,
    language: Language,
    code: &str,
    key: &'static str,
    canonical_english: &str,
) -> u8 {
    if json {
        return json_input_error(code, canonical_english);
    }
    let locale = crate::downloads::locale(language);
    eprintln!(
        "{}",
        liquid_i18n::format(
            locale,
            "queues-cli-input",
            &[
                (
                    "message",
                    liquid_i18n::Arg::Message(&liquid_i18n::text(locale, key))
                ),
                ("code", liquid_i18n::Arg::Text(code)),
            ]
        )
    );
    eprintln!("{}", liquid_i18n::text(locale, "queues-cli-input-action"));
    2
}
pub(crate) fn json_input_error(code: &str, canonical: &str) -> u8 {
    let problem = Problem::new(code, canonical, "Review arguments and try again");
    let _ = print_result(Ok(Reply::Error(problem)), true, Language::En);
    2
}
pub(crate) async fn snapshot(
    client: &Client,
    json: bool,
    language: Language,
) -> Result<Snapshot, u8> {
    match client.call(Command::List).await {
        Ok(Reply::Snapshot(snapshot)) => Ok(snapshot),
        error @ (Err(_) | Ok(Reply::Error(_))) => Err(print_queue_result(error, json, language)),
        _ => Err(report_transport("Unexpected daemon queue snapshot", json)),
    }
}
pub(crate) fn selected(
    snapshot: &Snapshot,
    id: Uuid,
) -> Option<&liquid_protocol::queues::QueueSummary> {
    snapshot
        .queues
        .iter()
        .find(|summary| summary.queue.id == id)
}
/// A queue revision is a first-acceptance precondition, not proof that an
/// idempotent intention still needs that queue. Only the daemon can reconcile
/// the durable key before deciding whether a new queue lookup is necessary.
fn prepared_selection(
    queue_id: Uuid,
    explicit_revision: Option<u64>,
    observed: Option<&Snapshot>,
) -> Option<QueueSelection> {
    let expected_revision = match explicit_revision {
        Some(revision) => revision,
        None => selected(observed?, queue_id).map_or(0, |summary| summary.queue.revision),
    };
    Some(QueueSelection {
        queue_id,
        expected_revision,
    })
}
pub(crate) async fn resolve_selection(
    client: &Client,
    queue_id: Uuid,
    explicit_revision: Option<u64>,
    json: bool,
    language: Language,
) -> Result<QueueSelection, u8> {
    if let Some(selection) = prepared_selection(queue_id, explicit_revision, None) {
        return Ok(selection);
    }
    // Observation failures remain transport/protocol errors; they must never
    // be converted to a fabricated empty snapshot or a new default policy.
    let observed = snapshot(client, json, language).await?;
    prepared_selection(queue_id, None, Some(&observed))
        .ok_or_else(|| report_transport("Cannot determine queue precondition", json))
}
fn optional_directory(value: Option<PathBuf>) -> Result<Option<PathBuf>, crate::OutputPathError> {
    value.map(absolute_output).transpose()
}
pub(crate) async fn execute(client: &Client, action: Action, json: bool, language: Language) -> u8 {
    let command = match action {
        Action::List => {
            let snapshot = match snapshot(client, json, language).await {
                Ok(value) => value,
                Err(exit) => return exit,
            };
            if json {
                return u8::from(crate::emit_json(&serde_json::json!({"schema_version":liquid_protocol::PROTOCOL_VERSION,"queues":snapshot.queues})).is_err());
            }
            for summary in snapshot.queues {
                println!(
                    "{}",
                    liquid_i18n::queue_summary_line(crate::downloads::locale(language), &summary)
                );
            }
            return 0;
        }
        Action::Inspect { id } => {
            let snapshot = match snapshot(client, json, language).await {
                Ok(value) => value,
                Err(exit) => return exit,
            };
            let Some(summary) = selected(&snapshot, id) else {
                return queue_input_error(
                    json,
                    language,
                    "queue_not_found",
                    "queues-cli-unavailable",
                    "Queue is unavailable",
                );
            };
            if json {
                return u8::from(crate::emit_json(&serde_json::json!({"schema_version":liquid_protocol::PROTOCOL_VERSION,"reply":Reply::Queue(summary.queue.clone()),"effective_policy":summary.effective_policy,"policy_origin":summary.policy_origin})).is_err());
            }
            print_queue(&summary.queue, language);
            if let Some(resolved) = &summary.resolved {
                crate::configuration::print_resolved(resolved, language);
                return 0;
            }
            let locale = crate::downloads::locale(language);
            println!(
                "{}",
                liquid_i18n::format(
                    locale,
                    "queues-cli-effective",
                    &[
                        (
                            "mode",
                            liquid_i18n::Arg::Message(&liquid_i18n::transfer_mode(
                                locale,
                                summary.effective_policy.mode
                            ))
                        ),
                        (
                            "streams",
                            liquid_i18n::Arg::Number(summary.effective_policy.max_streams)
                        ),
                        (
                            "rate",
                            liquid_i18n::Arg::Message(&liquid_i18n::bandwidth_cap(
                                locale,
                                summary.effective_policy.bytes_per_second
                            ))
                        ),
                    ]
                )
            );
            return 0;
        }
        Action::Create {
            name,
            priority,
            active_jobs,
            aggregate_rate,
            directory,
            profile_id,
            no_directory,
            policy,
            idempotency_key,
        } => {
            let directory = match optional_directory(directory) {
                Ok(value) => value,
                Err(_) => {
                    return queue_input_error(
                        json,
                        language,
                        "invalid_queue_directory",
                        "queues-cli-invalid-directory",
                        "Invalid directory",
                    );
                }
            };
            let config = QueueConfig {
                profile: profile_id,
                overrides: liquid_protocol::options::TransferOverrides {
                    policy: policy.fields(),
                    directory: if no_directory {
                        liquid_protocol::options::Override::Set(None)
                    } else {
                        directory.map_or(liquid_protocol::options::Override::Inherit, |p| {
                            liquid_protocol::options::Override::Set(Some(p))
                        })
                    },
                },
                name,
                priority: priority.into(),
                active_jobs,
                aggregate_bytes_per_second: aggregate_rate.filter(|v| *v != 0),
                directory: None,
                policy: None,
            };
            if let Err(problem) = config.validate() {
                let _ = print_queue_result(Ok(Reply::Error(problem)), json, language);
                return 2;
            }
            Command::CreateQueue {
                config,
                idempotency_key: idempotency_key.unwrap_or_else(Uuid::new_v4),
            }
        }
        Action::Edit {
            id,
            revision,
            name,
            priority,
            active_jobs,
            aggregate_rate,
            directory,
            clear_directory,
            profile_id,
            clear_profile,
            no_directory,
            policy,
            inherit_policy,
        } => {
            let snapshot = match snapshot(client, json, language).await {
                Ok(value) => value,
                Err(exit) => return exit,
            };
            let Some(summary) = selected(&snapshot, id) else {
                return queue_input_error(
                    json,
                    language,
                    "queue_not_found",
                    "queues-cli-unavailable",
                    "Queue is unavailable",
                );
            };
            let mut config = summary.queue.config.clone();
            crate::configuration::normalize_queue(&mut config);
            if clear_profile {
                config.profile = None;
            } else if let Some(id) = profile_id {
                config.profile = Some(id);
            }
            if let Some(name) = name {
                config.name = name;
            }
            if let Some(priority) = priority {
                config.priority = priority.into();
            }
            if let Some(active_jobs) = active_jobs {
                config.active_jobs = active_jobs;
            }
            if let Some(rate) = aggregate_rate {
                config.aggregate_bytes_per_second = (rate != 0).then_some(rate);
            }
            if clear_directory {
                config.overrides.directory = liquid_protocol::options::Override::Inherit;
            } else if no_directory {
                config.overrides.directory = liquid_protocol::options::Override::Set(None);
            } else if directory.is_some() {
                config.overrides.directory = match optional_directory(directory) {
                    Ok(value) => liquid_protocol::options::Override::Set(value),
                    Err(_) => {
                        return queue_input_error(
                            json,
                            language,
                            "invalid_queue_directory",
                            "queues-cli-invalid-directory",
                            "Invalid directory",
                        );
                    }
                };
            }
            if inherit_policy {
                config.overrides.policy = Default::default();
            } else if policy.has_changes() {
                crate::configuration::apply_policy_patch(&mut config.overrides.policy, &policy);
            }
            if let Err(problem) = config.validate() {
                let _ = print_queue_result(Ok(Reply::Error(problem)), json, language);
                return 2;
            }
            Command::PatchQueue {
                id,
                expected_revision: revision,
                config,
            }
        }
        Action::Remove { id, revision } => Command::RemoveQueue {
            id,
            expected_revision: revision,
        },
        Action::Assign {
            id,
            queue,
            revision,
            queue_revision,
            priority,
            inherit_policy,
        } => Command::SetJobQueue {
            id,
            expected_revision: Some(revision),
            selection: QueueSelection {
                queue_id: queue,
                expected_revision: queue_revision,
            },
            priority: priority.into(),
            inherit_policy,
        },
    };
    print_queue_result(client.call(command).await, json, language)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn localized_queue_help_keeps_every_canonical_action_and_assignment_parser() {
        use clap::CommandFactory;
        for language in [Language::Es, Language::En] {
            let mut command = localize_help(crate::Args::command(), language);
            let queues = command.find_subcommand_mut("queues").unwrap();
            let help = queues.render_long_help().to_string();
            assert!(!help.contains("[queues-"));
            for action in ["list", "inspect", "create", "edit", "remove", "assign"] {
                assert!(help.contains(action));
                assert!(
                    !queues
                        .find_subcommand_mut(action)
                        .unwrap()
                        .render_long_help()
                        .to_string()
                        .contains("[queues-")
                );
            }
            let job = Uuid::new_v4().to_string();
            let queue = Uuid::new_v4().to_string();
            let matches = localize_help(crate::Args::command(), language)
                .try_get_matches_from([
                    "liquid",
                    "queues",
                    "assign",
                    &job,
                    "--queue",
                    &queue,
                    "--revision",
                    "9007199254740993",
                    "--queue-revision",
                    "18446744073709551615",
                    "--priority",
                    "high",
                    "--inherit-policy",
                    "--json",
                ])
                .unwrap();
            let assign = matches
                .subcommand_matches("queues")
                .unwrap()
                .subcommand_matches("assign")
                .unwrap();
            assert_eq!(
                *assign.get_one::<u64>("revision").unwrap(),
                9007199254740993
            );
            assert_eq!(*assign.get_one::<u64>("queue_revision").unwrap(), u64::MAX);
            assert!(assign.get_flag("inherit_policy"));
        }
    }
    #[test]
    fn explicit_queue_revision_needs_no_observation_even_after_queue_removal() {
        let id = Uuid::new_v4();
        let selection = prepared_selection(id, Some(7), None).unwrap();
        assert_eq!(
            selection,
            QueueSelection {
                queue_id: id,
                expected_revision: 7
            }
        );
        assert_eq!(
            prepared_selection(id, Some(7), Some(&Snapshot::default())),
            Some(selection)
        );
    }
    #[test]
    fn implicit_queue_revision_uses_the_observed_configuration() {
        let mut queue = Queue::general();
        queue.revision = 9;
        let id = queue.id;
        let observed = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            queues: vec![liquid_protocol::queues::QueueSummary {
                resolved: None,
                effective_policy: queue.effective_policy(),
                policy_origin: queue.policy_origin(),
                queue,
                active: 0,
                waiting: 0,
                held: 0,
            }],
            ..Snapshot::default()
        };
        assert!(prepared_selection(id, None, None).is_none());
        assert_eq!(
            prepared_selection(id, None, Some(&observed)),
            Some(QueueSelection {
                queue_id: id,
                expected_revision: 9
            })
        );
        assert_eq!(
            prepared_selection(id, Some(2), Some(&observed)),
            Some(QueueSelection {
                queue_id: id,
                expected_revision: 2
            })
        );
    }
    #[test]
    fn missing_observed_queue_is_forwarded_for_durable_reconciliation_without_defaults() {
        let id = Uuid::new_v4();
        let observed = Snapshot::default();
        assert_eq!(
            prepared_selection(id, None, Some(&observed)),
            Some(QueueSelection {
                queue_id: id,
                expected_revision: 0
            })
        );
    }
}
