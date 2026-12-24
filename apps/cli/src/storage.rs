//! Explicit optimistic edits of the daemon's four logical storage quotas.
use crate::{Language, print_resource_result, report_transport, storage_usage};
use clap::Subcommand;
use liquid_protocol::{Command, Reply, client::Client, storage::StorageQuotas};

#[derive(Subcommand)]
pub(crate) enum Action {
    Quotas {
        #[command(subcommand)]
        action: QuotasAction,
    },
}
#[derive(Subcommand)]
pub(crate) enum QuotasAction {
    Show,
    /// Bytes lógicos por pool. Reducir no revoca el crédito ya reservado.
    Set {
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        job_json_bytes: u64,
        #[arg(long)]
        metadata_bytes: u64,
        #[arg(long)]
        ledger_bytes: u64,
        #[arg(long)]
        event_bytes: u64,
    },
}
pub(crate) async fn execute(client: &Client, action: Action, json: bool, lang: Language) -> u8 {
    let Action::Quotas { action } = action;
    let command = match action {
        QuotasAction::Show => {
            let snapshot = match client.call(Command::List).await {
                Ok(Reply::Snapshot(snapshot)) => snapshot,
                error @ (Err(_) | Ok(Reply::Error(_))) => {
                    return print_resource_result(error, json, lang);
                }
                _ => return report_transport("Unexpected daemon snapshot response", json),
            };
            if let Err(problem) = snapshot.storage_budget.validate(&snapshot.storage) {
                return print_resource_result(Ok(Reply::Error(problem)), json, lang);
            }
            if json {
                return u8::from(
                    crate::emit_json(&serde_json::json!({
                        "schema_version":liquid_protocol::PROTOCOL_VERSION,
                        "storage":snapshot.storage,"storage_budget":snapshot.storage_budget
                    }))
                    .is_err(),
                );
            }
            for line in storage_usage::budget_details(
                Some((&snapshot.storage, &snapshot.storage_budget)),
                lang,
            ) {
                println!("{line}");
            }
            return 0;
        }
        QuotasAction::Set {
            revision,
            job_json_bytes,
            metadata_bytes,
            ledger_bytes,
            event_bytes,
        } => {
            let quotas = StorageQuotas {
                job_json_bytes,
                metadata_bytes,
                ledger_bytes,
                event_bytes,
            };
            if let Err(problem) = quotas.validate() {
                return print_resource_result(Ok(Reply::Error(problem)), json, lang);
            }
            Command::SetStorageQuotas {
                quotas,
                expected_revision: revision,
            }
        }
    };
    let result = client.call(command.clone()).await;
    let Command::SetStorageQuotas {
        quotas: expected,
        expected_revision,
    } = command
    else {
        unreachable!("show returned above")
    };
    match result {
        Ok(Reply::StorageQuotas { quotas, revision })
            if expected_revision.checked_add(1) == Some(revision) && quotas == expected =>
        {
            print_resource_result(Ok(Reply::StorageQuotas { quotas, revision }), json, lang)
        }
        error @ (Err(_) | Ok(Reply::Error(_))) => print_resource_result(error, json, lang),
        _ => report_transport(
            "Storage quota acknowledgement did not match submitted revision and values",
            json,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    #[test]
    fn quota_cli_requires_an_explicit_revision_and_all_four_exact_byte_values() {
        let args = crate::Args::try_parse_from([
            "liquid",
            "storage",
            "quotas",
            "set",
            "--revision",
            "7",
            "--job-json-bytes",
            "65536",
            "--metadata-bytes",
            "131072",
            "--ledger-bytes",
            "262144",
            "--event-bytes",
            "1048576",
        ])
        .unwrap();
        let crate::Action::Storage {
            action:
                Action::Quotas {
                    action:
                        QuotasAction::Set {
                            revision,
                            job_json_bytes,
                            metadata_bytes,
                            ledger_bytes,
                            event_bytes,
                        },
                },
        } = args.command
        else {
            panic!()
        };
        assert_eq!(revision, 7);
        assert_eq!(
            [job_json_bytes, metadata_bytes, ledger_bytes, event_bytes],
            [65536, 131072, 262144, 1048576]
        );
        for missing in ["--revision", "--event-bytes"] {
            let mut args = vec![
                "liquid",
                "storage",
                "quotas",
                "set",
                "--revision",
                "7",
                "--job-json-bytes",
                "65536",
                "--metadata-bytes",
                "131072",
                "--ledger-bytes",
                "262144",
                "--event-bytes",
                "1048576",
            ];
            let index = args.iter().position(|arg| *arg == missing).unwrap();
            args.drain(index..index + 2);
            assert!(crate::Args::try_parse_from(args).is_err());
        }
    }
}
