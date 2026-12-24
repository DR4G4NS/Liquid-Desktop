use crate::{
    Arg, Locale, display_value,
    tool_actions::{FormAction, domain_action},
};
use liquid_protocol::{
    Reply,
    tool_forms::{Group, Tool},
    workflows::*,
};

fn t(l: Locale, key: &'static str) -> String {
    crate::text(l, key)
}
fn line(l: Locale, key: &'static str, v: impl ToString) -> String {
    let s = display_value(&v.to_string());
    crate::format(l, key, &[("value", Arg::Text(&s))])
}
fn state(l: Locale, s: RunState) -> String {
    t(
        l,
        match s {
            RunState::Queued => "tools-workflows-state-queued",
            RunState::Running => "tools-workflows-state-running",
            RunState::WaitingParts => "tools-workflows-state-parts",
            RunState::NeedsPassword => "tools-workflows-state-password",
            RunState::WaitingDelivery => "tools-workflows-state-delivery",
            RunState::Failed => "tools-workflows-state-failed",
            RunState::OutcomeUnknown => "tools-workflows-state-unknown",
            RunState::Completed => "tools-workflows-state-completed",
            RunState::Aborted => "tools-workflows-state-aborted",
        },
    )
}
fn phase(l: Locale, p: Phase) -> String {
    t(
        l,
        match p {
            Phase::Extract => "tools-workflows-phase-extract",
            Phase::Command => "tools-workflows-phase-command",
            Phase::Upload => "tools-workflows-phase-upload",
            Phase::Notify => "tools-workflows-phase-notify",
        },
    )
}
fn rule(l: Locale, r: &Rule) -> Vec<String> {
    let s = &r.spec;
    let mut lines = vec![
        line(l, "tools-workflows-line-rule", &s.id),
        line(l, "tools-workflows-line-revision", r.revision),
        t(
            l,
            if s.enabled {
                "tools-workflows-on"
            } else {
                "tools-workflows-off"
            },
        ),
        line(l, "tools-workflows-line-suffix", &s.scope.suffix),
    ];
    if let Some(o) = &s.scope.origin {
        lines.push(line(l, "tools-workflows-line-origin", o));
    }
    if let Some(d) = &s.scope.directory {
        lines.push(line(l, "tools-workflows-line-dir", d.display()));
    }
    if let Some(q) = s.scope.queue {
        lines.push(line(l, "tools-workflows-line-queue", q));
    }
    if let Some(e) = &s.extract {
        lines.extend([
            line(l, "tools-workflows-line-target", e.directory.display()),
            line(l, "tools-workflows-line-parts", e.parts),
            line(l, "tools-workflows-line-files", e.max_files),
            line(l, "tools-workflows-line-bytes", e.max_bytes),
        ]);
    }
    if let Some(c) = &s.command {
        lines.extend([
            line(l, "tools-workflows-line-program", c.program.display()),
            line(l, "tools-workflows-line-args", c.arguments_json()),
            line(l, "tools-workflows-line-time", c.timeout_seconds),
        ]);
    }
    if let Some(pin) = &r.executable_sha256 {
        lines.push(line(l, "tools-workflows-line-pin", pin));
    }
    if let Some(Delivery::Upload { destination, key }) = &s.upload {
        lines.extend([
            line(l, "tools-workflows-line-destination", destination),
            line(l, "tools-workflows-line-key", key),
        ]);
    }
    if let Some(Delivery::Webhook { endpoint }) = &s.notify {
        lines.push(line(l, "tools-workflows-line-hook", endpoint));
    }
    lines
}
pub fn rows(reply: &Reply, locale: crate::Locale) -> Option<Vec<String>> {
    let Reply::Workflow(reply) = reply else {
        return None;
    };
    let l = locale;
    Some(match reply {
        WorkflowReply::Artifacts { entries, .. } if entries.is_empty() => {
            vec![t(l, "tools-workflows-no-artifacts")]
        }
        WorkflowReply::Artifacts { entries, .. } => entries
            .iter()
            .flat_map(|c| {
                let a = &c.artifact;
                let mut rows = vec![
                    line(l, "tools-workflows-line-source", a.path.display()),
                    line(l, "tools-workflows-line-artifact", a.id),
                    line(l, "tools-workflows-line-sha", &a.sha256),
                ];
                if let Some(o) = &a.origin {
                    rows.push(line(l, "tools-workflows-line-origin", o));
                }
                if let Some(matches) = c.matches_rule {
                    rows.push(t(
                        l,
                        if matches {
                            "tools-workflows-match"
                        } else {
                            "tools-workflows-miss"
                        },
                    ));
                }
                rows
            })
            .collect(),
        WorkflowReply::Pruned {
            runs,
            artifacts,
            before_ms,
        } => vec![
            line(l, "tools-workflows-line-pruned-runs", runs),
            line(l, "tools-workflows-line-pruned-artifacts", artifacts),
            line(l, "tools-workflows-line-cutoff", before_ms),
        ],
        WorkflowReply::Rules(v) if v.is_empty() => vec![t(l, "tools-workflows-no-rules")],
        WorkflowReply::Rules(v) => v
            .iter()
            .map(|r| {
                format!(
                    "{} · {} · {}",
                    r.spec.id,
                    r.revision,
                    t(
                        l,
                        if r.spec.enabled {
                            "tools-workflows-on"
                        } else {
                            "tools-workflows-off"
                        }
                    )
                )
            })
            .collect(),
        WorkflowReply::Rule(r) => rule(l, r),
        WorkflowReply::Preview {
            rule: r,
            review,
            matches,
            phases,
        } => {
            let mut rows = rule(l, r);
            rows.push(line(
                l,
                "tools-workflows-line-stages",
                phases
                    .iter()
                    .map(|p| phase(l, *p))
                    .collect::<Vec<_>>()
                    .join(" → "),
            ));
            if let Some(b) = matches {
                rows.push(t(
                    l,
                    if *b {
                        "tools-workflows-match"
                    } else {
                        "tools-workflows-miss"
                    },
                ));
            }
            rows.push(line(l, "tools-workflows-line-review", review));
            rows
        }
        WorkflowReply::Runs { entries, .. } if entries.is_empty() => {
            vec![t(l, "tools-workflows-no-runs")]
        }
        WorkflowReply::Runs { entries, .. } => entries
            .iter()
            .map(|r| format!("{} · {} · {}", r.id, r.rule.spec.id, state(l, r.state)))
            .collect(),
        WorkflowReply::Run(r) => {
            let mut out = vec![
                line(l, "tools-workflows-line-run", r.id),
                line(l, "tools-workflows-line-artifact", r.artifact.id),
                line(l, "tools-workflows-line-rule", &r.rule.spec.id),
                line(l, "tools-workflows-line-revision", r.revision),
                state(l, r.state),
            ];
            if let Some(p) = r.stage {
                out.push(line(l, "tools-workflows-line-stage", phase(l, p)));
            }
            if let Some(err) = &r.result_code {
                out.push(line(l, "tools-workflows-line-code", err));
            }
            if let Some(outdir) = &r.extracted {
                out.push(line(l, "tools-workflows-line-target", outdir.display()));
            }
            for s in &r.history {
                out.push(format!(
                    "{} · {}",
                    phase(l, s.phase),
                    display_value(&s.result)
                ));
            }
            out
        }
    })
}
fn edit_fields(r: &Rule) -> Vec<(&'static str, String)> {
    let s = &r.spec;
    let mut fields = vec![
        ("rule", s.id.clone()),
        ("revision", r.revision.to_string()),
        ("enabled", s.enabled.to_string()),
        ("suffix", s.scope.suffix.clone()),
    ];
    if let Some(o) = &s.scope.origin {
        fields.push(("origin", o.clone()));
    }
    if let Some(d) = &s.scope.directory {
        fields.push(("directory", d.display().to_string()));
    }
    if let Some(q) = s.scope.queue {
        fields.push(("queue", q.to_string()));
    }
    if let Some(e) = &s.extract {
        fields.extend([
            ("extract-to", e.directory.display().to_string()),
            ("parts", e.parts.to_string()),
            ("max-files", e.max_files.to_string()),
            ("max-bytes", e.max_bytes.to_string()),
        ]);
    }
    if let Some(c) = &s.command {
        fields.extend([
            ("program", c.program.display().to_string()),
            ("arguments", c.arguments_json()),
            ("timeout", c.timeout_seconds.to_string()),
        ]);
    }
    if let Some(Delivery::Upload { destination, key }) = &s.upload {
        fields.extend([
            ("destination", destination.to_string()),
            ("object-key", key.clone()),
        ]);
    }
    if let Some(Delivery::Webhook { endpoint }) = &s.notify {
        fields.push(("webhook", endpoint.to_string()));
    }
    fields
}
pub fn actions(
    reply: &Reply,
    _tool: Tool,
    _values: &[String],
    locale: crate::Locale,
) -> Vec<FormAction> {
    let Reply::Workflow(reply) = reply else {
        return vec![];
    };
    let l = locale;
    let g = Group::Workflows;
    match reply {
        WorkflowReply::Artifacts {
            entries,
            before,
            rule,
        } => {
            let mut list = Vec::new();
            for item in entries {
                let a = &item.artifact;
                let name = display_value(a.path.file_name().and_then(|s| s.to_str()).unwrap_or(""));
                let id = a.id.to_string();
                let mut fields = rule.as_ref().map(edit_fields).unwrap_or_else(|| {
                    let mut f = vec![];
                    if let Some(parent) = a.path.parent() {
                        f.push(("directory", parent.display().to_string()));
                    }
                    if let Some(ext) = a.path.extension().and_then(|s| s.to_str()) {
                        f.push(("suffix", format!(".{ext}")));
                    }
                    f
                });
                fields.push(("sample", id.clone()));
                let draft = fields
                    .iter()
                    .map(|(k, v)| (*k, v.as_str()))
                    .collect::<Vec<_>>();
                list.push(domain_action(
                    g,
                    "preview",
                    line(l, "tools-workflows-preview-sample", &name),
                    &draft,
                ));
                if let Some(r) = rule
                    .as_ref()
                    .filter(|r| r.spec.enabled && item.matches_rule == Some(true))
                {
                    list.push(domain_action(
                        g,
                        "apply",
                        line(l, "tools-workflows-apply-sample", &name),
                        &[
                            ("rule", &r.spec.id),
                            ("revision", &r.revision.to_string()),
                            ("artifact", &id),
                        ],
                    ));
                } else if rule.is_none() {
                    list.push(domain_action(
                        g,
                        "apply",
                        line(l, "tools-workflows-apply-sample", &name),
                        &[("artifact", &id)],
                    ));
                }
            }
            if let Some(next) = before {
                let next = next.to_string();
                let mut fields = vec![("before", next.as_str())];
                if let Some(r) = rule {
                    fields.push(("rule", r.spec.id.as_str()));
                }
                list.push(domain_action(
                    g,
                    "artifacts",
                    t(l, "tools-workflows-more"),
                    &fields,
                ));
            }
            list
        }
        WorkflowReply::Pruned { .. } => vec![domain_action(
            g,
            "runs",
            t(l, "tools-workflows-op-runs"),
            &[],
        )],
        WorkflowReply::Rules(v) => v
            .iter()
            .map(|r| domain_action(g, "rule", r.spec.id.clone(), &[("rule", &r.spec.id)]))
            .collect(),
        WorkflowReply::Preview { review, .. } => vec![domain_action(
            g,
            "save",
            t(l, "tools-workflows-op-save"),
            &[("review", review)],
        )],
        WorkflowReply::Rule(r) => {
            let fields = edit_fields(r);
            let values = fields
                .iter()
                .map(|(k, s)| (*k, s.as_str()))
                .collect::<Vec<_>>();
            let mut list = vec![domain_action(
                g,
                "preview",
                t(l, "tools-workflows-edit"),
                &values,
            )];
            list.push(domain_action(
                g,
                "artifacts",
                t(l, "tools-workflows-select-artifact"),
                &[("rule", &r.spec.id)],
            ));
            if r.spec.enabled {
                list.push(domain_action(
                    g,
                    "apply",
                    t(l, "tools-workflows-op-apply"),
                    &[("rule", &r.spec.id), ("revision", &r.revision.to_string())],
                ));
            }
            list
        }
        WorkflowReply::Runs { entries, before } => {
            let mut list: Vec<_> = entries
                .iter()
                .map(|r| {
                    domain_action(
                        g,
                        "inspect",
                        r.id.to_string(),
                        &[("run", &r.id.to_string())],
                    )
                })
                .collect();
            if let Some(n) = before {
                list.push(domain_action(
                    g,
                    "runs",
                    t(l, "tools-workflows-more"),
                    &[("before", &n.to_string())],
                ));
            }
            list
        }
        WorkflowReply::Run(r) => {
            let id = r.id.to_string();
            let revision = r.revision.to_string();
            let mut list = vec![domain_action(
                g,
                "inspect",
                t(l, "tools-workflows-refresh"),
                &[("run", &id)],
            )];
            if r.state == RunState::NeedsPassword {
                list.push(domain_action(
                    g,
                    "password",
                    t(l, "tools-workflows-op-password"),
                    &[("run", &id), ("revision", &revision)],
                ));
            }
            for (show, d, key) in [
                (
                    matches!(
                        r.state,
                        RunState::Failed | RunState::OutcomeUnknown | RunState::WaitingParts
                    ),
                    "retry",
                    "tools-workflows-retry",
                ),
                (
                    r.state == RunState::OutcomeUnknown,
                    "accept-unknown",
                    "tools-workflows-accept",
                ),
                (
                    !matches!(
                        r.state,
                        RunState::Completed | RunState::Running | RunState::Aborted
                    ),
                    "abort",
                    "tools-workflows-abort",
                ),
            ] {
                if show {
                    list.push(domain_action(
                        g,
                        "decide",
                        t(l, key),
                        &[("run", &id), ("revision", &revision), ("decision", d)],
                    ));
                }
            }
            list
        }
    }
}
