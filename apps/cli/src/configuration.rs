//! Transfer recipes are edited as intent; only the daemon resolves inheritance.
use crate::{
    Language, PolicyArgs, absolute_output,
    queues::{origin_text, snapshot},
    report_transport, safe_text,
};
use clap::{Args, Subcommand};
use liquid_protocol::{
    Command, Reply, Uuid,
    client::Client,
    options::{
        JobOptionsPatch, Override, PolicyOverrides, TransferOverrides, TransferProfileConfig,
    },
    queues::QueueDestination,
};
use std::path::PathBuf;

fn print_configuration_result(result: Result<Reply, String>, json: bool, language: Language) -> u8 {
    if !json && let Ok(Reply::Error(problem)) = &result {
        eprintln!(
            "{}",
            liquid_i18n::configuration_problem(crate::downloads::locale(language), problem)
        );
        return 1;
    }
    crate::print_result(result, json, language)
}
fn configuration_input_error(
    json: bool,
    language: Language,
    code: &str,
    message_key: &'static str,
    canonical_english: &str,
) -> u8 {
    if json {
        return crate::queues::json_input_error(code, canonical_english);
    }
    let locale = crate::downloads::locale(language);
    let message = liquid_i18n::text(locale, message_key);
    eprintln!(
        "{}",
        liquid_i18n::format(
            locale,
            "configuration-cli-input",
            &[
                ("message", liquid_i18n::Arg::Message(&message)),
                ("code", liquid_i18n::Arg::Text(code))
            ]
        )
    );
    2
}

#[derive(Default, Args)]
pub(crate) struct DirectoryArgs {
    #[arg(long, conflicts_with_all=["no_directory","inherit_directory"], value_hint=clap::ValueHint::DirPath)]
    pub directory: Option<PathBuf>,
    #[arg(
        long,
        conflicts_with = "inherit_directory",
        help = "Sin carpeta explícitamente; no heredar"
    )]
    pub no_directory: bool,
    #[arg(long, help = "Heredar carpeta del nivel anterior")]
    pub inherit_directory: bool,
}
impl DirectoryArgs {
    fn apply(&self, value: &mut Override<Option<PathBuf>>) -> Result<(), ()> {
        if let Some(path) = &self.directory {
            *value = Override::Set(Some(absolute_output(path.clone()).map_err(|_| ())?));
        } else if self.no_directory {
            *value = Override::Set(None);
        } else if self.inherit_directory {
            *value = Override::Inherit;
        }
        Ok(())
    }
}
#[derive(Subcommand)]
pub(crate) enum ProfileAction {
    List,
    Inspect {
        id: Uuid,
    },
    Create {
        name: String,
        #[command(flatten)]
        policy: PolicyArgs,
        #[command(flatten)]
        directory: DirectoryArgs,
        #[arg(long)]
        idempotency_key: Option<Uuid>,
    },
    Edit {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        name: Option<String>,
        #[command(flatten)]
        policy: PolicyArgs,
        #[command(flatten)]
        directory: DirectoryArgs,
    },
    Remove {
        id: Uuid,
        #[arg(long)]
        revision: u64,
    },
}
#[derive(Subcommand)]
pub(crate) enum DefaultsAction {
    Get,
    Set {
        #[arg(long)]
        revision: u64,
        #[command(flatten)]
        policy: PolicyArgs,
        #[arg(long, conflicts_with = "no_directory", value_hint = clap::ValueHint::DirPath)]
        directory: Option<PathBuf>,
        #[arg(long)]
        no_directory: bool,
    },
}
#[derive(Args)]
pub(crate) struct JobFields {
    #[command(flatten)]
    policy: PolicyArgs,
    #[arg(long, conflicts_with = "inherit_name", value_hint = clap::ValueHint::FilePath)]
    output: Option<PathBuf>,
    #[arg(
        long,
        help = "Reaplicar carpeta heredada conservando este nombre de archivo"
    )]
    inherit_name: Option<String>,
}
impl JobFields {
    fn patch(&self) -> Result<JobOptionsPatch, ()> {
        Ok(JobOptionsPatch {
            policy: self.policy.patch(),
            directory: if let Some(path) = &self.output {
                Some(QueueDestination::Explicit {
                    path: absolute_output(path.clone()).map_err(|_| ())?,
                })
            } else {
                self.inherit_name
                    .as_ref()
                    .map(|name| QueueDestination::Inherited { name: name.clone() })
            },
        })
    }
}
#[derive(Subcommand)]
pub(crate) enum OptionsAction {
    Preview {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[command(flatten)]
        fields: JobFields,
    },
    Apply {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[command(flatten)]
        fields: JobFields,
    },
    /// Reaplicar sólo los campos elegidos desde la receta actual. Sin campos no cambia nada.
    Reset {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        mode: bool,
        #[arg(long)]
        streams: bool,
        #[arg(long)]
        rate: bool,
        #[arg(long)]
        inherit_name: Option<String>,
    },
}
pub(crate) fn apply_policy_patch(target: &mut PolicyOverrides, changes: &PolicyArgs) {
    let patch = changes.patch();
    if let Some(value) = patch.mode {
        target.mode = value;
    }
    if let Some(value) = patch.max_streams {
        target.max_streams = value;
    }
    if let Some(value) = patch.bytes_per_second {
        target.bytes_per_second = value;
    }
}
pub(crate) fn normalize_queue(config: &mut liquid_protocol::queues::QueueConfig) {
    if let Some(policy) = config.policy.take() {
        config.overrides.policy = PolicyOverrides::from_policy(&policy);
    }
    if let Some(path) = config.directory.take() {
        config.overrides.directory = Override::Set(Some(path));
    }
}
pub(crate) fn print_resolved(
    resolved: &liquid_protocol::options::ResolvedOptions,
    language: Language,
) {
    for line in liquid_i18n::resolved_lines(crate::downloads::locale(language), resolved) {
        println!("{line}");
    }
}
pub(crate) fn source_lines(
    origins: &liquid_protocol::options::PolicyOrigins,
    language: Language,
) -> Vec<String> {
    liquid_i18n::source_lines(crate::downloads::locale(language), origins)
}
/// A durable replay is reconciled before resolving a recipe that may no longer
/// exist. A new intention must obtain a daemon stamp before acceptance.
pub(crate) async fn configured_call(
    client: &Client,
    mut command: Command,
    reconcile_first: bool,
) -> Result<Reply, String> {
    if reconcile_first {
        let reply = client.call(command.clone()).await?;
        if !matches!(&reply,Reply::Error(problem) if problem.code=="options_preview_required") {
            return Ok(reply);
        }
    }
    let (selection, fields) = match &command {
        Command::AddToQueue { options, .. } => (
            options.selection,
            options.fields.clone().unwrap_or_default(),
        ),
        Command::CreateBatchToQueue { options, .. }
        | Command::ConfigureBatchQueue { options, .. } => (
            options.selection,
            options.fields.clone().unwrap_or_default(),
        ),
        _ => return client.call(command).await,
    };
    let request_id = Uuid::new_v4();
    let preview_command = if let Command::ConfigureBatchQueue {
        id,
        expected_revision,
        options,
        inherit_directory,
    } = &command
        && let Some(patch) = &options.patch
    {
        Command::PreviewBatchOptions {
            request_id,
            id: *id,
            expected_revision: *expected_revision,
            selection,
            patch: patch.clone(),
            inherit_directory: *inherit_directory,
        }
    } else {
        Command::PreviewOptions {
            request_id,
            selection,
            fields,
        }
    };
    let resolved = match client.call(preview_command).await? {
        Reply::Options(value)
            if value.request_id == request_id
                && value.job_id.is_none()
                && match &command {
                    Command::ConfigureBatchQueue {
                        id,
                        expected_revision,
                        ..
                    } => {
                        value.batch_id == Some(*id)
                            && value.batch_revision == Some(*expected_revision)
                    }
                    _ => value.batch_id.is_none() && value.batch_revision.is_none(),
                }
                && value.resolved.stamp.queue == selection =>
        {
            value.resolved
        }
        error @ Reply::Error(_) => return Ok(error),
        _ => return Err("Unexpected options preview".into()),
    };
    match &mut command {
        Command::AddToQueue { options, .. } => options.configuration_stamp = Some(resolved.stamp),
        Command::CreateBatchToQueue { options, .. }
        | Command::ConfigureBatchQueue { options, .. } => {
            options.configuration_stamp = Some(resolved.stamp)
        }
        _ => unreachable!(),
    }
    client.call(command).await
}
pub(crate) async fn profiles(
    client: &Client,
    action: ProfileAction,
    json: bool,
    language: Language,
) -> u8 {
    let command = match action {
        ProfileAction::List | ProfileAction::Inspect { .. } => {
            let state = match snapshot(client, json, language).await {
                Ok(v) => v,
                Err(e) => return e,
            };
            if let ProfileAction::Inspect { id } = action {
                let Some(summary) = state.transfer_profiles.iter().find(|s| s.profile.id == id)
                else {
                    return configuration_input_error(
                        json,
                        language,
                        "transfer_profile_not_found",
                        "configuration-cli-profile-unavailable",
                        "Transfer profile unavailable",
                    );
                };
                if json {
                    return u8::from(crate::emit_json(&serde_json::json!({"schema_version":liquid_protocol::PROTOCOL_VERSION,"profile":summary})).is_err());
                }
                println!(
                    "{} r{} {}",
                    summary.profile.id,
                    summary.profile.revision,
                    safe_text(&summary.profile.config.name)
                );
                println!(
                    "{} / {} / {}",
                    crate::mode_text(summary.policy.mode, language),
                    summary.policy.max_streams,
                    crate::rate_text(summary.policy.bytes_per_second, language)
                );
                for line in source_lines(&summary.origins, language) {
                    println!("{line}");
                }
                println!(
                    "{}",
                    liquid_i18n::format(
                        crate::downloads::locale(language),
                        "configuration-cli-directory",
                        &[
                            (
                                "value",
                                liquid_i18n::Arg::Message(
                                    &summary
                                        .directory
                                        .as_ref()
                                        .map(|p| liquid_i18n::display_value(&p.to_string_lossy()))
                                        .unwrap_or_else(|| liquid_i18n::text(
                                            crate::downloads::locale(language),
                                            "forms-common-no-directory"
                                        ))
                                )
                            ),
                            (
                                "origin",
                                liquid_i18n::Arg::Message(&origin_text(
                                    summary.directory_origin,
                                    language
                                ))
                            ),
                        ]
                    )
                );
            } else if json {
                return u8::from(crate::emit_json(&serde_json::json!({"schema_version":liquid_protocol::PROTOCOL_VERSION,"profiles":state.transfer_profiles})).is_err());
            } else {
                for value in state.transfer_profiles {
                    println!(
                        "{} r{} {}",
                        value.profile.id,
                        value.profile.revision,
                        safe_text(&value.profile.config.name)
                    );
                }
            }
            return 0;
        }
        ProfileAction::Create {
            name,
            policy,
            directory,
            idempotency_key,
        } => {
            let mut overrides = TransferOverrides {
                policy: policy.fields(),
                ..Default::default()
            };
            if directory.apply(&mut overrides.directory).is_err() {
                return configuration_input_error(
                    json,
                    language,
                    "invalid_transfer_directory",
                    "configuration-cli-invalid-directory",
                    "Invalid directory",
                );
            }
            let config = TransferProfileConfig { name, overrides };
            if let Err(p) = config.validate() {
                return print_configuration_result(Ok(Reply::Error(p)), json, language);
            }
            Command::CreateTransferProfile {
                config,
                idempotency_key: idempotency_key.unwrap_or_else(Uuid::new_v4),
            }
        }
        ProfileAction::Edit {
            id,
            revision,
            name,
            policy,
            directory,
        } => {
            let state = match snapshot(client, json, language).await {
                Ok(v) => v,
                Err(e) => return e,
            };
            let Some(value) = state.transfer_profiles.iter().find(|s| s.profile.id == id) else {
                return configuration_input_error(
                    json,
                    language,
                    "transfer_profile_not_found",
                    "configuration-cli-profile-unavailable",
                    "Transfer profile unavailable",
                );
            };
            let mut config = value.profile.config.clone();
            if let Some(name) = name {
                config.name = name;
            }
            apply_policy_patch(&mut config.overrides.policy, &policy);
            if directory.apply(&mut config.overrides.directory).is_err() {
                return configuration_input_error(
                    json,
                    language,
                    "invalid_transfer_directory",
                    "configuration-cli-invalid-directory",
                    "Invalid directory",
                );
            }
            if let Err(p) = config.validate() {
                return print_configuration_result(Ok(Reply::Error(p)), json, language);
            }
            Command::PatchTransferProfile {
                id,
                expected_revision: revision,
                config,
            }
        }
        ProfileAction::Remove { id, revision } => Command::RemoveTransferProfile {
            id,
            expected_revision: revision,
        },
    };
    print_configuration_result(client.call(command).await, json, language)
}
pub(crate) async fn defaults(
    client: &Client,
    action: DefaultsAction,
    json: bool,
    language: Language,
) -> u8 {
    let state = match snapshot(client, json, language).await {
        Ok(v) => v,
        Err(e) => return e,
    };
    let mut defaults = state.transfer_defaults;
    let command = match action {
        DefaultsAction::Get => {
            return print_configuration_result(
                Ok(Reply::TransferDefaults(defaults)),
                json,
                language,
            );
        }
        DefaultsAction::Set {
            revision,
            policy,
            directory,
            no_directory,
        } => {
            if policy.inherit_mode || policy.inherit_streams || policy.inherit_rate {
                return configuration_input_error(
                    json,
                    language,
                    "global_cannot_inherit",
                    "configuration-cli-no-parent",
                    "Global defaults have no parent level",
                );
            }
            defaults.policy = policy.apply(defaults.policy);
            if no_directory {
                defaults.directory = None;
            } else if let Some(path) = directory {
                defaults.directory = match absolute_output(path) {
                    Ok(p) => Some(p),
                    Err(_) => {
                        return configuration_input_error(
                            json,
                            language,
                            "invalid_transfer_directory",
                            "configuration-cli-invalid-directory",
                            "Invalid directory",
                        );
                    }
                };
            }
            Command::SetTransferDefaults {
                defaults,
                expected_revision: revision,
            }
        }
    };
    print_configuration_result(client.call(command).await, json, language)
}
pub(crate) async fn job_options(
    client: &Client,
    action: OptionsAction,
    json: bool,
    language: Language,
) -> u8 {
    let is_apply = matches!(&action, OptionsAction::Apply { .. });
    let (id, revision, patch, apply) = match action {
        OptionsAction::Preview {
            id,
            revision,
            fields,
        }
        | OptionsAction::Apply {
            id,
            revision,
            fields,
        } => {
            let patch = match fields.patch() {
                Ok(v) => v,
                Err(()) => {
                    return configuration_input_error(
                        json,
                        language,
                        "invalid_transfer_directory",
                        "configuration-cli-invalid-destination",
                        "Invalid destination",
                    );
                }
            };
            (id, revision, patch, is_apply)
        }
        OptionsAction::Reset {
            id,
            revision,
            mode,
            streams,
            rate,
            inherit_name,
        } => (
            id,
            revision,
            JobOptionsPatch {
                policy: liquid_protocol::options::PolicyPatch {
                    mode: mode.then_some(Override::Inherit),
                    max_streams: streams.then_some(Override::Inherit),
                    bytes_per_second: rate.then_some(Override::Inherit),
                },
                directory: inherit_name.map(|name| QueueDestination::Inherited { name }),
            },
            true,
        ),
    };
    let request_id = Uuid::new_v4();
    let preview = match client
        .call(Command::PreviewJobOptions {
            request_id,
            id,
            expected_revision: revision,
            patch: patch.clone(),
        })
        .await
    {
        Ok(Reply::Options(value))
            if value.request_id == request_id
                && value.job_id == Some(id)
                && value.job_revision == Some(revision) =>
        {
            value
        }
        error @ (Err(_) | Ok(Reply::Error(_))) => {
            return print_configuration_result(error, json, language);
        }
        _ => return report_transport("Unexpected job options preview", json),
    };
    if !apply {
        return print_configuration_result(Ok(Reply::Options(preview)), json, language);
    }
    print_configuration_result(
        client
            .call(Command::ApplyJobOptions {
                id,
                expected_revision: revision,
                patch,
                stamp: preview.resolved.stamp,
            })
            .await,
        json,
        language,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_queue_edit_migrates_explicit_values_and_only_touches_selected_overrides() {
        let mut config = liquid_protocol::queues::Queue::general().config;
        let old = liquid_protocol::TransferPolicy {
            mode: liquid_protocol::TransferMode::Manual,
            max_streams: 7,
            bytes_per_second: None,
        };
        let directory = std::env::temp_dir();
        config.policy = Some(old.clone());
        config.directory = Some(directory.clone());
        normalize_queue(&mut config);
        assert!(config.policy.is_none());
        assert!(config.directory.is_none());
        assert_eq!(config.overrides.policy, PolicyOverrides::from_policy(&old));
        assert_eq!(config.overrides.directory, Override::Set(Some(directory)));
        let changes = PolicyArgs {
            inherit_streams: true,
            ..Default::default()
        };
        apply_policy_patch(&mut config.overrides.policy, &changes);
        assert_eq!(
            config.overrides.policy.mode,
            Override::Set(liquid_protocol::TransferMode::Manual)
        );
        assert_eq!(config.overrides.policy.max_streams, Override::Inherit);
        assert_eq!(
            config.overrides.policy.bytes_per_second,
            Override::Set(None)
        );
    }
}
