//! Bounded noninteractive client of the daemon's durable link batches.
#[path = "links_packages.rs"]
mod packages;
use crate::downloads::{locale, tr};
use crate::{Language, PolicyArgs, absolute_output, print_result, report_transport};
use clap::{Subcommand, ValueEnum};
use liquid_i18n::{Arg, display_value, format};
use liquid_protocol::{
    Command, Reply, StartMode, Uuid,
    batch::{Batch, BatchDirectory, BatchEntryPatch, BatchEntryStatus, BatchQueueOptions},
    batch_input::{BatchInputError, BatchInputErrorKind, MAX_IMPORT_FILES, read_files, read_text},
    client::Client,
};
pub(super) use packages::localize_help;
use std::{io, path::PathBuf, sync::atomic::AtomicBool};

#[derive(Clone, Copy, ValueEnum)]
pub(super) enum Selection {
    Yes,
    No,
}

#[derive(Subcommand)]
pub(super) enum Action {
    Packages {
        #[command(subcommand)]
        action: packages::Action,
    },
    /// Preparar un lote durable sin descargar. INPUT admite hasta 8 listas UTF-8, un Metalink 4 o un '-' para stdin.
    Create {
        #[arg(value_name="INPUT", num_args=1.., required=true, value_hint=clap::ValueHint::FilePath)]
        inputs: Vec<PathBuf>,
        #[arg(
            long,
            required_unless_present = "inherit_directory",
            value_hint = clap::ValueHint::DirPath,
            conflicts_with = "inherit_directory"
        )]
        directory: Option<PathBuf>,
        #[arg(long)]
        queue: Option<Uuid>,
        #[arg(
            long,
            requires = "queue",
            help = "Revisión de primera aceptación; se envía directamente. Sin ella se observa, pero el daemon reconcilia claves antes de exigir la cola"
        )]
        queue_revision: Option<u64>,
        #[arg(
            long,
            requires = "queue",
            help = "Usar carpeta de cola. Sin personalización de política se hereda el snapshot al crear"
        )]
        inherit_directory: bool,
        #[arg(long, value_enum, requires = "queue")]
        priority: Option<crate::queues::PriorityArg>,
        #[command(flatten)]
        policy: PolicyArgs,
        #[arg(long, default_value = "Enlaces")]
        name: String,
        #[arg(long)]
        idempotency_key: Option<Uuid>,
    },
    /// Listar los lotes guardados en el perfil.
    List,
    /// Revisar entradas, selección, evidencia y resultados redactados.
    Inspect { id: Uuid },
    /// Reconfigurar sólo entradas pendientes. Las aceptadas conservan su trabajo y opciones.
    Queue {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        queue: Uuid,
        #[arg(long)]
        queue_revision: u64,
        #[arg(long, value_enum, default_value = "normal")]
        priority: crate::queues::PriorityArg,
        #[command(flatten)]
        policy: PolicyArgs,
        #[arg(
            long,
            help = "Reemplaza la carpeta de TODAS las pendientes, incluso destinos editados. Conserva nombres. Sin este flag mantiene cada ruta"
        )]
        inherit_directory: bool,
    },
    /// Cambiar destino o proporcionar una URL nueva sin exponer la URL almacenada.
    Edit {
        id: Uuid,
        row: u16,
        #[arg(long)]
        revision: u64,
        #[arg(long, value_hint = clap::ValueHint::FilePath)]
        output: Option<PathBuf>,
        #[arg(long)]
        url: Option<String>,
    },
    /// Seleccionar filas por ID; --all aplica a todas las entradas observadas.
    Select {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long, value_enum)]
        value: Selection,
        #[arg(long, value_delimiter=',', num_args=1.., required_unless_present="all", conflicts_with="all")]
        rows: Vec<u16>,
        #[arg(long)]
        all: bool,
    },
    /// Aceptar seleccionadas: Held sin transferir o iniciar explícitamente.
    Submit {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long, required_unless_present = "start", conflicts_with = "start")]
        hold: bool,
        #[arg(long, required_unless_present = "hold")]
        start: bool,
    },
    /// Retirar sólo metadatos del lote; no borra trabajos ni archivos.
    Remove {
        id: Uuid,
        #[arg(long)]
        revision: u64,
    },
}

fn read_input(inputs: Vec<PathBuf>) -> Result<String, BatchInputError> {
    let cancelled = AtomicBool::new(false);
    if inputs.len() == 1 && inputs[0].as_os_str() == "-" {
        read_text(io::stdin().lock(), &cancelled)
    } else {
        if inputs.iter().any(|path| path.as_os_str() == "-")
            || inputs.is_empty()
            || inputs.len() > MAX_IMPORT_FILES
        {
            return Err(BatchInputError {
                kind: BatchInputErrorKind::InvalidSelection,
                file_index: None,
            });
        }
        read_files(&inputs, &cancelled).map(|imported| imported.text)
    }
}

fn input_error_json(error: &BatchInputError) -> serde_json::Value {
    serde_json::json!({"schema_version":liquid_protocol::PROTOCOL_VERSION,"error":{"code":error.code(),"file_index":error.file_index,"message":error.message(true)}})
}

fn print_links_result(result: Result<Reply, String>, json: bool, language: Language) -> u8 {
    if !json && let Ok(Reply::Error(problem)) = &result {
        eprintln!("{}", liquid_i18n::batch_problem(locale(language), problem));
        return 1;
    }
    print_result(result, json, language)
}

fn argument_error(
    json: bool,
    language: Language,
    code: &str,
    key: &'static str,
    canonical_english: &str,
) -> u8 {
    if json {
        return crate::queues::json_input_error(code, canonical_english);
    }
    eprintln!(
        "{}",
        format(
            locale(language),
            "links-cli-input",
            &[
                ("message", Arg::Message(&tr(language, key))),
                ("code", Arg::Text(code)),
            ]
        )
    );
    2
}

pub(super) async fn execute(client: &Client, action: Action, json: bool, language: Language) -> u8 {
    let reconcile_first = matches!(
        &action,
        Action::Create {
            idempotency_key: Some(_),
            ..
        }
    );
    let command = match action {
        Action::Packages { action } => {
            return packages::execute(client, action, json, language).await;
        }
        Action::Create {
            inputs,
            directory,
            queue,
            queue_revision,
            inherit_directory,
            priority,
            policy,
            name,
            idempotency_key,
        } => {
            let fields = policy.fields();
            if queue.is_none() && policy.has_changes() {
                return argument_error(
                    json,
                    language,
                    "queue_required",
                    "links-cli-queue-required",
                    "Provide --queue to customize batch options",
                );
            }
            let text = match tokio::task::spawn_blocking(move || read_input(inputs)).await {
                Ok(Ok(text)) => text,
                Ok(Err(error)) => {
                    if json {
                        let _ = crate::emit_json(&input_error_json(&error));
                    } else {
                        eprintln!(
                            "{}",
                            liquid_i18n::batch_input_error(locale(language), &error)
                        );
                    }
                    return 2;
                }
                Err(_) => {
                    if json {
                        return report_transport("Cannot read bounded batch input", true);
                    }
                    eprintln!("{}", tr(language, "links-cli-input-worker"));
                    return 4;
                }
            };
            let directory = match directory.map(absolute_output).transpose() {
                Ok(value) => value,
                Err(_) => {
                    return argument_error(
                        json,
                        language,
                        "invalid_destination",
                        "links-cli-invalid-directory",
                        "Invalid directory",
                    );
                }
            };
            let key = idempotency_key.unwrap_or_else(Uuid::new_v4);
            if let Some(queue_id) = queue {
                let selection = match crate::queues::resolve_selection(
                    client,
                    queue_id,
                    queue_revision,
                    json,
                    language,
                )
                .await
                {
                    Ok(value) => value,
                    Err(exit) => return exit,
                };
                let directory = if inherit_directory {
                    BatchDirectory::Inherited
                } else {
                    let Some(path) = directory else {
                        return argument_error(
                            json,
                            language,
                            "invalid_destination",
                            "links-cli-directory-choice",
                            "Provide --directory or --inherit-directory",
                        );
                    };
                    BatchDirectory::Explicit { path }
                };
                Command::CreateBatchToQueue {
                    text,
                    directory,
                    name,
                    idempotency_key: key,
                    options: BatchQueueOptions {
                        patch: None,
                        fields: Some(fields),
                        configuration_stamp: None,
                        selection,
                        priority: priority.unwrap_or_default().into(),
                        policy_override: None,
                    },
                }
            } else {
                let Some(directory) = directory else {
                    return argument_error(
                        json,
                        language,
                        "invalid_destination",
                        "links-cli-directory-required",
                        "Provide --directory",
                    );
                };
                Command::CreateBatch {
                    text,
                    directory,
                    name,
                    idempotency_key: key,
                }
            }
        }
        Action::List => {
            let reply = client.call(Command::List).await;
            if !json && let Ok(Reply::Snapshot(snapshot)) = &reply {
                for batch in &snapshot.batches {
                    println!(
                        "{}",
                        format(
                            locale(language),
                            "links-cli-list-row",
                            &[
                                ("id", Arg::Text(&batch.id.to_string())),
                                ("revision", Arg::Text(&batch.revision.to_string())),
                                ("selected", Arg::Number(batch.selected)),
                                ("total", Arg::Number(batch.entries)),
                                ("name", Arg::Text(&batch.name)),
                            ]
                        )
                    );
                }
                if snapshot.batches.is_empty() {
                    println!("{}", tr(language, "links-cli-list-empty"));
                }
                return 0;
            }
            return print_links_result(reply, json, language);
        }
        Action::Inspect { id } => Command::InspectBatch { id },
        Action::Queue {
            id,
            revision,
            queue,
            queue_revision,
            priority,
            policy,
            inherit_directory,
        } => Command::ConfigureBatchQueue {
            id,
            expected_revision: revision,
            options: BatchQueueOptions {
                patch: Some(policy.patch()),
                fields: None,
                configuration_stamp: None,
                selection: liquid_protocol::queues::QueueSelection {
                    queue_id: queue,
                    expected_revision: queue_revision,
                },
                priority: priority.into(),
                policy_override: None,
            },
            inherit_directory,
        },
        Action::Edit {
            id,
            row,
            revision,
            output,
            url,
        } => {
            if output.is_none() && url.is_none() {
                if json {
                    // Preserve the pre-existing nonlocalized CLI stderr contract.
                    eprintln!("Indica --output o --url / Provide --output or --url");
                } else {
                    eprintln!("{}", tr(language, "links-cli-edit-required"));
                }
                return 2;
            }
            let destination = match output.map(absolute_output).transpose() {
                Ok(path) => path,
                Err(error) => {
                    if json {
                        eprintln!("{error}");
                    } else {
                        eprintln!("{}", tr(language, "links-cli-invalid-directory"));
                    }
                    return 2;
                }
            };
            Command::PatchBatch {
                id,
                expected_revision: revision,
                entries: vec![BatchEntryPatch {
                    entry_id: row,
                    selected: None,
                    destination,
                    url,
                }],
            }
        }
        Action::Select {
            id,
            revision,
            value,
            rows,
            all,
        } => {
            let ids = if all {
                match client.call(Command::InspectBatch { id }).await {
                    Ok(Reply::Batch(batch)) => {
                        batch.entries.into_iter().map(|entry| entry.id).collect()
                    }
                    result => return print_links_result(result, json, language),
                }
            } else {
                rows
            };
            Command::PatchBatch {
                id,
                expected_revision: revision,
                entries: ids
                    .into_iter()
                    .map(|entry_id| BatchEntryPatch {
                        entry_id,
                        selected: Some(matches!(value, Selection::Yes)),
                        destination: None,
                        url: None,
                    })
                    .collect(),
            }
        }
        Action::Submit {
            id,
            revision,
            hold,
            start: _,
        } => Command::SubmitBatch {
            id,
            expected_revision: revision,
            start_mode: if hold {
                StartMode::Held
            } else {
                StartMode::Immediate
            },
        },
        Action::Remove { id, revision } => Command::RemoveBatch {
            id,
            expected_revision: revision,
        },
    };
    let submitting = matches!(command, Command::SubmitBatch { .. });
    let result = crate::configuration::configured_call(client, command, reconcile_first).await;
    let partial = submitting
        && matches!(&result,Ok(Reply::Batch(batch)) if batch.last_submission.as_ref().is_some_and(|submission|submission.results.iter().any(|row|row.status==BatchEntryStatus::Rejected)));
    let exit = print_links_result(result, json, language);
    if partial && exit == 0 { 1 } else { exit }
}

fn current_projection_lines(
    row: &liquid_protocol::batch::BatchEntry,
    language: Language,
) -> Vec<String> {
    let loc = locale(language);
    let Some(job) = liquid_protocol::batch::projected_job(row) else {
        return vec![tr(language, "links-cli-current-unavailable")];
    };
    let mut lines = vec![
        format(
            loc,
            "links-cli-current",
            &[
                ("id", Arg::Text(&job.id.to_string())),
                ("revision", Arg::Text(&job.revision.to_string())),
                (
                    "state",
                    Arg::Message(&liquid_i18n::job_state(loc, &job.state)),
                ),
            ],
        ),
        format(
            loc,
            "links-cli-current-options",
            &[
                (
                    "mode",
                    Arg::Message(&liquid_i18n::transfer_mode(loc, job.policy.mode)),
                ),
                ("streams", Arg::Number(job.policy.max_streams)),
                (
                    "rate",
                    Arg::Message(&liquid_i18n::bandwidth_cap(
                        loc,
                        job.policy.bytes_per_second,
                    )),
                ),
            ],
        ),
        format(
            loc,
            "links-cli-current-queue",
            &[
                ("queue", Arg::Text(&job.placement.queue_id.to_string())),
                (
                    "priority",
                    Arg::Message(&liquid_i18n::priority(loc, job.placement.priority)),
                ),
            ],
        ),
        format(
            loc,
            "links-cli-origins",
            &[
                (
                    "policy",
                    Arg::Message(&liquid_i18n::option_origin(
                        loc,
                        job.placement.policy_origin,
                    )),
                ),
                (
                    "directory",
                    Arg::Message(&liquid_i18n::option_origin(
                        loc,
                        job.placement.directory_origin,
                    )),
                ),
            ],
        ),
        format(
            loc,
            "links-cli-current-path",
            &[(
                "path",
                Arg::Message(&display_value(&job.destination.to_string_lossy())),
            )],
        ),
    ];
    if let Some(origins) = &job.placement.policy_origins {
        lines.extend(liquid_i18n::source_lines(loc, origins));
    }
    lines.push(match job.total {
        Some(bytes) => format(
            loc,
            "links-cli-size",
            &[("bytes", Arg::Text(&bytes.to_string()))],
        ),
        None => tr(language, "links-cli-size-unknown"),
    });
    lines
}

fn submission_result_text(
    row: &liquid_protocol::batch::BatchEntryResult,
    language: Language,
) -> String {
    let loc = locale(language);
    let mut rendered = format(
        loc,
        "links-cli-result",
        &[
            ("id", Arg::Number(row.entry_id)),
            (
                "status",
                Arg::Message(&liquid_i18n::batch_entry_status(loc, row.status)),
            ),
        ],
    );
    if let Some(problem) = &row.problem {
        // A rendered diagnostic is a block. Keep its line separators outside
        // scalar Fluent arguments, which deliberately sanitize control bytes.
        rendered.push('\n');
        rendered.push_str(&liquid_i18n::batch_problem_detail(loc, problem));
    }
    rendered
}

pub(super) fn print_batch(batch: &Batch, language: Language) {
    let loc = locale(language);
    if let Some(placement) = &batch.placement {
        println!(
            "{}",
            format(
                loc,
                "links-cli-snapshot",
                &[
                    ("queue", Arg::Text(&placement.queue_id.to_string())),
                    ("revision", Arg::Text(&placement.queue_revision.to_string())),
                    (
                        "mode",
                        Arg::Message(&liquid_i18n::transfer_mode(loc, placement.policy.mode))
                    ),
                    ("streams", Arg::Number(placement.policy.max_streams)),
                    (
                        "origin",
                        Arg::Message(&liquid_i18n::option_origin(loc, placement.policy_origin))
                    ),
                ]
            )
        );
    }
    println!(
        "{}",
        format(
            loc,
            "links-cli-batch",
            &[
                ("id", Arg::Text(&batch.id.to_string())),
                ("revision", Arg::Text(&batch.revision.to_string())),
                ("name", Arg::Text(&batch.name)),
            ]
        )
    );
    println!(
        "{}",
        format(
            loc,
            "links-cli-directory",
            &[(
                "path",
                Arg::Message(&display_value(&batch.directory.to_string_lossy()))
            )]
        )
    );
    for row in &batch.entries {
        if let Some(receipt) = &row.retired_record {
            println!(
                "{}",
                format(
                    loc,
                    "links-cli-retired",
                    &[
                        ("id", Arg::Text(&receipt.id.to_string())),
                        ("revision", Arg::Text(&receipt.revision.to_string())),
                    ]
                )
            );
        }
        if row.job_id.is_some() {
            println!("{}", tr(language, "links-cli-pending-options-only"));
        } else {
            println!(
                "{}",
                format(
                    loc,
                    "links-cli-pending-queue",
                    &[
                        ("queue", Arg::Text(&row.placement.queue_id.to_string())),
                        (
                            "priority",
                            Arg::Message(&liquid_i18n::priority(loc, row.placement.priority))
                        ),
                    ]
                )
            );
            println!(
                "{}",
                format(
                    loc,
                    "links-cli-origins",
                    &[
                        (
                            "policy",
                            Arg::Message(&liquid_i18n::option_origin(
                                loc,
                                row.placement.policy_origin
                            ))
                        ),
                        (
                            "directory",
                            Arg::Message(&liquid_i18n::option_origin(loc, row.directory_origin))
                        ),
                    ]
                )
            );
        }
        println!(
            "{}",
            format(
                loc,
                "links-cli-entry",
                &[
                    ("id", Arg::Number(row.id)),
                    ("selected", Arg::Text(if row.selected { "x" } else { " " })),
                    ("name", Arg::Text(&row.name)),
                    ("source", Arg::Text(&row.source)),
                ]
            )
        );
        println!(
            "{}",
            format(
                loc,
                if row.job_id.is_some() {
                    "links-cli-capture-path"
                } else {
                    "links-cli-pending-path"
                },
                &[(
                    "path",
                    Arg::Message(&display_value(&row.destination.to_string_lossy()))
                )]
            )
        );
        println!(
            "{}",
            match row.total {
                Some(bytes) => format(
                    loc,
                    "links-cli-size",
                    &[("bytes", Arg::Text(&bytes.to_string()))]
                ),
                None => tr(language, "links-cli-size-unknown"),
            }
        );
        if let Some(reference) = &row.metalink {
            println!("{}", liquid_i18n::metalink_summary(loc, reference));
        }
        if let Some(id) = row.job_id {
            println!(
                "{}",
                format(loc, "links-cli-job", &[("id", Arg::Text(&id.to_string()))])
            );
            if row.retired_record.is_none() {
                for line in current_projection_lines(row, language) {
                    println!("  {line}");
                }
            }
        }
        if let Some(problem) = &row.problem {
            println!("  {}", liquid_i18n::batch_problem_detail(loc, problem));
        }
        for evidence in &row.duplicates {
            println!("  {}", liquid_i18n::batch_duplicate(loc, evidence));
        }
    }
    if let Some(submission) = &batch.last_submission {
        for row in &submission.results {
            println!("{}", submission_result_text(row, language));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::batch::MAX_BATCH_TEXT_BYTES;

    #[test]
    fn human_batch_projection_uses_current_options_and_never_reinterprets_capture() {
        use liquid_protocol::{
            JobState, TransferMode, TransferPolicy,
            batch::{BatchEntry, BatchJob},
        };
        let id = Uuid::new_v4();
        let mut row = BatchEntry {
            metalink: None,
            current_job: Some(BatchJob {
                id,
                revision: u64::MAX,
                state: JobState::Held,
                policy: TransferPolicy {
                    mode: TransferMode::Manual,
                    max_streams: 12,
                    bytes_per_second: None,
                },
                placement: Default::default(),
                destination: PathBuf::from("actual-café.bin"),
                total: Some(9007199254740993),
            }),
            retired_record: None,
            placement: Default::default(),
            directory_origin: Default::default(),
            id: 1,
            name: "captura-original.bin".into(),
            source: "https://example.test".into(),
            destination: PathBuf::from("captura-original.bin"),
            selected: true,
            job_id: Some(id),
            problem: None,
            duplicates: vec![],
            total: None,
        };
        let before = serde_json::to_string(&row).unwrap();
        for language in [Language::Es, Language::En] {
            let shown = current_projection_lines(&row, language).join("\n");
            assert!(shown.contains("18446744073709551615"));
            assert!(shown.contains("9007199254740993"));
            assert!(shown.contains("actual-café.bin"));
            assert!(!shown.contains("captura-original.bin"));
            assert!(!shown.contains("[links-"));
        }
        assert_eq!(serde_json::to_string(&row).unwrap(), before);
        row.current_job.as_mut().unwrap().id = Uuid::new_v4();
        for language in [Language::Es, Language::En] {
            let shown = current_projection_lines(&row, language).join("\n");
            assert!(!shown.contains("actual-café.bin"));
            assert!(!shown.contains("9007199254740993"));
            assert_eq!(shown, tr(language, "links-cli-current-unavailable"));
        }
        row.current_job = None;
        assert_eq!(
            current_projection_lines(&row, Language::En),
            vec![tr(Language::En, "links-cli-current-unavailable")]
        );
        let result = liquid_protocol::batch::BatchEntryResult {
            entry_id: 3,
            status: BatchEntryStatus::Rejected,
            job_id: None,
            problem: Some(liquid_protocol::Problem::new(
                "invalid_url",
                &"m".repeat(512),
                &"a".repeat(512),
            )),
        };
        let json = serde_json::to_string(&result).unwrap();
        for language in [Language::Es, Language::En] {
            let shown = submission_result_text(&result, language);
            assert!(!shown.contains('\u{fffd}'));
            assert!(shown.contains(&result.problem.as_ref().unwrap().message));
            assert!(shown.contains(&result.problem.as_ref().unwrap().action));
            assert!(shown.contains('\n') && shown.contains("invalid_url"));
        }
        assert_eq!(serde_json::to_string(&result).unwrap(), json);
    }
    #[test]
    fn bounded_utf8_input_preserves_literal_lines_and_rejects_excess() {
        let root = std::env::temp_dir().join(format!("liquid-links-{}", Uuid::new_v4()));
        std::fs::write(&root, "https://example.test/a\r\nq\nc").unwrap();
        assert_eq!(
            read_input(vec![root.clone()]).unwrap(),
            "https://example.test/a\r\nq\nc"
        );
        std::fs::write(&root, vec![b'x'; MAX_BATCH_TEXT_BYTES + 1]).unwrap();
        assert!(read_input(vec![root.clone()]).is_err());
        std::fs::write(&root, [0xff]).unwrap();
        assert!(read_input(vec![root.clone()]).is_err());
        std::fs::remove_file(root).unwrap();
    }

    #[test]
    fn multifile_input_uses_shared_bom_and_aggregate_rules_and_redacts_argument_errors() {
        let first = std::env::temp_dir().join(format!("liquid-input-a-{}", Uuid::new_v4()));
        let second = std::env::temp_dir().join(format!("liquid-input-b-{}", Uuid::new_v4()));
        std::fs::write(&first, "\u{feff}https://example.test/a?sig=%2f&b=1\r\n").unwrap();
        std::fs::write(&second, "https://example.test/b?b=2&a=%2B").unwrap();
        let text = read_input(vec![first.clone(), second.clone()]).unwrap();
        assert!(text.starts_with("https://example.test/a?sig=%2f&b=1\r\n"));
        assert!(text.ends_with("https://example.test/b?b=2&a=%2B"));
        assert!(!text.contains('\u{feff}'));
        let error = read_input(vec![PathBuf::from("-"), first.clone()]).unwrap_err();
        assert_eq!(error.kind, BatchInputErrorKind::InvalidSelection);
        let json = input_error_json(&error).to_string();
        assert!(json.contains(error.code()));
        assert!(!json.contains(&first.to_string_lossy().into_owned()));
        assert!(!json.contains("sig=%2f"));
        let absent: Vec<_> = (0..=MAX_IMPORT_FILES)
            .map(|index| PathBuf::from(format!("private-path-{index}.txt")))
            .collect();
        let error = read_input(absent).unwrap_err();
        assert_eq!(
            error.kind,
            BatchInputErrorKind::InvalidSelection,
            "reject excess selection before attempting file I/O"
        );
        let json = input_error_json(&error).to_string();
        assert!(json.contains("invalid_link_file_selection"));
        assert!(!json.contains("private-path"));
        std::fs::write(&first, vec![b'x'; MAX_BATCH_TEXT_BYTES / 2 + 1]).unwrap();
        std::fs::write(&second, vec![b'y'; MAX_BATCH_TEXT_BYTES / 2 + 1]).unwrap();
        assert_eq!(
            read_input(vec![first.clone(), second.clone()])
                .unwrap_err()
                .kind,
            BatchInputErrorKind::TooLarge
        );
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }
}
