use crate::tool_actions::{FormAction, domain_action};
use crate::tool_label;
use liquid_protocol::{
    Reply,
    sharing::*,
    tool_forms::{Group, Tool},
};
fn state(s: TransferState, locale: crate::Locale) -> &'static str {
    match s {
        TransferState::Pending => tool_label(locale, "tools-sharing-result-pending"),
        TransferState::Receiving => tool_label(locale, "tools-sharing-result-receiving"),
        TransferState::Paused => tool_label(locale, "tools-sharing-result-paused"),
        TransferState::Interrupted => tool_label(locale, "tools-sharing-result-interrupted"),
        TransferState::Failed => tool_label(locale, "tools-sharing-result-failed"),
        TransferState::Completed => tool_label(locale, "tools-sharing-result-verified"),
    }
}
fn transfer(t: &ShareTransfer, locale: crate::Locale) -> String {
    let total = t.total.map(|n| n.to_string()).unwrap_or_else(|| "?".into());
    format!(
        "{} · {} · {}/{} B · {}{}",
        t.id,
        state(t.state, locale),
        t.durable,
        total,
        t.output.display(),
        t.error
            .as_ref()
            .map(|e| format!(" · {} ({e})", tool_label(locale, problem_key(e))))
            .unwrap_or_default()
    )
}
fn offer(o: &Offer, locale: crate::Locale) -> String {
    format!(
        "{} · {} · {} B · SHA-256 {} · {} {} (Unix)",
        o.id,
        o.name,
        o.bytes,
        o.sha256,
        tool_label(locale, "tools-sharing-result-expires"),
        o.expires_at
    )
}
pub fn rows(reply: &Reply, locale: crate::Locale) -> Option<Vec<String>> {
    let Reply::Sharing(r) = reply else {
        return None;
    };
    let approved = |p: &Peer| {
        format!(
            "{} · {} · {}",
            p.label,
            p.fingerprint,
            p.address
                .map(|a| a.to_string())
                .unwrap_or_else(|| tool_label(
                    locale,
                    "tools-sharing-result-may-receive-from-this-device"
                )
                .into())
        )
    };
    let candidate = |c: &Candidate| format!("{} · {}", c.address, c.fingerprint);
    let mut rows = match r {
        SharingReply::Folder(folder) => {
            let scope = if folder.approved {
                "tools-sharing-folder-authorized"
            } else {
                "tools-sharing-folder-review"
            };
            let mut lines = vec![
                format!(
                    "{} · {} · {}",
                    tool_label(locale, scope),
                    folder.id,
                    folder.directory.display()
                ),
                format!(
                    "{} · {} · {} s",
                    folder.fingerprint,
                    tool_label(locale, "tools-sharing-folder-lifetime"),
                    folder.ttl_seconds
                ),
                format!(
                    "{} · {} (Unix) · {} {}",
                    tool_label(locale, "tools-sharing-result-expires"),
                    folder.expires_at,
                    folder.skipped,
                    tool_label(locale, "tools-sharing-folder-skipped")
                ),
            ];
            lines.extend(
                folder
                    .files
                    .iter()
                    .map(|o| format!("{} · {} B · SHA-256 {}", o.name, o.bytes, o.sha256)),
            );
            lines
        }

        SharingReply::OriginalLink { url } => vec![url.clone()],
        SharingReply::Status(s) => vec![
            format!(
                "{} · {}",
                tool_label(locale, "tools-sharing-result-profile-fingerprint"),
                s.fingerprint
            ),
            format!(
                "{} · {}",
                tool_label(locale, "tools-sharing-result-listener"),
                s.listening
                    .map(|a| a.to_string())
                    .unwrap_or_else(|| tool_label(locale, "tools-sharing-result-off").into())
            ),
            format!(
                "{} · {}",
                tool_label(locale, "tools-sharing-result-discovery"),
                if s.discovery {
                    tool_label(locale, "tools-sharing-result-on")
                } else {
                    tool_label(locale, "tools-sharing-result-off")
                }
            ),
            format!(
                "{} · {}",
                tool_label(locale, "tools-sharing-result-transfers"),
                if s.paused {
                    tool_label(locale, "tools-sharing-result-paused")
                } else {
                    tool_label(locale, "tools-sharing-result-allowed")
                }
            ),
        ],
        SharingReply::Candidate(c) => vec![
            candidate(c),
            tool_label(locale, "tools-sharing-result-compare-fingerprint").into(),
        ],
        SharingReply::Nearby(c) => c.iter().map(candidate).collect(),
        SharingReply::Peer(p) => vec![approved(p)],
        SharingReply::Peers(p) => p.iter().map(approved).collect(),
        SharingReply::Grants(g) => g
            .iter()
            .map(|g| format!("{} · {}", g.fingerprint, offer(&g.offer, locale)))
            .collect(),
        SharingReply::Grant(g) => vec![format!("{} · {}", g.fingerprint, offer(&g.offer, locale))],
        SharingReply::Offers { files, .. } => files.iter().map(|o| offer(o, locale)).collect(),
        SharingReply::Transfers(t) => t.iter().map(|t| transfer(t, locale)).collect(),
        SharingReply::Transfer(t) => vec![transfer(t, locale)],
        SharingReply::Revoked { id } => vec![format!(
            "{} · {}",
            tool_label(locale, "tools-sharing-result-grant-revoked"),
            id
        )],
        SharingReply::Unpaired { fingerprint } => vec![format!(
            "{} · {}",
            tool_label(locale, "tools-sharing-result-device-removed"),
            fingerprint
        )],
        SharingReply::Retired { id, partial } => {
            let mut rows = vec![format!(
                "{} · {}",
                tool_label(locale, "tools-sharing-result-record-retired"),
                id
            )];
            if let Some(p) = partial {
                rows.push(format!(
                    "{} · {}",
                    tool_label(locale, "tools-sharing-result-retained-partial"),
                    p.display()
                ))
            }
            rows
        }
    };
    if rows.is_empty() {
        rows.push(tool_label(locale, "tools-sharing-result-no-results").into())
    }
    Some(rows)
}
pub fn actions(
    reply: &Reply,
    _tool: Tool,
    _values: &[String],
    locale: crate::Locale,
) -> Vec<FormAction> {
    let Reply::Sharing(r) = reply else {
        return vec![];
    };
    let mut out = Vec::new();
    let mut add = |op: &str, name: String, fields: &[(&str, &str)]| {
        out.push(domain_action(Group::Sharing, op, name, fields));
    };
    let pair = tool_label(locale, "tools-sharing-result-compare-and-approve");
    let recv = tool_label(locale, "tools-sharing-result-receive");
    let grant = tool_label(locale, "tools-sharing-result-authorize-file");
    let revoke = tool_label(locale, "tools-sharing-result-revoke");
    match r {
        SharingReply::Folder(f) => {
            let op = if f.approved {
                "revoke-folder"
            } else {
                "grant-folder"
            };
            let key = if f.approved {
                "tools-sharing-op-revoke-folder"
            } else {
                "tools-sharing-op-grant-folder"
            };
            add(
                op,
                tool_label(locale, key).into(),
                &[("review", &f.id.to_string())],
            );
        }
        SharingReply::Candidate(c) => add(
            "pair",
            format!("{pair} {}", c.address),
            &[
                ("fingerprint", &c.fingerprint),
                ("address", &c.address.to_string()),
            ],
        ),
        SharingReply::Nearby(cs) => {
            for c in cs {
                add(
                    "pair",
                    format!("{pair} {}", c.address),
                    &[
                        ("fingerprint", &c.fingerprint),
                        ("address", &c.address.to_string()),
                    ],
                )
            }
        }
        SharingReply::Peer(p) => {
            add(
                "grant",
                format!("{grant} · {}", p.label),
                &[("fingerprint", &p.fingerprint)],
            );
            if p.address.is_some() {
                add(
                    "offers",
                    tool_label(locale, "tools-sharing-result-list-offered-files").into(),
                    &[("fingerprint", &p.fingerprint)],
                )
            }
        }
        SharingReply::Peers(ps) => {
            for p in ps {
                add(
                    "grant",
                    format!("{grant} · {}", p.label),
                    &[("fingerprint", &p.fingerprint)],
                );
                if p.address.is_some() {
                    add(
                        "offers",
                        format!(
                            "{} · {}",
                            tool_label(locale, "tools-sharing-result-offers"),
                            p.label
                        ),
                        &[("fingerprint", &p.fingerprint)],
                    )
                }
                add(
                    "unpair",
                    format!(
                        "{} · {}",
                        tool_label(locale, "tools-sharing-result-remove-device"),
                        p.label
                    ),
                    &[("fingerprint", &p.fingerprint)],
                )
            }
        }
        SharingReply::Offers { fingerprint, files } => {
            for o in files {
                add(
                    "receive",
                    format!("{recv} {}", o.name),
                    &[("fingerprint", fingerprint), ("grant", &o.id.to_string())],
                )
            }
        }
        SharingReply::Grants(gs) => {
            let mut groups = std::collections::BTreeSet::new();
            for g in gs {
                add(
                    "revoke",
                    format!("{revoke} {}", g.offer.name),
                    &[("id", &g.offer.id.to_string())],
                );
                if let Some(id) = g.folder
                    && groups.insert(id)
                {
                    add(
                        "revoke-folder",
                        format!(
                            "{} {id}",
                            tool_label(locale, "tools-sharing-op-revoke-folder")
                        ),
                        &[("review", &id.to_string())],
                    );
                }
            }
        }
        SharingReply::Grant(g) => add(
            "revoke",
            format!("{revoke} {}", g.offer.name),
            &[("id", &g.offer.id.to_string())],
        ),
        SharingReply::Transfer(t) => transfer_actions(t, locale, &mut add),
        SharingReply::Transfers(ts) => {
            for t in ts {
                transfer_actions(t, locale, &mut add)
            }
        }
        _ => (),
    }
    out
}
fn transfer_actions(
    t: &ShareTransfer,
    locale: crate::Locale,
    add: &mut impl FnMut(&str, String, &[(&str, &str)]),
) {
    let id = t.id.to_string();
    match t.state {
        TransferState::Pending | TransferState::Receiving => add(
            "pause",
            format!("{} {id}", tool_label(locale, "tools-sharing-result-pause")),
            &[("id", &id)],
        ),
        TransferState::Paused | TransferState::Interrupted | TransferState::Failed => {
            if t.error.as_deref() == Some("sharing_destination_exists") {
                add(
                    "save-as",
                    tool_label(locale, "tools-sharing-op-save-as").into(),
                    &[("id", &id)],
                );
            }
            add(
                "resume",
                format!("{} {id}", tool_label(locale, "tools-sharing-result-resume")),
                &[("id", &id)],
            );
            add(
                "retire",
                format!(
                    "{} {id}",
                    tool_label(locale, "tools-sharing-result-retire-record")
                ),
                &[("id", &id)],
            );
        }
        TransferState::Completed => add(
            "retire",
            format!(
                "{} {id}",
                tool_label(locale, "tools-sharing-result-retire-record")
            ),
            &[("id", &id)],
        ),
    }
}

pub(crate) fn problem_key(code: &str) -> &'static str {
    match code {
        "sharing_folder_review" => "tools-sharing-error-folder-review",
        "sharing_folder_empty" => "tools-sharing-error-folder-empty",
        "sharing_denied" => "tools-sharing-error-denied",
        "sharing_limit" => "tools-sharing-error-limit",
        "sharing_invalid" => "tools-sharing-error-invalid",
        "sharing_paused" => "tools-sharing-error-paused",
        "sharing_changed" => "tools-sharing-error-changed",
        "sharing_storage" => "tools-sharing-error-storage",
        "sharing_unreachable" => "tools-sharing-error-unreachable",
        "sharing_publication_unavailable" => "tools-sharing-error-publication-unavailable",
        "sharing_destination_exists" => "tools-sharing-error-destination-exists",
        "sharing_job_missing" => "tools-sharing-error-job-missing",
        "sharing_job_busy" => "tools-sharing-error-job-busy",
        "sharing_schema" => "tools-sharing-error-schema",
        "sharing_listening" => "tools-sharing-error-listening",
        "original_link_unavailable" => "tools-sharing-error-original-link-unavailable",
        _ => "tools-sharing-error-invalid",
    }
}
