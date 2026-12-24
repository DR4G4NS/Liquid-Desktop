//! Presentation of feature-specific operations shared by native clients.
use crate::tool_actions::FormAction;
use liquid_protocol::{
    Reply,
    tool_forms::{Group, Tool},
};
mod automation;
mod files;
mod sharing;
mod torrents;
mod uploads;
mod workflows;

use liquid_protocol::transfer_history::{Phase, RecentTransfer};

pub fn recent_title(row: &RecentTransfer, locale: impl Into<crate::Locale>) -> String {
    let name = row.name().map(crate::display_value).unwrap_or_default();
    if !name.trim().is_empty() {
        return name;
    }
    let group = crate::tool_label(locale, row.group().label_key());
    format!("{group} · {:.8}", row.id().to_string())
}

pub fn recent_parts(
    row: &RecentTransfer,
    locale: impl Into<crate::Locale>,
) -> (String, Option<String>) {
    let locale = locale.into();
    let phase = match row.phase {
        Phase::File(s) => crate::text(locale, files::state(s)),
        Phase::Torrent(s) => torrents::state(s, locale),
    };
    let size = (row.bytes() > 0 || row.total().is_some() || row.complete()).then(|| {
        let mut size = crate::compact_bytes(locale, row.bytes());
        if let Some(total) = row.total().filter(|_| !row.complete()) {
            size.push_str(" / ");
            size.push_str(&crate::compact_bytes(locale, total));
        }
        size
    });
    (phase, size)
}

pub fn recent_caption(row: &RecentTransfer, locale: impl Into<crate::Locale>) -> String {
    let (phase, size) = recent_parts(row, locale);
    let mut caption = format!("{} · {phase}", row.protocol);
    if let Some(size) = size {
        caption.push_str(" · ");
        caption.push_str(&size);
    }
    caption
}

/// A short localized phase for the transfer being inspected. Never infer
/// completion from a byte count or the availability of a digest.
pub fn transfer_phase(reply: &Reply, locale: impl Into<crate::Locale>) -> Option<String> {
    use liquid_protocol::{file_transfers::FileTransferReply, torrents::TorrentReply};
    let locale = locale.into();
    match reply {
        Reply::Torrent(TorrentReply::Job(job)) => Some(torrents::state(job.summary.state, locale)),
        Reply::FileTransfer(FileTransferReply::Job(job)) => {
            Some(crate::text(locale, files::state(job.state)))
        }
        _ => None,
    }
}

pub(super) fn recovery_key(code: &str) -> Option<&'static str> {
    if code.starts_with("sharing_") || code == "original_link_unavailable" {
        Some(sharing::problem_key(code))
    } else if code.starts_with("torrent_") {
        Some(torrents::problem_key(code))
    } else {
        uploads::problem_key(code).or_else(|| files::problem_key(code))
    }
}

pub(super) fn rows(reply: &Reply, locale: crate::Locale) -> Option<Vec<String>> {
    workflows::rows(reply, locale)
        .or_else(|| automation::rows(reply, locale))
        .or_else(|| torrents::rows(reply, locale))
        .or_else(|| files::rows(reply, locale))
        .or_else(|| uploads::rows(reply, locale))
        .or_else(|| sharing::rows(reply, locale))
}
pub(super) fn actions(
    group: Group,
    reply: &Reply,
    tool: Tool,
    values: &[String],
    locale: crate::Locale,
) -> Vec<FormAction> {
    match group {
        Group::Workflows => workflows::actions(reply, tool, values, locale),
        Group::Automation => automation::actions(reply, tool, values, locale),
        Group::Torrents => torrents::actions(reply, tool, values, locale),
        Group::Files => files::actions(reply, tool, values, locale),
        Group::Uploads => uploads::actions(reply, tool, values, locale),
        Group::Sharing => sharing::actions(reply, tool, values, locale),
        _ => vec![],
    }
}
