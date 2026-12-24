use crate::{
    display_value,
    tool_actions::{FormAction, domain_action},
};
use liquid_protocol::{
    Reply,
    tool_forms::{Group, Tool},
    torrents::{TorrentReply, TorrentState},
};
pub(super) fn state(s: TorrentState, locale: crate::Locale) -> String {
    let key = match s {
        TorrentState::Resolving => "tools-torrents-resolving",
        TorrentState::Ready => "tools-torrents-ready",
        TorrentState::Checking => "tools-torrents-checking",
        TorrentState::Downloading => "tools-torrents-downloading",
        TorrentState::Seeding => "tools-torrents-seeding",
        TorrentState::Paused => "tools-torrents-paused",
        TorrentState::Failed => "tools-torrents-failed",
        TorrentState::Completed => "tools-torrents-completed",
    };
    crate::text(locale, key)
}
pub fn rows(reply: &Reply, locale: crate::Locale) -> Option<Vec<String>> {
    let Reply::Torrent(value) = reply else {
        return None;
    };
    let text = |key| crate::text(locale, key);
    Some(match value {
        TorrentReply::Capabilities {
            backend,
            version,
            license,
            binding,
            binding_sha256,
        } => vec![
            format!("{backend} {version} · {license}"),
            display_value(binding),
            format!("SHA-256 {binding_sha256}"),
        ],
        TorrentReply::Retired { id } => vec![format!("{} · {id}", text("tools-torrents-retired"))],
        TorrentReply::Jobs(jobs) if jobs.is_empty() => vec![text("tools-torrents-empty")],
        TorrentReply::Jobs(jobs) => jobs
            .iter()
            .map(|j| {
                if j.wanted > 0 {
                    format!(
                        "{} · {} · {} / {} B",
                        j.id,
                        state(j.state, locale),
                        j.received,
                        j.wanted
                    )
                } else {
                    format!("{} · {}", j.id, state(j.state, locale))
                }
            })
            .collect(),
        TorrentReply::Job(j) => {
            let mut r = vec![format!(
                "{} · {}",
                j.summary.id,
                state(j.summary.state, locale)
            )];
            if j.summary.available {
                r.push(text("tools-torrents-available"));
            }
            if let Some(e) = &j.error {
                r.push(format!("{} · {}", display_value(e), text(problem_key(e))));
            }
            if let Some(m) = &j.metadata {
                let flags = match (m.v1.is_some(), m.v2.is_some()) {
                    (true, true) => "v1 + v2",
                    (false, true) => "v2",
                    _ => "v1",
                };
                let mode = text(if m.private {
                    "tools-torrents-private"
                } else {
                    "tools-torrents-public"
                });
                r.push(format!(
                    "{flags} · {mode} · {} {}",
                    m.trackers,
                    text("tools-torrents-trackers")
                ));
                r.push(format!("SHA-256 {}", m.snapshot));
                r.extend(m.files.iter().map(|f| {
                    let path = display_value(&f.path);
                    match j.status.files.iter().find(|(i, _)| *i == f.index) {
                        Some((_, done)) => format!("[{}] {path}  {done} / {} B", f.index, f.bytes),
                        None => format!("[{}] {path}  {} B", f.index, f.bytes),
                    }
                }));
            }
            if j.selection.is_some() {
                r.push(format!(
                    "{} / {} B · {} peers · {} {}",
                    j.summary.received,
                    j.summary.wanted,
                    j.status.peers,
                    j.status.pieces,
                    text("tools-torrents-pieces")
                ));
                if j.status.download_limit_bps > 0 {
                    r.push(format!(
                        "{} · ↓ {} B/s · ↑ {} B/s · ↑ {} B",
                        text("tools-torrents-active-limits"),
                        j.status.download_limit_bps,
                        j.status.upload_limit_bps,
                        j.status.uploaded
                    ));
                }
            }
            r
        }
    })
}
pub fn actions(
    reply: &Reply,
    _tool: Tool,
    _values: &[String],
    locale: crate::Locale,
) -> Vec<FormAction> {
    let action = |op: &str, key: &'static str, v: &[(&str, &str)]| {
        domain_action(Group::Torrents, op, crate::text(locale, key), v)
    };
    match reply {
        Reply::Torrent(TorrentReply::Jobs(jobs)) => jobs
            .iter()
            .map(|j| {
                domain_action(
                    Group::Torrents,
                    "inspect",
                    format!(
                        "{} {}",
                        crate::text(locale, "tools-torrents-op-inspect"),
                        j.id
                    ),
                    &[("id", &j.id.to_string())],
                )
            })
            .collect(),
        Reply::Torrent(TorrentReply::Job(j)) => {
            let id = j.summary.id.to_string();
            let v = [("id", id.as_str())];
            let mut acts = vec![action("inspect", "tools-torrents-refresh", &v)];
            match j.summary.state {
                TorrentState::Ready => {
                    if let Some(m) = &j.metadata {
                        let files = m
                            .files
                            .iter()
                            .map(|f| f.index.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        acts.push(action(
                            "start",
                            "tools-torrents-op-start",
                            &[v[0], ("snapshot", &m.snapshot), ("files", &files)],
                        ));
                    }
                }
                TorrentState::Downloading
                | TorrentState::Seeding
                | TorrentState::Resolving
                | TorrentState::Checking => {
                    acts.push(action("pause", "tools-torrents-op-pause", &v))
                }
                TorrentState::Paused | TorrentState::Failed => {
                    acts.push(action("resume", "tools-torrents-op-resume", &v))
                }
                TorrentState::Completed => (),
            }
            if matches!(
                j.summary.state,
                TorrentState::Completed
                    | TorrentState::Failed
                    | TorrentState::Paused
                    | TorrentState::Ready
            ) {
                if j.selection.is_some() {
                    acts.push(action("recheck", "tools-torrents-op-recheck", &v));
                }
                acts.push(action("retire", "tools-torrents-op-retire", &v));
            }
            acts
        }
        _ => vec![],
    }
}

pub(super) fn problem_key(code: &str) -> &'static str {
    match code {
        "torrent_backend_missing" | "torrent_backend_failed" => "tools-torrents-problem-component",
        "torrent_platform" => "tools-torrents-problem-platform",
        "torrent_budget_changed" => "tools-torrents-problem-budget",
        "torrent_limit" | "torrent_busy" => "tools-torrents-problem-limit",
        "torrent_tracker" => "tools-torrents-problem-tracker",
        "torrent_selection" | "torrent_conflict" => "tools-torrents-problem-identity",
        "torrent_destination" => "tools-torrents-problem-destination",
        "torrent_recheck_failed" => "tools-torrents-problem-recheck",
        "torrent_stage_changed" => "tools-torrents-problem-stage",
        "torrent_storage" => "tools-torrents-problem-storage",
        "torrent_paused" | "torrent_interrupted" => "tools-torrents-problem-paused",
        "torrent_no_progress" => "tools-torrents-problem-progress",
        "torrent_schema" => "tools-torrents-problem-schema",
        _ => "tools-torrents-problem-metadata",
    }
}
