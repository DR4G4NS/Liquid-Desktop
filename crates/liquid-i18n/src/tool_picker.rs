//! Build a draft from reviewed metadata. Row positions never become torrent file IDs.
use crate::display_value;
use liquid_protocol::{
    Reply,
    media_stream::MediaReply,
    tool_forms::{Group, Tool, public_candidate},
    torrents::{TorrentReply, TorrentState},
};

pub struct ToolPicker {
    pub tool: Tool,
    pub items: Vec<(String, String)>,
    pub field: &'static str,
    values: Vec<String>,
}

impl ToolPicker {
    pub fn from_reply(reply: &Reply, origin: Tool, context: &[String]) -> Option<Self> {
        match reply {
            Reply::Discovery(r) if !r.urls.is_empty() => Some(Self {
                tool: Tool::Metalink,
                field: "text",
                items: r
                    .urls
                    .iter()
                    .map(|v| (v.clone(), display_value(&public_candidate(v))))
                    .collect(),
                values: Tool::Metalink.values(&[]),
            }),
            Reply::Media(MediaReply::Manifest(m)) if !m.tracks.is_empty() => {
                let source = |id| {
                    origin
                        .fields()
                        .iter()
                        .position(|f| f.id == id)
                        .and_then(|i| context.get(i))
                        .map_or("", String::as_str)
                };
                Some(Self {
                    tool: Tool::Start,
                    field: "tracks",
                    items: m
                        .tracks
                        .iter()
                        .map(|t| (t.id.clone(), display_value(&t.id)))
                        .collect(),
                    values: Tool::Start
                        .values(&[("url", source("url")), ("account", source("account"))]),
                })
            }
            Reply::Torrent(TorrentReply::Job(job))
                if job.summary.state == TorrentState::Ready && job.selection.is_none() =>
            {
                let metadata = job.metadata.as_ref().filter(|m| !m.files.is_empty())?;
                let tool = *Tool::all(Group::Torrents)
                    .iter()
                    .find(|tool| tool.id() == "start")?;
                Some(Self {
                    tool,
                    field: "files",
                    items: metadata
                        .files
                        .iter()
                        .map(|f| {
                            (
                                f.index.to_string(),
                                format!("{} · {} · {} B", f.index, display_value(&f.path), f.bytes),
                            )
                        })
                        .collect(),
                    values: tool.values(&[
                        ("id", &job.summary.id.to_string()),
                        ("snapshot", &metadata.snapshot),
                    ]),
                })
            }
            _ => None,
        }
    }
    pub fn draft(&self, selected: impl IntoIterator<Item = usize>) -> Option<Vec<String>> {
        let values = selected
            .into_iter()
            .map(|i| self.items.get(i).map(|(v, _)| v.as_str()))
            .collect::<Option<Vec<_>>>()?;
        if values.is_empty() {
            return None;
        }
        let index = self.tool.fields().iter().position(|f| f.id == self.field)?;
        let mut draft = self.values.clone();
        draft[index] = values.join(if self.field == "text" { "\n" } else { "," });
        Some(draft)
    }
}

/// Resolve opaque local identifiers without leaving an operation's draft.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormReference {
    Account,
    Destination,
    Peer,
    Hook,
}

pub struct ReferenceEntry {
    pub value: String,
    pub label: String,
}

impl FormReference {
    pub fn at(tool: Tool, index: usize) -> Option<Self> {
        let Tool::Domain(op) = tool else { return None };
        match (op.group, tool.fields().get(index)?.id) {
            (Group::Files | Group::Uploads | Group::Automation, "account") => Some(Self::Account),
            (Group::Workflows | Group::Uploads, "destination") => Some(Self::Destination),
            (Group::Sharing, "fingerprint") if op.id != "pair" => Some(Self::Peer),
            (Group::Workflows, "webhook") => Some(Self::Hook),
            _ => None,
        }
    }
    pub fn command(self) -> liquid_protocol::Command {
        use liquid_protocol::{
            Command, automation::AutomationRequest, providers::ProviderRequest,
            sharing::SharingRequest, uploads::UploadRequest,
        };
        match self {
            Self::Account => Command::Provider(ProviderRequest::Accounts),
            Self::Destination => Command::Upload(UploadRequest::Destinations),
            Self::Peer => Command::Sharing(SharingRequest::Peers),
            Self::Hook => Command::Automation(AutomationRequest::Hooks),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Account => "tools-choose-account",
            Self::Destination => "tools-choose-destination",
            Self::Peer => "tools-choose-device",
            Self::Hook => "tools-choose-hook",
        }
    }
    pub fn entries(self, reply: &Reply) -> Option<Vec<ReferenceEntry>> {
        use liquid_protocol::{
            automation::AutomationReply, providers::ProviderReply, sharing::SharingReply,
            uploads::UploadReply,
        };
        let row = |id: String, name: &str, scope: &str| ReferenceEntry {
            label: format!(
                "{} · {} · {}",
                display_value(name),
                display_value(scope),
                display_value(&id)
            ),
            value: id,
        };
        Some(match (self, reply) {
            (Self::Account, Reply::Provider(ProviderReply::Accounts { accounts })) => accounts
                .iter()
                .map(|a| row(a.id.to_string(), &a.label, &a.origin))
                .collect(),
            (Self::Destination, Reply::Upload(UploadReply::Destinations(ds))) => ds
                .iter()
                .map(|d| row(d.id.to_string(), &d.label, &d.base))
                .collect(),
            (Self::Peer, Reply::Sharing(SharingReply::Peers(ps))) => ps
                .iter()
                .map(|p| ReferenceEntry {
                    label: format!(
                        "{} · {}",
                        display_value(&p.label),
                        display_value(&p.fingerprint)
                    ),
                    value: p.fingerprint.clone(),
                })
                .collect(),
            (Self::Hook, Reply::Automation(AutomationReply::Hooks(hs))) => hs
                .iter()
                .map(|h| row(h.id.to_string(), &h.name, &h.origin))
                .collect(),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{
        Uuid,
        torrents::{Metadata, Progress, TorrentFile, TorrentJob, TorrentSummary},
    };

    #[test]
    fn torrent_file_selection_binds_actual_file_ids_to_the_reviewed_snapshot() {
        let id = Uuid::new_v4();
        let reply = Reply::Torrent(TorrentReply::Job(Box::new(TorrentJob {
            summary: TorrentSummary {
                name: None,
                id,
                state: TorrentState::Ready,
                available: true,
                received: 0,
                wanted: 0,
            },
            metadata: Some(Metadata {
                snapshot: "fixture-digest".into(),
                v1: None,
                v2: None,
                private: true,
                trackers: 1,
                files: vec![
                    TorrentFile {
                        index: 4,
                        path: "visible.txt".into(),
                        bytes: 1,
                    },
                    TorrentFile {
                        index: 8,
                        path: "other.txt".into(),
                        bytes: 2,
                    },
                ],
            }),
            selection: None,
            status: Progress::default(),
            error: None,
        })));
        let origin = Tool::all(Group::Torrents)[0];
        let picker = ToolPicker::from_reply(&reply, origin, &[]).unwrap();
        assert!(picker.draft([]).is_none());
        assert!(picker.draft([10]).is_none());
        let draft = picker.draft([1]).unwrap();
        let get = |field| {
            &draft[picker
                .tool
                .fields()
                .iter()
                .position(|f| f.id == field)
                .unwrap()]
        };
        assert_eq!(get("files"), "8");
        assert_eq!(get("snapshot"), "fixture-digest");
        assert_eq!(get("id"), &id.to_string());
    }

    #[test]
    fn account_picker_selects_typed_ids_and_public_identity() {
        let origin = Tool::all(Group::Uploads)
            .iter()
            .find(|tool| tool.id() == "add-destination")
            .unwrap();
        let account = origin
            .fields()
            .iter()
            .position(|f| f.id == "account")
            .unwrap();
        let reference = FormReference::at(*origin, account).unwrap();
        assert!(matches!(
            reference.command(),
            liquid_protocol::Command::Provider(
                liquid_protocol::providers::ProviderRequest::Accounts
            )
        ));
        let id = Uuid::new_v4();
        let reply = Reply::Provider(liquid_protocol::providers::ProviderReply::Accounts {
            accounts: vec![liquid_protocol::providers::ProviderAccount {
                id,
                label: "Example".into(),
                origin: "https://storage.example".into(),
            }],
        });
        let entries = reference.entries(&reply).unwrap();
        assert_eq!(entries[0].value, id.to_string());
        assert!(entries[0].label.contains("storage.example"));
    }
}
