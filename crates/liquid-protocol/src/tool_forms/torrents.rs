use super::*;
use crate::torrents::{Selection, TorrentRequest as T};

const JOB: Input = Input::new("id", InputKind::Text, true, "", "tools-torrents-field-id");
const SOURCE: Input = Input::new(
    "source",
    InputKind::File,
    false,
    "",
    "tools-torrents-field-source",
);
const MAGNET: Input = Input::new(
    "magnet",
    InputKind::Secret,
    false,
    "",
    "tools-torrents-field-magnet",
);
const REQUEST_ID: Input = Input::new(
    "request-id",
    InputKind::Text,
    false,
    "",
    "tools-torrents-field-request-id",
);
const SNAPSHOT: Input = Input::new(
    "snapshot",
    InputKind::Text,
    true,
    "",
    "tools-torrents-field-snapshot",
);
const FILES: Input = Input::new(
    "files",
    InputKind::Text,
    true,
    "",
    "tools-torrents-field-files",
);
const DEST: Input = Input::new(
    "output",
    InputKind::Directory,
    true,
    "",
    "tools-torrents-field-output",
);
const PEERS: Input = Input::new(
    "peers",
    InputKind::Text,
    false,
    "",
    "tools-torrents-field-peers",
);
const COUNT: Input = Input::new(
    "max-peers",
    InputKind::Number,
    true,
    "8",
    "tools-torrents-field-peercount",
);
const DOWN: Input = Input::new(
    "download-bps",
    InputKind::Number,
    true,
    "4194304",
    "tools-torrents-field-down",
);
const UP: Input = Input::new(
    "upload-bps",
    InputKind::Number,
    true,
    "65536",
    "tools-torrents-field-up",
);
const SECS: Input = Input::new(
    "seed-seconds",
    InputKind::Number,
    true,
    "0",
    "tools-torrents-field-seconds",
);
const RATIO: Input = Input::new(
    "seed-ratio-percent",
    InputKind::Number,
    true,
    "100",
    "tools-torrents-field-ratio",
);
pub const TOOLS: &[Tool] = &[
    tool!(
        Torrents,
        "capabilities",
        "tools-torrents-op-capabilities",
        false,
        &[]
    ),
    tool!(
        Torrents,
        "prepare",
        "tools-torrents-op-prepare",
        true,
        &[SOURCE, MAGNET, REQUEST_ID]
    ),
    tool!(Torrents, "list", "tools-torrents-op-list", false, &[]),
    tool!(
        Torrents,
        "inspect",
        "tools-torrents-op-inspect",
        false,
        &[JOB]
    ),
    tool!(
        Torrents,
        "start",
        "tools-torrents-op-start",
        true,
        &[
            JOB, SNAPSHOT, FILES, DEST, PEERS, COUNT, DOWN, UP, SECS, RATIO
        ]
    ),
    tool!(Torrents, "pause", "tools-torrents-op-pause", true, &[JOB]),
    tool!(Torrents, "resume", "tools-torrents-op-resume", true, &[JOB]),
    tool!(
        Torrents,
        "recheck",
        "tools-torrents-op-recheck",
        true,
        &[JOB]
    ),
    tool!(Torrents, "retire", "tools-torrents-op-retire", true, &[JOB]),
];
pub fn command(id: &'static str, v: &FormValues<'_>) -> Result<Command, FormError> {
    let req = match id {
        "capabilities" => T::Capabilities,
        "list" => T::List,
        "prepare" => T::Prepare {
            request_id: if v.get("request-id").is_empty() {
                Uuid::new_v4()
            } else {
                v.checked_uuid("request-id")?
            },
            source: match (v.get("source"), v.get("magnet")) {
                ("", m) if m.starts_with("magnet:?") => m.to_owned(),
                (p, "") if !p.is_empty() => {
                    v.checked_path("source")?.to_string_lossy().into_owned()
                }
                _ => return Err(FormError::TorrentSource),
            },
        },
        "inspect" => T::Inspect {
            id: v.checked_uuid("id")?,
        },
        "start" => {
            let files = v
                .get("files")
                .split(',')
                .map(|s| s.trim().parse::<u32>().map_err(|_| FormError::FileIndex))
                .collect::<Result<Vec<_>, _>>()?;
            let peers = v
                .get("peers")
                .split(',')
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().parse().map_err(|_| FormError::Peer))
                .collect::<Result<Vec<_>, _>>()?;
            T::Start {
                id: v.checked_uuid("id")?,
                selection: Selection {
                    snapshot: v.get("snapshot").to_owned(),
                    files,
                    output: v.checked_path("output")?,
                    peers,
                    max_peers: v.checked_number("max-peers")?,
                    download_bps: v.checked_number("download-bps")?,
                    upload_bps: v.checked_number("upload-bps")?,
                    seed_seconds: v.checked_number("seed-seconds")?,
                    seed_ratio_percent: v.checked_number("seed-ratio-percent")?,
                },
            }
        }
        "pause" => T::Pause {
            id: v.checked_uuid("id")?,
        },
        "resume" => T::Resume {
            id: v.checked_uuid("id")?,
        },
        "recheck" => T::Recheck {
            id: v.checked_uuid("id")?,
        },
        "retire" => T::Retire {
            id: v.checked_uuid("id")?,
        },
        _ => return Err(FormError::UnknownTorrent),
    };
    Ok(Command::Torrent(req))
}
