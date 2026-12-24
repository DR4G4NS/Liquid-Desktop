//! Follow-up actions are unsubmitted drafts. The same selections work from both
//! interactive clients without exposing signed URLs or repeating identifiers.
use crate::{Arg, Locale};
use liquid_protocol::{
    Reply,
    media_stream::MediaReply,
    providers::{InteractionKind, ProviderBackend, ProviderReply},
    tool_forms::Tool,
};

#[derive(Clone)]
pub struct FormAction {
    pub label: String,
    pub tool: Tool,
    pub values: Vec<String>,
}

fn action(label: impl Into<String>, tool: Tool, values: &[(&str, &str)]) -> FormAction {
    FormAction {
        label: label.into(),
        tool,
        values: tool.values(values),
    }
}
pub(super) fn domain_action(
    group: liquid_protocol::tool_forms::Group,
    operation: &str,
    label: impl Into<String>,
    values: &[(&str, &str)],
) -> FormAction {
    let tool = Tool::all(group)
        .iter()
        .find(|tool| tool.id() == operation)
        .expect("registered follow-up operation");
    action(label, *tool, values)
}
fn clean(value: &str) -> String {
    let end = value.floor_char_boundary(value.len().min(128));
    let mut label = crate::display_value(&value[..end]);
    if end < value.len() {
        label.push('…');
    }
    label
}
pub fn tool_reply_actions(
    reply: &Reply,
    origin: Tool,
    values: &[String],
    locale: impl Into<Locale>,
) -> Vec<FormAction> {
    let locale = locale.into();
    let message = |key| crate::text(locale, key);
    let named = |key, value: &str| crate::format(locale, key, &[("value", Arg::Text(value))]);
    let field = |name: &str| {
        origin
            .fields()
            .iter()
            .position(|f| f.id == name)
            .and_then(|i| values.get(i))
            .map(String::as_str)
            .unwrap_or("")
    };
    let mut actions = Vec::new();
    match reply {
        Reply::Provider(ProviderReply::Plugins { plugins }) => {
            for plugin in plugins.iter().filter(|p| p.rollback_version.is_some()) {
                actions.push(action(
                    named("forms-tool-action-rollback", &clean(&plugin.id)),
                    Tool::RollbackPlugin,
                    &[("plugin-id", &plugin.id)],
                ));
            }
        }
        Reply::Provider(ProviderReply::PluginReview {
            plugin,
            review_sha256,
        }) if origin == Tool::ReviewPlugin => {
            actions.push(action(
                crate::format(
                    locale,
                    "forms-tool-action-install",
                    &[
                        ("plugin", Arg::Text(&clean(&plugin.id))),
                        ("version", Arg::Text(&plugin.version.to_string())),
                    ],
                ),
                Tool::InstallPlugin,
                &[
                    ("package", field("package")),
                    ("trusted-key", field("trusted-key")),
                    ("review-sha256", review_sha256),
                ],
            ));
        }
        Reply::Provider(ProviderReply::Job { job }) => {
            actions.push(action(
                message("forms-tool-action-review-retry-using-remembered-source"),
                Tool::RetryJob,
                &[
                    ("id", &job.id.to_string()),
                    ("revision", &job.revision.to_string()),
                ],
            ));
        }
        Reply::Provider(ProviderReply::Accounts { accounts }) => {
            for account in accounts {
                actions.push(action(
                    named("forms-tool-action-account", &clean(&account.label)),
                    Tool::Resolve,
                    &[("family", "session"), ("account", &account.id.to_string())],
                ));
                actions.push(action(
                    named("forms-tool-action-forget", &clean(&account.label)),
                    Tool::Forget,
                    &[("account", &account.id.to_string())],
                ));
            }
        }
        Reply::Provider(ProviderReply::Resolution { items }) => {
            for (i, item) in items.iter().enumerate() {
                let name = clean(&item.name);
                let number = (i + 1).to_string();
                let mut label = format!("{} · {name}", named("forms-tool-action-item", &number));
                if let Some(bytes) = item.bytes {
                    label.push_str(" · ");
                    label.push_str(&crate::compact_bytes(locale, bytes));
                }
                actions.push(match item.backend {
                    ProviderBackend::Media => action(
                        label,
                        Tool::Inspect,
                        &[("url", &item.url), ("account", field("account"))],
                    ),
                    ProviderBackend::NativeHttp => action(
                        label,
                        Tool::SaveResolved,
                        &[
                            ("url", &item.url),
                            ("sha256", item.sha256.as_deref().unwrap_or("")),
                        ],
                    ),
                });
                if let Some(sha) = &item.sha256
                    && !field("url").is_empty()
                {
                    actions.push(action(
                        format!("{} · {name}", named("forms-tool-action-renew", &number)),
                        Tool::Renew,
                        &[
                            ("family", field("family")),
                            ("account", field("account")),
                            ("url", field("url")),
                            ("resource-id", &item.id),
                            ("sha256", sha),
                        ],
                    ));
                }
            }
        }
        Reply::Provider(ProviderReply::Interaction {
            kind: InteractionKind::Login,
            origin,
            ..
        }) => {
            actions.push(action(
                message("forms-tool-action-authorize-account"),
                Tool::Authorize,
                &[("origin", origin)],
            ));
        }
        Reply::Provider(ProviderReply::Interaction { kind, .. })
            if matches!(origin, Tool::Resolve | Tool::Renew | Tool::RenewJob)
                && values.len() == origin.fields().len() =>
        {
            let label = match kind {
                InteractionKind::Quota => message("forms-tool-action-review-again-after-waiting"),
                InteractionKind::UserAction => {
                    message("forms-tool-action-review-after-completing-the-provider-action")
                }
                InteractionKind::Login => return actions,
            };
            actions.push(FormAction {
                label,
                tool: origin,
                values: values.to_vec(),
            });
        }
        Reply::Media(MediaReply::Formats(formats)) => {
            for format in formats {
                let id = clean(&format.id);
                actions.push(action(
                    crate::format(
                        locale,
                        "forms-tool-action-format",
                        &[
                            ("id", Arg::Text(&id)),
                            ("name", Arg::Text(&clean(&format.extension))),
                        ],
                    ),
                    Tool::Start,
                    &[
                        ("url", field("url")),
                        ("format", &format.id),
                        ("account", field("account")),
                    ],
                ));
            }
        }
        Reply::Media(MediaReply::Manifest(manifest)) => {
            for track in &manifest.tracks {
                actions.push(action(
                    crate::format(
                        locale,
                        "forms-tool-action-track",
                        &[
                            ("id", Arg::Text(&clean(&track.id))),
                            ("name", Arg::Text(&clean(&track.label))),
                        ],
                    ),
                    Tool::Start,
                    &[
                        ("url", field("url")),
                        ("tracks", &track.id),
                        ("account", field("account")),
                    ],
                ));
            }
        }
        Reply::Media(MediaReply::Region(region)) if origin == Tool::Read => {
            actions.push(action(
                message("forms-tool-action-refresh-job"),
                Tool::Status,
                &[("id", field("id"))],
            ));
            if let Some(next) = region.offset.checked_add(u64::from(region.length)) {
                actions.push(action(
                    message("forms-tool-action-request-next-region"),
                    Tool::Read,
                    &[
                        ("id", field("id")),
                        ("offset", &next.to_string()),
                        ("length", field("length")),
                    ],
                ));
            }
        }
        Reply::Media(MediaReply::Jobs(jobs)) => {
            for job in jobs {
                let id = job.id.to_string();
                actions.push(action(
                    named("forms-tool-action-inspect", &id),
                    Tool::Status,
                    &[("id", &id)],
                ));
            }
        }
        Reply::Media(MediaReply::Job(job)) => {
            let id = job.id.to_string();
            actions.push(action(
                message("forms-tool-action-refresh-job"),
                Tool::Status,
                &[("id", &id)],
            ));
            if job.live
                && job.segments > 0
                && matches!(job.state.as_str(), "running" | "paused" | "interrupted")
            {
                actions.push(action(
                    message("forms-tool-action-finish-live"),
                    Tool::Finish,
                    &[("id", &id)],
                ));
            }
            match job.state.as_str() {
                "queued" | "running" | "remuxing" => actions.push(action(
                    message("forms-tool-action-pause"),
                    Tool::Pause,
                    &[("id", &id)],
                )),
                "paused" | "interrupted" | "failed" => actions.push(action(
                    message("forms-tool-action-resume"),
                    Tool::Resume,
                    &[("id", &id)],
                )),
                _ => {}
            }
            if matches!(
                job.state.as_str(),
                "paused"
                    | "interrupted"
                    | "failed"
                    | "completed"
                    | "limited"
                    | "incomplete"
                    | "stopped"
            ) {
                actions.push(action(
                    message("forms-tool-action-review-retirement-and-retain-files"),
                    Tool::Retire,
                    &[("id", &id)],
                ));
            }
            if job.bytes > 0 {
                actions.push(action(
                    message("forms-tool-action-review-available-region"),
                    Tool::Read,
                    &[("id", &id)],
                ));
            }
        }
        _ => {
            if let Tool::Domain(op) = origin {
                actions = crate::domains::actions(op.group, reply, origin, values, locale);
            }
        }
    }
    actions
}

/// A local, short-lived draft linking a login prompt with the source the user
/// was resolving. A matching authorization offers a new review, never an RPC.
pub struct LoginContinuation {
    tool: Tool,
    values: Vec<String>,
    origin: String,
    started: std::time::Instant,
}
impl LoginContinuation {
    pub fn capture(reply: &Reply, tool: Tool, values: &[String]) -> Option<Self> {
        let Reply::Provider(ProviderReply::Interaction {
            kind: InteractionKind::Login,
            origin,
            ..
        }) = reply
        else {
            return None;
        };
        if !matches!(tool, Tool::Resolve | Tool::Renew | Tool::RenewJob)
            || values.len() != tool.fields().len()
        {
            return None;
        }
        Some(Self {
            tool,
            values: values.to_vec(),
            origin: origin.clone(),
            started: std::time::Instant::now(),
        })
    }
    pub fn after_authorize(
        &self,
        reply: &Reply,
        submitted: &[String],
        locale: impl Into<Locale>,
    ) -> Option<FormAction> {
        let Reply::Provider(ProviderReply::Accounts { accounts }) = reply else {
            return None;
        };
        if self.started.elapsed() > std::time::Duration::from_secs(300) {
            return None;
        }
        let field = |id: &str| {
            Tool::Authorize
                .fields()
                .iter()
                .position(|f| f.id == id)
                .and_then(|i| submitted.get(i))
        };
        let label = field("label")?;
        let origin = field("origin")?;
        if origin != &self.origin {
            return None;
        }
        let mut matches = accounts
            .iter()
            .filter(|a| &a.label == label && &a.origin == origin);
        let account = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        let mut values = self.values.clone();
        values[self.tool.fields().iter().position(|f| f.id == "account")?] = account.id.to_string();
        Some(FormAction {
            label: crate::text(locale.into(), "forms-tool-action-review-authorized"),
            tool: self.tool,
            values,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::Uuid;
    use liquid_protocol::providers::{PluginInfo, ProviderAccount, ResolvedItem};

    fn value(draft: &FormAction, name: &str) -> String {
        let index = draft
            .tool
            .fields()
            .iter()
            .position(|f| f.id == name)
            .unwrap();
        draft.values[index].clone()
    }

    #[test]
    fn authorize_only_resumes_a_unique_same_origin_request_before_expiry() {
        let origin = "https://docs.invalid";
        let pending = Reply::Provider(ProviderReply::Interaction {
            kind: InteractionKind::Login,
            origin: origin.into(),
            retry_after_seconds: None,
        });
        let source = "https://docs.invalid/resolve?ticket=private";
        let values = Tool::Resolve.values(&[("family", "session"), ("url", source)]);
        let mut continuation =
            LoginContinuation::capture(&pending, Tool::Resolve, &values).unwrap();
        let account = ProviderAccount {
            id: Uuid::new_v4(),
            label: "Test".into(),
            origin: origin.into(),
        };
        let submitted = Tool::Authorize.values(&[("label", "Test"), ("origin", origin)]);
        let accounts = |accounts| Reply::Provider(ProviderReply::Accounts { accounts });
        let one = accounts(vec![account.clone()]);
        let draft = continuation
            .after_authorize(&one, &submitted, true)
            .unwrap();
        assert_eq!(draft.tool, Tool::Resolve);
        assert_eq!(value(&draft, "url"), source);
        assert_eq!(value(&draft, "account"), account.id.to_string());
        assert!(!draft.label.contains("private"));
        assert!(
            continuation
                .after_authorize(&accounts(vec![account.clone(), account]), &submitted, true)
                .is_none()
        );
        assert!(
            continuation
                .after_authorize(
                    &one,
                    &Tool::Authorize
                        .values(&[("origin", "https://elsewhere.invalid"), ("label", "Test")]),
                    true
                )
                .is_none()
        );
        continuation.started -= std::time::Duration::from_secs(305);
        assert!(
            continuation
                .after_authorize(&one, &submitted, true)
                .is_none()
        );
    }

    #[test]
    fn resolved_item_is_a_draft_with_the_private_url_and_reference_digest() {
        let url = "https://docs.invalid/one?ticket=private";
        let digest = "a".repeat(64);
        let resolution = Reply::Provider(ProviderReply::Resolution {
            items: vec![ResolvedItem {
                id: "resource".into(),
                name: "sample".into(),
                url: url.into(),
                bytes: None,
                expires_unix: None,
                sha256: Some(digest.clone()),
                backend: ProviderBackend::NativeHttp,
            }],
        });
        let actions = tool_reply_actions(
            &resolution,
            Tool::Resolve,
            &Tool::Resolve.values(&[
                ("url", "https://docs.invalid/request"),
                ("family", "session"),
            ]),
            true,
        );
        assert!(actions.iter().all(|a| !a.label.contains("private")));
        assert!(actions[0].label.contains("sample"));
        assert_eq!(actions[0].tool, Tool::SaveResolved);
        assert_eq!(value(&actions[0], "url"), url);
        assert_eq!(value(&actions[0], "sha256"), digest);
        assert!(actions[0].tool.requires_confirmation());
        assert_eq!(value(&actions[1], "url"), "https://docs.invalid/request");
    }

    #[test]
    fn only_the_reviewed_package_key_and_snapshot_prefill_installation() {
        let digest = "f".repeat(64);
        let review = Reply::Provider(ProviderReply::PluginReview {
            plugin: PluginInfo {
                id: "test".into(),
                version: 1,
                origin: "https://docs.invalid".into(),
                module_sha256: "e".repeat(64),
                rollback_version: None,
                previous_origin: None,
            },
            review_sha256: digest.clone(),
        });
        let key = "1".repeat(64);
        let values =
            Tool::ReviewPlugin.values(&[("package", "/tmp/fixture.signed"), ("trusted-key", &key)]);
        let actions = tool_reply_actions(&review, Tool::ReviewPlugin, &values, true);
        assert_eq!(actions[0].tool, Tool::InstallPlugin);
        assert!(actions[0].tool.requires_confirmation());
        assert_eq!(value(&actions[0], "package"), "/tmp/fixture.signed");
        assert_eq!(value(&actions[0], "trusted-key"), key);
        assert_eq!(value(&actions[0], "review-sha256"), digest);
        assert!(tool_reply_actions(&review, Tool::Plugins, &[], true).is_empty());
    }
}
