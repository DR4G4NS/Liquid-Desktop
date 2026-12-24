//! Read-only compatibility data shipped with this build. A routing decision must
//! use the resolver's actual capabilities, never a matching domain in this list.
use serde::Serialize;

pub const CATALOG_VERSION: u16 = 1;
pub const SEED_DATE: &str = "2026-10-25";

#[derive(Debug, Serialize)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub domains: &'static [&'static str],
    pub planned_backend: &'static str,
    pub catalog_maintainer: &'static str,
    pub scenarios: &'static [Scenario],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Download,
    Resume,
    Collection,
    Renew,
    Quota,
    Replacement,
    Verify,
    ExportDocument,
    SharedLink,
    Password,
    ResolvePage,
    Metadata,
    SelectFormat,
    Subtitles,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Account {
    Anonymous,
    Authorized,
    Personal,
    Organization,
    Premium,
}

#[derive(Debug, Serialize)]
pub struct Scenario {
    pub operation: Operation,
    pub account: Account,
    pub platform: &'static str,
    pub priority: u8,
    pub execution_mode: &'static str,
    pub support_status: &'static str,
    pub verification_status: &'static str,
    pub verified_at: Option<&'static str>,
    /// Exact daemon containing the native adapter, identified by its binary SHA-256.
    pub adapter_version: Option<&'static str>,
    pub ipc_version: Option<u32>,
    pub evidence: &'static [&'static str],
    /// Only capabilities demonstrated for this operation and resource.
    pub capabilities: &'static [&'static str],
    pub limitations: &'static [&'static str],
}

const fn pending(operation: Operation, account: Account, priority: u8) -> Scenario {
    Scenario {
        operation,
        account,
        priority,
        platform: "unspecified",
        execution_mode: "none",
        support_status: "unsupported",
        verification_status: "pending",
        verified_at: None,
        adapter_version: None,
        ipc_version: None,
        evidence: &[],
        capabilities: &[],
        limitations: &["unverified"],
    }
}

struct VerifiedBuild {
    platform: &'static str,
    date: &'static str,
    adapter: &'static str,
    ipc: u32,
}

const DEBIAN_12: VerifiedBuild = VerifiedBuild {
    platform: "debian-12-x86_64",
    date: "2026-11-01",
    adapter: "16edc97d3d029eb054df1b0a73feee713d49a9e6978512a3151d4d4ce9e39d71",
    ipc: 24,
};
const DEBIAN_13: VerifiedBuild = VerifiedBuild {
    platform: "debian-13-x86_64",
    date: "2026-11-19",
    adapter: "4ee9ea9e839fd1d2092ca8868845e22993d37dea1fcf85fcbdd9af3af727cd5c",
    ipc: 25,
};

const fn local(
    build: &VerifiedBuild,
    operation: Operation,
    evidence: &'static [&'static str],
    capabilities: &'static [&'static str],
) -> Scenario {
    Scenario {
        operation,
        account: Account::Anonymous,
        priority: 1,
        platform: build.platform,
        execution_mode: "native",
        support_status: "partial",
        verification_status: "fixture_passed",
        verified_at: Some(build.date),
        adapter_version: Some(build.adapter),
        ipc_version: Some(build.ipc),
        evidence,
        capabilities,
        limitations: &["loopback_only", "http1_only"],
    }
}

const fn public_file(operation: Operation, capabilities: &'static [&'static str]) -> Scenario {
    Scenario {
        operation,
        account: Account::Anonymous,
        priority: 1,
        platform: "windows-11-x86_64",
        execution_mode: "native",
        support_status: "partial",
        verification_status: "canary_passed",
        verified_at: Some("2026-12-16"),
        adapter_version: Some("d37f79fdafafcccddcd4750d5782d7f3c9d2a89ac4bbce158446f2d2518b5e82"),
        ipc_version: Some(30),
        evidence: &["docs/evidence/windows/shared-links.json"],
        capabilities,
        limitations: &[
            "single_public_file",
            "no_login",
            "no_interactive_challenges",
        ],
    }
}

/// Windows checks of the public download path. Earlier checks of resume,
/// authentication and link resolution keep their own builds and evidence.
const fn public_download(operation: Operation, capabilities: &'static [&'static str]) -> Scenario {
    Scenario {
        verified_at: Some("2026-12-20"),
        adapter_version: Some("ef860863c808fc1ba549e5d2faad1adbea9f8931748c9ae134788e9bd060c1b9"),
        evidence: &["docs/evidence/windows/public-downloads.json"],
        ..public_file(operation, capabilities)
    }
}

const fn hosted_download(capabilities: &'static [&'static str]) -> Scenario {
    Scenario {
        adapter_version: Some("f1e97f4b87158e38ca0676e19bafe9c39def4ef8c3cef20e0d6cad5587cdb4ef"),
        evidence: &["docs/evidence/windows/microsoft-gofile.json"],
        ..public_download(Operation::Download, capabilities)
    }
}

const fn provider(
    id: &'static str,
    name: &'static str,
    domains: &'static [&'static str],
    planned_backend: &'static str,
    scenarios: &'static [Scenario],
) -> Provider {
    Provider {
        id,
        name,
        domains,
        planned_backend,
        catalog_maintainer: "Liquid",
        scenarios,
    }
}

pub const PROVIDERS: &[Provider] = &[
    provider(
        "direct-http",
        "HTTP",
        &[],
        "native_http",
        &[
            local(
                &DEBIAN_12,
                Operation::Download,
                &["docs/evidence/linux-wayland-keyboard-add-native.json"],
                &["direct_http"],
            ),
            local(
                &DEBIAN_12,
                Operation::Resume,
                &["docs/evidence/linux-tui-native-pause-resume.json"],
                &["byte_range", "strong_etag", "reference_sha256"],
            ),
            local(
                &DEBIAN_13,
                Operation::Resume,
                &["docs/evidence/provider-http-debian13-2026-11-19.json"],
                &["byte_range", "strong_etag", "reference_sha256"],
            ),
        ],
    ),
    provider(
        "sdk-collection",
        "SDK 1 · Colección con adaptador firmado",
        &[],
        "wasmi",
        &[local(
            &VerifiedBuild {
                platform: "debian-13-x86_64",
                date: "2026-12-10",
                adapter: "c475cf95a7a6d3c8691643b0c5a833ff07c913807511e78516acd5a303d8e13c",
                ipc: 28,
            },
            Operation::Collection,
            &["docs/evidence/sprint67/provider-wasm-linux.json"],
            &[
                "anonymous_metadata",
                "signed_wasm",
                "resource_sha256",
                "rollback_after_restart",
            ],
        )],
    ),
    provider(
        "github-releases",
        "GitHub Releases",
        &["github.com", "api.github.com"],
        "api_http",
        &[
            public_download(Operation::Metadata, &["release_assets", "asset_digest"]),
            public_download(Operation::Download, &["release_asset"]),
            pending(Operation::Download, Account::Authorized, 2),
            pending(Operation::Renew, Account::Authorized, 2),
            pending(Operation::Replacement, Account::Anonymous, 2),
            pending(Operation::Quota, Account::Authorized, 2),
        ],
    ),
    provider(
        "github-file",
        "GitHub",
        &["github.com", "raw.githubusercontent.com"],
        "native_http",
        &[public_download(Operation::Download, &["blob_file"])],
    ),
    provider(
        "google-drive",
        "Google Drive",
        &["drive.google.com"],
        "native_http",
        &[
            public_file(Operation::SharedLink, &["file_view"]),
            public_download(Operation::Download, &["attachment"]),
            pending(Operation::Download, Account::Authorized, 2),
            pending(Operation::Quota, Account::Authorized, 2),
            pending(Operation::ExportDocument, Account::Authorized, 2),
            pending(Operation::Collection, Account::Authorized, 3),
        ],
    ),
    provider(
        "onedrive",
        "OneDrive",
        &["1drv.ms", "onedrive.live.com"],
        "native_http",
        &[
            hosted_download(&["shared_link", "pdf", "xlsx", "filename"]),
            pending(Operation::Download, Account::Personal, 2),
            pending(Operation::Renew, Account::Personal, 2),
            pending(Operation::Collection, Account::Personal, 3),
        ],
    ),
    provider(
        "sharepoint",
        "SharePoint",
        &["sharepoint.com"],
        "native_http",
        &[
            hosted_download(&["shared_link", "pdf", "filename"]),
            pending(Operation::SharedLink, Account::Organization, 2),
            pending(Operation::Download, Account::Organization, 2),
            pending(Operation::Renew, Account::Organization, 2),
            pending(Operation::Collection, Account::Organization, 3),
        ],
    ),
    provider(
        "dropbox",
        "Dropbox",
        &["dropbox.com"],
        "native_http",
        &[
            public_file(Operation::SharedLink, &["dl_1"]),
            public_download(Operation::Download, &["attachment"]),
            pending(Operation::Download, Account::Authorized, 2),
            pending(Operation::Password, Account::Authorized, 2),
            pending(Operation::Renew, Account::Authorized, 2),
            pending(Operation::Collection, Account::Authorized, 3),
        ],
    ),
    provider(
        "mega",
        "MEGA",
        &["mega.nz", "mega.co.nz", "mega.app"],
        "native_http",
        &[
            public_download(Operation::Download, &["encrypted_file", "file_link"]),
            public_file(Operation::Verify, &["mega_file_mac"]),
            public_file(
                Operation::Resume,
                &["durable_prefix", "daemon_restart", "mega_file_mac"],
            ),
            pending(Operation::Verify, Account::Authorized, 2),
            pending(Operation::Resume, Account::Authorized, 2),
            pending(Operation::Quota, Account::Authorized, 2),
            pending(Operation::Collection, Account::Authorized, 3),
        ],
    ),
    provider(
        "mediafire",
        "MediaFire",
        &["mediafire.com"],
        "native_http",
        &[
            public_file(Operation::ResolvePage, &["download_button"]),
            public_download(Operation::Download, &["attachment"]),
            pending(Operation::Renew, Account::Anonymous, 2),
            pending(Operation::Replacement, Account::Anonymous, 2),
        ],
    ),
    provider(
        "gofile",
        "GoFile",
        &["gofile.io"],
        "native_http",
        &[
            hosted_download(&["direct_link", "filename"]),
            pending(Operation::Download, Account::Authorized, 2),
            pending(Operation::Quota, Account::Authorized, 2),
            pending(Operation::Collection, Account::Authorized, 3),
        ],
    ),
    provider(
        "pixeldrain",
        "Pixeldrain",
        &["pixeldrain.com"],
        "provider_api",
        &[
            public_download(Operation::Download, &["public_attachment"]),
            pending(Operation::Quota, Account::Authorized, 2),
            pending(Operation::Resume, Account::Authorized, 2),
            pending(Operation::Collection, Account::Authorized, 3),
        ],
    ),
    provider(
        "1fichier",
        "1fichier",
        &["1fichier.com"],
        "provider_adapter",
        &[
            pending(Operation::Download, Account::Anonymous, 1),
            pending(Operation::Password, Account::Authorized, 2),
            pending(Operation::Renew, Account::Authorized, 2),
            pending(Operation::Quota, Account::Premium, 2),
        ],
    ),
    provider(
        "internet-archive",
        "Internet Archive",
        &["archive.org"],
        "api_http",
        &[
            public_download(Operation::Download, &["public_file"]),
            public_download(Operation::Metadata, &["item_files"]),
            pending(Operation::Verify, Account::Anonymous, 1),
            pending(Operation::Download, Account::Authorized, 2),
            pending(Operation::Collection, Account::Anonymous, 3),
        ],
    ),
    provider(
        "yt-dlp",
        "yt-dlp",
        &[],
        "yt-dlp",
        &[
            pending(Operation::ResolvePage, Account::Anonymous, 1),
            pending(Operation::SelectFormat, Account::Anonymous, 1),
            pending(Operation::Subtitles, Account::Anonymous, 1),
            pending(Operation::Download, Account::Authorized, 2),
            pending(Operation::Renew, Account::Authorized, 2),
            pending(Operation::Collection, Account::Anonymous, 3),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeSet, fs, path::Path};

    #[test]
    fn provider_commands_round_trip_in_the_outer_ipc_envelope() {
        let cmd = crate::Command::Provider(ProviderRequest::Accounts);
        let wire = serde_json::to_vec(&cmd).unwrap();
        assert!(matches!(
            serde_json::from_slice(&wire).unwrap(),
            crate::Command::Provider(ProviderRequest::Accounts)
        ));
    }

    #[test]
    fn keys_priorities_and_evidence_agree_with_the_shipped_catalog() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut keys = BTreeSet::new();
        for p in PROVIDERS {
            assert!(keys.insert(p.id) && !p.scenarios.is_empty());
            let mut scenarios = BTreeSet::new();
            for s in p.scenarios {
                assert!(scenarios.insert((s.operation, s.account, s.platform)));
                assert!((1..=3).contains(&s.priority));
                if s.verification_status == "pending" {
                    assert_eq!(
                        (s.execution_mode, s.support_status),
                        ("none", "unsupported")
                    );
                    assert!(
                        s.evidence.is_empty()
                            && s.verified_at.is_none()
                            && s.capabilities.is_empty()
                    );
                } else {
                    assert!(s.verified_at.is_some() && !s.evidence.is_empty());
                    for file in s.evidence {
                        let report: serde_json::Value =
                            serde_json::from_slice(&fs::read(root.join(file)).unwrap()).unwrap();
                        assert_eq!(report["passed"], true, "{file}");
                        assert_eq!(report["binaries"]["liquidd"].as_str(), s.adapter_version);
                        assert_eq!(report["protocol"].as_u64(), s.ipc_version.map(u64::from));
                        if s.verification_status == "canary_passed" {
                            assert_eq!(report["platform"], s.platform);
                            assert_eq!(report["verified_at"].as_str(), s.verified_at);
                            let sample = &report["providers"][p.id];
                            assert!(
                                sample["operations"]
                                    .as_array()
                                    .unwrap()
                                    .contains(&serde_json::json!(s.operation))
                            );
                            assert_eq!(sample["state"], "completed");
                            let size = sample["bytes"].as_u64().unwrap();
                            assert!(size > 0);
                            let sha = sample["sha256"].as_str().unwrap();
                            assert!(sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()));
                            if matches!(
                                *file,
                                "docs/evidence/windows/public-downloads.json"
                                    | "docs/evidence/windows/microsoft-gofile.json"
                            ) {
                                if s.capabilities.contains(&"filename") {
                                    assert_eq!(sample["name_lookup"], true);
                                }
                                if s.capabilities.contains(&"xlsx") {
                                    let office = &report["providers"]["onedrive-office"];
                                    assert_eq!(office["passed"], true);
                                    assert_eq!(office["name_lookup"], true);
                                    assert_eq!(office["verification"], "matched");
                                }
                                assert_eq!(sample["passed"], true);
                                assert_eq!(sample["published"], true);
                                assert_eq!(sample["source_origin_only"], true);
                                assert_eq!(sample["verification"], "matched");
                                if s.operation == Operation::Metadata {
                                    assert_eq!(sample["collection"]["matched"], true);
                                    assert!(
                                        sample["collection"]["candidates"].as_u64().unwrap() > 0
                                    );
                                }
                            } else if p.id == "mega" {
                                assert_eq!(sample["mega_file_mac"], "matched");
                                let resumed = &sample["resume"];
                                let at = resumed["paused_durable"].as_u64().unwrap();
                                assert!(at > 0 && at < size);
                                assert_eq!(resumed["paused_received"], at);
                                assert_eq!(resumed["restarted_daemon"], true);
                                assert_eq!(resumed["state"], "completed");
                                assert_eq!(resumed["verification"], "matched");
                                assert_eq!(resumed["sha256"], sha);
                            } else {
                                assert_eq!(sample["verification"], "matched");
                            }
                            continue;
                        }
                        if p.id == "sdk-collection" {
                            assert_eq!(report["operation"], "signed_wasm_partner");
                            assert_eq!(report["requests"], 4);
                            assert_eq!(report["release_after_restart"], 1);
                            assert_eq!(report["trapped_releases"], serde_json::json!([2, 3]));
                            assert_eq!(report["sdk"], PROVIDER_SDK_VERSION);
                            assert!(
                                report["verified_at"]
                                    .as_str()
                                    .unwrap()
                                    .starts_with(s.verified_at.unwrap())
                            );
                            continue;
                        }
                        assert_eq!(report["job"]["state"], "completed");
                        assert_eq!(report["job"]["bytes"], 1_048_629);
                        match s.operation {
                            Operation::Download => {
                                assert_eq!(report["job"]["compared_every_byte"], true)
                            }
                            Operation::Resume => {
                                assert_eq!(report["job"]["verification"], "matched");
                                assert_eq!(report["job"]["file_matches"], true);
                                let at = report["paused"]["second_sample"]["durable"]
                                    .as_u64()
                                    .unwrap();
                                let resume = report["requests"]
                                    .as_array()
                                    .unwrap()
                                    .iter()
                                    .find(|r| r["kind"] == "resume")
                                    .unwrap();
                                assert_eq!(resume["range"], format!("bytes={at}-"));
                                assert_eq!(resume["status"], 206);
                                assert!(resume["if_range"].as_str().unwrap().starts_with('"'));
                            }
                            _ => unreachable!("missing evidence criteria for verified operation"),
                        }
                    }
                }
            }
        }
    }
}
// Versioned, local control-plane SDK. Resolution may carry short-lived signed
// URLs; summaries never require the private URL or a credential value.
use serde::Deserialize;
use std::fmt;
use uuid::Uuid;

pub const PROVIDER_SDK_VERSION: u16 = 1;
/// Only metadata supplied by the host may be transformed by SDK 1 guests.
pub const PLUGIN_COLLECTION_PERMISSION: &str = "transform_collection";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderFamily {
    Direct,
    Collection,
    Session,
    Media,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSource {
    pub family: ProviderFamily,
    pub url: String,
    pub account: Option<Uuid>,
}
impl fmt::Debug for ProviderSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderSource")
            .field("family", &self.family)
            .field("account", &self.account)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SecretToken(String);
impl Drop for SecretToken {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut self.0);
    }
}
impl SecretToken {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
}
impl fmt::Debug for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "provider_op", rename_all = "snake_case")]
pub enum ProviderRequest {
    VaultUnlock {
        passphrase: SecretToken,
    },
    VaultLock,
    Plugins,
    ReviewPlugin {
        package: std::path::PathBuf,
        trusted_key: String,
    },
    InstallPlugin {
        package: std::path::PathBuf,
        trusted_key: String,
        review_sha256: String,
    },
    RollbackPlugin {
        id: String,
    },
    Accounts,
    Authorize {
        label: String,
        origin: String,
        token: SecretToken,
    },
    Forget {
        account: Uuid,
    },
    Resolve {
        source: ProviderSource,
    },
    Renew {
        source: ProviderSource,
        resource_id: String,
        expected_sha256: String,
    },
    RenewJob {
        id: Uuid,
        expected_revision: u64,
        source: ProviderSource,
        resource_id: String,
        expected_sha256: String,
    },
    RetryJob {
        id: Uuid,
        expected_revision: u64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProviderAccount {
    pub id: Uuid,
    pub label: String,
    pub origin: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderBackend {
    NativeHttp,
    Media,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractionKind {
    Login,
    Quota,
    UserAction,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ResolvedItem {
    pub id: String,
    pub name: String,
    pub url: String,
    pub sha256: Option<String>,
    pub bytes: Option<u64>,
    pub backend: ProviderBackend,
    pub expires_unix: Option<u64>,
}
impl fmt::Debug for ResolvedItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResolvedItem")
            .field("bytes", &self.bytes)
            .field("backend", &self.backend)
            .field("expires_unix", &self.expires_unix)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum ProviderReply {
    Plugins {
        plugins: Vec<PluginInfo>,
    },
    PluginReview {
        plugin: PluginInfo,
        review_sha256: String,
    },
    Accounts {
        accounts: Vec<ProviderAccount>,
    },
    Resolution {
        items: Vec<ResolvedItem>,
    },
    Job {
        job: Box<crate::Job>,
    },
    Interaction {
        kind: InteractionKind,
        origin: String,
        retry_after_seconds: Option<u64>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginInfo {
    pub id: String,
    pub version: u64,
    pub origin: String,
    pub module_sha256: String,
    pub rollback_version: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_origin: Option<String>,
}
