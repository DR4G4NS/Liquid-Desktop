//! Native, bounded batch review. Only UI state lives here; the daemon owns
//! drafts, revisions, acceptance, source URLs and all transfer execution.
use crate::path_field::{PathField, PathKind, PathPicker};
use std::{ops::Range, path::PathBuf};
#[path = "external_drop.rs"]
mod external_drop;
#[path = "links_packages.rs"]
mod packages;
pub(crate) use external_drop::DropIssue;

use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{InputEvent, InputState, Textarea, TextareaState},
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    Command, Snapshot, StartMode, TransferMode, TransferPolicy, Uuid,
    batch::{
        Batch, BatchDirectory, BatchEntry, BatchEntryPatch, BatchEntryStatus, BatchJob,
        BatchJobRef, BatchOperation, BatchQueueOptions, BatchSummary, MAX_BATCH_NAME_BYTES,
        MAX_BATCH_TEXT_BYTES, current_job, projected_job,
    },
    batch_input::BatchInputError,
    batch_input::MAX_IMPORT_FILES,
    client::{BatchOutcome, ClientView, FileImportWorker},
    controls::ControlFailure,
    queues::{OptionOrigin, QueuePlacement, QueueSummary},
};

use crate::{
    imports::{ImportCapture, ImportIssue, ImportMode},
    locale::Language,
    options::{self, PolicyDraft, PolicyValues},
    queues::QueueChoice,
    theme::*,
};

fn locale(lang: Language) -> Locale {
    lang
}
fn ltext(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(lang), key)
}
fn lformat(lang: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(locale(lang), key, args)
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum LinksError {
    Local(&'static str),
    Input(BatchInputError),
    Capture(DropIssue),
    Control(ControlFailure),
    InvalidOptions,
    Technical(String),
}
impl LinksError {
    fn text(&self, lang: Language) -> String {
        match self {
            Self::Local(key) => ltext(lang, key),
            Self::Input(error) => liquid_i18n::batch_input_error(locale(lang), error),
            Self::Capture(issue) => issue.message(lang),
            Self::Control(error) => liquid_i18n::batch_failure(locale(lang), error),
            Self::InvalidOptions => options::invalid_options(lang),
            Self::Technical(value) => {
                liquid_i18n::control_failure(locale(lang), &ControlFailure::local(value, false))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LinksNotice {
    Local(&'static str),
    Imported(u8),
    Submission {
        accepted: usize,
        started: usize,
        existing: usize,
        rejected: usize,
    },
}
impl LinksNotice {
    fn text(&self, lang: Language) -> String {
        match self {
            Self::Local(key) => ltext(lang, key),
            Self::Imported(files) => lformat(
                lang,
                "links-gui-import-complete",
                &[("files", Arg::Number(u16::from(*files)))],
            ),
            Self::Submission {
                accepted,
                started,
                existing,
                rejected,
            } => lformat(
                lang,
                "links-gui-submission-summary",
                &[
                    ("accepted", Arg::Text(&accepted.to_string())),
                    ("started", Arg::Text(&started.to_string())),
                    ("existing", Arg::Text(&existing.to_string())),
                    ("rejected", Arg::Text(&rejected.to_string())),
                ],
            ),
        }
    }
}

fn policy_summary(policy: &TransferPolicy, lang: Language) -> String {
    let rate = policy
        .bytes_per_second
        .map(|rate| liquid_i18n::bandwidth_cap(locale(lang), Some(rate)))
        .unwrap_or_else(|| ltext(lang, "links-gui-no-own-cap-aggregate"));
    lformat(
        lang,
        "links-gui-policy-summary",
        &[
            (
                "mode",
                Arg::Message(&liquid_i18n::transfer_mode(locale(lang), policy.mode)),
            ),
            ("streams", Arg::Number(policy.max_streams)),
            ("rate", Arg::Message(&rate)),
        ],
    )
}

fn queue_preview_text(
    choice: &QueueChoice,
    policy: Option<&TransferPolicy>,
    lang: Language,
) -> String {
    let policy = policy.unwrap_or(&choice.effective_policy);
    let text = lformat(
        lang,
        "links-gui-queue-preview",
        &[
            (
                "name",
                Arg::Message(&liquid_i18n::display_value(&choice.name)),
            ),
            (
                "revision",
                Arg::Text(&choice.selection.expected_revision.to_string()),
            ),
            (
                "priority",
                Arg::Message(&liquid_i18n::priority(locale(lang), choice.priority)),
            ),
            (
                "origin",
                Arg::Message(&if choice.inherit_policy {
                    liquid_i18n::option_origin(locale(lang), choice.policy_origin)
                } else {
                    ltext(lang, "links-gui-custom-policy")
                }),
            ),
            ("policy", Arg::Message(&policy_summary(policy, lang))),
        ],
    );
    // When all values have the same source the summary already names it.
    // Mixed sources must remain individually attributable before submission.
    if let Some(resolved) = choice.resolved.as_ref().filter(|resolved| {
        resolved.origins.summary() == OptionOrigin::Mixed
            || resolved.origins.summary() != choice.policy_origin
    }) {
        lformat(
            lang,
            "links-gui-with-sources",
            &[
                ("summary", Arg::Message(&text)),
                (
                    "sources",
                    Arg::Message(
                        &liquid_i18n::source_lines(locale(lang), &resolved.origins).join(" / "),
                    ),
                ),
            ],
        )
    } else {
        text
    }
}

fn receipt_message(receipt: &liquid_protocol::library::RetiredRecord, lang: Language) -> String {
    lformat(
        lang,
        "links-gui-retired-receipt",
        &[
            ("id", Arg::Text(&receipt.id.to_string())),
            (
                "previous",
                Arg::Text(&receipt.previous_revision.to_string()),
            ),
            ("revision", Arg::Text(&receipt.revision.to_string())),
            ("sequence", Arg::Text(&receipt.sequence.to_string())),
        ],
    )
}

fn job_details(job: &liquid_protocol::batch::BatchJob, lang: Language) -> String {
    lformat(
        lang,
        "links-gui-job-details",
        &[
            ("revision", Arg::Text(&job.revision.to_string())),
            (
                "state",
                Arg::Message(&liquid_i18n::job_state(locale(lang), &job.state)),
            ),
            ("policy", Arg::Message(&policy_summary(&job.policy, lang))),
            (
                "destination",
                Arg::Message(&liquid_i18n::display_value(
                    &job.destination.to_string_lossy(),
                )),
            ),
        ],
    )
}

actions!(
    liquid_links,
    [
        NextEntry,
        PreviousEntry,
        ToggleEntry,
        EditEntry,
        ReviewLinks,
        ImportFiles
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", NextEntry, Some("LiquidBatchList")),
        KeyBinding::new("up", PreviousEntry, Some("LiquidBatchList")),
        KeyBinding::new("space", ToggleEntry, Some("LiquidBatchList")),
        KeyBinding::new("enter", EditEntry, Some("LiquidBatchList")),
        KeyBinding::new("ctrl-enter", ReviewLinks, Some("LiquidBatchCapture")),
        KeyBinding::new("ctrl-o", ImportFiles, Some("LiquidLinks")),
    ]);
}

#[derive(Clone)]
pub enum LinksEvent {
    Send(Box<Command>),
    OpenJob(Uuid),
    OpenReceipt(liquid_protocol::library::RetiredRecord),
    ChooseQueue {
        previous: Option<Box<QueueChoice>>,
        reviewing: bool,
        batch: Option<(Uuid, u64)>,
    },
}

#[derive(Clone)]
struct CaptureIntent {
    text: String,
    directory: PathBuf,
    name: String,
    key: Uuid,
    queue_options: Option<BatchQueueOptions>,
    inherit_directory: bool,
}

impl CaptureIntent {
    fn for_draft(text: String, directory: PathBuf, name: String, previous: Option<&Self>) -> Self {
        let key = previous
            .filter(|old| old.text == text && old.directory == directory && old.name == name)
            .map(|old| old.key)
            .unwrap_or_else(Uuid::new_v4);
        Self {
            text,
            directory,
            name,
            key,
            queue_options: None,
            inherit_directory: false,
        }
    }
    fn command(&self) -> Command {
        if let Some(options) = &self.queue_options {
            return Command::CreateBatchToQueue {
                text: self.text.clone(),
                directory: if self.inherit_directory {
                    BatchDirectory::Inherited
                } else {
                    BatchDirectory::Explicit {
                        path: self.directory.clone(),
                    }
                },
                name: self.name.clone(),
                idempotency_key: self.key,
                options: options.clone(),
            };
        }
        Command::CreateBatch {
            text: self.text.clone(),
            directory: self.directory.clone(),
            name: self.name.clone(),
            idempotency_key: self.key,
        }
    }
    fn with_queue(
        mut self,
        options: Option<BatchQueueOptions>,
        inherit_directory: bool,
        previous: Option<&Self>,
    ) -> Self {
        self.key = previous
            .filter(|old| {
                old.text == self.text
                    && old.directory == self.directory
                    && old.name == self.name
                    && old.queue_options == options
                    && old.inherit_directory == inherit_directory
            })
            .map(|old| old.key)
            .unwrap_or_else(Uuid::new_v4);
        self.queue_options = options;
        self.inherit_directory = inherit_directory;
        self
    }
}

#[derive(Clone, Copy)]
enum QueueTarget {
    Capture,
    Review { id: Uuid, revision: u64 },
}

#[derive(Clone)]
struct QueueConfiguration {
    id: Uuid,
    revision: u64,
    name: String,
    choice: QueueChoice,
}
impl QueueConfiguration {
    fn rebased(&self, current: &Batch) -> Option<Self> {
        (current.id == self.id && current.entries.iter().any(|entry| entry.job_id.is_none())).then(
            || Self {
                id: self.id,
                revision: current.revision,
                name: current.name.clone(),
                choice: self.choice.clone(),
            },
        )
    }
    fn command_for(&self, current: &Batch, policy: Option<TransferPolicy>) -> Option<Command> {
        (current.id == self.id
            && current.revision == self.revision
            && current.entries.iter().any(|e| e.job_id.is_none())
            && (self.choice.inherit_policy
                || self.choice.fields.is_some()
                || self.choice.patch.is_some()
                || policy.is_some()))
        .then_some(Command::ConfigureBatchQueue {
            id: self.id,
            expected_revision: self.revision,
            options: BatchQueueOptions {
                fields: self.choice.fields.clone(),
                patch: self.choice.patch.clone(),
                configuration_stamp: self.choice.resolved.as_ref().map(|r| r.stamp.clone()),
                selection: self.choice.selection,
                priority: self.choice.priority,
                policy_override: if self.choice.inherit_policy
                    || self.choice.fields.is_some()
                    || self.choice.patch.is_some()
                {
                    None
                } else {
                    policy
                },
            },
            inherit_directory: self.choice.inherit_directory,
        })
    }
}

fn complete_capture_intent(
    intent: &mut Option<CaptureIntent>,
    operation: Option<BatchOperation>,
    result: &Result<Option<Batch>, ControlFailure>,
) {
    // A successful Create finishes this intention. Repeating the same text
    // later is a new batch; only ambiguous/failed replies retain the old key.
    if matches!(result, Ok(Some(_)))
        && matches!(operation, Some(BatchOperation::Create { key }) if intent.as_ref().is_some_and(|intent| intent.key == key))
    {
        *intent = None;
    }
}

#[derive(Clone)]
struct PendingBatch {
    operation: BatchOperation,
    after: Option<u64>,
    replace_editor: bool,
}

impl PendingBatch {
    fn outcome(&self, outcome: &BatchOutcome) -> Option<Result<Option<Batch>, ControlFailure>> {
        (self.operation == outcome.operation
            && self
                .after
                .is_some_and(|after| outcome.completed_command > after))
        .then(|| outcome.result.clone())
    }
}

#[derive(Clone)]
struct RemoveConfirmation {
    id: Uuid,
    revision: u64,
    name: String,
    accepted: usize,
}

impl RemoveConfirmation {
    fn command(&self, current: &Batch) -> Option<Command> {
        (self.id == current.id && self.revision == current.revision).then_some(
            Command::RemoveBatch {
                id: self.id,
                expected_revision: self.revision,
            },
        )
    }
}

fn links_observation_current(view: &ClientView) -> bool {
    use liquid_protocol::{
        batch::{MAX_BATCH_ENTRIES, MAX_BATCHES},
        options::{MAX_TRANSFER_PROFILES, validate_directory},
        queues::MAX_QUEUES,
    };
    let snapshot = &view.snapshot;
    if !view.snapshot_current()
        || snapshot.transfer_defaults.validate().is_err()
        || snapshot.transfer_defaults.revision == 0
        || snapshot.transfer_profiles.len() > MAX_TRANSFER_PROFILES
        || snapshot.queues.len() > MAX_QUEUES
        || snapshot.batches.len() > MAX_BATCHES
        || !snapshot
            .queues
            .iter()
            .any(|summary| summary.queue.id == liquid_protocol::queues::GENERAL_QUEUE_ID)
    {
        return false;
    }
    for (index, summary) in snapshot.transfer_profiles.iter().enumerate() {
        let profile = &summary.profile;
        if profile.id.is_nil()
            || profile.revision == 0
            || profile.config.validate().is_err()
            || summary.policy.validate().is_err()
            || summary
                .directory
                .as_ref()
                .is_some_and(|path| validate_directory(path).is_err())
            || snapshot.transfer_profiles[..index]
                .iter()
                .any(|old| old.profile.id == profile.id)
        {
            return false;
        }
    }
    for (index, summary) in snapshot.queues.iter().enumerate() {
        let queue = &summary.queue;
        if queue.id.is_nil()
            || queue.revision == 0
            || queue.config.validate().is_err()
            || summary.effective_policy.validate().is_err()
            || snapshot.queues[..index]
                .iter()
                .any(|old| old.queue.id == queue.id)
        {
            return false;
        }
        let selected_profile = if let Some(id) = queue.config.profile {
            let Some(profile) = snapshot
                .transfer_profiles
                .iter()
                .find(|value| value.profile.id == id)
            else {
                return false;
            };
            Some(liquid_protocol::options::ProfileSelection {
                id,
                revision: profile.profile.revision,
            })
        } else {
            None
        };
        if let Some(resolved) = &summary.resolved
            && (resolved.policy.validate().is_err()
                || resolved.policy != summary.effective_policy
                // QueueConfig permits legacy absolute directory paths up to4096B;
                // a resolved value must not inherit the newer512B override limit.
                || resolved.directory.as_ref().is_some_and(|path|
                    !path.is_absolute() || path.to_string_lossy().len()>4096)
                || resolved.stamp.global_revision != snapshot.transfer_defaults.revision
                || resolved.stamp.queue != queue.selection()
                || resolved.stamp.profile != selected_profile)
        {
            return false;
        }
    }
    for (index, batch) in snapshot.batches.iter().enumerate() {
        if batch.id.is_nil()
            || batch.revision == 0
            || usize::from(batch.entries) > MAX_BATCH_ENTRIES
            || batch.selected > batch.entries
            || batch.accepted > batch.entries
            || snapshot.batches[..index]
                .iter()
                .any(|old| old.id == batch.id)
        {
            return false;
        }
    }
    true
}
struct LinksObservation {
    current: bool,
    changed: bool,
}
fn adopt_links_lists(
    queues: &mut Vec<QueueSummary>,
    batches: &mut Vec<BatchSummary>,
    view: &ClientView,
) -> LinksObservation {
    if !links_observation_current(view) {
        return LinksObservation {
            current: false,
            changed: false,
        };
    }
    let changed = queues.len() != view.snapshot.queues.len()
        || queues
            .iter()
            .zip(&view.snapshot.queues)
            .any(|(old, new)| old.queue != new.queue || old.resolved != new.resolved)
        || !same_summaries(batches, &view.snapshot.batches);
    if changed {
        *queues = view.snapshot.queues.clone();
        *batches = view.snapshot.batches.clone();
    }
    LinksObservation {
        current: true,
        changed,
    }
}

pub struct LinksView {
    packages: packages::Panel,
    package_label: Entity<InputState>,
    lang: Language,
    connected: bool,
    summaries: Vec<BatchSummary>,
    text: Entity<TextareaState>,
    package: Entity<InputState>,
    directory: Entity<InputState>,
    last_valid_text: String,
    capture_intent: Option<CaptureIntent>,
    capture_queue: Option<QueueChoice>,
    capture_initialized: bool,
    capture_edited: bool,
    capture_policy: PolicyDraft,
    configure_policy: PolicyDraft,
    queue_summaries: Vec<QueueSummary>,
    queue_target: Option<QueueTarget>,
    queue_configuration: Option<QueueConfiguration>,
    queue_refresh_after_inspect: bool,
    import_worker: Option<FileImportWorker>,
    import_capture: ImportCapture,
    import_mode: ImportMode,
    import_path: Entity<InputState>,
    show_import_path: bool,
    picking_import: bool,
    picker: PathPicker,
    import_origin: (bool, bool),
    _import_picker: Option<Task<()>>,
    current: Option<Batch>,
    selected_entry: Option<u16>,
    editor_name: Entity<InputState>,
    editor_directory: Entity<InputState>,
    editor_url: Entity<InputState>,
    show_review: bool,
    show_editor: bool,
    pending: Option<PendingBatch>,
    retry: Option<Command>,
    removal: Option<RemoveConfirmation>,
    error: Option<LinksError>,
    file_error: bool,
    notice: Option<LinksNotice>,
    root_focus: FocusHandle,
    list_focus: FocusHandle,
    scroll: UniformListScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<LinksEvent> for LinksView {}

impl LinksView {
    #[cfg(all(test, feature = "headless-drop-tests"))]
    pub(crate) fn capture_field(&self) -> Entity<TextareaState> {
        self.text.clone()
    }

    pub fn new(lang: Language, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| {
            TextareaState::new(window, cx).rows(4).placeholder(ltext(
                lang,
                "links-gui-one-link-per-line-pasting-does-not-start-downloads",
            ))
        });
        let package = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(ltext(lang, "links-gui-package-name"))
                .validate(|value, _| {
                    value.len() <= MAX_BATCH_NAME_BYTES && !value.chars().any(char::is_control)
                })
        });
        let directory = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(ltext(lang, "links-gui-existing-destination-directory"))
                .validate(|value, _| value.len() <= 4096 && !value.chars().any(char::is_control))
        });
        let editor_name = cx.new(|cx| {
            InputState::new(window, cx)
                .validate(|value, _| value.len() <= 255 && !value.chars().any(char::is_control))
        });
        let import_path = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(ltext(lang, "links-gui-utf-8-file-path"))
                .validate(|value, _| value.len() <= 4096 && !value.chars().any(char::is_control))
        });
        let editor_directory = cx.new(|cx| {
            InputState::new(window, cx)
                .validate(|value, _| value.len() <= 4096 && !value.chars().any(char::is_control))
        });
        let editor_url = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(ltext(
                    lang,
                    "links-gui-leave-empty-to-keep-the-private-link",
                ))
                .validate(|value, _| {
                    value.len() <= 16 * 1024 && !value.chars().any(char::is_control)
                })
        });
        let capture_policy = PolicyDraft::new(&TransferPolicy::default(), window, cx);
        let configure_policy = PolicyDraft::new(&TransferPolicy::default(), window, cx);
        let subscriptions = vec![
            cx.subscribe(&capture_policy.streams, |_, _, _: &InputEvent, cx| {
                cx.notify()
            }),
            cx.subscribe(&capture_policy.rate, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&configure_policy.streams, |_, _, _: &InputEvent, cx| {
                cx.notify()
            }),
            cx.subscribe(&configure_policy.rate, |_, _, _: &InputEvent, cx| {
                cx.notify()
            }),
            cx.subscribe(&package, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.capture_edited = true;
                    cx.notify();
                }
            }),
            cx.subscribe(&directory, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.capture_edited = true;
                    cx.notify();
                }
            }),
            cx.subscribe_in(&text, window, |this, state, event, window, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                this.capture_edited = true;
                let value = state.read(cx).value().to_string();
                if valid_capture(&value) {
                    this.last_valid_text = value;
                } else {
                    let previous = this.last_valid_text.clone();
                    this.text
                        .update(cx, |state, cx| state.set_value(previous, window, cx));
                    this.error = Some(LinksError::Local(
                        "links-gui-a-batch-accepts-at-most-64-kib-of-text-without-nul",
                    ));
                }
                cx.notify();
            }),
            cx.subscribe(&editor_name, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&editor_directory, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe(&editor_url, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.subscribe_in(
                &import_path,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.import_manual(window, cx);
                    }
                },
            ),
        ];
        Self {
            lang,
            packages: Default::default(),
            package_label: cx.new(|cx| InputState::new(window, cx).validate(|s, _| s.len() <= 128)),
            connected: false,
            summaries: vec![],
            text,
            package,
            directory,
            last_valid_text: String::new(),
            capture_intent: None,
            capture_queue: None,
            capture_initialized: false,
            capture_edited: false,
            capture_policy,
            configure_policy,
            queue_summaries: vec![],
            queue_target: None,
            queue_configuration: None,
            queue_refresh_after_inspect: false,
            import_worker: None,
            import_capture: ImportCapture::default(),
            import_mode: ImportMode::Append,
            import_path,
            show_import_path: false,
            picking_import: false,
            picker: PathPicker::default(),
            import_origin: (false, false),
            _import_picker: None,
            current: None,
            selected_entry: None,
            editor_name,
            editor_directory,
            editor_url,
            show_review: false,
            show_editor: false,
            pending: None,
            retry: None,
            removal: None,
            error: None,
            file_error: false,
            notice: None,
            root_focus: cx.focus_handle(),
            list_focus: cx.focus_handle().tab_stop(true),
            scroll: UniformListScrollHandle::new(),
            _subscriptions: subscriptions,
        }
    }

    pub fn sync(&mut self, view: &ClientView, window: &mut Window, cx: &mut Context<Self>) {
        self.poll_import(window, cx);
        let observation = adopt_links_lists(&mut self.queue_summaries, &mut self.summaries, view);
        let mut changed = self.connected != observation.current || observation.changed;
        self.connected = observation.current;
        let pristine = !self.capture_edited
            && !self.import_busy()
            && self.capture_intent.is_none()
            && !self.show_review;
        if crate::queues::adopt_initial_choice(
            &mut self.capture_initialized,
            pristine,
            observation.current,
            &mut self.capture_queue,
            &self.queue_summaries,
        ) {
            cx.notify();
        }
        let receipts =
            view.last_retirement
                .as_ref()
                .and_then(|outcome| outcome.result.as_ref().ok())
                .into_iter()
                .chain(view.last_add.as_ref().and_then(|outcome| {
                    match outcome.result.as_ref().ok()? {
                        liquid_protocol::library::AddAcceptance::Retired(receipt) => Some(receipt),
                        _ => None,
                    }
                }))
                .chain(view.last_inspection.as_ref().and_then(|outcome| {
                    match outcome.result.as_ref().ok()? {
                        liquid_protocol::inspection::InspectionRecord::Retired(receipt) => {
                            Some(receipt)
                        }
                        _ => None,
                    }
                }));
        if let Some(batch) = &mut self.current {
            for receipt in receipts {
                for entry in &mut batch.entries {
                    if entry.job_id == Some(receipt.id)
                        && entry.retired_record.as_ref() != Some(receipt)
                    {
                        entry.retired_record = Some(receipt.clone());
                        entry.current_job = None;
                        changed = true;
                    }
                }
            }
        }
        let outcome = view.last_batch.as_ref().and_then(|outcome| {
            self.pending
                .as_ref()
                .and_then(|pending| pending.outcome(outcome))
        });
        if let Some(outcome) = outcome {
            self.file_error = false;
            let pending = self.pending.take();
            let replace_editor = pending
                .as_ref()
                .is_some_and(|pending| pending.replace_editor);
            let operation = pending.map(|pending| pending.operation);
            complete_capture_intent(&mut self.capture_intent, operation, &outcome);
            match outcome {
                Ok(Some(batch)) => {
                    self.notice = Some(match operation {
                        Some(BatchOperation::Create { .. }) => LinksNotice::Local(
                            "links-gui-batch-prepared-for-review-no-downloads-have-been-started",
                        ),
                        Some(BatchOperation::Submit { .. }) => submission_notice(&batch),
                        Some(BatchOperation::Patch { .. }) => {
                            LinksNotice::Local("links-gui-review-changes-saved")
                        }
                        Some(BatchOperation::ConfigureQueue { .. }) => LinksNotice::Local(
                            "links-gui-pending-entry-options-saved-accepted-jobs-keep-their-configuration",
                        ),
                        _ => LinksNotice::Local("links-gui-batch-restored-from-the-daemon"),
                    });
                    self.selected_entry = self
                        .selected_entry
                        .filter(|id| batch.entries.iter().any(|entry| entry.id == *id))
                        .or_else(|| batch.entries.first().map(|entry| entry.id));
                    let refresh_queue = self.queue_refresh_after_inspect
                        && matches!(operation, Some(BatchOperation::Inspect { .. }))
                        && self
                            .queue_configuration
                            .as_ref()
                            .is_some_and(|c| c.id == batch.id);
                    self.current = Some(batch);
                    if !refresh_queue {
                        self.queue_configuration = None;
                    }
                    self.show_review = true;
                    self.removal = None;
                    self.error = None;
                    self.retry = None;
                    if replace_editor {
                        self.load_editor(window, cx);
                    }
                    if refresh_queue {
                        self.queue_refresh_after_inspect = false;
                        self.open_staged_picker(cx);
                    }
                }
                Ok(None) if matches!(operation, Some(BatchOperation::Remove { .. })) => {
                    self.current = None;
                    self.selected_entry = None;
                    self.removal = None;
                    self.show_review = false;
                    self.show_editor = false;
                    self.error = None;
                    self.retry = None;
                    self.notice = Some(LinksNotice::Local(
                        "links-gui-batch-removed-jobs-and-files-are-kept",
                    ));
                }
                Ok(None) => {
                    self.error = Some(LinksError::Local(
                        "links-gui-the-daemon-did-not-return-the-expected-review-reload-the-batch",
                    ))
                }
                Err(error) => self.error = Some(LinksError::Control(error)),
            }
            cx.notify();
        } else if changed {
            cx.notify();
        }
        if observation.current
            && let Some(batch) = &mut self.current
            && sync_batch_jobs(batch, &view.snapshot)
        {
            cx.notify();
        }
        self.sync_packages(view, cx);
    }

    pub fn command_sent(&mut self, after: u64, cx: &mut Context<Self>) {
        if let Some(p) = &mut self.packages.pending {
            p.sequence = Some(after.wrapping_add(1));
        }
        if let Some(pending) = &mut self.pending {
            pending.after = Some(after);
        }
        cx.notify();
    }

    pub fn operation_pending(&self) -> bool {
        self.pending.is_some() || self.packages.pending.is_some()
    }

    fn input_busy(&self) -> bool {
        self.picking_import || self.picker.busy() || self.import_capture.is_pending()
    }

    fn import_busy(&self) -> bool {
        self.input_busy()
            || self
                .import_worker
                .as_ref()
                .is_some_and(FileImportWorker::is_busy)
    }
    fn drop_capture_state(
        &self,
        route_occupied: bool,
        cx: &Context<Self>,
    ) -> external_drop::CaptureState {
        external_drop::CaptureState {
            route_occupied,
            pending_or_frozen: self.operation_pending()
                || self.capture_intent.is_some()
                || self.retry.is_some()
                || self.packages.protects_drop(),
            editing: self.show_editor
                || self.editor_dirty(cx)
                || self.queue_target.is_some()
                || self.queue_configuration.is_some()
                || self.removal.is_some()
                || self.show_import_path,
            importing: self.import_busy(),
        }
    }
    /// Native external URL drops have no queue, policy, destination or acceptance
    /// authority. Only the capture text and its local presentation change.
    pub(crate) fn prepare_external_links(
        &mut self,
        offer: &ExternalLinkDrop,
        route_occupied: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), DropIssue> {
        let state = self.drop_capture_state(route_occupied, cx);
        let value = external_drop::compose(state, &self.text.read(cx).value(), offer)?;
        self.capture_edited = true;
        self.last_valid_text = value.clone();
        self.text
            .update(cx, |input, cx| input.set_value(value, window, cx));
        self.show_review = false;
        self.show_editor = false;
        self.error = None;
        self.file_error = false;
        self.notice = Some(LinksNotice::Local("links-gui-drop-prepared"));
        cx.notify();
        Ok(())
    }

    pub(crate) fn append_clipboard(
        &mut self,
        link: &str,
        occupied: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let offer = ExternalLinkDrop::Links(vec![link.to_owned()]);
        match self.prepare_external_links(&offer, occupied, window, cx) {
            Ok(()) => {
                self.notice = Some(LinksNotice::Local("clipboard-added"));
                self.text.read(cx).focus_handle(cx).focus(window, cx);
                true
            }
            Err(issue) => {
                self.error = Some(LinksError::Capture(issue));
                cx.notify();
                false
            }
        }
    }

    /// Local input loading deliberately does not count as an IPC operation.
    /// Downloads remain controllable through the independent command worker.
    /// File drops always append; Replace is an explicit choice in the picker/path flow.
    pub fn import_paths(
        &mut self,
        paths: &[PathBuf],
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.drop_capture_state(false, cx).occupied() {
            self.file_error = true;
            self.error = Some(LinksError::Local(
                "links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before",
            ));
            cx.notify();
            return false;
        }
        self.start_import(paths, ImportMode::Append, cx)
    }

    fn start_import(
        &mut self,
        paths: &[PathBuf],
        mode: ImportMode,
        cx: &mut Context<Self>,
    ) -> bool {
        if paths.is_empty() {
            return false;
        }
        if self.pending.is_some()
            || self.import_busy()
            || self.editor_dirty(cx)
            || self.queue_configuration.is_some()
        {
            self.file_error = true;
            self.error = Some(LinksError::Local(
                "links-gui-wait-for-the-current-operation-or-save-discard-the-edit-before",
            ));
            cx.notify();
            return false;
        }
        if paths.len() > MAX_IMPORT_FILES {
            self.file_error = true;
            self.error = Some(LinksError::Local(
                "links-gui-select-at-most-8-utf-8-link-files-none-were-loaded",
            ));
            cx.notify();
            return false;
        }
        if self.import_worker.is_none() {
            match FileImportWorker::spawn() {
                Ok(worker) => self.import_worker = Some(worker),
                Err(error) => {
                    self.file_error = true;
                    self.error = Some(LinksError::Input(error));
                    cx.notify();
                    return false;
                }
            }
        }
        let id = Uuid::new_v4();
        match self
            .import_worker
            .as_ref()
            .unwrap()
            .read(id, paths.to_vec())
        {
            Ok(()) => {
                self.capture_edited = true;
                self.import_capture
                    .begin(id, self.text.read(cx).value().to_string(), mode);
                self.import_mode = mode;
                self.import_origin = (self.show_review, self.show_editor);
                self.show_review = false;
                self.show_editor = false;
                self.error = None;
                self.file_error = false;
                self.notice = Some(LinksNotice::Local(
                    "links-gui-reading-files-in-the-background-import-only-prepares-text-review-saves",
                ));
                cx.notify();
                true
            }
            Err(error) => {
                self.file_error = true;
                self.error = Some(LinksError::Input(error));
                cx.notify();
                false
            }
        }
    }

    fn import_manual(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let value = self.import_path.read(cx).value().trim().to_owned();
        if value.is_empty() {
            self.file_error = true;
            self.error = Some(LinksError::Local(
                "links-gui-enter-a-utf-8-file-path-with-one-link-per-line",
            ));
            cx.notify();
            return;
        }
        let mode = self.import_mode;
        self.import_mode = ImportMode::Append;
        self.start_import(&[PathBuf::from(value)], mode, cx);
    }

    fn choose_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.queue_configuration.is_some() {
            self.error = Some(LinksError::Local(
                "links-gui-confirm-or-cancel-batch-options-before-importing-the-capture-is-kept",
            ));
            cx.notify();
            return;
        }
        if self.pending.is_some() || self.import_busy() {
            return;
        }
        if self.editor_dirty(cx) {
            self.file_error = true;
            self.error = Some(LinksError::Local(
                "links-gui-save-or-discard-the-entry-edit-before-importing-the-capture-is",
            ));
            cx.notify();
            return;
        }
        let response = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(ltext(self.lang, "links-gui-import-utf-8-link-files").into()),
        });
        let mode = self.import_mode;
        self.picking_import = true;
        self._import_picker = Some(cx.spawn_in(window, async move |this, cx| {
            let result = response.await;
            let _ = this.update_in(cx, |this, _window, cx| {
                this.picking_import = false;
                this.import_mode = ImportMode::Append;
                match result {
                    Ok(Ok(Some(paths))) => {
                        this.start_import(&paths, mode, cx);
                    }
                    Ok(Ok(None)) => (),
                    _ => {
                        this.file_error = true;
                        this.error = Some(LinksError::Local(
                            "links-gui-could-not-open-the-picker-use-enter-path-to-load-a",
                        ));
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn cancel_import(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if !self.import_capture.cancel(id) {
            return;
        }
        if let Some(worker) = &self.import_worker {
            worker.cancel_request(id);
        }
        self.import_mode = ImportMode::Append;
        (self.show_review, self.show_editor) = self.import_origin;
        self.error = None;
        self.notice = Some(LinksNotice::Local(
            "links-gui-import-cancelled-you-can-edit-the-capture-if-the-system-is",
        ));
        cx.notify();
    }

    fn poll_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let outcome = self
            .import_worker
            .as_ref()
            .and_then(FileImportWorker::take_result);
        let Some(outcome) = outcome else {
            return;
        };
        let current = self.text.read(cx).value().to_string();
        if let Some(result) = self.import_capture.resolve(outcome, &current) {
            self.import_mode = ImportMode::Append;
            match result {
                Ok(imported) => {
                    self.last_valid_text = imported.text.clone();
                    self.text
                        .update(cx, |state, cx| state.set_value(imported.text, window, cx));
                    self.show_review = false;
                    self.show_editor = false;
                    self.removal = None;
                    self.error = None;
                    self.file_error = false;
                    self.notice = Some(LinksNotice::Imported(imported.files));
                }
                Err(issue) => {
                    self.file_error = true;
                    (self.show_review, self.show_editor) = self.import_origin;
                    self.notice = None;
                    self.error = Some(match issue {
                        ImportIssue::Input(error) => LinksError::Input(error),
                        ImportIssue::CaptureChanged => LinksError::Local(
                            "links-gui-the-capture-changed-during-the-read-that-edit-was-kept-import",
                        ),
                    });
                }
            }
        }
        // Even a cancelled request must be consumed so the bounded worker can
        // become idle. It never applies an old result to a new capture.
        cx.notify();
    }

    pub fn command_failed(&mut self, error: String, cx: &mut Context<Self>) {
        self.packages.pending = None;
        self.packages.refresh = false;
        self.file_error = false;
        self.pending = None;
        self.error = Some(LinksError::Technical(error));
        cx.notify();
    }

    pub fn reconnected(&mut self, cx: &mut Context<Self>) {
        self.abandon_package_request(cx);
        self.pending = None;
        self.connected = false;
        cx.notify();
    }

    pub fn set_language(
        &mut self,
        language: Language,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.lang = language;
        self.text.update(cx, |state, cx| {
            state.set_placeholder(
                ltext(
                    language,
                    "links-gui-one-link-per-line-pasting-does-not-start-downloads",
                ),
                window,
                cx,
            )
        });
        for (input, key) in [
            (&self.package, "links-gui-package-name"),
            (&self.directory, "links-gui-existing-destination-directory"),
            (&self.import_path, "links-gui-utf-8-file-path"),
            (
                &self.editor_url,
                "links-gui-leave-empty-to-keep-the-private-link",
            ),
        ] {
            input.update(cx, |state, cx| {
                state.set_placeholder(ltext(language, key), window, cx)
            });
        }
        cx.notify();
    }

    pub fn focus_content(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_target(cx).focus(window, cx);
    }
    pub fn focus_target(&self, cx: &App) -> FocusHandle {
        if self.input_busy() || self.queue_configuration.is_some() {
            return self.root_focus.clone();
        }
        if self.show_review {
            self.list_focus.clone()
        } else {
            self.text.read(cx).focus_handle(cx)
        }
    }

    /// Redirect a multiline paste from Add without overwriting that Add draft.
    /// Preserve a previous, unsubmitted capture by appending to it visibly.
    pub fn capture_text(
        &mut self,
        text: String,
        queue: Option<QueueChoice>,
        policy: PolicyValues,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.pending.is_some()
            || self.input_busy()
            || self.editor_dirty(cx)
            || self.queue_configuration.is_some()
        {
            self.error = Some(LinksError::Local(
                "links-gui-finish-the-request-or-save-discard-the-current-edit-before-pasting",
            ));
            cx.notify();
            return;
        }
        if !self.text.read(cx).value().trim().is_empty()
            && !same_capture_binding(
                self.capture_queue.as_ref(),
                queue.as_ref(),
                &self.capture_policy.values(cx),
                &policy,
            )
        {
            self.error = Some(LinksError::Local(
                "links-gui-the-existing-capture-uses-another-queue-inheritance-or-policy-and-is",
            ));
            cx.notify();
            return;
        }
        match append_capture(&self.text.read(cx).value(), &text) {
            Some(value) => {
                self.capture_queue = queue;
                self.capture_edited = true;
                self.capture_initialized = true;
                self.capture_policy.set_values(policy, window, cx);
                self.last_valid_text = value.clone();
                self.text
                    .update(cx, |state, cx| state.set_value(value, window, cx));
                self.show_review = false;
                self.show_editor = false;
                self.removal = None;
                self.error = None;
                self.notice = Some(LinksNotice::Local(
                    "links-gui-paste-prepared-for-review-the-single-download-form-is-kept",
                ));
                self.text.read(cx).focus_handle(cx).focus(window, cx);
            }
            None => {
                self.error = Some(LinksError::Local(
                    "links-gui-the-combined-capture-exceeds-64-kib-the-previous-input-was-kept",
                ))
            }
        }
        cx.notify();
    }

    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.packages.open {
            if !self.operation_pending() {
                self.packages.open = false;
                self.packages.refresh = false;
                self.packages.submit = None;
                self.packages.staged = None;
                self.list_focus.focus(window, cx);
                cx.notify();
            }
            return;
        }
        if self.pending.is_some() || self.input_busy() {
            return;
        }
        if self.editor_dirty(cx) {
            self.error = Some(LinksError::Local(
                "links-gui-the-entry-has-unsaved-changes-save-or-discard-the-edit-before",
            ));
            cx.notify();
            return;
        }
        if self.queue_configuration.take().is_some()
            || self.removal.take().is_some()
            || self.show_editor
        {
            self.queue_refresh_after_inspect = false;
            self.show_editor = false;
            self.list_focus.focus(window, cx);
        } else {
            self.show_review = false;
            self.text.read(cx).focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }

    fn begin(&mut self, command: Command, cx: &mut Context<Self>) {
        if !self.connected || self.pending.is_some() || self.input_busy() {
            return;
        }
        let Some(operation) = operation_for(&command) else {
            return;
        };
        self.retry = Some(command.clone());
        self.file_error = false;
        let replace_editor = !matches!(&command, Command::PatchBatch { entries, .. } if entries.iter().all(|entry| entry.destination.is_none() && entry.url.is_none()));
        self.pending = Some(PendingBatch {
            operation,
            after: None,
            replace_editor,
        });
        self.error = None;
        cx.emit(LinksEvent::Send(Box::new(command)));
        cx.notify();
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        if !self.connected || self.pending.is_some() || self.input_busy() {
            return;
        }
        let text = self.text.read(cx).value().to_string();
        let name = self.package.read(cx).value().trim().to_owned();
        let directory = PathBuf::from(self.directory.read(cx).value().to_string());
        if !valid_capture(&text)
            || text.trim().is_empty()
            || name.is_empty()
            || name.len() > MAX_BATCH_NAME_BYTES
            || (directory.as_os_str().is_empty()
                && !self
                    .capture_queue
                    .as_ref()
                    .is_some_and(|q| q.inherit_directory))
        {
            self.error = Some(LinksError::Local(
                "links-gui-enter-links-a-package-name-and-an-existing-directory-text-accepts",
            ));
            cx.notify();
            return;
        }
        let queue_options = match self
            .capture_queue
            .as_ref()
            .map(|choice| batch_options(choice, &self.capture_policy, cx))
        {
            Some(Ok(options)) => Some(options),
            None => None,
            Some(Err(())) => {
                self.error = Some(LinksError::InvalidOptions);
                cx.notify();
                return;
            }
        };
        let inherit_directory = self
            .capture_queue
            .as_ref()
            .is_some_and(|q| q.inherit_directory);
        let intent = CaptureIntent::for_draft(text, directory, name, self.capture_intent.as_ref())
            .with_queue(
                queue_options,
                inherit_directory,
                self.capture_intent.as_ref(),
            );
        let command = intent.command();
        self.capture_intent = Some(intent);
        self.begin(command, cx);
    }

    fn request_queue(&mut self, reviewing: bool, window: &mut Window, cx: &mut Context<Self>) {
        if reviewing && self.queue_configuration.is_some() {
            self.refresh_queue_configuration(cx);
            return;
        }
        if self.pending.is_some() || self.input_busy() || self.editor_dirty(cx) || !self.connected {
            return;
        }
        let (target, previous) = if reviewing {
            let Some(batch) = self.current.as_ref().filter(|_| self.mutable()) else {
                return;
            };
            if !batch.entries.iter().any(|e| e.job_id.is_none()) {
                return;
            }
            let applied = batch
                .placement
                .as_ref()
                .map(|p| p.policy.clone())
                .unwrap_or_default();
            self.configure_policy
                .set_values(PolicyValues::from_policy(&applied), window, cx);
            (
                QueueTarget::Review {
                    id: batch.id,
                    revision: batch.revision,
                },
                choice_for_batch(batch, &self.queue_summaries),
            )
        } else {
            (QueueTarget::Capture, self.capture_queue.clone())
        };
        self.queue_target = Some(target);
        cx.emit(LinksEvent::ChooseQueue {
            previous: previous.map(Box::new),
            reviewing,
            batch: match target {
                QueueTarget::Review { id, revision } => Some((id, revision)),
                _ => None,
            },
        });
        cx.notify();
    }
    fn open_staged_picker(&mut self, cx: &mut Context<Self>) {
        let Some(configuration) = self
            .queue_configuration
            .as_ref()
            .zip(self.current.as_ref())
            .and_then(|(configuration, current)| configuration.rebased(current))
        else {
            self.error = Some(LinksError::Local(
                "links-gui-no-pending-entries-remain-or-batch-identity-changed-edited-selection-is",
            ));
            cx.notify();
            return;
        };
        self.queue_target = Some(QueueTarget::Review {
            id: configuration.id,
            revision: configuration.revision,
        });
        cx.emit(LinksEvent::ChooseQueue {
            previous: Some(Box::new(configuration.choice.clone())),
            reviewing: true,
            batch: Some((configuration.id, configuration.revision)),
        });
        self.queue_configuration = Some(configuration);
        cx.notify();
    }
    fn refresh_queue_configuration(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() || self.input_busy() || !self.connected {
            return;
        }
        if self.stale() {
            let Some(id) = self.queue_configuration.as_ref().map(|c| c.id) else {
                return;
            };
            self.queue_refresh_after_inspect = true;
            self.begin(Command::InspectBatch { id }, cx);
            return;
        }
        self.open_staged_picker(cx);
    }
    pub fn queue_selection_cancelled(&mut self, cx: &mut Context<Self>) {
        self.queue_target = None;
        cx.notify();
    }
    pub fn choose_queue(
        &mut self,
        choice: Option<QueueChoice>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.pending.is_some() || self.input_busy() {
            return;
        }
        let Some(target) = self.queue_target.take() else {
            return;
        };
        match target {
            QueueTarget::Capture => {
                self.capture_edited = true;
                self.capture_initialized = true;
                self.capture_queue = choice;
                self.show_review = false;
                self.show_editor = false;
                self.error = None;
                self.notice = Some(LinksNotice::Local(
                    "links-gui-local-selection-kept-review-will-freeze-its-values-in-the-daemon",
                ));
                self.text.read(cx).focus_handle(cx).focus(window, cx);
            }
            QueueTarget::Review { id, revision } => {
                if !self
                    .current
                    .as_ref()
                    .is_some_and(|b| b.id == id && b.revision == revision)
                    || self.stale()
                {
                    self.error = Some(LinksError::Local(
                        "links-gui-batch-changed-during-selection-reopen-and-review-it-again-no-option",
                    ));
                    cx.notify();
                    return;
                }
                let Some(choice) = choice else {
                    self.error = Some(LinksError::Local(
                        "links-gui-choose-general-or-another-queue-to-reconfigure-the-previous-review-is",
                    ));
                    cx.notify();
                    return;
                };
                self.queue_configuration = Some(QueueConfiguration {
                    id,
                    revision,
                    name: self.current.as_ref().unwrap().name.clone(),
                    choice,
                });
                self.show_editor = false;
                self.error = None;
                self.notice = None;
                self.root_focus.focus(window, cx);
            }
        }
        cx.notify();
    }
    fn confirm_queue(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() || self.input_busy() || !self.connected || self.stale() {
            return;
        }
        let Some(configuration) = &self.queue_configuration else {
            return;
        };
        let options = match batch_options(&configuration.choice, &self.configure_policy, cx) {
            Ok(o) => o,
            Err(()) => {
                self.error = Some(LinksError::InvalidOptions);
                cx.notify();
                return;
            }
        };
        let command = self
            .current
            .as_ref()
            .and_then(|batch| configuration.command_for(batch, options.policy_override));
        if let Some(command) = command {
            self.begin(command, cx);
        } else {
            self.error = Some(LinksError::Local(
                "links-gui-confirmation-no-longer-matches-the-batch-or-no-entries-remain-pending",
            ));
            cx.notify();
        }
    }

    fn stale(&self) -> bool {
        self.current.as_ref().is_some_and(|batch| {
            self.summaries
                .iter()
                .find(|summary| summary.id == batch.id)
                .is_some_and(|summary| summary.revision != batch.revision)
        })
    }

    fn mutable(&self) -> bool {
        self.connected
            && self.pending.is_none()
            && !self.input_busy()
            && !self.stale()
            && self.removal.is_none()
            && self.queue_configuration.is_none()
    }

    fn selected(&self) -> Option<&BatchEntry> {
        self.current
            .as_ref()?
            .entries
            .iter()
            .find(|entry| Some(entry.id) == self.selected_entry)
    }

    fn editor_dirty(&self, cx: &App) -> bool {
        let Some(entry) = self.selected() else {
            return false;
        };
        if entry.job_id.is_some() {
            return false;
        }
        let directory = entry
            .destination
            .parent()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.editor_name.read(cx).value().as_ref() != entry.name
            || self.editor_directory.read(cx).value().as_ref() != directory
            || !self.editor_url.read(cx).value().is_empty()
    }

    fn load_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.selected().cloned() else {
            return;
        };
        let directory = entry
            .destination
            .parent()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.editor_name
            .update(cx, |state, cx| state.set_value(entry.name, window, cx));
        self.editor_directory
            .update(cx, |state, cx| state.set_value(directory, window, cx));
        self.editor_url
            .update(cx, |state, cx| state.set_value("", window, cx));
    }

    fn select_entry(&mut self, id: u16, edit: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending.is_some()
            || !self
                .current
                .as_ref()
                .is_some_and(|batch| batch.entries.iter().any(|entry| entry.id == id))
        {
            return;
        }
        if self.selected_entry != Some(id) && self.editor_dirty(cx) {
            self.error = Some(LinksError::Local(
                "links-gui-save-or-discard-the-edit-before-changing-entries",
            ));
            cx.notify();
            return;
        }
        let changed = self.selected_entry != Some(id);
        self.selected_entry = Some(id);
        self.show_editor = edit;
        if changed {
            self.load_editor(window, cx);
        }
        if edit {
            self.editor_name.read(cx).focus_handle(cx).focus(window, cx);
        } else {
            self.list_focus.focus(window, cx);
        }
        cx.notify();
    }

    fn move_entry(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(batch) = &self.current else {
            return;
        };
        if batch.entries.is_empty() || self.pending.is_some() {
            return;
        }
        let index = batch
            .entries
            .iter()
            .position(|entry| Some(entry.id) == self.selected_entry)
            .unwrap_or(0);
        let next = index
            .saturating_add_signed(delta)
            .min(batch.entries.len() - 1);
        let id = batch.entries[next].id;
        self.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
        self.select_entry(id, false, window, cx);
    }

    fn toggle(&mut self, id: u16, cx: &mut Context<Self>) {
        if !self.mutable() {
            return;
        }
        let Some(batch) = &self.current else {
            return;
        };
        let Some(entry) = batch.entries.iter().find(|entry| entry.id == id) else {
            return;
        };
        let command = Command::PatchBatch {
            id: batch.id,
            expected_revision: batch.revision,
            entries: vec![BatchEntryPatch {
                entry_id: id,
                selected: Some(!entry.selected),
                destination: None,
                url: None,
            }],
        };
        self.begin(command, cx);
    }

    fn select_all(&mut self, selected: bool, cx: &mut Context<Self>) {
        if !self.mutable() {
            return;
        }
        let Some(batch) = &self.current else {
            return;
        };
        let entries = selection_patches(batch, selected);
        if entries.is_empty() {
            return;
        }
        self.begin(
            Command::PatchBatch {
                id: batch.id,
                expected_revision: batch.revision,
                entries,
            },
            cx,
        );
    }

    fn apply_editor(&mut self, cx: &mut Context<Self>) {
        if !self.mutable() {
            return;
        }
        let Some(batch) = &self.current else {
            return;
        };
        let Some(entry) = self.selected() else {
            return;
        };
        if entry.job_id.is_some() {
            return;
        }
        let name = self.editor_name.read(cx).value().to_string();
        let directory = PathBuf::from(self.editor_directory.read(cx).value().to_string());
        let url = self.editor_url.read(cx).value().trim().to_owned();
        if !valid_file_name(&name) || directory.as_os_str().is_empty() {
            self.error = Some(LinksError::Local(
                "links-gui-enter-a-file-name-without-separators-and-an-existing-directory-the",
            ));
            cx.notify();
            return;
        }
        let command = Command::PatchBatch {
            id: batch.id,
            expected_revision: batch.revision,
            entries: vec![BatchEntryPatch {
                entry_id: entry.id,
                selected: None,
                destination: Some(directory.join(name)),
                url: (!url.is_empty()).then_some(url),
            }],
        };
        self.begin(command, cx);
    }

    fn submit(&mut self, start_mode: StartMode, cx: &mut Context<Self>) {
        if !self.packages.open {
            if self.mutable() && !self.editor_dirty(cx) {
                self.open_packages(Some(start_mode), cx);
            }
            return;
        }
        if !self.mutable() {
            return;
        }
        if self.editor_dirty(cx) {
            self.show_editor = true;
            self.error = Some(LinksError::Local(
                "links-gui-save-or-discard-the-entry-edit-before-accepting-the-batch",
            ));
            cx.notify();
            return;
        }
        let Some(batch) = &self.current else {
            return;
        };
        if !batch.entries.iter().any(|entry| entry.selected)
            || self.packages.submit != Some(start_mode)
            || !self.packages.ready(batch)
        {
            return;
        }
        self.packages.open = false;
        self.packages.submit = None;
        self.begin(
            Command::SubmitBatch {
                id: batch.id,
                expected_revision: batch.revision,
                start_mode,
            },
            cx,
        );
    }

    fn request_remove(&mut self, cx: &mut Context<Self>) {
        if !self.mutable() {
            return;
        }
        if self.editor_dirty(cx) {
            self.error = Some(LinksError::Local(
                "links-gui-save-or-discard-the-edit-before-removing-the-batch",
            ));
            cx.notify();
            return;
        }
        let Some(batch) = &self.current else {
            return;
        };
        self.removal = Some(RemoveConfirmation {
            id: batch.id,
            revision: batch.revision,
            name: batch.name.clone(),
            accepted: batch
                .entries
                .iter()
                .filter(|entry| entry.job_id.is_some())
                .count(),
        });
        cx.notify();
    }

    fn confirm_remove(&mut self, cx: &mut Context<Self>) {
        if self.pending.is_some() {
            return;
        }
        let Some(command) = self
            .removal
            .as_ref()
            .zip(self.current.as_ref())
            .and_then(|(confirmation, batch)| confirmation.command(batch))
        else {
            return;
        };
        self.begin(command, cx);
    }

    fn policy_fields(&self, configure: bool, cx: &mut Context<Self>) -> AnyElement {
        let draft = if configure {
            &self.configure_policy
        } else {
            &self.capture_policy
        };
        let busy = self.pending.is_some() || self.input_busy();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(note(
                if configure {
                    "configure-policy-label"
                } else {
                    "capture-policy-label"
                },
                ltext(self.lang, "links-gui-custom-policy-for-pending-entries"),
            ))
            .child(
                div().flex().flex_wrap().gap_2().children(
                    [
                        TransferMode::Auto,
                        TransferMode::Sequential,
                        TransferMode::Manual,
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, mode)| {
                        Button::new((
                            if configure {
                                "configure-policy-mode"
                            } else {
                                "capture-policy-mode"
                            },
                            index,
                        ))
                        .ghost()
                        .small()
                        .label(liquid_i18n::transfer_mode(locale(self.lang), mode))
                        .toggled(draft.mode == mode)
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if configure {
                                this.configure_policy.mode = mode;
                            } else {
                                this.capture_policy.mode = mode;
                            }
                            cx.notify();
                        }))
                    }),
                ),
            )
            .child(field(
                if configure {
                    "configure-streams"
                } else {
                    "capture-streams"
                },
                ltext(self.lang, "links-gui-stream-ceiling-1-64"),
                &draft.streams,
                busy,
            ))
            .child(field(
                if configure {
                    "configure-rate"
                } else {
                    "capture-rate"
                },
                ltext(
                    self.lang,
                    "links-gui-rate-bytes-s-empty-or-0-has-no-own-cap",
                ),
                &draft.rate,
                busy,
            ))
            .into_any_element()
    }
    fn queue_preview(
        &self,
        id: &'static str,
        choice: &QueueChoice,
        policy: Option<&TransferPolicy>,
    ) -> AnyElement {
        if !choice.inherit_policy && policy.is_none() {
            return note(
                id,
                ltext(
                    self.lang,
                    "links-gui-custom-policy-is-incomplete-or-invalid-correct-the-fields-before-confirming",
                ),
            );
        }
        let text = queue_preview_text(choice, policy, self.lang);
        div()
            .id(id)
            .role(Role::Label)
            .aria_label(text.clone())
            .text_size(px(12.))
            .text_color(color(TEXT_SECONDARY))
            .child(text)
            .into_any_element()
    }
    fn queue_confirmation(&self, cx: &mut Context<Self>) -> AnyElement {
        let (Some(configuration), Some(batch)) = (&self.queue_configuration, &self.current) else {
            return div().into_any_element();
        };
        let pending = batch.entries.iter().filter(|e| e.job_id.is_none()).count();
        let accepted = batch.entries.len() - pending;
        let custom = self.configure_policy.read(cx).ok();
        div().id("batch-queue-confirmation").role(Role::Region).aria_label(ltext(self.lang, "links-gui-confirm-pending-entry-options"))
            .flex().flex_col().flex_1().min_h(px(0.)).min_w(px(0.)).overflow_y_scroll().p_4().gap_3()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(lformat(self.lang, "links-gui-reconfigure-title", &[
    ("name", Arg::Message(&liquid_i18n::display_value(&configuration.name))),
    ("revision", Arg::Text(&configuration.revision.to_string())),
])))
            .when(self.stale(),|panel|panel.child(note("configure-batch-stale",ltext(self.lang, "links-gui-another-client-changed-the-batch-keep-previous-options-reload-the-review"))))
            .child(note("configure-batch-scope",lformat(self.lang, "links-gui-configure-scope", &[
    ("pending", Arg::Text(&pending.to_string())), ("accepted", Arg::Text(&accepted.to_string())),
])))
            .child(self.queue_preview("configure-batch-choice",&configuration.choice,if configuration.choice.inherit_policy{None}else{custom.as_ref()}))
            .when(!configuration.choice.inherit_policy,|panel|panel.child(self.policy_fields(true,cx)))
            .child(note("configure-batch-destination-scope",if configuration.choice.inherit_directory {ltext(self.lang, "links-gui-directories-of-all-pending-entries-are-replaced-including-custom-ones-every")}else{ltext(self.lang, "links-gui-the-destination-and-its-origin-are-kept-for-every-row-only")}))
            .when(configuration.choice.inherit_directory,|panel|panel.child(note("configure-batch-directory-preview",lformat(self.lang, "links-gui-new-directory-value", &[("directory", Arg::Message(&configuration.choice.directory.as_ref()
    .map(|path| liquid_i18n::display_value(&path.to_string_lossy()))
    .unwrap_or_else(|| ltext(self.lang, "links-gui-no-directory-choose-again"))))]))))
            .child(div().flex().flex_wrap().gap_2()
                .child(Button::new("confirm-batch-queue").primary().label(lformat(self.lang, "links-gui-apply-pending", &[("pending", Arg::Text(&pending.to_string()))])).disabled(!self.connected||self.pending.is_some()||self.stale()||pending==0).on_click(cx.listener(|this,_,_,cx|this.confirm_queue(cx))))
                .child(Button::new("cancel-batch-queue").ghost().label(ltext(self.lang, "links-gui-keep-previous-options")).disabled(self.pending.is_some()).on_click(cx.listener(|this,_,window,cx|this.back(window,cx)))))
            .child(Button::new("refresh-staged-batch-queue").ghost().label(ltext(self.lang, "links-gui-refresh-revision-preview-keep-fields")).disabled(self.pending.is_some()||!self.connected).on_click(cx.listener(|this,_,_,cx|this.refresh_queue_configuration(cx))))
            .into_any_element()
    }

    fn import_controls(&self, cx: &mut Context<Self>) -> AnyElement {
        let waiting = self.pending.is_some() || self.import_busy();
        div().flex().flex_col().gap_2().min_w(px(0.))
            .child(div().flex().flex_wrap().items_center().gap_2()
                .child(Button::new("import-link-files").icon(Glyph::FolderOpen).tooltip(ltext(self.lang,"links-gui-utf-8-files-up-to-8-files-128-lines-and-64")).label(ltext(self.lang, "links-gui-import-files"))
                    .disabled(waiting).on_click(cx.listener(|this, _, window, cx| this.choose_import(window, cx))))
                .child(Button::new("import-link-path").ghost().icon(Glyph::File).label(ltext(self.lang, "links-gui-enter-path"))
                    .toggled(self.show_import_path).disabled(waiting).on_click(cx.listener(|this, _, window, cx| {
                        this.show_import_path = !this.show_import_path;
                        if this.show_import_path { this.import_path.read(cx).focus_handle(cx).focus(window, cx); }
                        cx.notify();
                    })))
                .when(!self.text.read(cx).value().is_empty() || self.import_mode == ImportMode::Replace, |row| row
                .child(Button::new("import-append").ghost().icon(Glyph::Plus).when(self.import_mode==ImportMode::Append,|b|b.bg(color(SELECTION)).text_color(color(PRIMARY))).label(ltext(self.lang, "links-gui-append-to-capture"))
                    .toggled(self.import_mode == ImportMode::Append).disabled(waiting).on_click(cx.listener(|this, _, _, cx| { this.import_mode = ImportMode::Append; cx.notify(); })))
                .child(Button::new("import-replace").ghost().icon(Glyph::RotateCw).when(self.import_mode==ImportMode::Replace,|b|b.bg(color(SELECTION)).text_color(color(PRIMARY))).label(ltext(self.lang, "links-gui-replace-capture"))
                    .toggled(self.import_mode == ImportMode::Replace).disabled(waiting).on_click(cx.listener(|this, _, _, cx| { this.import_mode = ImportMode::Replace; cx.notify(); })))))
            .when(self.show_import_path, |panel|panel.child(note("import-links-help", ltext(self.lang, "links-gui-utf-8-files-up-to-8-files-128-lines-and-64"))))
            .when(self.import_mode == ImportMode::Replace, |panel| panel.child(note("replace-import-help", ltext(self.lang, "links-gui-a-successful-load-replaces-the-capture-text-cancelling-or-an-error"))))
            .when(self.show_import_path, |panel| panel.child(div().flex().items_end().gap_2().min_w(px(0.))
                .child(div().flex_1().min_w(px(0.)).child(field("import-file-path", ltext(self.lang, "links-gui-link-file"), &self.import_path, waiting)))
                .child(Button::new("read-link-file-path").small().label(ltext(self.lang, "links-gui-load-file"))
                    .disabled(waiting).on_click(cx.listener(|this, _, window, cx| this.import_manual(window, cx))))))
            .into_any_element()
    }

    fn capture(&self, cx: &mut Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        let pending = self.pending.is_some() || self.input_busy();
        let inherited_directory = self.capture_queue.as_ref().filter(|q| q.inherit_directory);
        let directory = if let Some(choice) = inherited_directory {
            note(
                "capture-inherited-directory",
                lformat(
                    self.lang,
                    "links-gui-inherited-directory-value",
                    &[(
                        "directory",
                        Arg::Message(
                            &choice
                                .directory
                                .as_ref()
                                .map(|path| liquid_i18n::display_value(&path.to_string_lossy()))
                                .unwrap_or_else(|| ltext(self.lang, "links-gui-no-directory")),
                        ),
                    )],
                ),
            )
        } else {
            self.picker.field(
                PathField {
                    id: "batch-directory",
                    kind: PathKind::Folder,
                    label: ltext(self.lang, "links-gui-destination-directory"),
                    input: &self.directory,
                    readonly: pending,
                },
                self.lang,
                |this| &mut this.picker,
                cx,
            )
        };
        div().id("links-capture").key_context("LiquidBatchCapture")
            .flex().flex_col().flex_1().min_h_0().min_w_0().overflow_y_scroll().px_6().py_4().gap_4()
            .on_action(cx.listener(|this, _: &ReviewLinks, _, cx| this.create(cx)))
            .child(div().flex().flex_col().flex_shrink_0().gap_3().p_5().rounded(px(14.)).bg(color(PANEL))
            .child(div().id("batch-capture-heading").role(Role::Heading).aria_level(2).aria_label(ltext(self.lang, "links-gui-prepare-a-batch")).text_size(px(18.)).font_weight(FontWeight::SEMIBOLD).child(ltext(self.lang, "links-gui-prepare-a-batch")))
            .child(Textarea::new(&self.text).h(px(144.)).w_full().disabled(pending)
                .large().rounded(px(12.)).bg(color(BACKGROUND)).p_3()
                .accessibility_id("batch-links-text").aria_label(ltext(self.lang, "links-gui-batch-links-one-per-line"))
                .on_paste(move |clipboard, _, cx| {
                    let Some(value) = clipboard.text() else { return false; };
                    if valid_capture(&value) { return false; }
                    let _ = weak.update(cx, |this, cx| {
                        this.error = Some(LinksError::Local("links-gui-the-paste-exceeds-64-kib-or-contains-nul-nothing-was-inserted"));
                        cx.notify();
                    });
                    true
                }))
            .child(self.import_controls(cx))
            .child(div().flex().flex_wrap().gap_3()
                .child(div().flex_1().min_w(px(216.)).child(field("batch-name", ltext(self.lang, "links-gui-package"), &self.package, pending)))
                .child(div().flex_1().min_w(px(216.)).child(directory)))
            .child(div().flex().flex_wrap().gap_3().items_center().mt_1().pt_4().border_t_1().border_color(color(BORDER))
            .child(Button::new("review-batch").primary().icon(Glyph::ListOrdered).h(px(42.)).px_5().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).label(ltext(self.lang, "links-gui-review-batch"))
                .tooltip(ltext(self.lang, "links-gui-paste-one-link-per-line-up-to-128-entries-and-64"))
                .disabled(!self.connected || pending).on_click(cx.listener(|this, _, _, cx| this.create(cx))))
            .child(Button::new("capture-queue-options").ghost().icon(Glyph::Layers).label(ltext(self.lang, "links-gui-batch-queue-and-inheritance")).disabled(!self.connected||pending).on_click(cx.listener(|this,_,window,cx|this.request_queue(false,window,cx)))))
            .when_some(self.capture_queue.as_ref(),|panel,choice|{
                let custom=self.capture_policy.read(cx).ok();
                panel.when(choice.has_custom_options(),
                    |panel| panel.child(self.queue_preview("capture-queue-preview",choice,if choice.inherit_policy{None}else{custom.as_ref()})))
                    .when(!choice.inherit_policy,|panel|panel.child(self.policy_fields(false,cx)))
                    .when(crate::queues::choice_stale(choice,&self.queue_summaries),|panel|panel.child(note("capture-queue-stale",ltext(self.lang, "links-gui-queue-recipe-or-global-base-changed-request-a-new-preview-text"))))
            }))
            .when(!self.summaries.is_empty(), |body| body.child(div().id("batch-history-heading").role(Role::Heading).aria_level(2).aria_label(ltext(self.lang, "links-gui-saved-batches")).font_weight(FontWeight::SEMIBOLD).child(ltext(self.lang, "links-gui-saved-batches"))))
            .children(self.summaries.iter().map(|summary| {
                let id = summary.id;
                div().flex().items_center().gap_3().min_w(px(0.)).py_2().border_b_1().border_color(color(BORDER))
                    .child(div().flex_1().min_w(px(0.)).flex().flex_col().gap_1()
                        .child(div().text_ellipsis().font_weight(FontWeight::SEMIBOLD).child(liquid_i18n::display_value(&summary.name)))
                        .child(div().text_size(px(12.)).text_color(color(TEXT_SECONDARY)).child(lformat(self.lang, "links-gui-batch-counts", &[("entries", Arg::Number(summary.entries)), ("accepted", Arg::Number(summary.accepted))]))))
                    .child(Button::new(SharedString::from(format!("open-batch-{id}"))).ghost().small()
                        .label(ltext(self.lang, "links-gui-reopen"))
                        .accessibility_label(lformat(self.lang, "links-gui-reopen-name", &[("name", Arg::Message(&liquid_i18n::display_value(&summary.name)))]))
                        .disabled(!self.connected || pending)
                        .on_click(cx.listener(move |this, _, _, cx| this.begin(Command::InspectBatch { id }, cx))))
            })).into_any_element()
    }

    fn entry_rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(batch) = &self.current else {
            return vec![];
        };
        let entries = range
            .filter_map(|index| batch.entries.get(index).cloned())
            .collect::<Vec<_>>();
        entries
            .into_iter()
            .map(|entry| {
                let id = entry.id;
                let focused = self.selected_entry == Some(id);
                let issue = entry_problem(&entry, self.lang);
                let detail = issue
                    .clone()
                    .unwrap_or_else(|| duplicate_text(&entry, self.lang));
                let selected = entry.selected;
                let provenance = self.entry_provenance(&entry);
                let caption = if let Some(receipt) = &entry.retired_record {
                    receipt_message(receipt, self.lang)
                } else {
                    match entry.job_id {
                        Some(_) => {
                            let state = projected_job(&entry)
                                .map(|job| liquid_i18n::job_state(locale(self.lang), &job.state))
                                .unwrap_or_else(|| {
                                    ltext(self.lang, "links-gui-record-not-observed-reload")
                                });
                            lformat(
                                self.lang,
                                "links-gui-state-size",
                                &[
                                    ("state", Arg::Message(&state)),
                                    (
                                        "size",
                                        Arg::Message(
                                            &projected_job(&entry)
                                                .and_then(|job| job.total)
                                                .or(entry.total)
                                                .map(|n| {
                                                    liquid_i18n::compact_bytes(locale(self.lang), n)
                                                })
                                                .unwrap_or_else(|| {
                                                    ltext(self.lang, "links-gui-unknown-size")
                                                }),
                                        ),
                                    ),
                                ],
                            )
                        }
                        None => entry
                            .total
                            .map(|n| liquid_i18n::compact_bytes(locale(self.lang), n))
                            .unwrap_or_else(|| ltext(self.lang, "links-gui-unknown-size")),
                    }
                };
                div()
                    .id(SharedString::from(format!("batch-entry-{id}")))
                    .h(px(112.))
                    .w_full()
                    .min_w(px(0.))
                    .px_4()
                    .py_2()
                    .border_b_1()
                    .border_color(color(BORDER))
                    .bg(color(if focused { SELECTION } else { BACKGROUND }))
                    .role(Role::ListBoxOption)
                    .aria_selected(focused)
                    .aria_label(lformat(
                        self.lang,
                        "links-gui-entry-accessibility",
                        &[
                            ("id", Arg::Number(id)),
                            (
                                "name",
                                Arg::Message(&liquid_i18n::display_value(&entry.name)),
                            ),
                            (
                                "selection",
                                Arg::Message(&ltext(
                                    self.lang,
                                    if selected {
                                        "links-gui-included"
                                    } else {
                                        "links-gui-excluded"
                                    },
                                )),
                            ),
                            ("caption", Arg::Message(&caption)),
                            ("provenance", Arg::Message(&provenance)),
                        ],
                    ))
                    .when(focused, |row| row.aria_active_descendant())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select_entry(id, false, window, cx)
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w(px(0.))
                            .child(
                                Button::new(SharedString::from(format!("toggle-batch-entry-{id}")))
                                    .ghost()
                                    .small()
                                    .toggled(selected)
                                    .label(ltext(
                                        self.lang,
                                        if selected {
                                            "links-gui-included-2"
                                        } else {
                                            "links-gui-include"
                                        },
                                    ))
                                    .accessibility_label(lformat(
                                        self.lang,
                                        "links-gui-toggle-row",
                                        &[("id", Arg::Number(id))],
                                    ))
                                    .disabled(!self.mutable())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.toggle(id, cx);
                                    })),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_ellipsis()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(liquid_i18n::display_value(&entry.name)),
                            )
                            .child(
                                Button::new(SharedString::from(format!("edit-batch-entry-{id}")))
                                    .ghost()
                                    .small()
                                    .label(ltext(self.lang, "links-gui-edit"))
                                    .disabled(self.pending.is_some())
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.select_entry(id, true, window, cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(TEXT_SECONDARY))
                            .text_ellipsis()
                            .child(lformat(
                                self.lang,
                                "links-gui-source-destination",
                                &[
                                    (
                                        "source",
                                        Arg::Message(&liquid_i18n::display_value(&entry.source)),
                                    ),
                                    (
                                        "destination",
                                        Arg::Message(&liquid_i18n::display_value(
                                            &entry.destination.to_string_lossy(),
                                        )),
                                    ),
                                ],
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(TEXT_SECONDARY))
                            .text_ellipsis()
                            .child(provenance),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(if issue.is_some() {
                                ERROR_TEXT
                            } else if entry.duplicates.is_empty() {
                                MUTED
                            } else {
                                WARNING_TEXT
                            }))
                            .text_ellipsis()
                            .child(if detail.is_empty() { caption } else { detail }),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn entry_provenance(&self, entry: &BatchEntry) -> String {
        entry_provenance_text(entry, &self.queue_summaries, self.lang)
    }
    fn entry_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.current.as_ref().map_or(0, |batch| batch.entries.len());
        div()
            .id("batch-entry-list")
            .role(Role::ListBox)
            .aria_label(ltext(self.lang, "links-gui-batch-entries"))
            .track_focus(&self.list_focus)
            .key_context("LiquidBatchList")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .on_action(
                cx.listener(|this, _: &NextEntry, window, cx| this.move_entry(1, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &PreviousEntry, window, cx| this.move_entry(-1, window, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleEntry, _, cx| {
                if let Some(id) = this.selected_entry {
                    this.toggle(id, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &EditEntry, window, cx| {
                if let Some(id) = this.selected_entry {
                    this.select_entry(id, true, window, cx);
                }
            }))
            .child(
                uniform_list("batch-entries", count, cx.processor(Self::entry_rows))
                    .track_scroll(&self.scroll)
                    .flex_1()
                    .min_h(px(0.)),
            )
            .into_any_element()
    }

    fn editor(&self, narrow: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(entry) = self.selected() else {
            return div().into_any_element();
        };
        let accepted = entry.job_id.is_some();
        div().id("batch-entry-editor").role(Role::Region).aria_label(ltext(self.lang, "links-gui-edit-selected-entry"))
            .flex().flex_col().gap_3().p_4().min_w(px(0.)).min_h(px(0.)).overflow_y_scroll()
            .when(narrow, |panel| panel.flex_1())
            .when(!narrow, |panel| panel.w(px(320.)).border_l_1().border_color(color(BORDER)))
            .when(narrow, |panel| panel.child(Button::new("back-to-batch-entries").ghost().label(ltext(self.lang, "links-gui-back-to-entries"))
                .on_click(cx.listener(|this, _, window, cx| this.back(window, cx)))))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(lformat(self.lang, "links-gui-entry-heading", &[("id", Arg::Number(entry.id))])))
            .child(note("batch-entry-origin", lformat(self.lang, if accepted {"links-gui-captured-origin-value"} else {"links-gui-origin-value"}, &[("origin", Arg::Message(&if entry.source.is_empty() {
    ltext(self.lang, "links-gui-invalid-origin-correct-this-entry-s-link")
} else { liquid_i18n::display_value(&entry.source) }))])))
            .when_some(entry.metalink.as_ref(), |panel, reference| panel.child(note("batch-entry-metalink", liquid_i18n::metalink_summary(locale(self.lang), reference))))
            .child(note("batch-entry-queue-provenance",self.entry_provenance(entry)))
            .when_some(entry_problem(entry, self.lang), |panel, problem| panel.child(div().id("batch-entry-problem").role(Role::Alert).aria_label(problem.clone()).whitespace_normal().text_size(px(12.)).text_color(color(ERROR_TEXT)).child(problem)))
            .when(!entry.duplicates.is_empty(), |panel| panel
                .child(note("batch-entry-duplicates", duplicate_text(entry, self.lang)))
                .child(note("batch-entry-duplicate-help", ltext(self.lang, "links-gui-these-are-literal-matches-not-evidence-of-the-same-content-both"))))
            .child(field("batch-entry-name", ltext(self.lang, if accepted {"links-gui-captured-file-name"} else {"links-gui-file-name"}), &self.editor_name, accepted || self.pending.is_some()))
            .child(self.picker.field(
                PathField {
                    id: "batch-entry-directory", kind: PathKind::Folder,
                    label: ltext(self.lang, if accepted {"links-gui-captured-directory"} else {"links-gui-this-entry-s-directory"}),
                    input: &self.editor_directory, readonly: accepted || self.pending.is_some(),
                },
                self.lang, |this| &mut this.picker, cx,
            ))
            .child(field("batch-entry-url", ltext(self.lang, "links-gui-replace-link-optional"), &self.editor_url, accepted || self.pending.is_some()))
            .child(note("batch-entry-url-help", ltext(self.lang, "links-gui-leave-empty-to-keep-the-private-link-the-daemon-validates-a")))
            .when(!accepted, |panel| panel.child(Button::new("save-batch-entry").primary().label(ltext(self.lang, "links-gui-save-entry-changes"))
                .disabled(!self.mutable()).on_click(cx.listener(|this, _, _, cx| this.apply_editor(cx)))))
            .when(!accepted && self.editor_dirty(cx), |panel| panel
                .child(note("batch-entry-dirty", ltext(self.lang, "links-gui-there-are-unsaved-changes-accepting-the-batch-uses-only-the-saved")))
                .child(Button::new("discard-batch-entry-edit").ghost().label(ltext(self.lang, "links-gui-discard-local-edit"))
                    .disabled(self.pending.is_some()).on_click(cx.listener(|this, _, window, cx| { this.load_editor(window, cx); this.error = None; cx.notify(); }))))
            .when_some(entry.retired_record.clone(),|panel,receipt| panel
                .child(note("batch-entry-retired-receipt",receipt_message(&receipt,self.lang)))
                .child(note("batch-entry-retired-capture",ltext(self.lang, "links-gui-the-job-record-was-retired-fields-show-the-batch-s-saved")))
                .child(Button::new("open-batch-retired-receipt").label(ltext(self.lang, "links-gui-view-receipt-in-library")).on_click(cx.listener(move|_,_,_,cx|cx.emit(LinksEvent::OpenReceipt(receipt.clone()))))))
            .when_some(entry.job_id.filter(|_|entry.retired_record.is_none()), |panel, id| panel
                .child(note("accepted-batch-entry", ltext(self.lang, "links-gui-this-entry-already-has-a-job-changing-the-batch-review-does")))
                .child(Button::new("open-batch-job").label(ltext(self.lang, "links-gui-open-job-in-downloads"))
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(LinksEvent::OpenJob(id))))))
            .when_some(projected_job(entry), |panel, job|panel.child(note("batch-entry-current-job", job_details(job, self.lang))))
            .when(entry.job_id.is_some()&&entry.retired_record.is_none()&&projected_job(entry).is_none(),|panel|panel.child(note("batch-entry-unobserved-record",ltext(self.lang, "links-gui-inspect-the-job-by-uuid-or-reload-the-batch-to-obtain"))))
            .into_any_element()
    }

    fn review(&self, narrow: bool, cx: &mut Context<Self>) -> AnyElement {
        if self.packages.open {
            return self.package_panel(cx);
        }
        if self.queue_configuration.is_some() {
            return self.queue_confirmation(cx);
        }
        let Some(batch) = &self.current else {
            return self.capture(cx);
        };
        let id = batch.id;
        let selected = batch.entries.iter().filter(|entry| entry.selected).count();
        div().flex().flex_col().flex_1().min_w(px(0.)).min_h(px(0.))
            .child(div().p_4().bg(color(PANEL)).border_b_1().border_color(color(BORDER)).flex().flex_col().gap_2()
                .child(div().flex().flex_wrap().items_center().gap_2()
                    .child(Button::new("batch-history").ghost().small().label(ltext(self.lang, "links-gui-batches-new"))
                        .disabled(self.pending.is_some()).on_click(cx.listener(|this, _, window, cx| {
                            if this.editor_dirty(cx) { this.error = Some(LinksError::Local("links-gui-save-or-discard-the-edit-before-returning-to-batches")); }
                            else { this.show_review = false; this.focus_content(window, cx); }
                            cx.notify();
                        })))
                    .child(div().flex_1().min_w(px(0.)).text_ellipsis().font_weight(FontWeight::SEMIBOLD).child(liquid_i18n::display_value(&batch.name)))
                    .child(Button::new("reload-batch").ghost().small().label(ltext(self.lang, if self.editor_dirty(cx) {"links-gui-discard-edit-and-reload"} else {"links-gui-reload-review"}))
                        .disabled(!self.connected || self.pending.is_some()).on_click(cx.listener(move |this, _, _, cx| this.begin(Command::InspectBatch { id }, cx)))))
                .child(note("batch-selected-count", lformat(self.lang, "links-gui-selected-count", &[("selected", Arg::Text(&selected.to_string())), ("total", Arg::Text(&batch.entries.len().to_string()))])))
                .child(note("batch-applied-queue",batch_placement_text(batch,&self.queue_summaries,self.lang)))
                .child(note("batch-applied-snapshot",ltext(self.lang, "links-gui-these-options-are-saved-editing-a-queue-does-not-change-the")))
                .child(div().flex().flex_wrap().gap_2()
                    .child(Button::new("select-all-batch").ghost().small().label(ltext(self.lang, "links-gui-select-all")).disabled(!self.mutable()).on_click(cx.listener(|this, _, _, cx| this.select_all(true, cx))))
                    .child(Button::new("select-none-batch").ghost().small().label(ltext(self.lang, "links-gui-deselect-all")).disabled(!self.mutable()).on_click(cx.listener(|this, _, _, cx| this.select_all(false, cx))))
                    .child(Button::new("remove-batch").ghost().small().label(ltext(self.lang, "links-gui-remove-batch")).disabled(!self.mutable()).on_click(cx.listener(|this, _, _, cx| this.request_remove(cx))))))
            .child(Button::new("review-packages").ghost().small().label(ltext(self.lang,"links-package-title")).disabled(!self.mutable()||self.editor_dirty(cx)).on_click(cx.listener(|this,_,_,cx|this.open_packages(None,cx))))
            .child(Button::new("configure-batch-queue").ghost().small().label(ltext(self.lang, "links-gui-reconfigure-pending-queue-and-options")).disabled(!self.mutable()||self.editor_dirty(cx)||!batch.entries.iter().any(|e|e.job_id.is_none())).on_click(cx.listener(|this,_,window,cx|this.request_queue(true,window,cx))))
            .when(self.stale(), |panel| panel.child(note("stale-batch", ltext(self.lang, "links-gui-another-client-changed-the-batch-local-edits-were-kept-reloading-replaces"))))
            .when_some(self.removal.as_ref(), |panel, confirmation| panel.child(
                div().p_5().flex().flex_col().gap_3().child(div().font_weight(FontWeight::SEMIBOLD).child(lformat(self.lang, "links-gui-remove-title", &[("name", Arg::Message(&liquid_i18n::display_value(&confirmation.name)))])))
                    .child(note("remove-batch-consequence", lformat(self.lang, "links-gui-remove-consequence", &[("accepted", Arg::Text(&confirmation.accepted.to_string()))])))
                    .child(Button::new("confirm-remove-batch").label(ltext(self.lang, "links-gui-confirm-remove-this-batch")).disabled(self.pending.is_some()).on_click(cx.listener(|this, _, _, cx| this.confirm_remove(cx))))
                    .child(Button::new("cancel-remove-batch").ghost().label(ltext(self.lang, "links-gui-keep-batch")).disabled(self.pending.is_some()).on_click(cx.listener(|this, _, _, cx| { this.removal = None; cx.notify(); })))
            ))
            .when(self.removal.is_none(), |panel| panel
                .child(div().flex().flex_1().min_w(px(0.)).min_h(px(0.))
                    .when(!(narrow && self.show_editor), |main| main.child(self.entry_list(cx)))
                    .when(self.show_editor, |main| main.child(self.editor(narrow, cx))))
                .when(!(narrow && self.show_editor), |main| main.child(div().p_4().flex().flex_col().gap_2().bg(color(PANEL)).border_t_1().border_color(color(BORDER))
                    .child(div().flex().flex_wrap().gap_2()
                        .child(Button::new("submit-batch-held").label(ltext(self.lang, "links-gui-save-selected-in-queue")).disabled(!self.mutable() || selected == 0 || self.editor_dirty(cx)).on_click(cx.listener(|this, _, _, cx| this.submit(StartMode::Held, cx))))
                        .child(Button::new("submit-batch-immediate").primary().label(ltext(self.lang, "links-gui-add-and-start-selected")).disabled(!self.mutable() || selected == 0 || self.editor_dirty(cx)).on_click(cx.listener(|this, _, _, cx| this.submit(StartMode::Immediate, cx)))))
                    .child(note("batch-submit-help", ltext(self.lang, "links-gui-save-keeps-new-entries-without-starting-them-add-and-start-also")))
                )))
            .into_any_element()
    }
}

impl Render for LinksView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let narrow = window.viewport_size().width < px(980.);
        div().id("links-view").role(Role::Region).aria_label(ltext(self.lang, "links-gui-links-and-batches"))
            .track_focus(&self.root_focus).key_context("LiquidLinks").flex().flex_col().flex_1().min_w(px(0.)).min_h(px(0.))
            .on_action(cx.listener(|this, _: &ImportFiles, window, cx| this.choose_import(window, cx)))
            .when(!self.connected, |panel| panel.child(note("batch-observation-status", ltext(self.lang,
                if self.queue_summaries.is_empty() { "links-gui-observation-unavailable" } else { "links-gui-observation-last-known" }))))
            .when_some(self.error.as_ref().map(|error| error.text(self.lang)), |panel, error| panel.child(div().id("batch-client-error").p_3().bg(color(PANEL)).role(Role::Alert).aria_label(error.clone()).text_color(color(ERROR_TEXT)).child(error)))
            .when_some(self.notice.as_ref().map(|notice| notice.text(self.lang)), |panel, notice| panel.child(div().id("batch-client-status").role(Role::Status).aria_label(notice.clone()).px_4().py_2().text_size(px(12.)).text_color(color(TEXT_SECONDARY)).child(notice)))
            .when(self.pending.is_some(), |panel| panel.child(note("batch-operation-pending", ltext(self.lang, "links-gui-waiting-for-the-daemon-s-confirmation-the-intention-is-kept-do"))))
            .when(self.import_busy(), |panel| panel.child(div().px_4().py_2().flex().flex_wrap().items_center().gap_2()
                .child(div().flex_1().min_w(px(0.)).child(note("file-import-pending", if self.input_busy() {
                    ltext(self.lang, "links-gui-local-read-in-progress-you-can-go-to-downloads-and-control")
                } else {
                    ltext(self.lang, "links-gui-the-system-is-finishing-the-cancelled-read-the-capture-is-editable")
                })))
                .when_some(self.import_capture.request_id(), |panel, id| panel.child(Button::new("cancel-link-import").ghost().small().label(ltext(self.lang, "links-gui-cancel-read"))
                    .on_click(cx.listener(move |this, _, _, cx| this.cancel_import(id, cx)))))))
            .when(self.error.is_some() && !self.file_error && self.retry.is_some() && self.pending.is_none(), |panel| panel.child(Button::new("retry-batch-request").ghost().label(ltext(self.lang, "links-gui-retry-the-same-request"))
                .disabled(!self.connected || self.input_busy()).on_click(cx.listener(|this, _, _, cx| { if let Some(command) = this.retry.clone() { this.begin(command, cx); } }))))
            .child(if self.show_review { self.review(narrow, cx) } else { self.capture(cx) })
    }
}

fn valid_capture(text: &str) -> bool {
    text.len() <= MAX_BATCH_TEXT_BYTES && !text.contains('\0')
}
fn append_capture(previous: &str, pasted: &str) -> Option<String> {
    if !valid_capture(pasted) {
        return None;
    }
    let separator = if previous.is_empty() || previous.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    if previous
        .len()
        .checked_add(separator.len())?
        .checked_add(pasted.len())?
        > MAX_BATCH_TEXT_BYTES
    {
        return None;
    }
    Some(format!("{previous}{separator}{pasted}"))
}
fn valid_file_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
}
fn operation_for(command: &Command) -> Option<BatchOperation> {
    Some(match command {
        Command::CreateBatch {
            idempotency_key, ..
        }
        | Command::CreateBatchToQueue {
            idempotency_key, ..
        } => BatchOperation::Create {
            key: *idempotency_key,
        },
        Command::InspectBatch { id } => BatchOperation::Inspect { id: *id },
        Command::PatchBatch {
            id,
            expected_revision,
            ..
        } => BatchOperation::Patch {
            id: *id,
            revision: *expected_revision,
        },
        Command::SubmitBatch {
            id,
            expected_revision,
            ..
        } => BatchOperation::Submit {
            id: *id,
            revision: *expected_revision,
        },
        Command::RemoveBatch {
            id,
            expected_revision,
        } => BatchOperation::Remove {
            id: *id,
            revision: *expected_revision,
        },
        Command::ConfigureBatchQueue {
            id,
            expected_revision,
            ..
        } => BatchOperation::ConfigureQueue {
            id: *id,
            revision: *expected_revision,
        },
        _ => return None,
    })
}

fn batch_options(
    choice: &QueueChoice,
    draft: &PolicyDraft,
    cx: &App,
) -> Result<BatchQueueOptions, ()> {
    Ok(BatchQueueOptions {
        fields: choice.fields.clone(),
        patch: choice.patch.clone(),
        configuration_stamp: choice.resolved.as_ref().map(|r| r.stamp.clone()),
        selection: choice.selection,
        priority: choice.priority,
        policy_override: if choice.inherit_policy
            || choice.fields.is_some()
            || choice.patch.is_some()
        {
            None
        } else {
            Some(draft.read(cx)?)
        },
    })
}
fn queue_name(id: Uuid, summaries: &[QueueSummary]) -> String {
    summaries
        .iter()
        .find(|s| s.queue.id == id)
        .map(|s| s.queue.config.name.clone())
        .unwrap_or_else(|| id.to_string())
}
fn choice_for_batch(batch: &Batch, summaries: &[QueueSummary]) -> Option<QueueChoice> {
    batch.placement.as_ref().map(|p| QueueChoice {
        fields: None,
        patch: None,
        resolved: p
            .configuration_stamp
            .as_ref()
            .zip(p.policy_origins.as_ref())
            .map(
                |(stamp, origins)| liquid_protocol::options::ResolvedOptions {
                    policy: p.policy.clone(),
                    origins: origins.clone(),
                    directory: Some(batch.directory.clone()),
                    directory_origin: batch.directory_origin,
                    stamp: stamp.clone(),
                },
            ),
        selection: liquid_protocol::queues::QueueSelection {
            queue_id: p.queue_id,
            expected_revision: p.queue_revision,
        },
        name: queue_name(p.queue_id, summaries),
        priority: p.priority,
        inherit_policy: p.policy_origin != OptionOrigin::Explicit,
        inherit_directory: false,
        effective_policy: p.policy.clone(),
        policy_origin: p.policy_origin,
        directory: Some(batch.directory.clone()),
    })
}
fn batch_placement_text(batch: &Batch, summaries: &[QueueSummary], lang: Language) -> String {
    match &batch.placement {
        Some(p) => lformat(
            lang,
            "links-gui-batch-placement",
            &[
                (
                    "queue",
                    Arg::Message(&liquid_i18n::display_value(&queue_name(
                        p.queue_id, summaries,
                    ))),
                ),
                ("revision", Arg::Text(&p.queue_revision.to_string())),
                (
                    "priority",
                    Arg::Message(&liquid_i18n::priority(locale(lang), p.priority)),
                ),
                (
                    "origin",
                    Arg::Message(&liquid_i18n::option_origin(locale(lang), p.policy_origin)),
                ),
                ("policy", Arg::Message(&policy_summary(&p.policy, lang))),
                (
                    "directory",
                    Arg::Message(&liquid_i18n::option_origin(
                        locale(lang),
                        batch.directory_origin,
                    )),
                ),
            ],
        ),
        None => ltext(
            lang,
            "links-gui-general-saved-explicit-pending-entry-options-this-does-not-prove-past",
        ),
    }
}
fn entry_placement(entry: &BatchEntry) -> Option<(&QueuePlacement, OptionOrigin)> {
    if entry.retired_record.is_some() {
        return None;
    }
    if let Some(job) = projected_job(entry) {
        return Some((&job.placement, job.placement.directory_origin));
    }
    entry
        .job_id
        .is_none()
        .then_some((&entry.placement, entry.directory_origin))
}

fn entry_provenance_text(entry: &BatchEntry, summaries: &[QueueSummary], lang: Language) -> String {
    if let Some(receipt) = &entry.retired_record {
        return lformat(
            lang,
            "links-gui-retired-provenance",
            &[("receipt", Arg::Message(&receipt_message(receipt, lang)))],
        );
    }
    let Some((placement, directory_origin)) = entry_placement(entry) else {
        return lformat(
            lang,
            "links-gui-unobserved-provenance",
            &[(
                "id",
                Arg::Text(&entry.job_id.map(|id| id.to_string()).unwrap_or_default()),
            )],
        );
    };
    lformat(
        lang,
        "links-gui-entry-provenance",
        &[
            (
                "kind",
                Arg::Message(&ltext(
                    lang,
                    if entry.job_id.is_some() {
                        "links-gui-job-record"
                    } else {
                        "links-gui-pending-entry-options"
                    },
                )),
            ),
            (
                "queue",
                Arg::Message(&liquid_i18n::display_value(&queue_name(
                    placement.queue_id,
                    summaries,
                ))),
            ),
            (
                "priority",
                Arg::Message(&liquid_i18n::priority(locale(lang), placement.priority)),
            ),
            (
                "policy",
                Arg::Message(
                    &placement
                        .policy_origins
                        .as_ref()
                        .map(|origins| liquid_i18n::source_lines(locale(lang), origins).join(" / "))
                        .unwrap_or_else(|| {
                            liquid_i18n::option_origin(locale(lang), placement.policy_origin)
                        }),
                ),
            ),
            (
                "directory",
                Arg::Message(&liquid_i18n::option_origin(locale(lang), directory_origin)),
            ),
        ],
    )
}

/// Keep only this bounded batch's thin references. A missing resident Job does
/// not erase the Store projection or turn an accepted row into a new intention.
fn sync_batch_jobs(batch: &mut Batch, snapshot: &Snapshot) -> bool {
    let mut changed = false;
    for entry in &mut batch.entries {
        let incoming = match current_job(entry, snapshot) {
            Some(BatchJobRef::Resident(job)) => Some(BatchJob::from(job)),
            Some(BatchJobRef::Projected(_)) => continue,
            None => None,
        };
        if match (&entry.current_job, &incoming) {
            (Some(old), Some(new)) => {
                old.id != new.id
                    || old.revision != new.revision
                    || old.state != new.state
                    || old.policy != new.policy
                    || old.placement != new.placement
                    || old.destination != new.destination
                    || old.total != new.total
            }
            (None, None) => false,
            _ => true,
        } {
            entry.current_job = incoming;
            changed = true;
        }
    }
    changed
}
fn same_capture_binding(
    current: Option<&QueueChoice>,
    incoming: Option<&QueueChoice>,
    current_policy: &PolicyValues,
    incoming_policy: &PolicyValues,
) -> bool {
    if current.and_then(|c| c.fields.as_ref()) != incoming.and_then(|c| c.fields.as_ref())
        || current.and_then(|c| c.patch.as_ref()) != incoming.and_then(|c| c.patch.as_ref())
        || current.and_then(|c| c.resolved.as_ref()).map(|r| &r.stamp)
            != incoming.and_then(|c| c.resolved.as_ref()).map(|r| &r.stamp)
    {
        return false;
    }
    let key = |choice: &QueueChoice| {
        (
            choice.selection,
            choice.priority,
            choice.inherit_policy,
            choice.inherit_directory,
        )
    };
    current.map(key) == incoming.map(key)
        && incoming.is_none_or(|choice| {
            choice.fields.is_some()
                || choice.patch.is_some()
                || choice.inherit_policy
                || current_policy == incoming_policy
        })
}
fn same_summaries(left: &[BatchSummary], right: &[BatchSummary]) -> bool {
    left == right
}
fn selection_patches(batch: &Batch, selected: bool) -> Vec<BatchEntryPatch> {
    batch
        .entries
        .iter()
        .filter(|entry| entry.selected != selected)
        .map(|entry| BatchEntryPatch {
            entry_id: entry.id,
            selected: Some(selected),
            destination: None,
            url: None,
        })
        .collect()
}
fn entry_problem(entry: &BatchEntry, lang: Language) -> Option<String> {
    entry
        .problem
        .as_ref()
        .map(|problem| liquid_i18n::batch_problem_detail(locale(lang), problem))
}
fn duplicate_text(entry: &BatchEntry, lang: Language) -> String {
    entry
        .duplicates
        .iter()
        .map(|evidence| liquid_i18n::batch_duplicate(locale(lang), evidence))
        .collect::<Vec<_>>()
        .join(" / ")
}
fn submission_notice(batch: &Batch) -> LinksNotice {
    let Some(submission) = &batch.last_submission else {
        return LinksNotice::Local("links-gui-review-updated");
    };
    LinksNotice::Submission {
        accepted: submission
            .results
            .iter()
            .filter(|result| result.status == BatchEntryStatus::Accepted)
            .count(),
        started: submission
            .results
            .iter()
            .filter(|result| result.status == BatchEntryStatus::Started)
            .count(),
        existing: submission
            .results
            .iter()
            .filter(|result| result.status == BatchEntryStatus::AlreadyAccepted)
            .count(),
        rejected: submission
            .results
            .iter()
            .filter(|result| result.status == BatchEntryStatus::Rejected)
            .count(),
    }
}
fn field(
    id: &'static str,
    label: String,
    input: &Entity<InputState>,
    readonly: bool,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .min_w(px(0.))
        .child(
            div()
                .text_size(px(13.))
                .text_color(color(TEXT_SECONDARY))
                .child(label.clone()),
        )
        .child(
            field_input(input)
                .h(px(46.))
                .id(id)
                .accessibility_id(id)
                .aria_label(label)
                .readonly(readonly),
        )
        .into_any_element()
}
fn note(id: &'static str, text: impl AsRef<str>) -> AnyElement {
    let text = text.as_ref();
    div()
        .id(id)
        .role(Role::Label)
        .aria_value(text.to_owned())
        .w_full()
        .min_w(px(0.))
        .whitespace_normal()
        .text_size(px(12.))
        .text_color(color(TEXT_SECONDARY))
        .child(text.to_owned())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    // Import helpers explicitly. A glob through the UI module also imports
    // gpui_kit's `test` procedural macro and shadows Rust's builtin #[test].
    use super::{
        CaptureIntent, LinksError, LinksNotice, PendingBatch, QueueConfiguration,
        RemoveConfirmation, adopt_links_lists, append_capture, batch_placement_text,
        choice_for_batch, complete_capture_intent, duplicate_text, entry_placement, entry_problem,
        entry_provenance_text, policy_summary, queue_preview_text, receipt_message,
        same_capture_binding, selection_patches, sync_batch_jobs, valid_capture, valid_file_name,
    };
    use crate::{
        imports::{ImportCapture, ImportIssue, ImportMode},
        locale::Language,
        options::PolicyValues,
        queues::QueueChoice,
    };
    use liquid_protocol::{
        Command, Job, JobState, Snapshot, TransferMode, TransferPolicy, Uuid,
        batch::{
            Batch, BatchDirectory, BatchEntry, BatchJob, BatchOperation, BatchPlacement,
            BatchQueueOptions, DuplicateKind, DuplicateTarget, MAX_BATCH_TEXT_BYTES,
        },
        client::BatchOutcome,
        controls::ControlFailure,
        queues::{OptionOrigin, Priority, Queue, QueuePlacement, QueueSummary},
    };
    fn plain(value: &str) -> String {
        value
            .chars()
            .filter(|ch| !('\u{2066}'..='\u{2069}').contains(ch))
            .collect()
    }

    #[test]
    fn localized_batch_failure_preserves_create_key_private_capture_and_exact_ack_scope() {
        let mut intent = Some(CaptureIntent::for_draft(
            "https://user:fixture-secret@example.test/private/file?token=fixture-token&literal=%2B\r\nhttps://example.test/two".into(),
            "C:/Downloads".into(), "Café package".into(), None,
        ));
        let original = intent.as_ref().unwrap().clone();
        let operation = BatchOperation::Create { key: original.key };
        let pending = PendingBatch {
            operation,
            after: Some(7),
            replace_editor: true,
        };
        let problem = liquid_protocol::Problem::new(
            "revision_conflict",
            "batch_removed is diagnostic text only",
            "Review the batch revision",
        );
        let failure = ControlFailure::from_problem(problem.clone(), false);
        let mut outcome = BatchOutcome {
            completed_command: 7,
            operation,
            result: Err(failure.clone()),
        };
        assert!(pending.outcome(&outcome).is_none());
        outcome.completed_command = 8;
        outcome.operation = BatchOperation::Create {
            key: Uuid::new_v4(),
        };
        assert!(pending.outcome(&outcome).is_none());
        outcome.operation = operation;
        let result = pending.outcome(&outcome).unwrap();
        complete_capture_intent(&mut intent, Some(operation), &result);
        let error = LinksError::Control(result.unwrap_err());
        let es = plain(&error.text(Language::Es));
        let en = plain(&error.text(Language::En));
        assert_ne!(es, en);
        for message in [&es, &en] {
            assert!(message.contains("revision_conflict"));
            assert!(!message.contains("batch_removed"));
            assert!(!message.contains("fixture-secret") && !message.contains("fixture-token"));
            assert!(!message.contains("links-gui-") && !message.contains("links-common-"));
        }
        assert!(
            matches!(&error, LinksError::Control(value) if value.problem.as_ref() == Some(&problem) && !value.indeterminate)
        );
        let kept = intent.as_ref().unwrap();
        assert_eq!(kept.key, original.key);
        match kept.command() {
            Command::CreateBatch {
                text,
                directory,
                name,
                idempotency_key,
            } => {
                assert_eq!(text, original.text);
                assert_eq!(directory, original.directory);
                assert_eq!(name, original.name);
                assert_eq!(idempotency_key, original.key);
            }
            _ => panic!("same capture must keep its exact CreateBatch intention"),
        }
    }

    #[test]
    fn localized_import_issue_and_notice_never_replace_original_capture_or_classify_opaque_text() {
        use liquid_protocol::{
            batch_input::{BatchInputErrorKind, ImportedLinks},
            client::FileImportOutcome,
        };
        let original = "https://example.test/private?signature=fixture%2Bvalue&x=1\r\n";
        let mut capture = ImportCapture::default();
        let id = Uuid::new_v4();
        assert!(capture.begin(id, original.into(), ImportMode::Append));
        let issue = capture
            .resolve(
                FileImportOutcome {
                    request_id: id,
                    result: Ok(ImportedLinks {
                        text: "invalid\0input".into(),
                        files: 1,
                    }),
                },
                original,
            )
            .unwrap()
            .err()
            .unwrap();
        let ImportIssue::Input(input) = issue else {
            panic!("invalid imported controls must remain a typed input failure");
        };
        assert_eq!(input.kind, BatchInputErrorKind::UnsupportedControls);
        let error = LinksError::Input(input);
        assert_ne!(error.text(Language::Es), error.text(Language::En));
        assert!(matches!(error, LinksError::Input(value) if value == input));
        // A new, valid import still appends to the byte-exact original capture
        // after the failed read; presenting the error never normalizes its URL.
        let retry = Uuid::new_v4();
        assert!(capture.begin(retry, original.into(), ImportMode::Append));
        let merged = capture
            .resolve(
                FileImportOutcome {
                    request_id: retry,
                    result: Ok(ImportedLinks {
                        text: "https://example.test/new?x=%20&y=2".into(),
                        files: 1,
                    }),
                },
                original,
            )
            .unwrap()
            .ok()
            .unwrap();
        assert_eq!(
            merged.text,
            "https://example.test/private?signature=fixture%2Bvalue&x=1\r\n\nhttps://example.test/new?x=%20&y=2"
        );
        let notice = LinksNotice::Imported(2);
        assert!(plain(&notice.text(Language::Es)).contains("2 archivos"));
        assert!(plain(&notice.text(Language::En)).contains("2 files"));
        assert!(plain(&LinksNotice::Imported(1).text(Language::En)).contains("One file"));
        let diagnostic = LinksError::Technical("revision_conflict\u{1b}[31m\u{202e}opaque".into());
        for language in [Language::Es, Language::En] {
            let message = diagnostic.text(language);
            assert!(message.contains("revision_conflict"));
            assert!(!message.chars().any(char::is_control));
            assert!(!message.contains('\u{202e}'));
        }
        assert!(matches!(diagnostic, LinksError::Technical(_)));
    }

    #[test]
    fn fluent_batch_receipt_and_policy_keep_exact_u64_values_and_public_provenance() {
        let receipt = liquid_protocol::library::RetiredRecord {
            id: Uuid::new_v4(),
            previous_revision: u64::MAX - 2,
            revision: u64::MAX - 1,
            sequence: u64::MAX,
        };
        let policy = TransferPolicy {
            mode: TransferMode::Manual,
            max_streams: 64,
            bytes_per_second: Some(u64::MAX - 7),
        };
        let original = (receipt.clone(), policy.clone());
        for language in [Language::Es, Language::En] {
            let message = plain(&receipt_message(&receipt, language));
            assert!(message.contains(&receipt.id.to_string()));
            assert!(message.contains(&receipt.previous_revision.to_string()));
            assert!(message.contains(&receipt.revision.to_string()));
            assert!(message.contains(&receipt.sequence.to_string()));
            let message = plain(&policy_summary(&policy, language));
            assert!(message.contains("64") && message.contains(&(u64::MAX - 7).to_string()));
            assert!(!message.contains("links-gui-"));
        }
        assert_eq!(receipt, original.0);
        assert_eq!(policy, original.1);
    }

    #[test]
    fn links_last_valid_lists_survive_failed_list_worker_reset_and_do_not_ack_submit() {
        let current = batch();
        let mut view = liquid_protocol::client::ClientView {
            connected: true,
            snapshot: Snapshot {
                queues: vec![QueueSummary {
                    resolved: None,
                    queue: Queue::general(),
                    active: 0,
                    waiting: 0,
                    held: 0,
                    effective_policy: TransferPolicy::default(),
                    policy_origin: OptionOrigin::Global,
                }],
                batches: vec![liquid_protocol::batch::BatchSummary {
                    id: current.id,
                    revision: current.revision,
                    name: current.name.clone(),
                    entries: 2,
                    selected: 1,
                    accepted: 1,
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        let mut queues = vec![];
        let mut batches = vec![];
        let initial = adopt_links_lists(&mut queues, &mut batches, &view);
        assert!(initial.current && initial.changed);
        let saved_queues = queues.clone();
        let saved_batches = batches.clone();
        let intent = CaptureIntent::for_draft(
            "https://example.test/private?token=literal".into(),
            "C:/Downloads".into(),
            "Unsent capture".into(),
            None,
        );
        let operation = BatchOperation::Submit {
            id: current.id,
            revision: current.revision,
        };
        let pending = PendingBatch {
            operation,
            after: Some(12),
            replace_editor: true,
        };
        view.snapshot_error = Some("List failed".into());
        view.snapshot.queues.clear();
        view.snapshot.batches.clear();
        for unavailable in [&view, &liquid_protocol::client::ClientView::default()] {
            let observation = adopt_links_lists(&mut queues, &mut batches, unavailable);
            assert!(!observation.current && !observation.changed);
            assert_eq!(batches, saved_batches);
            assert_eq!(queues.len(), saved_queues.len());
            assert_eq!(queues[0].queue, saved_queues[0].queue);
            assert_eq!(queues[0].resolved, saved_queues[0].resolved);
            assert!(
                unavailable
                    .last_batch
                    .as_ref()
                    .and_then(|value| pending.outcome(value))
                    .is_none()
            );
        }
        // A sent receipt still reconciles by operation+ordinal while List is unavailable.
        let receipt = BatchOutcome {
            completed_command: 13,
            operation,
            result: Ok(Some(current.clone())),
        };
        assert_eq!(
            pending.outcome(&receipt).unwrap().unwrap().unwrap().id,
            current.id
        );
        view.snapshot_error = None;
        view.snapshot.queues = saved_queues;
        view.snapshot.batches = saved_batches;
        view.snapshot.batches[0].revision += 1;
        let observation = adopt_links_lists(&mut queues, &mut batches, &view);
        assert!(observation.current && observation.changed);
        assert_eq!(batches[0].revision, current.revision + 1);
        assert_eq!(intent.text, "https://example.test/private?token=literal");
        assert!(
            matches!(intent.command(), Command::CreateBatch { idempotency_key, .. } if idempotency_key == intent.key)
        );
        view.snapshot.batches[0].accepted = 3;
        assert!(!adopt_links_lists(&mut queues, &mut batches, &view).current);
        assert_eq!(batches[0].accepted, 1);
    }
    fn batch() -> Batch {
        Batch {
            placement: None,
            directory_origin: OptionOrigin::Explicit,
            id: Uuid::new_v4(),
            revision: 7,
            name: "Documents".into(),
            directory: "C:/Downloads".into(),
            entries: vec![
                BatchEntry {
                    metalink: None,
                    current_job: None,
                    retired_record: None,
                    placement: Default::default(),
                    directory_origin: OptionOrigin::Explicit,
                    id: 5,
                    name: "a.bin".into(),
                    source: "https://example.test".into(),
                    destination: "C:/Downloads/a.bin".into(),
                    selected: true,
                    job_id: None,
                    problem: None,
                    duplicates: vec![],
                    total: None,
                },
                BatchEntry {
                    metalink: None,
                    current_job: None,
                    retired_record: None,
                    placement: Default::default(),
                    directory_origin: OptionOrigin::Explicit,
                    id: 12,
                    name: "b.bin".into(),
                    source: "https://example.test".into(),
                    destination: "C:/Downloads/b.bin".into(),
                    selected: false,
                    job_id: Some(Uuid::new_v4()),
                    problem: None,
                    duplicates: vec![],
                    total: None,
                },
            ],
            last_submission: None,
        }
    }
    fn projection(id: Uuid) -> BatchJob {
        BatchJob {
            id,
            revision: 8,
            state: JobState::Paused,
            policy: TransferPolicy::default(),
            placement: QueuePlacement::default(),
            destination: "C:/Current/current.bin".into(),
            total: Some(1024),
        }
    }
    #[test]
    fn retired_or_unobserved_accepted_job_never_claims_the_pending_queues_later_options() {
        // Metadata-only projection fixture: accepted A applied X, then the
        // batch's remaining pending rows were configured to Y. No transfer.
        let mut current = batch();
        let id = current.entries[1].job_id.unwrap();
        let queue_x = Uuid::new_v4();
        let queue_y = Uuid::new_v4();
        let mut applied = projection(id);
        applied.placement.queue_id = queue_x;
        current.entries[1].current_job = Some(applied);
        current.placement = Some(BatchPlacement {
            queue_id: queue_y,
            queue_revision: 9,
            priority: Priority::High,
            policy: TransferPolicy::default(),
            policy_origin: OptionOrigin::Explicit,
            policy_origins: None,
            configuration_stamp: None,
        });
        for row in &mut current.entries {
            row.placement.queue_id = queue_y;
        }
        let observed = entry_provenance_text(&current.entries[1], &[], Language::En);
        assert!(observed.contains(&queue_x.to_string()));
        assert!(!observed.contains(&queue_y.to_string()));
        current.entries[1].current_job = None;
        let unobserved = entry_provenance_text(&current.entries[1], &[], Language::En);
        assert!(unobserved.contains(&id.to_string()));
        assert!(unobserved.contains("cannot be verified"));
        assert!(!unobserved.contains(&queue_y.to_string()));
        assert!(!unobserved.contains(&queue_x.to_string()));
        assert!(entry_placement(&current.entries[1]).is_none());
        current.entries[1].retired_record = Some(liquid_protocol::library::RetiredRecord {
            id,
            previous_revision: 8,
            revision: 9,
            sequence: 41,
        });
        let retired = entry_provenance_text(&current.entries[1], &[], Language::En);
        assert!(retired.contains(&id.to_string()));
        assert!(retired.contains("Previous applied queue and policy cannot be verified."));
        assert!(!retired.contains(&queue_y.to_string()));
        assert!(!retired.contains(&queue_x.to_string()));
        assert!(entry_placement(&current.entries[1]).is_none());
        let pending = entry_provenance_text(&current.entries[0], &[], Language::En);
        assert!(pending.contains(&queue_y.to_string()));
        let header = batch_placement_text(&current, &[], Language::En);
        assert!(header.contains("Pending-entry options"));
        assert!(header.contains(&queue_y.to_string()));
    }
    fn resident(projection: &BatchJob) -> Job {
        Job {
            id: projection.id,
            revision: projection.revision,
            generation: 1,
            name: "current.bin".into(),
            source: "https://example.test".into(),
            destination: projection.destination.clone(),
            state: projection.state.clone(),
            policy: projection.policy.clone(),
            placement: projection.placement.clone(),
            metrics: Default::default(),
            mirror_origins: vec![],
            received: 512,
            durable_bytes: 256,
            resumable: true,
            total: projection.total,
            expected_sha256: None,
            local_sha256: None,
            verification: liquid_protocol::Verification::NotRequested,
            problem: None,
        }
    }
    #[test]
    fn batch_projection_survives_missing_residency_and_only_newer_observation_replaces_it() {
        let mut current = batch();
        let id = current.entries[1].job_id.unwrap();
        let original_row = (
            current.entries[1].destination.clone(),
            current.entries[1].selected,
            current.entries[1].placement.clone(),
        );
        current.entries[1].current_job = Some(projection(id));
        assert!(!sync_batch_jobs(&mut current, &Snapshot::default()));
        assert_eq!(
            entry_placement(&current.entries[1]).unwrap().0,
            &current.entries[1].current_job.as_ref().unwrap().placement
        );
        let mut job = resident(current.entries[1].current_job.as_ref().unwrap());
        job.revision = 7;
        job.destination = "C:/Stale/old.bin".into();
        let mut snapshot = Snapshot {
            jobs: vec![job],
            ..Default::default()
        };
        assert!(!sync_batch_jobs(&mut current, &snapshot));
        assert_eq!(current.entries[1].current_job.as_ref().unwrap().revision, 8);
        snapshot.jobs[0].revision = 9;
        snapshot.jobs[0].placement.priority = Priority::High;
        assert!(sync_batch_jobs(&mut current, &snapshot));
        assert_eq!(current.entries[1].current_job.as_ref().unwrap().revision, 9);
        assert_eq!(
            entry_placement(&current.entries[1]).unwrap().0.priority,
            Priority::High
        );
        assert!(!sync_batch_jobs(&mut current, &Snapshot::default()));
        assert_eq!(
            (
                current.entries[1].destination.clone(),
                current.entries[1].selected,
                current.entries[1].placement.clone()
            ),
            original_row
        );
        current.entries[1].retired_record = Some(liquid_protocol::library::RetiredRecord {
            id,
            previous_revision: 9,
            revision: 10,
            sequence: 33,
        });
        assert!(sync_batch_jobs(&mut current, &snapshot));
        assert!(current.entries[1].current_job.is_none());
        assert_eq!(
            current.entries[1].retired_record.as_ref().unwrap().sequence,
            33
        );
        assert_eq!(
            (
                current.entries[1].destination.clone(),
                current.entries[1].selected,
                current.entries[1].placement.clone()
            ),
            original_row
        );
    }
    #[test]
    fn capture_intentions_keep_the_key_until_the_actual_draft_changes() {
        let first = CaptureIntent::for_draft(
            "https://example.test/a\nhttps://example.test/b".into(),
            "C:/Downloads".into(),
            "Package".into(),
            None,
        );
        let replay = CaptureIntent::for_draft(
            first.text.clone(),
            first.directory.clone(),
            first.name.clone(),
            Some(&first),
        );
        assert_eq!(first.key, replay.key);
        let changed = CaptureIntent::for_draft(
            first.text.clone(),
            first.directory.clone(),
            "Other package".into(),
            Some(&first),
        );
        assert_ne!(first.key, changed.key);
        assert!(
            matches!(first.command(), Command::CreateBatch { idempotency_key, .. } if idempotency_key == replay.key)
        );
    }
    #[test]
    fn accepted_capture_finishes_the_intention_but_failed_create_keeps_its_retry_key() {
        let first = CaptureIntent::for_draft(
            "https://example.test/a".into(),
            "C:/Downloads".into(),
            "Package".into(),
            None,
        );
        let mut pending = Some(first.clone());
        let create = Some(BatchOperation::Create { key: first.key });
        complete_capture_intent(
            &mut pending,
            create,
            &Err(ControlFailure::transport("IPC timeout")),
        );
        let retry = CaptureIntent::for_draft(
            first.text.clone(),
            first.directory.clone(),
            first.name.clone(),
            pending.as_ref(),
        );
        assert_eq!(retry.key, first.key);
        let accepted = Ok(Some(batch()));
        complete_capture_intent(
            &mut pending,
            Some(BatchOperation::Inspect { id: Uuid::new_v4() }),
            &accepted,
        );
        assert_eq!(pending.as_ref().unwrap().key, first.key);
        complete_capture_intent(
            &mut pending,
            Some(BatchOperation::Create {
                key: Uuid::new_v4(),
            }),
            &accepted,
        );
        assert_eq!(pending.as_ref().unwrap().key, first.key);
        complete_capture_intent(&mut pending, create, &accepted);
        assert!(pending.is_none());
        let next = CaptureIntent::for_draft(
            first.text.clone(),
            first.directory.clone(),
            first.name.clone(),
            pending.as_ref(),
        );
        assert_ne!(
            next.key, first.key,
            "identical input after an ACK is another intention"
        );
        assert_eq!(next.text, first.text);
        assert_eq!(next.directory, first.directory);
        assert_eq!(next.name, first.name);
    }
    #[test]
    fn batch_ack_requires_the_exact_operation_revision_and_later_sequence() {
        let batch = batch();
        let operation = BatchOperation::Submit {
            id: batch.id,
            revision: batch.revision,
        };
        let pending = PendingBatch {
            operation,
            after: Some(4),
            replace_editor: true,
        };
        let mut outcome = BatchOutcome {
            completed_command: 4,
            operation,
            result: Ok(Some(batch.clone())),
        };
        assert!(pending.outcome(&outcome).is_none());
        outcome.completed_command = 5;
        outcome.operation = BatchOperation::Submit {
            id: batch.id,
            revision: batch.revision + 1,
        };
        assert!(pending.outcome(&outcome).is_none());
        outcome.operation = operation;
        assert_eq!(
            pending.outcome(&outcome).unwrap().unwrap().unwrap().id,
            batch.id
        );
        outcome.result = Err(ControlFailure::transport("IPC timeout"));
        assert_eq!(
            pending.outcome(&outcome).unwrap().unwrap_err(),
            ControlFailure::transport("IPC timeout")
        );
    }
    #[test]
    fn mass_selection_uses_stable_entry_ids_and_never_changes_url_or_destination() {
        let batch = batch();
        let selected = selection_patches(&batch, true);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].entry_id, 12);
        assert_eq!(selected[0].selected, Some(true));
        assert!(selected[0].url.is_none() && selected[0].destination.is_none());
        let excluded = selection_patches(&batch, false);
        assert_eq!(excluded[0].entry_id, 5);
    }
    #[test]
    fn multiline_capture_is_bounded_and_preserves_previous_input() {
        assert_eq!(
            append_capture("first", "second\nthird").unwrap(),
            "first\nsecond\nthird"
        );
        assert!(append_capture(&"x".repeat(MAX_BATCH_TEXT_BYTES), "next").is_none());
        assert!(append_capture("kept", "invalid\0input").is_none());
        assert!(valid_capture(&"x".repeat(MAX_BATCH_TEXT_BYTES)));
        assert!(!valid_capture(&"x".repeat(MAX_BATCH_TEXT_BYTES + 1)));
    }
    #[test]
    fn duplicate_evidence_names_literal_matches_without_claiming_content_identity() {
        let mut entry = batch().entries.remove(0);
        entry.duplicates = vec![
            liquid_protocol::batch::DuplicateEvidence {
                kind: DuplicateKind::SameInputUrl,
                target: DuplicateTarget::Entry { entry_id: 12 },
            },
            liquid_protocol::batch::DuplicateEvidence {
                kind: DuplicateKind::SameDestination,
                target: DuplicateTarget::Job {
                    job_id: Uuid::nil(),
                },
            },
        ];
        let message = plain(&duplicate_text(&entry, Language::En));
        assert!(message.contains("Same literal input URL: row 12"));
        assert!(message.contains("Same destination: job"));
        assert!(!message.contains("same file") && !message.contains("same content"));
        entry.problem = Some(liquid_protocol::Problem::new(
            "destination_collision",
            "Destination is already used",
            "Rename this entry or deselect it",
        ));
        assert!(
            entry_problem(&entry, Language::En)
                .unwrap()
                .contains("Rename this entry or deselect it")
        );
    }
    #[test]
    fn removal_confirmation_captures_identity_and_revision_without_job_or_file_commands() {
        let current = batch();
        let confirmation = RemoveConfirmation {
            id: current.id,
            revision: current.revision,
            name: current.name.clone(),
            accepted: 1,
        };
        assert!(
            matches!(confirmation.command(&current), Some(Command::RemoveBatch { id, expected_revision }) if id == current.id && expected_revision == current.revision)
        );
        let mut changed = current.clone();
        changed.revision += 1;
        assert!(confirmation.command(&changed).is_none());
        changed = current;
        changed.id = Uuid::new_v4();
        assert!(confirmation.command(&changed).is_none());
        assert!(!valid_file_name("../escape.bin"));
        assert!(!valid_file_name("..\\escape.bin"));
        assert!(!valid_file_name("C:escape.bin"));
        assert!(valid_file_name("document.bin"));
    }

    fn queue_choice() -> QueueChoice {
        let queue = Queue::general();
        QueueChoice {
            fields: None,
            patch: None,
            resolved: None,
            selection: queue.selection(),
            name: queue.config.name.clone(),
            priority: Priority::High,
            inherit_policy: true,
            inherit_directory: true,
            effective_policy: queue.effective_policy(),
            policy_origin: queue.policy_origin(),
            directory: Some("C:/Queue".into()),
        }
    }
    #[test]
    fn queued_capture_key_binds_inheritance_and_survives_import_composition() {
        let options = BatchQueueOptions {
            fields: None,
            patch: None,
            configuration_stamp: None,
            selection: Queue::general().selection(),
            priority: Priority::High,
            policy_override: None,
        };
        let first = CaptureIntent::for_draft(
            "https://example.test/a?sig=%2B".into(),
            "C:/Custom".into(),
            "Archive".into(),
            None,
        )
        .with_queue(Some(options.clone()), true, None);
        let retry = CaptureIntent::for_draft(
            first.text.clone(),
            first.directory.clone(),
            first.name.clone(),
            Some(&first),
        )
        .with_queue(Some(options.clone()), true, Some(&first));
        assert_eq!(retry.key, first.key);
        assert!(
            matches!(first.command(),Command::CreateBatchToQueue{directory:BatchDirectory::Inherited,options:sent,idempotency_key,..} if sent==options&&idempotency_key==first.key)
        );
        let mut changed = options.clone();
        changed.selection.expected_revision += 1;
        let stale = CaptureIntent::for_draft(
            first.text.clone(),
            first.directory.clone(),
            first.name.clone(),
            Some(&first),
        )
        .with_queue(Some(changed), true, Some(&first));
        assert_ne!(stale.key, first.key);
        let explicit = CaptureIntent::for_draft(
            first.text.clone(),
            first.directory.clone(),
            first.name.clone(),
            Some(&first),
        )
        .with_queue(Some(options.clone()), false, Some(&first));
        assert_ne!(explicit.key, first.key);
        for replace in [false, true] {
            let text = liquid_protocol::batch_input::merge_text(
                &first.text,
                "https://example.test/b\r\n",
                replace,
            )
            .unwrap();
            let imported = CaptureIntent::for_draft(
                text,
                first.directory.clone(),
                first.name.clone(),
                Some(&first),
            )
            .with_queue(Some(options.clone()), true, Some(&first));
            assert_eq!(imported.queue_options, first.queue_options);
            assert_eq!(imported.directory, first.directory);
            assert_eq!(imported.name, first.name);
            assert!(imported.inherit_directory);
            assert_ne!(imported.key, first.key);
        }
        let legacy = CaptureIntent::for_draft(
            first.text.clone(),
            first.directory.clone(),
            first.name.clone(),
            Some(&first),
        )
        .with_queue(None, false, Some(&first));
        assert_ne!(legacy.key, first.key);
        assert!(matches!(legacy.command(), Command::CreateBatch { .. }));
    }
    #[test]
    fn configure_confirmation_binds_scope_identity_and_keeps_accepted_rows_untouched() {
        let current = batch();
        let snapshot = |batch: &Batch| {
            batch
                .entries
                .iter()
                .map(|entry| {
                    (
                        entry.id,
                        entry.job_id,
                        entry.destination.clone(),
                        entry.placement.clone(),
                        entry.directory_origin,
                        entry.selected,
                        entry.name.clone(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let before = snapshot(&current);
        let mut confirmation = QueueConfiguration {
            id: current.id,
            revision: current.revision,
            name: current.name.clone(),
            choice: queue_choice(),
        };
        for inherit in [false, true] {
            confirmation.choice.inherit_directory = inherit;
            assert!(
                matches!(confirmation.command_for(&current,None),Some(Command::ConfigureBatchQueue{id,expected_revision,inherit_directory,..}) if id==current.id&&expected_revision==current.revision&&inherit_directory==inherit)
            );
        }
        assert_eq!(snapshot(&current), before);
        let mut changed = current.clone();
        changed.revision += 1;
        assert!(confirmation.command_for(&changed, None).is_none());
        changed = current.clone();
        changed.id = Uuid::new_v4();
        assert!(confirmation.command_for(&changed, None).is_none());
        changed = current.clone();
        for entry in &mut changed.entries {
            entry.job_id = Some(Uuid::new_v4());
        }
        assert!(confirmation.command_for(&changed, None).is_none());
        confirmation.choice.inherit_policy = false;
        assert!(confirmation.command_for(&current, None).is_none());
        assert!(
            confirmation
                .command_for(&current, Some(TransferPolicy::default()))
                .is_some()
        );
    }
    #[test]
    fn multiline_add_paste_cannot_silently_change_an_existing_capture_binding() {
        let choice = queue_choice();
        let raw = PolicyValues {
            mode: TransferMode::Manual,
            streams: "4".into(),
            rate: "1024".into(),
        };
        assert!(same_capture_binding(
            Some(&choice),
            Some(&choice),
            &raw,
            &raw
        ));
        assert!(!same_capture_binding(None, Some(&choice), &raw, &raw));
        assert!(!same_capture_binding(Some(&choice), None, &raw, &raw));
        let mut changed = choice.clone();
        changed.selection.expected_revision += 1;
        assert!(!same_capture_binding(
            Some(&choice),
            Some(&changed),
            &raw,
            &raw
        ));
        changed = choice.clone();
        changed.inherit_directory = false;
        assert!(!same_capture_binding(
            Some(&choice),
            Some(&changed),
            &raw,
            &raw
        ));
        changed = choice.clone();
        changed.inherit_policy = false;
        let incomplete = PolicyValues {
            streams: "unfinished".into(),
            ..raw.clone()
        };
        assert!(!same_capture_binding(
            Some(&changed),
            Some(&changed),
            &raw,
            &incomplete
        ));
        assert!(same_capture_binding(
            Some(&changed),
            Some(&changed),
            &incomplete,
            &incomplete
        ));
    }
    #[test]
    fn capture_preview_names_a_shared_source_once_and_preserves_mixed_origins() {
        use liquid_protocol::options::{ConfigurationStamp, PolicyOrigins};

        let mut current = batch();
        let queue = Queue::general();
        let origin = OptionOrigin::GlobalRevision { revision: 73 };
        let mut origins = PolicyOrigins::uniform(origin);
        for mixed in [false, true] {
            if mixed {
                origins.bytes_per_second = OptionOrigin::Explicit;
            }
            current.placement = Some(BatchPlacement {
                policy_origins: Some(origins.clone()),
                configuration_stamp: Some(ConfigurationStamp {
                    global_revision: 73,
                    queue: queue.selection(),
                    profile: None,
                }),
                queue_id: queue.id,
                queue_revision: queue.revision,
                priority: Priority::Normal,
                policy: TransferPolicy::default(),
                policy_origin: origins.summary(),
            });
            let choice = choice_for_batch(&current, &[]).unwrap();
            for lang in [Language::Es, Language::En] {
                let preview = plain(&queue_preview_text(&choice, None, lang));
                let source = plain(&liquid_i18n::option_origin(lang, origin));
                assert_eq!(preview.matches(&source).count(), if mixed { 2 } else { 1 });
                for line in liquid_i18n::source_lines(lang, &origins) {
                    assert_eq!(preview.contains(&plain(&line)), mixed, "{preview}");
                }
            }
        }
    }

    #[test]
    fn applied_batch_preview_keeps_its_saved_revision_and_policy_after_queue_changes() {
        let mut current = batch();
        let mut queue = Queue::general();
        let applied = TransferPolicy {
            mode: TransferMode::Manual,
            max_streams: 6,
            bytes_per_second: Some(1000),
        };
        current.placement = Some(BatchPlacement {
            policy_origins: None,
            configuration_stamp: None,
            queue_id: queue.id,
            queue_revision: 3,
            priority: Priority::High,
            policy: applied.clone(),
            policy_origin: OptionOrigin::Queue {
                id: queue.id,
                revision: 3,
            },
        });
        queue.revision = 4;
        queue.config.policy = Some(TransferPolicy {
            mode: TransferMode::Sequential,
            max_streams: 1,
            bytes_per_second: None,
        });
        let summary = QueueSummary {
            resolved: None,
            effective_policy: queue.effective_policy(),
            policy_origin: queue.policy_origin(),
            queue,
            active: 0,
            waiting: 0,
            held: 0,
        };
        let choice = choice_for_batch(&current, &[summary]).unwrap();
        assert_eq!(choice.selection.expected_revision, 3);
        assert_eq!(choice.effective_policy, applied);
        assert!(
            !choice.inherit_directory,
            "reconfiguration initially preserves every row's destination"
        );
    }
    #[test]
    fn retired_batch_entry_never_uses_a_cached_live_job_placement() {
        let mut current = batch();
        let entry = &mut current.entries[1];
        let id = entry.job_id.unwrap();
        entry.retired_record = Some(liquid_protocol::library::RetiredRecord {
            id,
            previous_revision: 7,
            revision: 8,
            sequence: 20,
        });
        let moved = QueuePlacement {
            queue_id: Uuid::new_v4(),
            priority: Priority::High,
            ..Default::default()
        };
        entry.current_job = Some(BatchJob {
            placement: moved,
            ..projection(id)
        });
        assert!(entry_placement(entry).is_none());
    }

    #[test]
    fn accepted_entry_uses_the_canonical_job_placement_while_pending_uses_saved_options() {
        let mut current = batch();
        let moved = QueuePlacement {
            queue_id: Uuid::new_v4(),
            priority: Priority::Low,
            policy_origin: OptionOrigin::Queue {
                id: Uuid::new_v4(),
                revision: 9,
            },
            directory_origin: OptionOrigin::Explicit,
            ..Default::default()
        };
        current.entries[1].current_job = Some(BatchJob {
            placement: moved.clone(),
            ..projection(current.entries[1].job_id.unwrap())
        });
        let accepted = &current.entries[1];
        let pending = &current.entries[0];
        assert_eq!(
            entry_placement(accepted),
            Some((&moved, OptionOrigin::Explicit))
        );
        assert_eq!(
            entry_placement(pending),
            Some((&pending.placement, pending.directory_origin))
        );
    }
    #[test]
    fn configure_queue_ack_cannot_be_completed_by_another_batch_operation() {
        let id = Uuid::new_v4();
        let operation = BatchOperation::ConfigureQueue { id, revision: 7 };
        let pending = PendingBatch {
            operation,
            after: Some(20),
            replace_editor: true,
        };
        let mut outcome = BatchOutcome {
            completed_command: 21,
            operation: BatchOperation::Submit { id, revision: 7 },
            result: Ok(Some(batch())),
        };
        assert!(pending.outcome(&outcome).is_none());
        outcome.operation = operation;
        assert!(pending.outcome(&outcome).is_some());
        outcome.completed_command = 20;
        assert!(pending.outcome(&outcome).is_none());
        outcome.completed_command = 21;
        outcome.operation = BatchOperation::ConfigureQueue { id, revision: 8 };
        assert!(pending.outcome(&outcome).is_none());
    }
    #[test]
    fn refreshing_batch_preconditions_keeps_staged_patch_queue_and_directory_scope() {
        use liquid_protocol::options::{Override, PolicyPatch};
        let current = batch();
        let mut choice = queue_choice();
        choice.patch = Some(PolicyPatch {
            mode: Some(Override::Inherit),
            max_streams: None,
            bytes_per_second: Some(Override::Set(None)),
        });
        choice.inherit_directory = true;
        let confirmation = QueueConfiguration {
            id: current.id,
            revision: current.revision,
            name: current.name.clone(),
            choice,
        };
        let mut latest = current.clone();
        latest.revision += 2;
        let refreshed = confirmation.rebased(&latest).unwrap();
        assert_eq!(refreshed.revision, latest.revision);
        assert_eq!(refreshed.choice.patch, confirmation.choice.patch);
        assert_eq!(refreshed.choice.selection, confirmation.choice.selection);
        assert!(refreshed.choice.inherit_directory);
        assert!(
            matches!(refreshed.command_for(&latest,None),Some(Command::ConfigureBatchQueue{expected_revision,options,inherit_directory:true,..}) if expected_revision==latest.revision&&options.patch==confirmation.choice.patch)
        );
        latest.id = Uuid::new_v4();
        assert!(confirmation.rebased(&latest).is_none());
    }
}
