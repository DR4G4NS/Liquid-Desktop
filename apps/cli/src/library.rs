//! Automated history queries and explicit, bounded local artifact actions.
use crate::Language;
use clap::Subcommand;
use liquid_protocol::{
    Command, Reply, Uuid,
    client::Client,
    file_actions::FileActionWorker,
    library::{
        FileAction, FileActionMode, FileActionStatus, LibraryCursor, LibraryFilter, LibraryPage,
        LibraryQuery,
    },
};
use std::time::{Duration, Instant};

#[derive(Subcommand)]
pub(super) enum Action {
    /// Archivos completados; --history incluye cancelados, fallidos e interrumpidos.
    List {
        #[arg(long)]
        history: bool,
        #[arg(
            long,
            default_value = "",
            help = "Nombre o UUID completo; un UUID retirado devuelve sólo su recibo técnico"
        )]
        search: String,
        #[arg(long,default_value_t=32,value_parser=clap::value_parser!(u16).range(1..=32))]
        limit: u16,
        #[arg(long,value_parser=parse_cursor,help="Cursor JSON older o newer devuelto por Biblioteca; conserva búsqueda/filtro/tamaño")]
        cursor: Option<LibraryCursor>,
    },
    /// Inspeccionar el registro actual o su recibo de retirada, sin abrir archivos.
    Inspect { id: Uuid },
    /// Retirar sólo el registro; conserva el archivo y la identidad de las aceptaciones.
    Retire {
        id: Uuid,
        #[arg(long)]
        revision: u64,
    },
    /// Abrir explícitamente el archivo publicado; --probe comprueba sin abrir aplicaciones.
    Open {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        probe: bool,
    },
    /// Seleccionar el archivo publicado en el explorador; --probe no abre aplicaciones.
    Locate {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        probe: bool,
    },
    /// Abrir explícitamente la carpeta de destino; es independiente de abrir/localizar el archivo.
    OpenDirectory {
        id: Uuid,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        probe: bool,
    },
}
fn parse_cursor(value: &str) -> Result<LibraryCursor, String> {
    if value.len() > 1024 {
        return Err("Library cursor exceeds1024 bytes".into());
    }
    serde_json::from_str(value).map_err(|_| "Use the JSON cursor returned by library list".into())
}
fn parse_cursor_localized(value: &str, language: Language) -> Result<LibraryCursor, String> {
    let key = if value.len() > 1024 {
        "library-cli-cursor-too-long"
    } else {
        "library-cli-cursor-invalid"
    };
    parse_cursor(value).map_err(|_| liquid_i18n::text(crate::downloads::locale(language), key))
}
fn print_result(result: Result<Reply, String>, json: bool, language: Language) -> u8 {
    if !json {
        match &result {
            Ok(Reply::Error(problem)) => {
                eprintln!(
                    "{}",
                    liquid_i18n::library_problem_detail(
                        crate::downloads::locale(language),
                        problem
                    )
                );
                return 1;
            }
            Err(detail) => return transport(detail, false, language),
            _ => {}
        }
    }
    crate::print_result(result, json, language)
}
fn transport(detail: &str, json: bool, language: Language) -> u8 {
    if json {
        return crate::report_transport(detail, true);
    }
    eprintln!(
        "{}",
        liquid_i18n::format(
            crate::downloads::locale(language),
            "library-cli-transport",
            &[(
                "detail",
                liquid_i18n::Arg::Text(liquid_i18n::technical_detail(detail))
            )]
        )
    );
    4
}
pub(super) fn print_receipt(receipt: &liquid_protocol::library::RetiredRecord, language: Language) {
    for line in liquid_i18n::retired_record_lines(crate::downloads::locale(language), receipt) {
        println!("{line}");
    }
}
pub(super) fn print_target(target: &liquid_protocol::library::ArtifactTarget, language: Language) {
    println!(
        "{}",
        liquid_i18n::format(
            crate::downloads::locale(language),
            "library-cli-artifact-target",
            &[
                ("id", liquid_i18n::Arg::Text(&target.id.to_string())),
                (
                    "revision",
                    liquid_i18n::Arg::Text(&target.revision.to_string())
                ),
                (
                    "path",
                    liquid_i18n::Arg::Message(&liquid_i18n::display_value(
                        &target.destination.to_string_lossy()
                    ))
                ),
            ]
        )
    );
}
pub(super) fn print_page(page: &LibraryPage, language: Language) {
    use liquid_i18n::{Arg, format};
    let locale = crate::downloads::locale(language);
    if let Some(receipt) = &page.retired_record {
        print_receipt(receipt, language);
        return;
    }
    println!(
        "{}",
        format(
            locale,
            "library-cli-page",
            &[
                ("revision", Arg::Text(&page.revision.to_string())),
                (
                    "first",
                    Arg::Text(
                        &if page.entries.is_empty() {
                            0
                        } else {
                            page.offset.saturating_add(1)
                        }
                        .to_string()
                    )
                ),
                (
                    "last",
                    Arg::Text(
                        &page
                            .offset
                            .saturating_add(page.entries.len() as u64)
                            .to_string()
                    )
                ),
                ("total", Arg::Text(&page.total.to_string())),
            ]
        )
    );
    for entry in &page.entries {
        println!(
            "{}",
            format(
                locale,
                "library-cli-row",
                &[
                    ("id", Arg::Text(&entry.job.id.to_string())),
                    (
                        "state",
                        Arg::Message(&liquid_i18n::job_state(locale, &entry.job.state))
                    ),
                    (
                        "name",
                        Arg::Message(&liquid_i18n::display_value(&entry.job.name))
                    ),
                ]
            )
        );
    }
    for (cursor, key) in [
        (&page.older, "library-cli-older"),
        (&page.newer, "library-cli-newer"),
    ] {
        if let Some(cursor) = cursor {
            let encoded = serde_json::to_string(cursor).expect("bounded cursor serializes");
            println!(
                "{}",
                format(locale, key, &[("cursor", Arg::Message(&encoded))])
            );
        }
    }
}
pub(crate) fn localize_help(command: clap::Command, language: Language) -> clap::Command {
    let tr = |key| liquid_i18n::text(crate::downloads::locale(language), key);
    command.mut_subcommand("library", |mut library| {
        library = library.about(tr("library-cli-help-about"));
        for (name, key) in [
            ("list", "library-cli-help-list"),
            ("inspect", "library-cli-help-inspect"),
            ("retire", "library-cli-help-retire"),
            ("open", "library-cli-help-open"),
            ("locate", "library-cli-help-locate"),
            ("open-directory", "library-cli-help-open-directory"),
        ] {
            library = library.mut_subcommand(name, |sub| {
                sub.about(tr(key)).mut_args(|arg| {
                    let key = match arg.get_id().as_str() {
                        "id" => "library-cli-help-id",
                        "revision" => "library-cli-help-revision",
                        "history" => "library-cli-help-history",
                        "search" => "library-cli-help-search",
                        "limit" => "library-cli-help-limit",
                        "cursor" => "library-cli-help-cursor",
                        "probe" => "library-cli-help-probe",
                        _ => return arg,
                    };
                    if arg.get_id().as_str() == "cursor" {
                        return arg
                            .help(tr(key))
                            .value_parser(clap::builder::ValueParser::new(move |value: &str| {
                                parse_cursor_localized(value, language)
                            }));
                    }
                    arg.help(tr(key))
                })
            });
        }
        library
    })
}
pub(super) async fn execute(client: &Client, action: Action, json: bool, language: Language) -> u8 {
    let (id, revision, action, probe) = match action {
        Action::List {
            history,
            search,
            limit,
            cursor,
        } => {
            let query = LibraryQuery {
                filter: if history {
                    LibraryFilter::History
                } else {
                    LibraryFilter::Completed
                },
                search,
                limit,
                cursor,
            };
            if let Err(error) = query.validate() {
                let _ = print_result(Ok(Reply::Error(error)), json, language);
                return 2;
            }
            let request_id = Uuid::new_v4();
            let result = client
                .call(Command::ListLibrary {
                    request_id,
                    query: query.clone(),
                })
                .await;
            return match result {
                Ok(Reply::Library(page)) if page.matches(request_id, &query) => {
                    print_result(Ok(Reply::Library(page)), json, language)
                }
                error @ (Err(_) | Ok(Reply::Error(_))) => print_result(error, json, language),
                _ => transport(
                    "Library page did not match the requested scope and positions",
                    json,
                    language,
                ),
            };
        }
        Action::Inspect { id } => {
            return match client.call(Command::Inspect { id }).await {
                Ok(Reply::Job(job)) if job.id == id && job.revision > 0 => {
                    print_result(Ok(Reply::Job(job)), json, language)
                }
                Ok(Reply::RetiredRecord(receipt))
                    if receipt.matches(id, receipt.previous_revision) =>
                {
                    print_result(Ok(Reply::RetiredRecord(receipt)), json, language)
                }
                result @ (Err(_) | Ok(Reply::Error(_))) => print_result(result, json, language),
                _ => transport(
                    "Unexpected inspection response; inspect the same UUID before retrying",
                    json,
                    language,
                ),
            };
        }
        Action::Retire { id, revision } => {
            return match client
                .call(Command::RetireRecord {
                    id,
                    expected_revision: revision,
                })
                .await
            {
                Ok(Reply::RetiredRecord(receipt)) if receipt.matches(id, revision) => {
                    print_result(Ok(Reply::RetiredRecord(receipt)), json, language)
                }
                result @ (Err(_) | Ok(Reply::Error(_))) => print_result(result, json, language),
                _ => transport(
                    "Unexpected retirement receipt; inspect the same UUID before retrying",
                    json,
                    language,
                ),
            };
        }
        Action::Open {
            id,
            revision,
            probe,
        } => (id, revision, FileAction::OpenFile, probe),
        Action::Locate {
            id,
            revision,
            probe,
        } => (id, revision, FileAction::RevealFile, probe),
        Action::OpenDirectory {
            id,
            revision,
            probe,
        } => (id, revision, FileAction::OpenDirectory, probe),
    };
    let target = match client
        .call(Command::ArtifactTarget {
            id,
            expected_revision: revision,
        })
        .await
    {
        Ok(Reply::ArtifactTarget(target)) if target.id == id && target.revision == revision => {
            target
        }
        error @ (Err(_) | Ok(Reply::Error(_))) => return print_result(error, json, language),
        _ => return transport("Unexpected artifact target acknowledgement", json, language),
    };
    let worker = match FileActionWorker::spawn() {
        Ok(worker) => worker,
        Err(error) => return print_result(Ok(Reply::Error(error)), json, language),
    };
    let request_id = Uuid::new_v4();
    let mode = if probe {
        FileActionMode::Probe
    } else {
        FileActionMode::Dispatch
    };
    if let Err(error) = worker.submit(request_id, target, action, mode) {
        return print_result(Ok(Reply::Error(error)), json, language);
    }
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Some(outcome) = worker.take_result() {
            if outcome.request_id != request_id {
                return transport("Unexpected local action acknowledgement", json, language);
            }
            return match outcome.result {
                Ok(result)
                    if result.request_id == request_id
                        && result.id == id
                        && result.revision == revision
                        && result.action == action
                        && result.mode == mode
                        && result.status
                            == (if probe {
                                FileActionStatus::Validated
                            } else {
                                FileActionStatus::Submitted
                            })
                        && !result.content_verified =>
                {
                    print_result(Ok(Reply::FileAction(result)), json, language)
                }
                Ok(_) => transport("Unexpected local action result", json, language),
                Err(error) => print_result(Ok(Reply::Error(error)), json, language),
            };
        }
        if Instant::now() >= deadline {
            if json {
                let _ = crate::emit_json(
                    &serde_json::json!({"schema_version":liquid_protocol::PROTOCOL_VERSION,"error":{"code":"file_action_pending","job_id":id,"request_id":request_id,"message":"Local action has no confirmed result; it may already have been submitted. Do not retry automatically."}}),
                );
            } else {
                eprintln!(
                    "{}",
                    liquid_i18n::text(
                        crate::downloads::locale(language),
                        "library-cli-local-pending"
                    )
                );
            }
            return 5;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    #[test]
    fn library_actions_require_explicit_revision_and_keep_probe_distinct_from_dispatch() {
        let id = Uuid::new_v4().to_string();
        for verb in ["open", "locate", "open-directory", "retire"] {
            assert!(crate::Args::try_parse_from(["liquid", "library", verb, &id]).is_err());
            assert!(
                crate::Args::try_parse_from([
                    "liquid",
                    "library",
                    verb,
                    &id,
                    "--revision",
                    "7",
                    "--json"
                ])
                .is_ok()
            );
        }
        assert!(matches!(
            crate::Args::try_parse_from([
                "liquid",
                "library",
                "open",
                &id,
                "--revision",
                "7",
                "--probe"
            ])
            .unwrap()
            .command,
            crate::Action::Library {
                action: Action::Open { probe: true, .. }
            }
        ));
    }
    #[test]
    fn cursor_parser_accepts_both_edges_and_query_rejects_changed_scope() {
        for direction in [
            liquid_protocol::catalog::PageDirection::Older,
            liquid_protocol::catalog::PageDirection::Newer,
        ] {
            let mut query = LibraryQuery::default();
            let cursor = LibraryCursor {
                revision: 3,
                query_fingerprint: query.fingerprint(),
                edge_ordinal: 9,
                direction,
            };
            let encoded = serde_json::to_string(&cursor).unwrap();
            query.cursor = Some(parse_cursor(&encoded).unwrap());
            assert!(query.validate().is_ok());
            let parsed =
                crate::Args::try_parse_from(["liquid", "library", "list", "--cursor", &encoded])
                    .unwrap();
            assert!(
                matches!(parsed.command, crate::Action::Library { action: Action::List { cursor: Some(received), .. } } if received == cursor)
            );
            query.search = "other".into();
            assert!(query.validate().is_err());
        }
        assert!(parse_cursor(&"x".repeat(1025)).is_err());
        assert!(
            parse_cursor(r#"{"revision":3,"query_fingerprint":"old","after_ordinal":9}"#).is_err()
        );
    }
    #[test]
    fn localized_library_help_keeps_canonical_flags_exact_revisions_and_probe() {
        use clap::CommandFactory;
        for language in [Language::Es, Language::En] {
            let mut command = localize_help(crate::Args::command(), language);
            let library = command.find_subcommand_mut("library").unwrap();
            let help = library.render_long_help().to_string();
            assert!(!help.contains("[library-"));
            assert!(help.contains(if language.english() {
                "Query Library"
            } else {
                "Consultar Biblioteca"
            }));
            for name in [
                "list",
                "inspect",
                "retire",
                "open",
                "locate",
                "open-directory",
            ] {
                assert!(
                    !library
                        .find_subcommand_mut(name)
                        .unwrap()
                        .render_long_help()
                        .to_string()
                        .contains("[library-")
                );
            }
            for invalid in ["broken", &"x".repeat(1025)] {
                let error = localize_help(crate::Args::command(), language)
                    .try_get_matches_from(["liquid", "library", "list", "--cursor", invalid])
                    .unwrap_err()
                    .to_string();
                assert!(error.contains(if language.english() {
                    "JSON cursor"
                } else {
                    "cursor JSON"
                }));
            }
            let id = Uuid::new_v4().to_string();
            let args = localize_help(crate::Args::command(), language)
                .try_get_matches_from([
                    "liquid",
                    "library",
                    "open",
                    &id,
                    "--revision",
                    "18446744073709551615",
                    "--probe",
                    "--json",
                ])
                .unwrap();
            let open = args
                .subcommand_matches("library")
                .unwrap()
                .subcommand_matches("open")
                .unwrap();
            assert_eq!(*open.get_one::<u64>("revision").unwrap(), u64::MAX);
            assert!(open.get_flag("probe"));
        }
    }
}
