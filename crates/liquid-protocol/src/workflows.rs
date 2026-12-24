//! Profile-local rules. Published artifacts are supplied by the daemon, never by a feed.
use crate::{Uuid, providers::SecretToken};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishedArtifact {
    pub id: Uuid,
    pub published_ms: i64,
    pub path: PathBuf,
    pub sha256: String,
    pub origin: Option<String>,
    pub queue: Option<Uuid>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    pub artifact: PublishedArtifact,
    pub matches_rule: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scope {
    pub suffix: String,
    pub origin: Option<String>,
    pub directory: Option<PathBuf>,
    pub queue: Option<Uuid>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Extraction {
    pub directory: PathBuf,
    pub parts: u8,
    pub max_files: u32,
    pub max_bytes: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub timeout_seconds: u16,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "delivery", rename_all = "snake_case")]
pub enum Delivery {
    Upload { destination: Uuid, key: String },
    Webhook { endpoint: Uuid },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleSpec {
    pub id: String,
    pub enabled: bool,
    pub scope: Scope,
    pub extract: Option<Extraction>,
    pub command: Option<PostCommand>,
    pub upload: Option<Delivery>,
    pub notify: Option<Delivery>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub spec: RuleSpec,
    pub revision: u64,
    /// Pin of the executable reviewed by the user, when a command is configured.
    pub executable_sha256: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Extract,
    Command,
    Upload,
    Notify,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Queued,
    Running,
    WaitingParts,
    NeedsPassword,
    WaitingDelivery,
    Failed,
    OutcomeUnknown,
    Completed,
    Aborted,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepReceipt {
    pub phase: Phase,
    pub result: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowRun {
    pub id: Uuid,
    pub artifact: PublishedArtifact,
    pub rule: Rule,
    pub stage: Option<Phase>,
    pub state: RunState,
    pub revision: u64,
    pub result_code: Option<String>,
    pub extracted: Option<PathBuf>,
    pub history: Vec<StepReceipt>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Retry,
    AcceptUnknown,
    Abort,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "workflow_op", rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkflowRequest {
    Rules,
    Artifacts {
        before: Option<i64>,
        rule: Option<String>,
    },
    Prune {
        keep_days: u16,
    },
    GetRule {
        id: String,
    },
    Preview {
        rule: Box<RuleSpec>,
        expected_revision: u64,
        sample: Option<Uuid>,
    },
    Save {
        review: String,
    },
    /// Explicitly apply an existing rule to a previously published root artifact.
    Apply {
        rule: String,
        expected_revision: u64,
        artifact: Uuid,
    },
    Runs {
        before: Option<i64>,
    },
    Inspect {
        id: Uuid,
    },
    Password {
        id: Uuid,
        revision: u64,
        password: SecretToken,
    },
    Decide {
        id: Uuid,
        revision: u64,
        decision: Decision,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum WorkflowReply {
    Artifacts {
        entries: Vec<Candidate>,
        before: Option<i64>,
        rule: Option<Rule>,
    },
    Pruned {
        runs: u32,
        artifacts: u32,
        before_ms: i64,
    },
    Rules(Vec<Rule>),
    Rule(Rule),
    Preview {
        rule: Rule,
        review: String,
        matches: Option<bool>,
        phases: Vec<Phase>,
    },
    Runs {
        entries: Vec<WorkflowRun>,
        before: Option<i64>,
    },
    Run(WorkflowRun),
}

impl PostCommand {
    pub fn arguments_json(&self) -> String {
        serde_json::to_string(&self.args).expect("strings serialize as JSON")
    }
}
