use crate::{
    Arg, Locale, display_value,
    tool_actions::{FormAction, domain_action},
};
use liquid_protocol::{
    Reply,
    file_transfers::{FileJob, FileState, FileTransferReply as R},
    tool_forms::{Group, Tool},
};

pub(crate) fn problem_key(code: &str) -> Option<&'static str> {
    Some(match code {
        "file_input" => "tools-files-fix-input",
        "file_host_pin_required" => "tools-files-fix-host-pin-required",
        "file_login_required" => "tools-files-fix-login-required",
        "file_cleartext_credentials" => "tools-files-fix-cleartext-credentials",
        "file_explicit_port" => "tools-files-fix-explicit-port",
        "file_backend_unavailable" => "tools-files-fix-backend-unavailable",
        "file_platform" => "tools-files-fix-platform",
        "file_peer_identity" => "tools-files-fix-peer-identity",
        "file_tls" => "tools-files-fix-tls",
        "file_authentication" => "tools-files-fix-authentication",
        "file_not_found" => "tools-files-fix-not-found",
        "file_resume_unsupported" => "tools-files-fix-resume-unsupported",
        "file_identity_changed" => "tools-files-fix-identity-changed",
        "file_restart_required" => "tools-files-fix-restart-required",
        "file_sha256_mismatch" => "tools-files-fix-sha256-mismatch",
        "file_output_exists" => "tools-files-fix-output-exists",
        "file_publication_ready" => "tools-files-fix-publication-ready",
        "file_limit" => "tools-files-fix-limit",
        "file_storage" => "tools-files-fix-storage",
        "file_profile_version" => "tools-files-fix-profile-version",
        "file_rate_changed" => "tools-files-fix-rate-changed",
        "file_id_conflict" => "tools-files-fix-id-conflict",
        "file_active" => "tools-files-fix-active",
        "file_job_missing" => "tools-files-fix-job-missing",
        "file_paused" => "tools-files-fix-paused",
        "file_transport" => "tools-files-fix-transport",
        _ => return None,
    })
}

pub(super) fn state(s: FileState) -> &'static str {
    match s {
        FileState::Queued => "tools-files-queued",
        FileState::Running => "tools-files-running",
        FileState::Paused => "tools-files-paused",
        FileState::Interrupted => "tools-files-interrupted",
        FileState::Failed => "tools-files-failed",
        FileState::Ready => "tools-files-ready",
        FileState::Completed => "tools-files-completed",
    }
}
fn job(j: &FileJob, l: Locale) -> String {
    crate::format(
        l,
        "tools-files-job",
        &[
            ("id", Arg::Text(&j.id.to_string())),
            ("protocol", Arg::Text(&j.protocol)),
            ("state", Arg::Text(&crate::text(l, state(j.state)))),
            ("bytes", Arg::Text(&j.durable_bytes.to_string())),
        ],
    )
}
pub fn rows(reply: &Reply, locale: crate::Locale) -> Option<Vec<String>> {
    let Reply::FileTransfer(reply) = reply else {
        return None;
    };
    let l = locale;
    let tr = |key| crate::text(l, key);
    Some(match reply {
        R::Capabilities(c) => vec![
            format!(
                "curl {} · {}",
                display_value(&c.version),
                c.protocols.join(", ")
            ),
            tr(if c.verified_publication {
                "tools-files-platform-available"
            } else {
                "tools-files-platform-pending"
            }),
        ],
        R::Jobs(js) if js.is_empty() => vec![tr("tools-files-empty")],
        R::Jobs(js) => js.iter().map(|j| job(j, l)).collect(),
        R::Job(j) => {
            let mut rows = vec![job(j, l), display_value(&j.output.to_string_lossy())];
            if let Some(sha) = &j.sha256 {
                rows.push(format!(
                    "{} · {sha}",
                    tr(if j.reference_verified {
                        "tools-files-verified"
                    } else {
                        "tools-files-calculated"
                    })
                ));
            }
            if let Some(p) = &j.error {
                rows.push(display_value(&p.code));
                if let Some(key) = problem_key(&p.code) {
                    rows.push(tr(key));
                } else {
                    rows.push(display_value(&p.message));
                    rows.push(display_value(&p.action));
                }
            }
            rows
        }
        R::Retired { id, partial } => {
            let mut rows = vec![format!("{} · {id}", tr("tools-files-retired"))];
            if let Some(p) = partial {
                rows.push(format!(
                    "{} · {}",
                    tr("tools-files-partial"),
                    display_value(&p.to_string_lossy())
                ));
            }
            rows
        }
    })
}
pub fn actions(
    reply: &Reply,
    _tool: Tool,
    _values: &[String],
    locale: crate::Locale,
) -> Vec<FormAction> {
    let Reply::FileTransfer(reply) = reply else {
        return vec![];
    };
    let l = locale;
    let link = |op, label, id: &str| domain_action(Group::Files, op, label, &[("id", id)]);
    match reply {
        R::Jobs(items) => items
            .iter()
            .map(|j| link("status", job(j, l), &j.id.to_string()))
            .collect(),
        R::Job(j) => {
            let id = j.id.to_string();
            let mut actions = vec![link("status", crate::text(l, "tools-files-status"), &id)];
            let mut add = |op, key| actions.push(link(op, crate::text(l, key), &id));
            match j.state {
                FileState::Running | FileState::Queued => add("pause", "tools-files-pause"),
                FileState::Ready => add("resume", "tools-files-resume"),
                FileState::Failed | FileState::Paused | FileState::Interrupted => {
                    if (j.durable_bytes == 0 || j.resume_with_reference)
                        && j.error
                            .as_ref()
                            .is_none_or(|e| e.code != "file_sha256_mismatch")
                    {
                        add("resume", "tools-files-resume");
                    }
                    if j.durable_bytes > 0 {
                        add("restart", "tools-files-restart");
                    }
                }
                FileState::Completed => (),
            }
            if !matches!(j.state, FileState::Running | FileState::Queued) {
                add("retire", "tools-files-retire")
            }
            actions
        }
        _ => vec![],
    }
}
