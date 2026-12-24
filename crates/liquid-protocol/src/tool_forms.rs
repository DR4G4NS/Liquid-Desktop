//! Forms shared by GPUI, the TUI and the noninteractive CLI.
use crate::media_stream::MediaRequest as M;
use crate::providers::{ProviderFamily, ProviderRequest as P, ProviderSource, SecretToken};
use crate::{Command, Reply, Uuid};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Providers,
    Discovery,
    Media,
    Workflows,
    Automation,
    Torrents,
    Files,
    Uploads,
    Sharing,
}
impl Group {
    pub const ALL: [Self; 9] = [
        Self::Providers,
        Self::Discovery,
        Self::Media,
        Self::Workflows,
        Self::Automation,
        Self::Torrents,
        Self::Files,
        Self::Uploads,
        Self::Sharing,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Providers => "providers",
            Self::Discovery => "discover",
            Self::Media => "media",
            Self::Workflows => "workflows",
            Self::Automation => "automation",
            Self::Torrents => "torrents",
            Self::Files => "files",
            Self::Uploads => "uploads",
            Self::Sharing => "sharing",
        }
    }
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Providers => "tools-group-providers",
            Self::Discovery => "tools-group-discovery",
            Self::Media => "tools-group-media",
            Self::Workflows => "tools-group-workflows",
            Self::Automation => "tools-group-automation",
            Self::Torrents => "tools-group-torrents",
            Self::Files => "tools-group-files",
            Self::Uploads => "tools-group-uploads",
            Self::Sharing => "tools-group-sharing",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    Multiline,
    Text,
    Secret,
    File,
    Directory,
    Number,
    Choice,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    pub id: &'static str,
    pub kind: InputKind,
    pub required: bool,
    pub default: &'static str,
    label_key: &'static str,
    pub choices: &'static [&'static str],
}
impl Input {
    pub const fn new(
        id: &'static str,
        kind: InputKind,
        required: bool,
        default: &'static str,
        label_key: &'static str,
    ) -> Self {
        Self {
            id,
            kind,
            required,
            default,
            label_key,
            choices: &[],
        }
    }
    pub const fn with_choices(mut self, choices: &'static [&'static str]) -> Self {
        self.choices = choices;
        self
    }
    pub fn label_key(&self) -> &'static str {
        self.label_key
    }
}
macro_rules! fields {
    ($( $name:ident: $id:literal, $kind:ident, $req:literal, $default:literal, $key:literal; )*) => {
        $( const $name: Input = Input {
            id: $id,
            kind: InputKind::$kind,
            required: $req,
            default: $default,
            label_key: $key,
            choices: &[],
        }; )*
    };
}
fields! {
    PACKAGE: "package", File, true, "", "tools-field-package";
    TRUST: "trusted-key", Text, true, "", "tools-field-trust";
    REVIEW: "review-sha256", Text, true, "", "tools-field-review";
    PLUGIN: "plugin-id", Text, true, "", "tools-field-plugin";
    FILTER: "path-contains", Text, false, "", "tools-field-filter";
    DEPTH: "depth", Number, true, "1", "tools-field-depth";
    CONTENT: "text", Multiline, true, "", "tools-field-content";
    DIRECTORY: "directory", Directory, true, "", "tools-field-directory";
    NAME: "name", Text, true, "Import", "tools-field-name";
    URL: "url", Text, true, "", "tools-field-url";
    REV: "revision", Number, true, "", "tools-field-rev";
    ID: "id", Text, true, "", "tools-field-id";
    LABEL: "label", Text, true, "", "tools-field-label";
    ORIGIN: "origin", Text, true, "", "tools-field-origin";
    PASSPHRASE: "passphrase", Secret, true, "", "tools-field-passphrase";
    TOKEN: "token", Secret, true, "", "tools-field-token";
    ACCOUNT: "account", Text, false, "", "tools-field-account";
    ACCOUNT_ID: "account", Text, true, "", "tools-field-account-id";

    RESOURCE_ID: "resource-id", Text, true, "", "tools-field-resource-id";
    HASH: "sha256", Text, true, "", "tools-field-hash";
    OPT_HASH: "sha256", Text, false, "", "tools-field-opt-hash";
    OUTPUT: "output", File, true, "", "tools-field-output";
    FORMAT: "format", Text, false, "", "tools-field-format";
    TRACKS: "tracks", Text, false, "", "tools-field-tracks";
    SECONDS: "max-seconds", Number, true, "3600", "tools-field-seconds";
    BYTES: "max-bytes", Number, true, "268435456", "tools-field-bytes";
    REQUEST: "request-id", Text, false, "", "tools-field-request";
    OFFSET: "offset", Number, true, "0", "tools-field-offset";
    LENGTH: "length", Number, true, "65536", "tools-field-length";
}
const FAMILY: Input = Input::new(
    "family",
    InputKind::Choice,
    true,
    "direct",
    "tools-field-family",
)
.with_choices(&["direct", "collection", "session", "media"]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DomainOperation {
    pub group: Group,
    pub id: &'static str,
    pub label: &'static str,
    pub confirm: bool,
    pub fields: &'static [Input],
}

pub struct FormValues<'a> {
    fields: &'static [Input],
    values: &'a [String],
}

impl FormValues<'_> {
    pub fn get(&self, id: &str) -> &str {
        self.fields
            .iter()
            .zip(self.values)
            .find(|(f, _)| f.id == id)
            .map_or("", |(_, v)| v)
    }
    pub fn opt(&self, id: &str) -> Option<String> {
        let value = self.get(id);
        (!value.is_empty()).then(|| value.to_owned())
    }
    fn parsed<T: std::str::FromStr>(&self, id: &str) -> Option<T> {
        self.get(id).parse().ok()
    }
    fn absolute_path(&self, id: &str) -> Option<PathBuf> {
        let path = PathBuf::from(self.get(id));
        path.is_absolute().then_some(path)
    }
    pub fn uuid(&self, id: &str) -> Result<Uuid, String> {
        self.parsed(id)
            .ok_or_else(|| format!("Invalid UUID / UUID inválido: {id}"))
    }
    pub fn number<T: std::str::FromStr>(&self, id: &str) -> Result<T, String> {
        self.parsed(id)
            .ok_or_else(|| format!("Invalid number / Número inválido: {id}"))
    }
    pub fn path(&self, id: &str) -> Result<PathBuf, String> {
        self.absolute_path(id)
            .ok_or_else(|| format!("Use an absolute path / Usa una ruta absoluta: {id}"))
    }

    fn checked_uuid(&self, id: &'static str) -> Result<Uuid, FormError> {
        self.parsed(id).ok_or(FormError::InvalidUuid(id))
    }
    fn checked_number<T: std::str::FromStr>(&self, id: &'static str) -> Result<T, FormError> {
        self.parsed(id).ok_or(FormError::InvalidNumber(id))
    }
    fn checked_path(&self, id: &'static str) -> Result<PathBuf, FormError> {
        self.absolute_path(id).ok_or(FormError::AbsolutePath(id))
    }
}

macro_rules! tool {
    ($group:ident,$id:literal,$label:literal,$confirm:expr,$fields:expr $(,)?) => {
        Tool::Domain(&DomainOperation {
            group: Group::$group,
            id: $id,
            label: $label,
            confirm: $confirm,
            fields: $fields,
        })
    };
}
mod error;
pub use error::FormError;
mod automation;
mod files;
mod sharing;
mod torrents;
mod uploads;
mod workflows;
macro_rules! operations {
    ($( $tool:ident, $id:literal, $confirm:literal, [$($field:ident),*]; )*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Tool { $( $tool, )* Domain(&'static DomainOperation) }

        impl Tool {
            pub fn id(self) -> &'static str {
                match self { Self::Domain(op) => op.id, $( Self::$tool => $id, )* }
            }
            pub fn fields(self) -> &'static [Input] {
                match self { Self::Domain(op) => op.fields, $( Self::$tool => &[$( $field ),*], )* }
            }
            pub fn label_key(self) -> &'static str {
                match self { Self::Domain(op) => op.label, $( Self::$tool => concat!("tools-op-", $id), )* }
            }
            pub fn requires_confirmation(self) -> bool {
                match self { Self::Domain(op) => op.confirm, $( Self::$tool => $confirm, )* }
            }
        }
    };
}
operations! {
    VaultUnlock, "unlock-vault", true, [PASSPHRASE];
    VaultLock, "lock-vault", true, [];
    Plugins, "plugins", false, [];
    ReviewPlugin, "review-plugin", false, [PACKAGE, TRUST];
    InstallPlugin, "install-plugin", true, [PACKAGE, TRUST, REVIEW];
    RollbackPlugin, "rollback-plugin", true, [PLUGIN];
    Catalog, "catalog", false, [];
    Accounts, "accounts", false, [];
    Authorize, "authorize", true, [LABEL, ORIGIN, TOKEN];
    Forget, "forget", true, [ACCOUNT_ID];
    Resolve, "resolve", false, [FAMILY, URL, ACCOUNT];
    Renew, "renew", false, [FAMILY, URL, ACCOUNT, RESOURCE_ID, HASH];
    RenewJob, "renew-job", true, [ID, REV, FAMILY, URL, ACCOUNT, RESOURCE_ID, HASH];
    RetryJob, "retry-job", true, [ID, REV];
    SaveResolved, "save", true, [URL, OUTPUT, OPT_HASH, REQUEST];
    Components, "components", false, [];
    Formats, "formats", false, [URL];
    Inspect, "inspect", false, [URL, ACCOUNT];
    Start, "start", true, [URL, OUTPUT, FORMAT, TRACKS, SECONDS, BYTES, REQUEST, ACCOUNT];
    Status, "status", false, [ID];
    List, "list", false, [];
    Pause, "pause", true, [ID];
    Resume, "resume", true, [ID];
    Retire, "retire", true, [ID];
    Finish, "finish", true, [ID];
    Read, "read", false, [ID, OFFSET, LENGTH];
    Grab, "crawl", false, [URL, DEPTH, FILTER];
    Metalink, "import", true, [CONTENT, DIRECTORY, NAME, REQUEST];
}
impl Tool {
    pub fn all(group: Group) -> &'static [Self] {
        match group {
            Group::Workflows => workflows::TOOLS,
            Group::Automation => automation::TOOLS,
            Group::Torrents => torrents::TOOLS,
            Group::Files => files::TOOLS,
            Group::Uploads => uploads::TOOLS,
            Group::Sharing => sharing::TOOLS,
            Group::Providers => &[
                Self::Catalog,
                Self::Accounts,
                Self::Authorize,
                Self::VaultUnlock,
                Self::VaultLock,
                Self::Forget,
                Self::Resolve,
                Self::Renew,
                Self::RenewJob,
                Self::RetryJob,
                Self::SaveResolved,
                Self::Plugins,
                Self::ReviewPlugin,
                Self::InstallPlugin,
                Self::RollbackPlugin,
            ],
            Group::Discovery => &[Self::Grab, Self::Metalink],
            Group::Media => &[
                Self::Components,
                Self::Formats,
                Self::Inspect,
                Self::Start,
                Self::List,
                Self::Status,
                Self::Pause,
                Self::Resume,
                Self::Read,
                Self::Retire,
                Self::Finish,
            ],
        }
    }
    pub fn values(self, overrides: &[(&str, &str)]) -> Vec<String> {
        self.fields()
            .iter()
            .map(|f| {
                overrides.iter().find(|(id, _)| *id == f.id).map_or_else(
                    || {
                        if f.id == "request-id" {
                            Uuid::new_v4().to_string()
                        } else {
                            f.default.to_owned()
                        }
                    },
                    |(_, v)| (*v).to_owned(),
                )
            })
            .collect()
    }
    /// Populate draft fields only for a selected, published library artifact.
    /// The daemon revalidates identity and permissions when a user submits the form.
    pub fn library_values(self, entry: Option<&crate::library::LibraryEntry>) -> Vec<String> {
        let Some(entry) = entry.filter(|entry| entry.can_open) else {
            return self.values(&[]);
        };
        let job = &entry.job;
        let id = job.id.to_string();
        let path = job.destination.to_str().unwrap_or("");
        let key = job
            .destination
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("");
        let Self::Domain(op) = self else {
            return self.values(&[]);
        };
        match (op.group, op.id) {
            (Group::Uploads, "start") => self.values(&[
                ("source", path),
                ("key", key),
                ("sha256", job.local_sha256.as_deref().unwrap_or("")),
            ]),
            (Group::Sharing, "grant") => self.values(&[("file", path)]),
            (Group::Sharing, "original-link") => self.values(&[("artifact", &id)]),
            (Group::Workflows, "apply") => self.values(&[("artifact", &id)]),
            (Group::Workflows, "preview" | "preview-command" | "preview-extract") => {
                let suffix = job
                    .destination
                    .extension()
                    .and_then(|v| v.to_str())
                    .map(|s| format!(".{s}"))
                    .unwrap_or_default();
                self.values(&[
                    ("sample", &id),
                    (
                        "directory",
                        job.destination
                            .parent()
                            .and_then(|p| p.to_str())
                            .unwrap_or(""),
                    ),
                    ("suffix", &suffix),
                ])
            }
            _ => self.values(&[]),
        }
    }
    /// Legacy diagnostic text used by noninteractive and JSON clients.
    pub fn command(self, values: &[String]) -> Result<Command, String> {
        self.checked_command(values).map_err(|err| err.to_string())
    }

    /// Validate local input without including field values in user-facing diagnostics.
    pub fn checked_command(self, values: &[String]) -> Result<Command, FormError> {
        let fields = self.fields();
        if values.len() != fields.len() {
            return Err(FormError::InvalidForm);
        }
        for (f, v) in fields.iter().zip(values) {
            if (f.required && v.is_empty())
                || (!v.is_empty() && !f.choices.is_empty() && !f.choices.contains(&v.as_str()))
                || v.len()
                    > (if f.kind == InputKind::Multiline {
                        crate::batch::MAX_BATCH_TEXT_BYTES
                    } else {
                        8192
                    })
                || v.chars().any(|c| {
                    c.is_control()
                        && !(f.kind == InputKind::Multiline && matches!(c, '\n' | '\r' | '\t'))
                })
            {
                return Err(FormError::InvalidField(f.id));
            }
        }
        if let Self::Domain(op) = self {
            let values = FormValues { fields, values };
            return match op.group {
                Group::Workflows => workflows::command(op.id, &values),
                Group::Automation => automation::command(op.id, &values),
                Group::Torrents => torrents::command(op.id, &values),
                Group::Files => files::command(op.id, &values),
                Group::Uploads => uploads::command(op.id, &values),
                Group::Sharing => sharing::command(op.id, &values),
                _ => Err(FormError::InvalidRegistration),
            };
        }
        let input = FormValues { fields, values };
        let val = |id: &str| input.get(id);
        let opt = |id: &str| input.opt(id);
        let uuid = |id| input.checked_uuid(id);
        let nonce = || {
            if val("request-id").is_empty() {
                Ok(Uuid::new_v4())
            } else {
                uuid("request-id")
            }
        };
        let unsigned = |id| input.checked_number::<u32>(id);
        let large = |id| input.checked_number::<u64>(id);
        // The CLI has historically used a distinct diagnostic for the built-in tools.
        let path = |id| {
            input
                .checked_path(id)
                .map_err(|_| FormError::NativeAbsolutePath(id))
        };
        let account = || {
            if val("account").is_empty() {
                Ok(None)
            } else {
                uuid("account").map(Some)
            }
        };
        let source = || -> Result<ProviderSource, FormError> {
            Ok(ProviderSource {
                family: match val("family") {
                    "direct" => ProviderFamily::Direct,
                    "collection" => ProviderFamily::Collection,
                    "session" => ProviderFamily::Session,
                    "media" => ProviderFamily::Media,
                    _ => {
                        return Err(FormError::ProviderFamily);
                    }
                },
                url: val("url").into(),
                account: account()?,
            })
        };
        if self == Self::Start && !val("format").is_empty() && !val("account").is_empty() {
            return Err(FormError::NativeAccount);
        }
        Ok(match self {
            Self::Domain(_) => unreachable!("domain forms routed above"),
            Self::Catalog => return Err(FormError::LocalCatalog),
            Self::VaultUnlock => {
                if val("passphrase").len() < 12 {
                    return Err(FormError::ShortPassphrase);
                }
                Command::Provider(P::VaultUnlock {
                    passphrase: SecretToken::new(val("passphrase").into()),
                })
            }
            Self::VaultLock => Command::Provider(P::VaultLock),
            Self::Plugins => Command::Provider(P::Plugins),
            Self::ReviewPlugin => Command::Provider(P::ReviewPlugin {
                package: path("package")?,
                trusted_key: val("trusted-key").into(),
            }),
            Self::InstallPlugin => Command::Provider(P::InstallPlugin {
                package: path("package")?,
                trusted_key: val("trusted-key").into(),
                review_sha256: val("review-sha256").into(),
            }),
            Self::RollbackPlugin => Command::Provider(P::RollbackPlugin {
                id: val("plugin-id").into(),
            }),
            Self::Accounts => Command::Provider(P::Accounts),
            Self::Authorize => Command::Provider(P::Authorize {
                label: val("label").into(),
                origin: val("origin").into(),
                token: SecretToken::new(val("token").into()),
            }),
            Self::Forget => Command::Provider(P::Forget {
                account: uuid("account")?,
            }),
            Self::Resolve => Command::Provider(P::Resolve { source: source()? }),
            Self::Renew => Command::Provider(P::Renew {
                source: source()?,
                resource_id: val("resource-id").into(),
                expected_sha256: val("sha256").into(),
            }),
            Self::RenewJob => Command::Provider(P::RenewJob {
                id: uuid("id")?,
                expected_revision: large("revision")?,
                source: source()?,
                resource_id: val("resource-id").into(),
                expected_sha256: val("sha256").into(),
            }),
            Self::RetryJob => Command::Provider(P::RetryJob {
                id: uuid("id")?,
                expected_revision: large("revision")?,
            }),
            Self::SaveResolved => Command::Add {
                url: val("url").into(),
                destination: path("output")?,
                idempotency_key: nonce()?,
                expected_sha256: opt("sha256"),
                policy: Default::default(),
                start_mode: crate::StartMode::Held,
            },
            Self::Components => Command::Media(M::Components),
            Self::Formats => Command::Media(M::ExtractFormats {
                url: val("url").into(),
            }),
            Self::Inspect => Command::Media(M::Inspect {
                account: account()?,
                url: val("url").into(),
            }),
            Self::List => Command::Media(M::List),
            Self::Status => Command::Media(M::Status { id: uuid("id")? }),
            Self::Start => Command::Media(M::Start {
                account: account()?,
                request_id: nonce()?,
                url: val("url").into(),
                format_id: opt("format"),
                tracks: val("tracks")
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect(),
                output: path("output")?,
                max_seconds: unsigned("max-seconds")?,
                max_bytes: large("max-bytes")?,
            }),
            Self::Pause => Command::Media(M::Pause { id: uuid("id")? }),
            Self::Resume => Command::Media(M::Resume { id: uuid("id")? }),
            Self::Retire => Command::Media(M::Retire { id: uuid("id")? }),
            Self::Finish => Command::Media(M::Finish { id: uuid("id")? }),
            Self::Read => Command::Media(M::Read {
                id: uuid("id")?,
                offset: large("offset")?,
                length: unsigned("length")?,
            }),
            Self::Grab => Command::Discover(crate::discovery::DiscoveryRequest::Crawl {
                path_contains: val("path-contains").into(),
                url: val("url").into(),
                depth: val("depth").parse().map_err(|_| FormError::Depth)?,
            }),
            Self::Metalink => Command::CreateBatch {
                text: val("text").to_owned(),
                directory: path("directory")?,
                name: val("name").into(),
                idempotency_key: nonce()?,
            },
        })
    }
}

pub fn public_origin(value: &str) -> String {
    url::Url::parse(value)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
        .map(|u| u.origin().ascii_serialization())
        .unwrap_or_default()
}
/// Display the public path so resources on the same origin can be distinguished.
pub fn public_candidate(value: &str) -> String {
    url::Url::parse(value)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
        .map(|u| format!("{}{}", u.origin().ascii_serialization(), u.path()))
        .unwrap_or_default()
}
/// Bind a selection to the exact ordered, unredacted URLs in the reviewed scan.
pub fn preview_digest(urls: &[String]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for url in urls {
        h.update((url.len() as u64).to_be_bytes());
        h.update(url.as_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
/// Unsolicited replies cannot reveal a bearer URL, even on a local IPC channel.
pub fn allow_sensitive_reply(reply: &Reply, origin: Option<Tool>) -> bool {
    match reply {
        Reply::Upload(crate::uploads::UploadReply::Revealed { .. }) => {
            matches!(origin,Some(Tool::Domain(op)) if op.group == Group::Uploads && op.id == "reveal-link")
        }
        Reply::Sharing(crate::sharing::SharingReply::OriginalLink { .. }) => {
            matches!(origin,Some(Tool::Domain(op)) if op.group == Group::Sharing && op.id == "original-link")
        }
        _ => true,
    }
}
/// Only a matching, explicit operation can prepare a link for clipboard export.
pub fn copyable_link(reply: &Reply, origin: Tool) -> Option<&str> {
    if !allow_sensitive_reply(reply, Some(origin)) {
        return None;
    }
    match reply {
        Reply::Upload(crate::uploads::UploadReply::Revealed { url, .. }) => Some(url.expose()),
        Reply::Sharing(crate::sharing::SharingReply::OriginalLink { url }) => Some(url.as_str()),
        _ => None,
    }
}

/// Projection for stdout and widgets. Raw temporary URLs stay in the typed
/// receipt until the user reviews the next action.
pub fn public_reply(reply: &Reply) -> Option<serde_json::Value> {
    public_reply_for(reply, None)
}

pub fn public_reply_for(reply: &Reply, origin: Option<Tool>) -> Option<serde_json::Value> {
    if !allow_sensitive_reply(reply, origin) {
        return None;
    }
    use crate::media_stream::MediaReply as MR;
    use crate::providers::ProviderReply as PR;
    use serde_json::json;
    Some(match reply {
        Reply::Provider(PR::Resolution { items }) => {
            json!({"kind":"resolution","items":items.iter().map(|i|json!({"id":i.id,"name":i.name,"origin":public_origin(&i.url),"backend":i.backend,"sha256":i.sha256,"bytes":i.bytes,"expires_unix":i.expires_unix})).collect::<Vec<_>>()})
        }
        Reply::Provider(PR::Job { job }) => {
            json!({"kind":"job","id":job.id,"state":job.state,"revision":job.revision})
        }
        Reply::Provider(other) => serde_json::to_value(other).ok()?,
        Reply::Discovery(report) => {
            json!({"kind":"discovery","preview_sha256":preview_digest(&report.urls),"reason":report.reason,"pages":report.pages,"skipped":report.skipped,"truncated":report.truncated,"candidates":report.urls.iter().enumerate().map(|(i,u)|json!({"index":i+1,"url":public_candidate(u)})).collect::<Vec<_>>()})
        }
        Reply::Media(MR::Job(job)) => json!({"kind":"job","job":job}),
        Reply::Media(other) => serde_json::to_value(other).ok()?,
        Reply::Workflow(other) => serde_json::to_value(other).ok()?,
        Reply::Automation(other) => serde_json::to_value(other).ok()?,
        Reply::Torrent(other) => serde_json::to_value(other).ok()?,
        Reply::FileTransfer(other) => serde_json::to_value(other).ok()?,
        Reply::Upload(other) => serde_json::to_value(other).ok()?,
        Reply::Sharing(other) => serde_json::to_value(other).ok()?,
        Reply::Job(job) => {
            json!({"kind":"job","id":job.id,"state":job.state,"revision":job.revision})
        }
        Reply::Batch(b) => {
            json!({"kind":"batch","id":b.id,"revision":b.revision,"entries":b.entries.len()})
        }
        Reply::Error(e) => {
            json!({"kind":"error","code":e.code,"message":e.message,"action":e.action})
        }
        _ => return None,
    })
}

#[cfg(test)]
mod domain_projection_tests {
    use super::*;
    use crate::uploads::{ShareLink, UploadReply};

    #[test]
    fn revealing_a_bearer_url_requires_the_matching_operation() {
        let id = Uuid::new_v4();
        let link = ShareLink {
            id,
            upload: id,
            expires_unix: 42,
            state: "active".to_owned(),
        };
        let url = "https://example.invalid/share?test=synthetic";
        let reply = Reply::Upload(UploadReply::Revealed {
            url: SecretToken::new(url.into()),
            link: link.clone(),
        });
        assert!(public_reply(&reply).is_none());
        let tool = |id: &str| {
            Tool::all(Group::Uploads)
                .iter()
                .find(|t| t.id() == id)
                .copied()
        };
        assert!(public_reply_for(&reply, tool("links")).is_none());
        let revealed = public_reply_for(&reply, tool("reveal-link")).unwrap();
        assert_eq!(revealed["value"]["url"], url);
        let list = Reply::Upload(UploadReply::Links(vec![link]));
        assert!(!public_reply(&list).unwrap().to_string().contains(url));
        assert!(!format!("{reply:?}").contains(url));
    }
    #[test]
    fn original_links_do_not_escape_outside_the_reviewed_request() {
        let url = "https://example.invalid/sample";
        let reply = Reply::Sharing(crate::sharing::SharingReply::OriginalLink { url: url.into() });
        let tool = |operation| {
            Tool::all(Group::Sharing)
                .iter()
                .find(|t| t.id() == operation)
                .copied()
                .unwrap()
        };
        assert!(public_reply(&reply).is_none());
        assert!(copyable_link(&reply, tool("grants")).is_none());
        assert_eq!(copyable_link(&reply, tool("original-link")), Some(url));
    }
}
