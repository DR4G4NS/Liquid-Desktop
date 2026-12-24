use crate::{
    tool_actions::{FormAction, domain_action},
    tool_label,
};
use liquid_protocol::{
    Reply,
    tool_forms::{Group, Tool},
    uploads::{Backend, UploadJob, UploadReply as R, UploadState},
};
pub(super) fn problem_key(code: &str) -> Option<&'static str> {
    Some(match code {
        "upload_ambiguous" => "tools-uploads-recovery-ambiguous",
        "upload_authorization" => "tools-uploads-recovery-auth",
        "upload_busy" | "upload_paused" => "tools-uploads-recovery-busy",
        "upload_changed" => "tools-uploads-recovery-changed",
        "upload_cleanup_review" => "tools-uploads-recovery-cleanup",
        "upload_conflict" | "upload_in_use" => "tools-uploads-recovery-conflict",
        "upload_invalid" => "tools-uploads-recovery-config",
        "upload_limit" => "tools-uploads-recovery-limit",
        "upload_links_unavailable" => "tools-uploads-recovery-links",
        "upload_link_expired" => "tools-uploads-recovery-expiry",
        "upload_local" => "tools-uploads-recovery-local",
        "upload_missing" => "tools-uploads-recovery-missing",
        "upload_network" | "upload_remote" | "upload_worker" => "tools-uploads-recovery-network",
        "upload_quota" => "tools-uploads-recovery-quota",
        "upload_record" | "upload_storage" => "tools-uploads-recovery-storage",
        "upload_redirect" => "tools-uploads-recovery-redirect",
        _ => return None,
    })
}
fn state(s: UploadState) -> &'static str {
    match s {
        UploadState::Queued => "queued",
        UploadState::Running => "running",
        UploadState::Paused => "paused",
        UploadState::Interrupted => "interrupted",
        UploadState::Failed => "failed",
        UploadState::AbortPending => "abort-pending",
        UploadState::Cancelled => "cancelled",
        UploadState::Complete => "complete",
    }
}
fn job(j: &UploadJob, locale: crate::Locale) -> String {
    format!(
        "{} · {} · {} · {}/{} B",
        j.id,
        j.key,
        tool_label(locale, &format!("tools-uploads-{}", state(j.state))),
        if j.state == UploadState::Complete {
            j.bytes
        } else {
            j.checkpoint_bytes
        },
        j.bytes
    )
}
pub fn rows(reply: &Reply, locale: crate::Locale) -> Option<Vec<String>> {
    let Reply::Upload(r) = reply else { return None };
    let l = |k: &str| tool_label(locale, k).to_owned();
    let dest = |d: &liquid_protocol::uploads::Destination| {
        format!(
            "{} · {} · {} · {}",
            d.id,
            d.label,
            match d.backend {
                Backend::S3 => "S3",
                Backend::Webdav => "WebDAV",
            },
            d.base
        )
    };
    let link = |l: &liquid_protocol::uploads::ShareLink| {
        format!(
            "{} · {} · {} · {} {}",
            l.id,
            l.upload,
            tool_label(locale, &format!("tools-uploads-{}", l.state)),
            tool_label(locale, "tools-uploads-expiry"),
            l.expires_unix
        )
    };
    let mut v = match r {
        R::Destinations(items) => items.iter().map(dest).collect(),
        R::Jobs(items) => items.iter().map(|j| job(j, locale)).collect(),
        R::Job(j) => {
            let mut lines = vec![
                job(j, locale),
                format!(
                    "{} · {}",
                    l("tools-uploads-field-source"),
                    j.source.display()
                ),
                l("tools-uploads-original-kept"),
            ];
            if let Some(d) = &j.remote_sha256 {
                lines.push(format!("{} · {}", l("tools-uploads-verified"), d))
            }
            if let Some(e) = &j.error {
                let hint = problem_key(&e.code)
                    .or_else(|| crate::domains::recovery_key(&e.code))
                    .map(|key| tool_label(locale, key))
                    .unwrap_or("");
                lines.push(format!(
                    "{} · {} · {} · {}",
                    e.code, hint, e.message, e.action
                ))
            }
            lines
        }
        R::Destination(d) => vec![dest(d)],
        R::Removed { id } => vec![id.to_string()],
        R::Links(items) => items.iter().map(link).collect(),
        R::Link(item) => vec![link(item)],
        R::Revealed { link: item, url } => vec![
            link(item),
            format!("{} · {}", l("tools-uploads-copy-url"), url.expose()),
        ],
    };
    if v.is_empty() {
        v.push(l("tools-uploads-no-items"))
    }
    Some(v)
}
pub fn actions(
    reply: &Reply,
    _tool: Tool,
    _values: &[String],
    locale: crate::Locale,
) -> Vec<FormAction> {
    let Reply::Upload(r) = reply else {
        return vec![];
    };
    let a = |op: &str, field: &str, id: liquid_protocol::Uuid| {
        domain_action(
            Group::Uploads,
            op,
            format!(
                "{} · {}",
                tool_label(locale, &format!("tools-uploads-op-{op}")),
                id
            ),
            &[(field, &id.to_string())],
        )
    };
    match r {
        R::Destinations(items) => items
            .iter()
            .map(|d| a("start", "destination", d.id))
            .collect(),
        R::Destination(d) => vec![
            a("start", "destination", d.id),
            a("remove-destination", "id", d.id),
        ],
        R::Jobs(items) => items.iter().map(|j| a("status", "id", j.id)).collect(),
        R::Job(j) => {
            let ops: &[&str] = match j.state {
                UploadState::Queued | UploadState::Running => &["status", "pause"],
                UploadState::Complete if j.can_publish_link => &["publish-link", "retire"],
                UploadState::Complete => &["retire"],
                UploadState::Cancelled => &["retire"],
                UploadState::AbortPending
                    if j.error
                        .as_ref()
                        .is_some_and(|e| e.code == "upload_ambiguous") =>
                {
                    &["confirm-remote", "abort", "status"]
                }
                UploadState::AbortPending => &["abort", "status"],
                _ if j
                    .error
                    .as_ref()
                    .is_some_and(|e| e.code == "upload_ambiguous") =>
                {
                    &["resume", "confirm-remote", "abort"]
                }
                _ => &["resume", "abort"],
            };
            ops.iter().map(|op| a(op, "id", j.id)).collect()
        }
        R::Links(items) => items
            .iter()
            .filter(|l| l.state != "revoked")
            .flat_map(|l| {
                let mut actions = vec![a("revoke-link", "id", l.id)];
                if l.state == "active" {
                    actions.insert(0, a("reveal-link", "id", l.id));
                }
                actions
            })
            .collect(),
        R::Link(l) | R::Revealed { link: l, .. } if l.state == "active" => {
            vec![a("reveal-link", "id", l.id), a("revoke-link", "id", l.id)]
        }
        _ => vec![],
    }
}
