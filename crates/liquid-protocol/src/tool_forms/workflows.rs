use super::*;
use crate::workflows::{
    Decision, Delivery, Extraction, PostCommand, RuleSpec, Scope, WorkflowRequest as W,
};

macro_rules! field {
    ($id:literal,$kind:ident,$required:literal,$default:literal) => {
        Input::new(
            $id,
            InputKind::$kind,
            $required,
            $default,
            concat!("tools-workflows-field-", $id),
        )
    };
}
const RULE: Input = field!("rule", Text, true, "");
const REV: Input = field!("revision", Number, true, "0");
const ENABLED: Input = field!("enabled", Choice, true, "true").with_choices(&["true", "false"]);
const SUFFIX: Input = field!("suffix", Text, true, "*");
const ORIGIN: Input = field!("origin", Text, false, "");
const DIRECTORY: Input = field!("directory", Directory, false, "");
const QUEUE: Input = field!("queue", Text, false, "");
const SAMPLE: Input = field!("sample", Text, false, "");
const EXTRACT: Input = field!("extract-to", Directory, false, "");
const PARTS: Input = field!("parts", Number, true, "1");
const FILES: Input = field!("max-files", Number, true, "1024");
const BYTES: Input = field!("max-bytes", Number, true, "67108864");
const PROGRAM: Input = field!("program", File, false, "");
const ARGS: Input = field!("arguments", Multiline, false, "[]");
const TIME: Input = field!("timeout", Number, true, "30");
const DEST: Input = field!("destination", Text, false, "");
const KEY: Input = field!("object-key", Text, false, "");
const HOOK: Input = field!("webhook", Text, false, "");
const RUN: Input = field!("run", Text, true, "");
pub const TOOLS: &[Tool] = &[
    tool!(Workflows, "rules", "tools-workflows-op-rules", false, &[]),
    tool!(
        Workflows,
        "artifacts",
        "tools-workflows-op-artifacts",
        false,
        &[
            field!("rule", Text, false, ""),
            field!("before", Number, false, "")
        ]
    ),
    tool!(Workflows, "rule", "tools-workflows-op-rule", false, &[RULE]),
    tool!(
        Workflows,
        "preview-extract",
        "tools-workflows-op-preview-extract",
        false,
        &[
            RULE,
            REV,
            ENABLED,
            SUFFIX,
            DIRECTORY,
            ORIGIN,
            QUEUE,
            Input {
                required: true,
                ..EXTRACT
            },
            PARTS,
            FILES,
            BYTES,
            SAMPLE
        ]
    ),
    tool!(
        Workflows,
        "preview-command",
        "tools-workflows-op-preview-command",
        false,
        &[
            RULE,
            REV,
            ENABLED,
            SUFFIX,
            DIRECTORY,
            ORIGIN,
            QUEUE,
            Input {
                required: true,
                ..PROGRAM
            },
            ARGS,
            TIME,
            SAMPLE
        ]
    ),
    tool!(
        Workflows,
        "preview",
        "tools-workflows-op-preview",
        false,
        &[
            RULE, REV, ENABLED, SUFFIX, DIRECTORY, ORIGIN, QUEUE, EXTRACT, PARTS, FILES, BYTES,
            PROGRAM, ARGS, TIME, DEST, KEY, HOOK, SAMPLE
        ]
    ),
    tool!(
        Workflows,
        "save",
        "tools-workflows-op-save",
        true,
        &[field!("review", Text, true, "")]
    ),
    tool!(
        Workflows,
        "apply",
        "tools-workflows-op-apply",
        true,
        &[RULE, REV, field!("artifact", Text, true, "")]
    ),
    tool!(
        Workflows,
        "runs",
        "tools-workflows-op-runs",
        false,
        &[field!("before", Number, false, "")]
    ),
    tool!(
        Workflows,
        "inspect",
        "tools-workflows-op-inspect",
        false,
        &[RUN]
    ),
    tool!(
        Workflows,
        "password",
        "tools-workflows-op-password",
        true,
        &[RUN, REV, field!("password", Secret, true, "")]
    ),
    tool!(
        Workflows,
        "decide",
        "tools-workflows-op-decide",
        true,
        &[
            RUN,
            REV,
            field!("decision", Choice, true, "abort").with_choices(&[
                "abort",
                "retry",
                "accept-unknown"
            ])
        ]
    ),
    tool!(
        Workflows,
        "prune",
        "tools-workflows-op-prune",
        true,
        &[field!("keep-days", Number, true, "30")]
    ),
];
pub fn command(op: &str, v: &FormValues<'_>) -> Result<Command, FormError> {
    let optional_id = |key: &'static str| v.opt(key).map(|_| v.checked_uuid(key)).transpose();
    let arg = |key: &str| v.get(key).to_owned();
    let r = match op {
        "rules" => W::Rules,
        "artifacts" => W::Artifacts {
            before: v
                .opt("before")
                .map(|_| v.checked_number("before"))
                .transpose()?,
            rule: v.opt("rule"),
        },
        "prune" => W::Prune {
            keep_days: v.checked_number("keep-days")?,
        },
        "rule" => W::GetRule { id: arg("rule") },
        "preview" | "preview-extract" | "preview-command" => {
            let extract = v
                .opt("extract-to")
                .map(|_| {
                    Ok::<_, FormError>(Extraction {
                        directory: v.checked_path("extract-to")?,
                        parts: v.checked_number("parts")?,
                        max_files: v.checked_number("max-files")?,
                        max_bytes: v.checked_number("max-bytes")?,
                    })
                })
                .transpose()?;
            let command = v
                .opt("program")
                .map(|_| {
                    Ok::<_, FormError>(PostCommand {
                        program: v.checked_path("program")?,
                        args: serde_json::from_str(v.get("arguments"))
                            .map_err(|_| FormError::JsonArgs)?,
                        timeout_seconds: v.checked_number("timeout")?,
                    })
                })
                .transpose()?;
            let upload = optional_id("destination")?.map(|destination| Delivery::Upload {
                destination,
                key: arg("object-key"),
            });
            let notify = optional_id("webhook")?.map(|endpoint| Delivery::Webhook { endpoint });
            let enabled = v.get("enabled").parse().map_err(|_| FormError::Boolean)?;
            W::Preview {
                rule: Box::new(RuleSpec {
                    id: arg("rule"),
                    enabled,
                    scope: Scope {
                        suffix: arg("suffix"),
                        origin: v.opt("origin"),
                        directory: v
                            .opt("directory")
                            .map(|_| v.checked_path("directory"))
                            .transpose()?,
                        queue: optional_id("queue")?,
                    },
                    extract,
                    command,
                    upload,
                    notify,
                }),
                expected_revision: v.checked_number("revision")?,
                sample: optional_id("sample")?,
            }
        }
        "save" => W::Save {
            review: arg("review"),
        },
        "apply" => W::Apply {
            rule: arg("rule"),
            expected_revision: v.checked_number("revision")?,
            artifact: v.checked_uuid("artifact")?,
        },
        "runs" => W::Runs {
            before: v
                .opt("before")
                .map(|_| v.checked_number("before"))
                .transpose()?,
        },
        "inspect" => W::Inspect {
            id: v.checked_uuid("run")?,
        },
        "password" => W::Password {
            id: v.checked_uuid("run")?,
            revision: v.checked_number("revision")?,
            password: SecretToken::new(arg("password")),
        },
        "decide" => W::Decide {
            id: v.checked_uuid("run")?,
            revision: v.checked_number("revision")?,
            decision: match v.get("decision") {
                "abort" => Decision::Abort,
                "retry" => Decision::Retry,
                "accept-unknown" => Decision::AcceptUnknown,
                _ => return Err(FormError::WorkflowDecision),
            },
        },
        _ => return Err(FormError::UnknownWorkflow),
    };
    Ok(Command::Workflow(r))
}
