//! Localized, reusable presentation of typed tool operations and their receipts.
use crate::{Locale, optional_text};
use liquid_protocol::{
    Reply,
    tool_forms::{preview_digest, public_candidate, public_origin},
};
use std::{collections::BTreeMap, sync::OnceLock};

pub fn running_tool_label(
    locale: Locale,
    group: liquid_protocol::tool_forms::Group,
    count: u16,
) -> String {
    crate::format(
        locale,
        "activity-count",
        &[
            (
                "group",
                crate::Arg::Message(tool_label(locale, group.label_key())),
            ),
            ("count", crate::Arg::Number(count)),
        ],
    )
}

// GPUI accessibility labels and clap both retain these labels. Bound the cache
// to keys in the embedded catalogs and never insert caller-supplied text.
pub fn tool_label(locale: impl Into<Locale>, key: &str) -> &str {
    type Labels = BTreeMap<String, String>;
    static LABELS: [OnceLock<Labels>; Locale::ALL.len()] =
        [const { OnceLock::new() }; Locale::ALL.len()];
    let locale = locale.into();
    LABELS[locale as usize]
        .get_or_init(|| {
            let mut labels = Labels::new();
            for &catalog in &crate::EN_RESOURCES[9..] {
                let Ok(resource) = fluent_bundle::FluentResource::try_new(catalog.to_owned())
                else {
                    continue;
                };
                for entry in resource.entries() {
                    if let fluent_syntax::ast::Entry::Message(msg) = entry
                        && let Some(text) = optional_text(locale, msg.id.name)
                    {
                        labels.insert(msg.id.name.to_owned(), text);
                    }
                }
            }
            labels
        })
        .get(key)
        .map_or(key, String::as_str)
}

/// The editor keeps canonical field values for the wire and CLI.
pub fn provider_family_label(locale: Locale, value: &str) -> &str {
    let key = match value {
        "direct" => "tools-family-direct",
        "collection" => "tools-family-collection",
        "session" => "tools-family-session",
        "media" => "tools-family-media",
        other => return other,
    };
    tool_label(locale, key)
}

/// Show what a user can paste. The JSON catalog retains per-operation test
/// records, permissions, version digests and evidence for diagnostics.
pub fn tool_catalog_lines(locale: impl Into<Locale>) -> Vec<String> {
    use liquid_protocol::providers::{Account, Operation, PROVIDERS};
    let locale = locale.into();
    let l = |key| tool_label(locale, key);
    let mut files = Vec::new();
    let mut local = Vec::new();
    let mut pending = Vec::new();
    for provider in PROVIDERS {
        let verified = provider.scenarios.iter().find(|s| {
            s.operation == Operation::Download
                && s.account == Account::Anonymous
                && s.verification_status == "canary_passed"
        });
        if let Some(scenario) = verified {
            let kind = match provider.id {
                "github-file" => l("tools-catalog-repository"),
                "mega" => l("tools-catalog-key"),
                "google-drive" | "mediafire" | "pixeldrain" | "dropbox" | "onedrive"
                | "sharepoint" | "1fichier" => l("tools-catalog-page"),
                _ => l("tools-family-direct"),
            };
            let collection = provider.scenarios.iter().any(|s| {
                s.operation == Operation::Metadata
                    && s.account == Account::Anonymous
                    && s.verification_status == "canary_passed"
                    && s.platform == scenario.platform
            });
            let platform = match scenario.platform {
                "windows-11-x86_64" => "Windows 11 x64",
                platform => platform,
            };
            let mut row = format!("{} · {kind}", provider.name);
            if collection {
                row.push_str(" · ");
                row.push_str(l("tools-family-collection"));
            }
            files.push(format!(
                "{row} · {platform} · {}",
                scenario.verified_at.unwrap_or_default()
            ));
        } else if provider
            .scenarios
            .iter()
            .any(|s| s.verification_status == "fixture_passed")
        {
            local.push(if provider.id == "sdk-collection" {
                l("tools-family-collection")
            } else {
                provider.name
            });
        } else {
            pending.push(provider.name);
        }
    }
    let mut lines = Vec::new();
    if !files.is_empty() {
        lines.push(l("tools-catalog-public").to_owned());
        lines.extend(files);
    }
    for (key, group) in [
        ("tools-catalog-local", local),
        ("tools-catalog-pending", pending),
    ] {
        if !group.is_empty() {
            lines.push(format!("{} · {}", l(key), group.join(", ")));
        }
    }
    lines
}

pub fn tool_reply_lines(reply: &Reply, locale: impl Into<Locale>) -> Option<Vec<String>> {
    use liquid_protocol::media_stream::MediaReply as M;
    use liquid_protocol::providers::ProviderReply as P;
    let locale = locale.into();
    let l = |key| tool_label(locale, key);
    let mut rows = Vec::new();
    let job_summary = |job: &liquid_protocol::Job| {
        format!(
            "{} · {}",
            crate::display_value(&job.name),
            crate::job_state(locale, &job.state)
        )
    };
    match reply {
        Reply::Provider(P::Job { job }) => rows.push(job_summary(job)),
        Reply::Provider(P::Plugins { plugins }) => {
            rows.push(format!("Plugins: {}", plugins.len()));
            rows.extend(plugins.iter().map(|p| {
                format!(
                    "{} v{} · {} · {}",
                    p.id, p.version, p.origin, p.module_sha256
                )
            }));
        }
        Reply::Provider(P::PluginReview {
            plugin,
            review_sha256,
        }) => {
            rows.push(format!(
                "{} v{} · {}",
                plugin.id, plugin.version, plugin.origin
            ));
            if let Some(previous) = &plugin.previous_origin {
                rows.push(format!(
                    "{}: {}",
                    l("tools-result-previous-origin"),
                    previous
                ));
                rows.push(format!(
                    "{}: {}",
                    l("tools-result-new-origin"),
                    plugin.origin
                ));
            }
            rows.push(format!(
                "{}: {}",
                l("tools-result-plugin-permission"),
                liquid_protocol::providers::PLUGIN_COLLECTION_PERMISSION
            ));
            rows.push(format!("SHA-256: {}", plugin.module_sha256));
            rows.push(format!("{}: {}", l("tools-result-review"), review_sha256));
        }
        Reply::Provider(P::Accounts { accounts }) => {
            rows.push(format!(
                "{}: {}",
                l("tools-result-accounts"),
                accounts.len()
            ));
            rows.extend(
                accounts
                    .iter()
                    .map(|a| format!("{} · {} · {}", a.label, a.origin, a.id)),
            );
        }
        Reply::Provider(P::Resolution { items }) => {
            rows.push(format!("{}: {}", l("tools-result-resources"), items.len()));
            for item in items {
                rows.push(format!(
                    "{} · {} · {}",
                    item.id,
                    item.name,
                    public_origin(&item.url)
                ));
                if let Some(hash) = &item.sha256 {
                    rows.push(format!("  SHA-256: {hash}"));
                }
                if let Some(bytes) = item.bytes {
                    rows.push(format!("  {bytes} B · {:?}", item.backend));
                }
                if let Some(expires) = item.expires_unix {
                    rows.push(format!("  {}: {expires}", l("tools-result-expires-unix")));
                }
            }
        }
        Reply::Provider(P::Interaction {
            kind,
            origin,
            retry_after_seconds,
        }) => {
            use liquid_protocol::providers::InteractionKind;
            let (name, action) = match kind {
                InteractionKind::Login => (
                    l("tools-result-login-required"),
                    l("tools-result-authorize-an-account-for-this-origin-and-review-the-requ"),
                ),
                InteractionKind::Quota => (
                    l("tools-result-quota-reached"),
                    l("tools-result-wait-for-the-provider-s-quota-window-and-review-the-requ"),
                ),
                InteractionKind::UserAction => (
                    l("tools-result-action-required"),
                    l("tools-result-complete-the-pending-step-at-the-provider-and-review-the"),
                ),
            };
            rows.push(format!("{name} · {origin}"));
            rows.push(action.into());
            if let Some(s) = retry_after_seconds {
                rows.push(format!("{}: {s} s", l("tools-result-retry-after")))
            }
        }
        Reply::Discovery(r) => {
            rows.push(format!(
                "{}: {} · {}: {} · {}: {}",
                l("tools-result-pages"),
                r.pages,
                l("tools-result-links"),
                r.urls.len(),
                l("tools-result-skipped"),
                r.skipped
            ));
            rows.push(format!(
                "{}: {}",
                l("tools-result-preview"),
                preview_digest(&r.urls)
            ));
            if r.truncated {
                let key = match r.reason.as_deref() {
                    Some("discovery_timeout") => "tools-crawl-timeout",
                    Some("discovery_rate") => "tools-crawl-rate",
                    Some("discovery_type") => "tools-crawl-type",
                    Some("discovery_fetch") => "tools-crawl-fetch",
                    Some("discovery_limit") => "tools-crawl-limit",
                    _ => "tools-crawl-partial",
                };
                rows.push(l(key).into());
            }
            rows.extend(
                r.urls
                    .iter()
                    .enumerate()
                    .map(|(i, u)| format!("{} · {}", i + 1, public_candidate(u))),
            );
        }
        Reply::Media(M::Components(components)) => {
            for c in components {
                rows.push(format!(
                    "{} · {} · {}",
                    c.id,
                    c.version.as_deref().unwrap_or("—"),
                    c.error.as_deref().or(c.license.as_deref()).unwrap_or("—")
                ));
                if let Some(origin) = &c.origin {
                    rows.push(format!("  {}: {origin}", l("tools-result-origin")));
                }
                if let Some(hash) = &c.sha256 {
                    rows.push(format!("  SHA-256: {hash}"));
                }
                if !c.operations.is_empty() {
                    rows.push(format!(
                        "  {}: {}",
                        l("tools-catalog-capabilities"),
                        c.operations.join(", ")
                    ));
                }
            }
        }
        Reply::Media(M::Formats(formats)) => {
            for format in formats {
                let size = format
                    .width
                    .zip(format.height)
                    .map(|(w, h)| format!(" · {w}×{h}"))
                    .unwrap_or_default();
                rows.push(format!(
                    "{} · {} · {} · {} · {}{size}",
                    format.id,
                    format.kind,
                    format.extension,
                    format.protocol,
                    format.language.as_deref().unwrap_or("—")
                ));
            }
        }
        Reply::Media(M::Manifest(m)) => {
            rows.push(format!(
                "{} · {}",
                m.kind,
                match m.live {
                    Some(true) => l("tools-result-live"),
                    Some(false) => "VOD",
                    None => l("tools-result-per-track"),
                }
            ));
            rows.extend(m.tracks.iter().map(|x| {
                format!(
                    "{} · {} · {} · {}",
                    x.id,
                    x.kind,
                    x.label,
                    x.language.as_deref().unwrap_or("—")
                )
            }));
        }
        Reply::Media(M::Job(j)) => {
            rows.push(format!("{} · {} · {} B", j.id, j.state, j.bytes));
            rows.push(format!(
                "{}: {} · {}: {}",
                l("tools-result-segments"),
                j.segments,
                l("tools-result-gaps"),
                j.gaps
            ));
            rows.push(format!(
                "{}: {}",
                l("tools-result-discontinuities"),
                j.discontinuities
            ));
            if let Some(hash) = &j.local_sha256 {
                rows.push(format!("{}: {hash}", l("tools-result-local-fingerprint")));
            }
            if let Some(e) = &j.error {
                rows.push(e.clone());
            }
            rows.extend(j.tracks.iter().map(|t| {
                format!(
                    "{} · {} · {} B · {} ms",
                    t.id, t.state, t.bytes, t.duration_ms
                )
            }));
        }
        Reply::Media(M::Jobs(jobs)) => {
            rows.push(format!("{}: {}", l("tools-result-jobs"), jobs.len()));
            rows.extend(
                jobs.iter()
                    .map(|j| format!("{} · {} · {} B", j.id, j.state, j.bytes)),
            );
        }
        Reply::Media(M::Retired { id, stage }) => {
            rows.push(format!("{}: {id}", l("tools-result-retired-record")));
            rows.push(l("tools-result-published-output-and-local-segments-are-retained").into());
            rows.push(stage.display().to_string());
        }
        Reply::Media(M::Region(r)) => {
            rows.push(format!(
                "{}: {} B · {}: {} B",
                l("tools-result-available"),
                r.available,
                l("tools-result-length"),
                r.length
            ));
            rows.push(format!(
                "{}: {} B · {}",
                l("tools-field-offset"),
                r.offset,
                l(if r.finished {
                    "tools-result-sealed"
                } else {
                    "tools-result-still-open"
                })
            ));
            rows.push(r.path.display().to_string());
            rows.push(format!(
                "{}: {} B",
                l("tools-result-file-offset"),
                r.file_offset
            ));
        }
        Reply::Job(j) => rows.push(job_summary(j)),
        Reply::Batch(b) => rows.push(format!(
            "{} · {} · {}: {}",
            l("tools-result-batch"),
            b.id,
            l("tools-result-links"),
            b.entries.len()
        )),
        Reply::Error(e) => {
            // Lead with the localized next step, also on short terminals. Keep
            // the daemon's public diagnostic and code available for support.
            let key = crate::domains::recovery_key(&e.code).unwrap_or_else(|| problem_key(&e.code));
            rows.push(l(key).into());
            for detail in [&e.message, &e.action, &e.code] {
                if !detail.is_empty() && !rows.contains(detail) {
                    rows.push(detail.clone());
                }
            }
        }
        _ => rows = crate::domains::rows(reply, locale)?,
    }
    if rows.is_empty() {
        rows.push(l("tools-result-no-results").into());
    }
    for row in &mut rows {
        row.retain(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'));
        if row.chars().any(char::is_control) {
            *row = row.replace(char::is_control, " ");
        }
    }
    Some(rows)
}

fn problem_key(code: &str) -> &'static str {
    match code {
        "media_component_hash"
        | "media_component_missing"
        | "media_component_pin"
        | "media_extractor_version"
        | "media_js_required" => "tools-problem-component",
        "provider_account_scope" | "provider_session_changed" | "media_authentication_required" => {
            "tools-problem-authentication"
        }
        "media_busy"
        | "media_paused"
        | "media_cancelled"
        | "media_worker_stopped"
        | "provider_busy"
        | "discovery_busy" => "tools-problem-background",
        "provider_reference"
        | "provider_binding_conflict"
        | "provider_representation_changed"
        | "media_publication_changed"
        | "media_source_changed"
        | "media_remux_mismatch" => "tools-problem-identity",
        "media_identity_limit"
        | "media_limit"
        | "provider_account_limit"
        | "provider_binding_limit"
        | "provider_wait_limit"
        | "discovery_limit" => "tools-problem-capacity",
        "media_retired"
        | "media_job_missing"
        | "media_object_missing"
        | "provider_binding_missing"
        | "provider_job_state"
        | "provider_removed" => "tools-problem-catalog",
        "provider_manifest"
        | "provider_invalid"
        | "provider_schema"
        | "provider_sdk_version"
        | "provider_refresh_endpoint"
        | "provider_asset_scope" => "tools-problem-provider",
        "provider_plugin_rejected" | "provider_plugin_trap" => "tools-problem-plugin",
        "media_io" | "media_workspace" | "media_storage" | "provider_storage"
        | "media_destination" => "tools-problem-output",
        "media_region_unavailable" | "media_region_gap" => "tools-problem-region",
        "media_format_changed"
        | "media_extractor_unsupported"
        | "media_no_formats"
        | "media_extraction_failed"
        | "media_unsupported"
        | "media_invalid"
        | "discovery_type" => "tools-problem-format",
        "provider_status" | "provider_transport" | "provider_expired" | "provider_redirect"
        | "media_http" | "media_rate_limited" | "discovery_input" | "discovery_fetch"
        | "discovery_rate" | "discovery_timeout" => "tools-problem-network",
        "media_drm" => "tools-problem-protected",
        "discovery_robots" => "tools-problem-robots",
        "media_platform_unavailable" | "media_windows_job" | "workflow_platform" => {
            "tools-problem-platform"
        }
        otherwise if otherwise.starts_with("vault_") => "tools-problem-vault",
        _ => "tools-problem-fallback",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::tool_forms::{Group, Tool};

    #[test]
    fn public_catalog_distinguishes_tested_files_from_pending_services() {
        for locale in Locale::ALL {
            let lines = tool_catalog_lines(locale);
            assert_eq!(lines[0], tool_label(locale, "tools-catalog-public"));
            for name in [
                "GitHub Releases",
                "GitHub",
                "MEGA",
                "Internet Archive",
                "Google Drive",
                "Dropbox",
                "Pixeldrain",
                "MediaFire",
                "OneDrive",
                "SharePoint",
                "GoFile",
            ] {
                assert!(
                    lines
                        .iter()
                        .any(|line| line.starts_with(&format!("{name} · "))
                            && line.contains("Windows 11 x64")
                            && line.contains("2026-12-20")),
                    "{lines:?}"
                );
            }
            let pending = lines
                .iter()
                .find(|line| line.starts_with(tool_label(locale, "tools-catalog-pending")))
                .unwrap();
            assert!(pending.contains("1fichier") && pending.contains("yt-dlp"));
            assert!(!pending.contains("OneDrive") && !pending.contains("GoFile"));
            assert!(!lines.iter().any(|line| {
                ["docs/", ".json", "sha256", "native_http", "canary_passed"]
                    .iter()
                    .any(|s| line.contains(s))
            }));
            for family in ["direct", "collection", "session", "media"] {
                let label = provider_family_label(locale, family);
                assert!(!label.is_empty() && !label.starts_with("tools-"));
            }
        }
    }

    #[test]
    fn recovery_is_localized_before_raw_diagnostics_in_all_clients() {
        let reply = Reply::Error(liquid_protocol::Problem::new(
            "torrent_backend_missing",
            "technical\nmessage",
            "action",
        ));
        for locale in Locale::ALL {
            let lines = tool_reply_lines(&reply, locale).unwrap();
            assert_eq!(
                lines[0],
                tool_label(locale, "tools-torrents-problem-component")
            );
            assert_eq!(lines.last().unwrap(), "torrent_backend_missing");
            let moved = Reply::Error(liquid_protocol::Problem::new(
                "torrent_stage_changed",
                "technical",
                "action",
            ));
            let moved_lines = tool_reply_lines(&moved, locale).unwrap();
            assert_eq!(
                moved_lines[0],
                tool_label(locale, "tools-torrents-problem-stage")
            );
            assert_eq!(moved_lines.last().unwrap(), "torrent_stage_changed");
            assert!(!lines.iter().any(|line| line.contains('\n')));
        }
    }

    #[test]
    fn every_tool_and_input_has_a_localized_accessible_label_in_both_catalogs() {
        for group in Group::ALL {
            let tools = Tool::all(group);
            assert!(!tools.is_empty(), "empty group: {group:?}");
            let mut ids = std::collections::BTreeSet::new();
            let mut keys = vec![group.label_key()];
            for &tool in Tool::all(group) {
                assert!(
                    ids.insert(tool.id()),
                    "duplicate operation: {group:?}/{}",
                    tool.id()
                );
                let mut fields = std::collections::BTreeSet::new();
                for f in tool.fields() {
                    assert!(
                        fields.insert(f.id),
                        "duplicate field: {group:?}/{} {}",
                        tool.id(),
                        f.id
                    );
                    if !f.choices.is_empty() {
                        assert_eq!(f.kind, liquid_protocol::tool_forms::InputKind::Choice);
                        assert!(f.default.is_empty() || f.choices.contains(&f.default));
                    }
                }
                keys.push(tool.label_key());
                keys.extend(tool.fields().iter().map(|input| input.label_key()));
            }
            for key in keys {
                for english in [false, true] {
                    let rendered = tool_label(english, key);
                    assert!(!rendered.is_empty() && rendered != key, "{key}");
                }
            }
        }
    }
}
