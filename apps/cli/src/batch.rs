//! Links workspace: a bounded editor and review of daemon-owned batches.
use super::{
    Field, Language, Theme,
    queues::{BatchQueue, SelectionAction, Selector},
};
use crate::{absolute_output, safe_text};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use liquid_protocol::{
    Command, Snapshot, StartMode, TransferPolicy, Uuid,
    batch::{
        Batch, BatchDirectory, BatchEntry, BatchEntryPatch, BatchEntryStatus, BatchOperation,
        BatchQueueOptions, MAX_BATCH_TEXT_BYTES,
    },
    batch_input::{BatchInputError, BatchInputErrorKind, MAX_IMPORT_FILES, merge_text},
    client::{BatchOutcome, FileImportOutcome},
    controls::ControlFailure,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{Cell, Paragraph, Row, Table, TableState, Wrap},
};
use std::path::PathBuf;

#[allow(
    clippy::large_enum_variant,
    reason = "Commands are bounded control-plane values; keep them inline without another allocation per command"
)]
pub(super) enum Action {
    EditQueueFields(liquid_protocol::options::PolicyOverrides),
    EditQueuePatch(liquid_protocol::options::PolicyPatch),
    None,
    Send(Command),
    Downloads,
    OpenJob(Uuid),
    ReadFiles {
        request_id: Uuid,
        paths: Vec<PathBuf>,
    },
    CancelRead {
        request_id: Uuid,
    },
    Exit,
}
#[derive(Clone, Copy)]
enum Page {
    CaptureOptions,
    Options,
    ConfigureQueue,
    List,
    New,
    Import,
    Review,
    Edit,
    Confirm(StartMode),
    Remove,
}

#[derive(Clone, Copy)]
enum ImportMode {
    Append,
    Replace,
}

struct PendingImport {
    request_id: Uuid,
    mode: ImportMode,
    original_text: String,
}
struct EntryOptions<'a> {
    placement: Option<&'a liquid_protocol::queues::QueuePlacement>,
    directory_origin: Option<liquid_protocol::queues::OptionOrigin>,
    destination: &'a std::path::Path,
    current_job: Option<liquid_protocol::batch::BatchJobRef<'a>>,
}
fn entry_options<'a>(row: &'a BatchEntry, snapshot: &'a Snapshot) -> EntryOptions<'a> {
    let current_job = liquid_protocol::batch::current_job(row, snapshot);
    if let Some(job) = current_job.as_ref() {
        EntryOptions {
            placement: Some(job.placement()),
            directory_origin: Some(job.placement().directory_origin),
            destination: job.destination(),
            current_job,
        }
    } else {
        EntryOptions {
            placement: row.job_id.is_none().then_some(&row.placement),
            directory_origin: row.job_id.is_none().then_some(row.directory_origin),
            destination: &row.destination,
            current_job: None,
        }
    }
}

#[derive(Default)]
struct Text {
    value: String,
    cursor: usize,
}
impl Text {
    fn insert(&mut self, value: &str) -> bool {
        if self.value.len().saturating_add(value.len()) > MAX_BATCH_TEXT_BYTES
            || value
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\r' | '\n'))
        {
            return false;
        }
        self.value.insert_str(self.cursor, value);
        self.cursor += value.len();
        true
    }
    fn key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                self.insert("\n");
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.value.clear();
                self.cursor = 0;
            }
            _ => {
                // Field's Unicode movement/editing is reused; only insertion
                // has the multiline buffer's independent aggregate limit.
                if let KeyCode::Char(c) = key.code
                    && !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                {
                    self.insert(&c.to_string());
                } else {
                    let mut field = Field {
                        value: std::mem::take(&mut self.value),
                        cursor: self.cursor,
                    };
                    field.key(key);
                    self.value = field.value;
                    self.cursor = field.cursor;
                }
            }
        }
    }
}

enum LinksError {
    Local(&'static str),
    Failure(ControlFailure),
    Input(BatchInputError),
}
impl LinksError {
    fn render(&self, language: Language) -> String {
        let locale = crate::downloads::locale(language);
        match self {
            Self::Local(key) => tr(language, key),
            Self::Failure(failure) => liquid_i18n::batch_failure(locale, failure),
            Self::Input(error) => liquid_i18n::batch_input_error(locale, error),
        }
    }
}
enum LinksNotice {
    Local(&'static str),
    Imported {
        files: u8,
    },
    Submission {
        accepted: usize,
        started: usize,
        rejected: usize,
    },
}
impl LinksNotice {
    fn render(&self, language: Language) -> String {
        use liquid_i18n::Arg;
        match self {
            Self::Local(key) => tr(language, key),
            Self::Imported { files } => msg(
                language,
                "links-tui-imported-count",
                &[("files", Arg::Number(u16::from(*files)))],
            ),
            Self::Submission {
                accepted,
                started,
                rejected,
            } => msg(
                language,
                "links-tui-submission-counts",
                &[
                    ("accepted", Arg::Text(&accepted.to_string())),
                    ("started", Arg::Text(&started.to_string())),
                    ("rejected", Arg::Text(&rejected.to_string())),
                ],
            ),
        }
    }
}
fn tr(language: Language, key: &'static str) -> String {
    super::terminal_translation(language, key)
}
fn msg(
    language: Language,
    key: &'static str,
    args: &[(&'static str, liquid_i18n::Arg<'_>)],
) -> String {
    liquid_i18n::format(crate::downloads::locale(language), key, args)
}
// Fluent isolates protect composed strings, but are not terminal cells.
// Remove them before Ratatui layout in both modes: retaining them lets its
// buffer differ from ConPTY/headless cursor widths during incremental updates.
// Editable buffers, DTOs and the shared Fluent catalog remain untouched.
fn present(value: &str, ascii: bool) -> String {
    value
        .chars()
        .filter(|c| (!c.is_control() || *c == '\n') && (!matches!(c, '\u{2066}'..='\u{2069}')))
        .map(|c| crate::tui::terminal_char(c, ascii))
        .collect()
}
fn data(value: &str) -> String {
    liquid_i18n::display_value(value)
}

fn value_line(language: Language, label: &'static str, value: &str) -> String {
    msg(
        language,
        "links-tui-field-value",
        &[
            ("label", liquid_i18n::Arg::Message(&tr(language, label))),
            ("value", liquid_i18n::Arg::Message(value)),
        ],
    )
}
fn policy_line(language: Language, policy: &TransferPolicy) -> String {
    msg(
        language,
        "links-tui-policy-values",
        &[
            (
                "mode",
                liquid_i18n::Arg::Message(&liquid_i18n::transfer_mode(
                    crate::downloads::locale(language),
                    policy.mode,
                )),
            ),
            ("streams", liquid_i18n::Arg::Number(policy.max_streams)),
            (
                "rate",
                liquid_i18n::Arg::Message(&liquid_i18n::bandwidth_cap(
                    crate::downloads::locale(language),
                    policy.bytes_per_second,
                )),
            ),
        ],
    )
}
fn public_problem_lines(language: Language, problem: &liquid_protocol::Problem) -> Vec<String> {
    let mut lines = vec![liquid_i18n::batch_problem(
        crate::downloads::locale(language),
        problem,
    )];
    if problem.abbreviated {
        lines.push(tr(language, "links-tui-public-diagnostic-abbreviated"));
    }
    // These are already public bounded diagnostics. Preserve every provided
    // byte of visible message/action rather than applying another display cap.
    lines.extend([
        tr(language, "links-tui-public-diagnostic-message"),
        safe_text(&problem.message),
        tr(language, "links-tui-public-diagnostic-action"),
        safe_text(&problem.action),
    ]);
    lines
}

pub(super) struct Screen {
    observation_current: bool,
    defaults_pending: bool,
    options_scroll: u16,
    capture_queue: Option<BatchQueue>,
    staged_queue: Option<(Uuid, u64, BatchQueue)>,
    queue_selector: Option<Selector>,
    queue_selector_review: bool,
    page: Page,
    text: Text,
    directory: Field,
    name: Field,
    create_key: Uuid,
    submitted_create: Option<(String, PathBuf, String, Option<BatchQueue>)>,
    focus: usize,
    batch: Option<Batch>,
    list_index: usize,
    row: usize,
    table: TableState,
    edit_destination: Field,
    edit_url: Field,
    pending: Option<(BatchOperation, u64)>,
    retry: Option<Command>,
    error: Option<LinksError>,
    notice: Option<LinksNotice>,
    import_paths: Text,
    import_pending: Option<PendingImport>,
    import_return: Page,
}
impl Default for Screen {
    fn default() -> Self {
        Self {
            observation_current: false,
            defaults_pending: true,
            options_scroll: 0,
            capture_queue: None,
            staged_queue: None,
            queue_selector: None,
            queue_selector_review: false,
            page: Page::List,
            text: Text::default(),
            directory: Field::default(),
            name: Field {
                value: "Enlaces".into(),
                cursor: 7,
            },
            create_key: Uuid::new_v4(),
            submitted_create: None,
            focus: 0,
            batch: None,
            list_index: 0,
            row: 0,
            table: TableState::default(),
            edit_destination: Field::default(),
            edit_url: Field::default(),
            pending: None,
            retry: None,
            error: None,
            notice: None,
            import_paths: Text::default(),
            import_pending: None,
            import_return: Page::List,
        }
    }
}
impl Screen {
    /// A package editor may borrow only the explicitly opened, idle Links review.
    pub(super) fn package_batch(&self) -> Option<&Batch> {
        (self.pending.is_none()
            && self.queue_selector.is_none()
            && self.import_pending.is_none()
            && matches!(self.page, Page::Review))
        .then_some(self.batch.as_ref())
        .flatten()
    }
    pub(super) fn adopt_package_batch(&mut self, batch: Batch) {
        if self.pending.is_none()
            && matches!(self.page, Page::Review | Page::Confirm(_))
            && self
                .batch
                .as_ref()
                .is_some_and(|old| old.id == batch.id && old.revision <= batch.revision)
        {
            self.row = self.row.min(batch.entries.len().saturating_sub(1));
            self.batch = Some(batch);
        }
    }
    pub(super) fn package_submission(&self) -> Option<(&Batch, StartMode)> {
        match self.page {
            Page::Confirm(mode) if self.pending.is_none() => Some((self.batch.as_ref()?, mode)),
            _ => None,
        }
    }
    pub fn retire_reference(&mut self, receipt: &liquid_protocol::library::RetiredRecord) {
        if !receipt.matches(receipt.id, receipt.previous_revision) {
            return;
        }
        if let Some(batch) = &mut self.batch {
            for row in &mut batch.entries {
                if row.job_id == Some(receipt.id) {
                    row.current_job = None;
                    row.retired_record = Some(receipt.clone());
                }
            }
        }
    }
    pub fn can_open_settings(&self) -> bool {
        self.pending.is_none()
            && self.import_pending.is_none()
            && self.queue_selector.is_none()
            && (matches!(
                self.page,
                Page::List | Page::Review | Page::Options | Page::CaptureOptions
            ) || matches!(self.page, Page::New) && self.focus >= 3)
    }
    pub fn adopt_defaults(&mut self, snapshot: &Snapshot, current: bool) {
        self.observation_current = current;
        if !current || !self.defaults_pending || !matches!(self.page, Page::New) {
            return;
        }
        if self.capture_queue.is_some()
            || !self.text.value.is_empty()
            || !self.directory.value.is_empty()
            || self.name.value != "Enlaces"
            || self.submitted_create.is_some()
            || self.import_pending.is_some()
        {
            self.defaults_pending = false;
            return;
        }
        let Some(summary) = snapshot
            .queues
            .iter()
            .find(|s| s.queue.id == liquid_protocol::queues::GENERAL_QUEUE_ID)
        else {
            return;
        };
        let Some(resolved) = &summary.resolved else {
            return;
        };
        self.capture_queue = Some(BatchQueue {
            resolved: Some(Box::new(resolved.clone())),
            options: BatchQueueOptions {
                fields: Some(Default::default()),
                patch: None,
                configuration_stamp: Some(resolved.stamp.clone()),
                selection: summary.queue.selection(),
                priority: liquid_protocol::queues::Priority::Normal,
                policy_override: None,
            },
            name: summary.queue.config.name.clone(),
            inherit_directory: resolved.directory.is_some(),
        });
        self.defaults_pending = false;
    }
    pub fn set_queue_fields(
        &mut self,
        fields: liquid_protocol::options::PolicyOverrides,
        snapshot: &Snapshot,
    ) {
        self.defaults_pending = false;
        self.set_queue_policy(TransferPolicy::default(), snapshot);
        let review = matches!(self.page, Page::Review);
        let binding = if review {
            self.staged_queue.as_mut().map(|(_, _, b)| b)
        } else {
            self.capture_queue.as_mut()
        };
        if let Some(binding) = binding {
            binding.options.fields = Some(fields);
            binding.options.patch = None;
            binding.options.policy_override = None;
            binding.options.configuration_stamp = None;
        }
    }
    pub fn set_queue_patch(
        &mut self,
        patch: liquid_protocol::options::PolicyPatch,
        snapshot: &Snapshot,
    ) {
        if let Some(batch) = &self.batch
            && let Some(mut binding) = self.queue_for_review(snapshot)
        {
            binding.options.patch = Some(patch);
            binding.options.fields = None;
            binding.options.policy_override = None;
            binding.options.configuration_stamp = None;
            self.staged_queue = Some((batch.id, batch.revision, binding));
        }
    }
    pub fn reconcile_options(&mut self, outcome: Option<&liquid_protocol::client::OptionsOutcome>) {
        if let Some(selector) = &mut self.queue_selector {
            selector.reconcile_options(outcome);
        }
    }
    pub fn observe_queues(&mut self, snapshot: &Snapshot, current: bool) {
        if let Some(selector) = &mut self.queue_selector {
            selector.observe_queues(snapshot, current);
        }
    }
    pub fn paste_from_add(
        &mut self,
        value: &str,
        directory: Option<PathBuf>,
        queue: Option<BatchQueue>,
    ) -> bool {
        if !self.paste_new(value, directory) {
            return false;
        }
        self.capture_queue = queue;
        true
    }
    fn queue_for_review(&self, snapshot: &Snapshot) -> Option<BatchQueue> {
        let batch = self.batch.as_ref()?;
        if let Some((id, _, binding)) = &self.staged_queue
            && *id == batch.id
        {
            return Some(binding.clone());
        }
        let placement = batch.placement.as_ref();
        let queue_id = placement.map_or(liquid_protocol::queues::GENERAL_QUEUE_ID, |p| p.queue_id);
        let summary = snapshot.queues.iter().find(|s| s.queue.id == queue_id)?;
        Some(BatchQueue {
            resolved: None,
            options: BatchQueueOptions {
                fields: None,
                configuration_stamp: placement.and_then(|p| p.configuration_stamp.clone()),
                patch: Some(Default::default()),
                selection: liquid_protocol::queues::QueueSelection {
                    queue_id,
                    expected_revision: placement
                        .map_or(summary.queue.revision, |p| p.queue_revision),
                },
                priority: placement
                    .map_or(liquid_protocol::queues::Priority::Normal, |p| p.priority),
                policy_override: None,
            },
            name: summary.queue.config.name.clone(),
            inherit_directory: false,
        })
    }
    pub fn editable_queue_policy(&self, snapshot: &Snapshot) -> Option<TransferPolicy> {
        let binding = if matches!(self.page, Page::Review) {
            self.queue_for_review(snapshot)
        } else {
            self.capture_queue.clone()
        };
        if let Some(policy) = binding
            .as_ref()
            .and_then(|b| b.options.policy_override.clone())
        {
            return Some(policy);
        }
        if matches!(self.page, Page::Review)
            && let Some(policy) = self
                .batch
                .as_ref()
                .and_then(|b| b.placement.as_ref().map(|p| p.policy.clone()))
        {
            return Some(policy);
        }
        let id = binding.map_or(liquid_protocol::queues::GENERAL_QUEUE_ID, |b| {
            b.options.selection.queue_id
        });
        snapshot
            .queues
            .iter()
            .find(|s| s.queue.id == id)
            .map(|s| s.effective_policy.clone())
    }
    pub fn set_queue_policy(&mut self, policy: TransferPolicy, snapshot: &Snapshot) {
        let review = matches!(self.page, Page::Review);
        let mut binding = if review {
            self.queue_for_review(snapshot)
        } else {
            self.capture_queue.clone()
        };
        if binding.is_none()
            && let Some(summary) = snapshot
                .queues
                .iter()
                .find(|s| s.queue.id == liquid_protocol::queues::GENERAL_QUEUE_ID)
        {
            binding = Some(BatchQueue {
                resolved: None,
                options: BatchQueueOptions {
                    fields: None,
                    configuration_stamp: None,
                    patch: None,
                    selection: summary.queue.selection(),
                    priority: liquid_protocol::queues::Priority::Normal,
                    policy_override: None,
                },
                name: summary.queue.config.name.clone(),
                inherit_directory: false,
            });
        }
        if let Some(mut binding) = binding {
            binding.options.policy_override = Some(policy);
            if review {
                if let Some(batch) = &self.batch {
                    self.staged_queue = Some((batch.id, batch.revision, binding));
                }
            } else {
                self.capture_queue = Some(binding);
            }
            self.notice = Some(LinksNotice::Local("links-tui-policy-prepared"));
        }
    }
    fn clipboard_ready(&self) -> bool {
        matches!(self.page, Page::List | Page::New)
            && self.queue_selector.is_none()
            && self.pending.is_none()
            && self.import_pending.is_none()
            && self.retry.is_none()
            && self.submitted_create.is_none()
    }
    #[cfg(windows)]
    pub(super) fn paste_target(&self) -> Option<Uuid> {
        (self.clipboard_ready() && (matches!(self.page, Page::List) || self.focus == 0))
            .then_some(self.create_key)
    }
    #[cfg(windows)]
    pub(super) fn accepts_new_capture(&self) -> bool {
        self.clipboard_ready()
            && self.text.value.is_empty()
            && self.directory.value.is_empty()
            && self.name.value == "Enlaces"
            && self.capture_queue.is_none()
    }
    #[cfg(windows)]
    pub(super) fn paste_failed(&mut self, message: &'static str) {
        self.error = Some(LinksError::Local(message));
    }
    pub fn append_clipboard(&mut self, link: &str, snapshot: &Snapshot) -> bool {
        if !self.clipboard_ready() {
            self.error = Some(LinksError::Local("clipboard-finish-editor"));
            return false;
        }
        match liquid_protocol::batch_input::merge_text(&self.text.value, link, false) {
            Ok(value) => {
                self.adopt_defaults(snapshot, self.observation_current);
                let cursor = value.len();
                self.install_paste(Text { value, cursor }, None);
                let message = if link.trim_end_matches(['\r', '\n']).contains(['\r', '\n']) {
                    "clipboard-tui-appended"
                } else {
                    "clipboard-added"
                };
                self.notice = Some(LinksNotice::Local(message));
                true
            }
            Err(e) => {
                self.error = Some(LinksError::Input(e));
                false
            }
        }
    }
    pub fn paste_new(&mut self, value: &str, directory: Option<PathBuf>) -> bool {
        // A durable result for the old command may still arrive while this
        // workspace is hidden behind Downloads or Add. Never replace that
        // intention's draft with unrelated text before its outcome is known.
        if self.pending.is_some() || self.import_pending.is_some() {
            self.error = Some(LinksError::Local("links-tui-pending-capture"));
            return false;
        }
        let mut next = Text::default();
        if !next.insert(value) {
            self.error = Some(LinksError::Local("links-tui-invalid-paste"));
            return false;
        }
        self.install_paste(next, directory);
        true
    }
    pub fn paste_error(&self, language: Language) -> Option<String> {
        self.error.as_ref().map(|error| error.render(language))
    }
    fn install_paste(&mut self, next: Text, directory: Option<PathBuf>) {
        self.page = Page::New;
        self.defaults_pending = false;
        self.focus = 0;
        self.text = next;
        if let Some(directory) = directory {
            self.directory.value = directory.to_string_lossy().into_owned();
            self.directory.cursor = self.directory.value.len();
        }
        self.error = None;
    }
    pub fn failed_send(&mut self, error: String) {
        self.pending = None;
        self.error = Some(LinksError::Failure(ControlFailure::local(error, false)));
    }
    pub fn import_failed(&mut self, request_id: Uuid, error: BatchInputError, _language: Language) {
        if self
            .import_pending
            .as_ref()
            .is_none_or(|pending| pending.request_id != request_id)
        {
            return;
        }
        self.import_pending = None;
        self.error = Some(LinksError::Input(error));
        self.notice = None;
    }
    pub fn reconcile_import(&mut self, outcome: &FileImportOutcome, _language: Language) {
        let Some(pending) = self.import_pending.as_ref() else {
            return;
        };
        if pending.request_id != outcome.request_id {
            return;
        }
        let pending = self.import_pending.take().unwrap();
        match &outcome.result {
            Err(error) => {
                self.error = Some(LinksError::Input(*error));
                self.notice = None;
            }
            Ok(_) if self.text.value != pending.original_text => {
                self.error = Some(LinksError::Local(
                    "links-tui-the-capture-changed-loaded-text-was-not",
                ));
                self.notice = None;
            }
            Ok(imported) => match merge_text(
                &self.text.value,
                &imported.text,
                matches!(pending.mode, ImportMode::Replace),
            ) {
                Ok(text) => {
                    self.text.cursor = text.len();
                    self.text.value = text;
                    self.page = Page::New;
                    self.focus = 0;
                    self.error = None;
                    self.notice = Some(LinksNotice::Imported {
                        files: imported.files,
                    });
                }
                Err(error) => {
                    self.error = Some(LinksError::Input(error));
                    self.notice = None;
                }
            },
        }
    }
    fn begin_import_form(&mut self) {
        self.defaults_pending = false;
        self.import_return = self.page;
        self.page = Page::Import;
        self.focus = 0;
        self.error = None;
    }
    fn begin_import(&mut self, mode: ImportMode) -> Action {
        let mut paths = Vec::new();
        for line in self
            .import_paths
            .value
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
        {
            let line = line
                .strip_prefix('"')
                .and_then(|line| line.strip_suffix('"'))
                .unwrap_or(line);
            paths.push(PathBuf::from(line));
            if paths.len() > MAX_IMPORT_FILES {
                break;
            }
        }
        if paths.is_empty()
            || paths.len() > MAX_IMPORT_FILES
            || paths.iter().any(|path| path.as_os_str().is_empty())
        {
            let error = BatchInputError {
                kind: BatchInputErrorKind::InvalidSelection,
                file_index: None,
            };
            self.error = Some(LinksError::Input(error));
            return Action::None;
        }
        let request_id = Uuid::new_v4();
        self.import_pending = Some(PendingImport {
            request_id,
            mode,
            original_text: self.text.value.clone(),
        });
        self.error = None;
        self.notice = None;
        Action::ReadFiles { request_id, paths }
    }
    pub fn reconcile(&mut self, outcome: Option<&BatchOutcome>) {
        let (Some((wanted, after)), Some(outcome)) = (&self.pending, outcome) else {
            return;
        };
        if wanted != &outcome.operation || outcome.completed_command <= *after {
            return;
        }
        let removed = matches!(wanted, BatchOperation::Remove { .. });
        let created = matches!(wanted, BatchOperation::Create { .. });
        let configured = matches!(wanted, BatchOperation::ConfigureQueue { .. });
        self.pending = None;
        match &outcome.result {
            Ok(Some(batch)) => {
                if configured {
                    self.staged_queue = None;
                }
                if created {
                    // An acceptance finishes this capture intention. A later
                    // identical paste is a new batch, not implicit dedupe.
                    self.submitted_create = None;
                    self.create_key = Uuid::new_v4();
                }
                self.batch = Some(batch.clone());
                self.row = self.row.min(batch.entries.len().saturating_sub(1));
                self.page = Page::Review;
                self.error = None;
                self.retry = None;
                self.notice =
                    batch
                        .last_submission
                        .as_ref()
                        .map(|submission| LinksNotice::Submission {
                            accepted: submission
                                .results
                                .iter()
                                .filter(|row| row.status == BatchEntryStatus::Accepted)
                                .count(),
                            started: submission
                                .results
                                .iter()
                                .filter(|row| row.status == BatchEntryStatus::Started)
                                .count(),
                            rejected: submission
                                .results
                                .iter()
                                .filter(|row| row.status == BatchEntryStatus::Rejected)
                                .count(),
                        });
            }
            Ok(None) if removed => {
                self.batch = None;
                self.page = Page::List;
                self.error = None;
                self.retry = None;
                self.notice = Some(LinksNotice::Local("links-tui-batch-removed"));
            }
            Ok(None) => self.error = Some(LinksError::Local("links-tui-incomplete-response")),
            Err(error) => {
                self.error = Some(LinksError::Failure(error.clone()));
                self.notice = Some(LinksNotice::Local("links-tui-retry-notice"));
            }
        }
    }
    fn send(&mut self, command: Command, operation: BatchOperation, after: u64) -> Action {
        self.error = None;
        self.pending = Some((operation, after));
        self.retry = Some(command.clone());
        Action::Send(command)
    }
    fn retry(&mut self, after: u64) -> Action {
        let Some(command) = self.retry.clone() else {
            return Action::None;
        };
        let operation = match &command {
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
            _ => return Action::None,
        };
        self.send(command, operation, after)
    }
    fn selected(&self) -> Option<&BatchEntry> {
        self.batch.as_ref()?.entries.get(self.row)
    }
    fn patch(&mut self, entries: Vec<BatchEntryPatch>, after: u64) -> Action {
        let Some(batch) = &self.batch else {
            return Action::None;
        };
        let id = batch.id;
        let revision = batch.revision;
        self.send(
            Command::PatchBatch {
                id,
                expected_revision: revision,
                entries,
            },
            BatchOperation::Patch { id, revision },
            after,
        )
    }
    pub fn handle(&mut self, event: Event, snapshot: &Snapshot, after: u64) -> Action {
        self.adopt_defaults(snapshot, self.observation_current);
        if matches!(self.page, Page::New)
            && (matches!(&event, Event::Paste(_))
                || matches!(&event,Event::Key(key) if matches!(key.code,KeyCode::Backspace|KeyCode::Delete)||matches!(key.code,KeyCode::Char(_))&&!key.modifiers.intersects(KeyModifiers::CONTROL|KeyModifiers::ALT)))
        {
            self.defaults_pending = false;
        }
        if matches!(&event,Event::Key(key) if key.kind!=KeyEventKind::Release && key.code==KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
        {
            return Action::Exit;
        }
        if self.pending.is_some() {
            return if matches!(&event,Event::Key(key) if key.code==KeyCode::Esc) {
                Action::Downloads
            } else {
                Action::None
            };
        }
        if let Some(selector) = &mut self.queue_selector {
            return match selector.handle(event, snapshot, after) {
                SelectionAction::Batch { binding, apply } => {
                    self.queue_selector = None;
                    if apply {
                        if self.queue_selector_review {
                            if let (Some(batch), Some(binding)) = (&self.batch, binding) {
                                self.staged_queue = Some((batch.id, batch.revision, binding));
                                self.page = Page::ConfigureQueue;
                            }
                        } else {
                            self.capture_queue = binding;
                            self.defaults_pending = false;
                        }
                    }
                    Action::None
                }
                SelectionAction::Exit => Action::Exit,
                SelectionAction::Send(command) => Action::Send(command),
                _ => Action::None,
            };
        }
        if self.import_pending.is_some() {
            return match event {
                Event::Key(key)
                    if key.kind != KeyEventKind::Release && key.code == KeyCode::Esc =>
                {
                    let request_id = self.import_pending.take().unwrap().request_id;
                    self.notice = Some(LinksNotice::Local("links-tui-read-cancelled"));
                    self.error = None;
                    Action::CancelRead { request_id }
                }
                Event::Key(key)
                    if key.kind != KeyEventKind::Release && key.code == KeyCode::Char('d') =>
                {
                    Action::Downloads
                }
                _ => Action::None,
            };
        }
        if let Event::Paste(value) = event {
            let accepted = match self.page {
                Page::New if self.focus == 0 => self.text.insert(&value),
                Page::New if self.focus == 1 => {
                    self.directory.insert(value.trim_end_matches(['\r', '\n']))
                }
                Page::New if self.focus == 2 => {
                    self.name.insert(value.trim_end_matches(['\r', '\n']))
                }
                Page::Import if self.focus == 0 => self.import_paths.insert(&value),
                Page::Edit if self.focus == 0 => self
                    .edit_destination
                    .insert(value.trim_end_matches(['\r', '\n'])),
                Page::Edit if self.focus == 1 => {
                    self.edit_url.insert(value.trim_end_matches(['\r', '\n']))
                }
                Page::List => {
                    let mut next = Text::default();
                    if !next.insert(&value) {
                        self.error = Some(LinksError::Local("links-tui-invalid-paste"));
                        return Action::None;
                    }
                    self.page = Page::New;
                    self.adopt_defaults(snapshot, self.observation_current);
                    self.install_paste(next, None);
                    return Action::None;
                }
                _ => true,
            };
            if !accepted {
                self.error = Some(LinksError::Local("links-tui-invalid-input"));
            }
            return Action::None;
        }
        let Event::Key(key) = event else {
            return Action::None;
        };
        if key.kind == KeyEventKind::Release {
            return Action::None;
        }
        if matches!(self.page, Page::CaptureOptions) {
            match key.code {
                KeyCode::Esc | KeyCode::F(2) => self.page = Page::New,
                KeyCode::Down | KeyCode::PageDown => {
                    self.options_scroll = self.options_scroll.saturating_add(1)
                }
                KeyCode::Up | KeyCode::PageUp => {
                    self.options_scroll = self.options_scroll.saturating_sub(1)
                }
                _ => {}
            }
            return Action::None;
        }
        if matches!(self.page, Page::New) && key.code == KeyCode::F(2) {
            self.page = Page::CaptureOptions;
            self.options_scroll = 0;
            return Action::None;
        }
        if matches!(self.page, Page::New | Page::Review)
            && key.modifiers.contains(KeyModifiers::CONTROL)
        {
            if key.code == KeyCode::Char('g') {
                let review = matches!(self.page, Page::Review);
                if review
                    && self
                        .batch
                        .as_ref()
                        .is_none_or(|b| b.entries.iter().all(|r| r.job_id.is_some()))
                {
                    self.error = Some(LinksError::Local("links-tui-no-pending-config"));
                    return Action::None;
                }
                let binding = if review {
                    self.queue_for_review(snapshot)
                } else {
                    self.capture_queue.clone()
                };
                let policy = self.editable_queue_policy(snapshot).unwrap_or_default();
                let directory = if review {
                    self.batch
                        .as_ref()
                        .map(|b| b.directory.clone())
                        .unwrap_or_default()
                } else {
                    self.directory.value.clone().into()
                };
                let mut selector = Selector::batch(
                    binding,
                    policy,
                    directory,
                    review,
                    snapshot,
                    self.observation_current,
                );
                if review && let Some(batch) = &self.batch {
                    selector.set_batch_scope(batch.id, batch.revision);
                }
                self.queue_selector = Some(selector);
                self.queue_selector_review = review;
                self.error = None;
                return Action::None;
            }
            if key.code == KeyCode::Char('o') {
                if matches!(self.page, Page::Review)
                    && self
                        .batch
                        .as_ref()
                        .is_none_or(|b| b.entries.iter().all(|r| r.job_id.is_some()))
                {
                    self.error = Some(LinksError::Local("links-tui-no-pending-options"));
                    return Action::None;
                }
                if matches!(self.page, Page::Review) {
                    let patch = self
                        .queue_for_review(snapshot)
                        .and_then(|b| b.options.patch)
                        .unwrap_or_default();
                    return Action::EditQueuePatch(patch);
                }
                let fields = self
                    .capture_queue
                    .as_ref()
                    .and_then(|b| b.options.fields.clone())
                    .unwrap_or_default();
                return Action::EditQueueFields(fields);
            }
        }
        if matches!(self.page, Page::ConfigureQueue) {
            if matches!(key.code, KeyCode::Esc | KeyCode::Enter) {
                self.page = Page::Review;
                return Action::None;
            }
            if key.code == KeyCode::Char('g')
                && !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                && let Some((id, revision, binding)) = self.staged_queue.clone()
            {
                return self.send(
                    Command::ConfigureBatchQueue {
                        id,
                        expected_revision: revision,
                        options: binding.options,
                        inherit_directory: binding.inherit_directory,
                    },
                    BatchOperation::ConfigureQueue { id, revision },
                    after,
                );
            }
            return Action::None;
        }
        if matches!(self.page, Page::Options) {
            match key.code {
                KeyCode::Esc | KeyCode::Enter => self.page = Page::Review,
                KeyCode::Up => self.options_scroll = self.options_scroll.saturating_sub(1),
                KeyCode::Down => {
                    self.options_scroll = self.options_scroll.saturating_add(1).min(1024)
                }
                KeyCode::PageDown => {
                    self.options_scroll = self.options_scroll.saturating_add(5).min(1024)
                }
                KeyCode::PageUp => self.options_scroll = self.options_scroll.saturating_sub(5),
                KeyCode::Home => self.options_scroll = 0,
                KeyCode::Char('j') => {
                    if let Some(id) = self
                        .selected()
                        .filter(|row| row.retired_record.is_none())
                        .and_then(|r| r.job_id)
                    {
                        return Action::OpenJob(id);
                    }
                }
                _ => {}
            }
            return Action::None;
        }
        if matches!(self.page, Page::New) {
            match key.code {
                KeyCode::Esc => self.page = Page::List,
                KeyCode::Tab => self.focus = (self.focus + 1) % 5,
                KeyCode::BackTab => self.focus = (self.focus + 4) % 5,
                KeyCode::Enter if self.focus == 4 => self.begin_import_form(),
                KeyCode::Enter if self.focus == 3 => {
                    let inherited = self
                        .capture_queue
                        .as_ref()
                        .is_some_and(|q| q.inherit_directory);
                    let directory = if inherited {
                        PathBuf::new()
                    } else {
                        match absolute_output(self.directory.value.clone().into()) {
                            Ok(path) => path,
                            Err(error) => {
                                self.error = Some(LinksError::Local(error.key()));
                                return Action::None;
                            }
                        }
                    };
                    let draft = (
                        self.text.value.clone(),
                        directory.clone(),
                        self.name.value.clone(),
                        self.capture_queue.clone(),
                    );
                    if self
                        .submitted_create
                        .as_ref()
                        .is_some_and(|old| old != &draft)
                    {
                        self.create_key = Uuid::new_v4();
                    }
                    self.submitted_create = Some(draft);
                    let command = if let Some(binding) = &self.capture_queue {
                        if binding.options.fields.is_some()
                            && binding.options.configuration_stamp.is_none()
                        {
                            self.error = Some(LinksError::Local("links-tui-recipe-preview"));
                            return Action::None;
                        }
                        Command::CreateBatchToQueue {
                            text: self.text.value.clone(),
                            directory: if binding.inherit_directory {
                                BatchDirectory::Inherited
                            } else {
                                BatchDirectory::Explicit { path: directory }
                            },
                            name: self.name.value.clone(),
                            idempotency_key: self.create_key,
                            options: binding.options.clone(),
                        }
                    } else {
                        Command::CreateBatch {
                            text: self.text.value.clone(),
                            directory,
                            name: self.name.value.clone(),
                            idempotency_key: self.create_key,
                        }
                    };
                    return self.send(
                        command,
                        BatchOperation::Create {
                            key: self.create_key,
                        },
                        after,
                    );
                }
                _ => match self.focus {
                    0 => self.text.key(key),
                    1 => self.directory.key(key),
                    2 => self.name.key(key),
                    _ => {}
                },
            }
            return Action::None;
        }
        if matches!(self.page, Page::Import) {
            match key.code {
                KeyCode::Esc => self.page = self.import_return,
                KeyCode::Tab => self.focus = (self.focus + 1) % 4,
                KeyCode::BackTab => self.focus = (self.focus + 3) % 4,
                KeyCode::Enter if self.focus == 1 => return self.begin_import(ImportMode::Append),
                KeyCode::Enter if self.focus == 2 => return self.begin_import(ImportMode::Replace),
                KeyCode::Enter if self.focus == 3 => self.page = self.import_return,
                _ if self.focus == 0 => self.import_paths.key(key),
                _ => {}
            }
            return Action::None;
        }
        if matches!(self.page, Page::Edit) {
            match key.code {
                KeyCode::Esc => self.page = Page::Review,
                KeyCode::Tab => self.focus = (self.focus + 1) % 3,
                KeyCode::BackTab => self.focus = (self.focus + 2) % 3,
                KeyCode::Enter if self.focus == 2 => {
                    let Some(entry_id) = self.selected().map(|row| row.id) else {
                        return Action::None;
                    };
                    let destination =
                        match absolute_output(self.edit_destination.value.clone().into()) {
                            Ok(path) => path,
                            Err(error) => {
                                self.error = Some(LinksError::Local(error.key()));
                                return Action::None;
                            }
                        };
                    let url =
                        (!self.edit_url.value.is_empty()).then(|| self.edit_url.value.clone());
                    return self.patch(
                        vec![BatchEntryPatch {
                            entry_id,
                            selected: None,
                            destination: Some(destination),
                            url,
                        }],
                        after,
                    );
                }
                KeyCode::Enter => self.focus = (self.focus + 1) % 3,
                _ => match self.focus {
                    0 => self.edit_destination.key(key),
                    1 => self.edit_url.key(key),
                    _ => {}
                },
            }
            return Action::None;
        }
        if let Page::Confirm(mode) = self.page {
            if key.code == KeyCode::Esc {
                self.page = Page::Review;
                return Action::None;
            }
            if key.code == KeyCode::Char(if mode == StartMode::Held { 'h' } else { 'i' }) {
                let Some(batch) = &self.batch else {
                    return Action::None;
                };
                let id = batch.id;
                let revision = batch.revision;
                return self.send(
                    Command::SubmitBatch {
                        id,
                        expected_revision: revision,
                        start_mode: mode,
                    },
                    BatchOperation::Submit { id, revision },
                    after,
                );
            }
            return Action::None;
        }
        if matches!(self.page, Page::Remove) {
            if key.code == KeyCode::Esc {
                self.page = Page::Review;
            } else if key.code == KeyCode::Char('x') {
                let Some(batch) = &self.batch else {
                    return Action::None;
                };
                let id = batch.id;
                let revision = batch.revision;
                return self.send(
                    Command::RemoveBatch {
                        id,
                        expected_revision: revision,
                    },
                    BatchOperation::Remove { id, revision },
                    after,
                );
            }
            return Action::None;
        }
        match key.code {
            KeyCode::Char('f') if matches!(self.page, Page::List | Page::Review) => {
                if matches!(self.page, Page::List) {
                    self.page = Page::New;
                    self.adopt_defaults(snapshot, self.observation_current);
                    self.page = Page::List;
                }
                self.begin_import_form()
            }
            KeyCode::Char('d') => return Action::Downloads,
            KeyCode::Esc => {
                if matches!(self.page, Page::Review) {
                    self.page = Page::List
                } else {
                    return Action::Downloads;
                }
            }
            KeyCode::Char('n') => {
                self.page = Page::New;
                self.focus = 0;
                self.text = Text::default();
                self.create_key = Uuid::new_v4();
                self.submitted_create = None;
                self.error = None;
                self.adopt_defaults(snapshot, self.observation_current);
            }
            KeyCode::Char('r') => return self.retry(after),
            KeyCode::Down | KeyCode::Char('j') if matches!(self.page, Page::List) => {
                self.list_index =
                    (self.list_index + 1).min(snapshot.batches.len().saturating_sub(1))
            }
            KeyCode::Up | KeyCode::Char('k') if matches!(self.page, Page::List) => {
                self.list_index = self.list_index.saturating_sub(1)
            }
            KeyCode::Enter if matches!(self.page, Page::List) => {
                if let Some(batch) = snapshot.batches.get(self.list_index) {
                    return self.send(
                        Command::InspectBatch { id: batch.id },
                        BatchOperation::Inspect { id: batch.id },
                        after,
                    );
                }
            }
            KeyCode::Down if matches!(self.page, Page::Review) => {
                self.row = (self.row + 1).min(
                    self.batch
                        .as_ref()
                        .map_or(0, |batch| batch.entries.len().saturating_sub(1)),
                )
            }
            KeyCode::Up if matches!(self.page, Page::Review) => {
                self.row = self.row.saturating_sub(1)
            }
            KeyCode::PageDown if matches!(self.page, Page::Review) => {
                self.row = (self.row + 10).min(
                    self.batch
                        .as_ref()
                        .map_or(0, |batch| batch.entries.len().saturating_sub(1)),
                )
            }
            KeyCode::PageUp if matches!(self.page, Page::Review) => {
                self.row = self.row.saturating_sub(10)
            }
            KeyCode::Char(' ') if matches!(self.page, Page::Review) => {
                if let Some(row) = self.selected() {
                    return self.patch(
                        vec![BatchEntryPatch {
                            entry_id: row.id,
                            selected: Some(!row.selected),
                            destination: None,
                            url: None,
                        }],
                        after,
                    );
                }
            }
            KeyCode::Char('*') | KeyCode::Char('-') if matches!(self.page, Page::Review) => {
                if let Some(batch) = &self.batch {
                    return self.patch(
                        batch
                            .entries
                            .iter()
                            .map(|row| BatchEntryPatch {
                                entry_id: row.id,
                                selected: Some(key.code == KeyCode::Char('*')),
                                destination: None,
                                url: None,
                            })
                            .collect(),
                        after,
                    );
                }
            }
            KeyCode::Char('e') if matches!(self.page, Page::Review) => {
                if let Some(row) = self.selected() {
                    let value = row.destination.to_string_lossy().into_owned();
                    self.edit_destination = Field {
                        cursor: value.len(),
                        value,
                    };
                    self.edit_url = Field::default();
                    self.focus = 0;
                    self.page = Page::Edit;
                }
            }
            KeyCode::Char('v') if matches!(self.page, Page::Review) => {
                self.page = Page::Options;
                self.options_scroll = 0;
            }
            KeyCode::Char('h') if matches!(self.page, Page::Review) => {
                self.page = Page::Confirm(StartMode::Held)
            }
            KeyCode::Char('i') if matches!(self.page, Page::Review) => {
                self.page = Page::Confirm(StartMode::Immediate)
            }
            KeyCode::Char('x') if matches!(self.page, Page::Review) => self.page = Page::Remove,
            KeyCode::Char('j') if matches!(self.page, Page::Review) => {
                if let Some(id) = self
                    .selected()
                    .filter(|row| row.retired_record.is_none())
                    .and_then(|row| row.job_id)
                {
                    return Action::OpenJob(id);
                }
            }
            KeyCode::Enter if matches!(self.page, Page::Review) => {
                if let Some(batch) = &self.batch {
                    let id = batch.id;
                    return self.send(
                        Command::InspectBatch { id },
                        BatchOperation::Inspect { id },
                        after,
                    );
                }
            }
            _ => {}
        }
        Action::None
    }
    pub fn help(&self, language: Language, ascii: bool) -> String {
        let language = if ascii { Language::En } else { language };
        let text = if self.queue_selector.is_some() {
            tr(
                language,
                "links-tui-tab-action-arrows-space-change-enter-apply",
            )
        } else if self.import_pending.is_some() {
            tr(language, "links-tui-reading-esc-cancel-d-downloads-ctrl-c")
        } else if self.pending.is_some() {
            tr(language, "links-tui-waiting-esc-downloads-ctrl-c-quit")
        } else {
            match self.page {
                Page::CaptureOptions => tr(language, "links-tui-f2-esc-back-up-down-scroll"),
                Page::Options => tr(language, "links-tui-up-down-pageup-pagedown-scroll-j-job"),
                Page::ConfigureQueue => tr(
                    language,
                    "links-tui-g-confirm-pending-options-esc-enter-back",
                ),
                Page::List => tr(language, "links-tui-n-new-f-import-enter-open-d"),
                Page::New => tr(language, "links-tui-tab-enter-field-ctrl-g-queue-ctrl"),
                Page::Import => tr(language, "links-tui-tab-action-enter-line-button-esc-back"),
                Page::Review => format!(
                    "{}\n{}",
                    tr(language, "links-package-tui-open"),
                    tr(language, "links-tui-space-mark-all-none-e-edit-v")
                ),
                Page::Edit => tr(language, "links-tui-tab-field-enter-apply-blank-url-keeps"),
                Page::Confirm(StartMode::Held) => tr(language, "links-tui-h-confirm-save-esc-back"),
                Page::Confirm(StartMode::Immediate) => {
                    tr(language, "links-tui-i-confirm-start-esc-back")
                }
                Page::Remove => tr(language, "links-tui-x-confirm-remove-batch-only-esc-back"),
            }
        };
        text.chars()
            .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
            .map(|c| crate::tui::terminal_char(c, ascii))
            .collect()
    }
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        snapshot: &Snapshot,
        language: Language,
        theme: Theme,
        ascii: bool,
    ) {
        let language = if ascii { Language::En } else { language };
        if let Some(selector) = &self.queue_selector {
            selector.draw(frame, area, language, theme, ascii);
            return;
        }
        let [body, message] = Layout::vertical([
            Constraint::Min(1),
            Constraint::Length(if self.error.is_some() { 2 } else { 1 }),
        ])
        .areas(area);
        let info = self
            .error
            .as_ref()
            .map(|error| error.render(language))
            .or_else(|| self.notice.as_ref().map(|notice| notice.render(language)));
        if let Some(info) = info {
            frame.render_widget(
                Paragraph::new(present(&safe_text(&info), ascii))
                    .wrap(Wrap { trim: true })
                    .style(if self.error.is_some() {
                        theme.error
                    } else {
                        theme.muted
                    }),
                message,
            );
        }
        match self.page {
            Page::CaptureOptions => {
                let mut lines = vec![tr(language, "links-tui-capture-values-and-sources")];
                if let Some(binding) = &self.capture_queue
                    && let Some(value) = &binding.resolved
                {
                    if binding.options.configuration_stamp.is_none() {
                        lines[0] = tr(language, "links-tui-last-preview-draft-changed");
                    }
                    lines.extend(liquid_i18n::resolved_lines(
                        crate::downloads::locale(language),
                        value,
                    ));
                    lines.push(msg(
                        language,
                        "links-tui-global-stamp",
                        &[(
                            "revision",
                            liquid_i18n::Arg::Text(&value.stamp.global_revision.to_string()),
                        )],
                    ));
                    lines.push(msg(
                        language,
                        "links-tui-queue-stamp",
                        &[
                            (
                                "id",
                                liquid_i18n::Arg::Text(&value.stamp.queue.queue_id.to_string()),
                            ),
                            (
                                "revision",
                                liquid_i18n::Arg::Text(
                                    &value.stamp.queue.expected_revision.to_string(),
                                ),
                            ),
                        ],
                    ));
                } else {
                    lines.push(tr(language, "links-tui-no-daemon-values-ctrl-g-previews"));
                }
                lines.push(tr(language, "links-tui-0-no-job-cap-global-host-caps"));
                let lines = lines
                    .into_iter()
                    .map(|v| Line::from(present(&safe_text(&v), ascii)))
                    .collect::<Vec<_>>();
                let max = super::configuration::scroll_limit(&lines, body.width, body.height);
                frame.render_widget(
                    Paragraph::new(lines)
                        .wrap(Wrap { trim: true })
                        .scroll((self.options_scroll.min(max), 0)),
                    body,
                );
            }
            Page::ConfigureQueue => {
                if let Some((id, revision, binding)) = &self.staged_queue {
                    let [identity, scope, target] = Layout::vertical([
                        Constraint::Length(3),
                        Constraint::Length(3),
                        Constraint::Min(1),
                    ])
                    .areas(body);
                    let batch = self.batch.as_ref();
                    frame.render_widget(
                        Paragraph::new(present(
                            &msg(
                                language,
                                "links-tui-identity",
                                &[
                                    (
                                        "name",
                                        liquid_i18n::Arg::Message(
                                            &batch.map(|b| data(&b.name)).unwrap_or_default(),
                                        ),
                                    ),
                                    ("id", liquid_i18n::Arg::Text(&id.to_string())),
                                    ("revision", liquid_i18n::Arg::Text(&revision.to_string())),
                                ],
                            ),
                            ascii,
                        )),
                        identity,
                    );
                    let scope_text = if binding.inherit_directory {
                        tr(
                            language,
                            "links-tui-all-pending-including-edited-paths-names-kept",
                        )
                    } else {
                        tr(
                            language,
                            "links-tui-options-of-all-pending-entries-only-each",
                        )
                    };
                    frame.render_widget(Paragraph::new(scope_text).style(theme.accent), scope);
                    let pending = batch.map_or(0, |b| {
                        b.entries.iter().filter(|r| r.job_id.is_none()).count()
                    });
                    frame.render_widget(
                        Paragraph::new(present(
                            &msg(
                                language,
                                "links-tui-queue-pending",
                                &[
                                    ("name", liquid_i18n::Arg::Message(&data(&binding.name))),
                                    (
                                        "revision",
                                        liquid_i18n::Arg::Text(
                                            &binding
                                                .options
                                                .selection
                                                .expected_revision
                                                .to_string(),
                                        ),
                                    ),
                                    ("pending", liquid_i18n::Arg::Text(&pending.to_string())),
                                ],
                            ),
                            ascii,
                        ))
                        .wrap(Wrap { trim: true }),
                        target,
                    );
                }
            }
            Page::Options => {
                if let (Some(batch), Some(row)) = (&self.batch, self.selected()) {
                    let options = entry_options(row, snapshot);
                    let unverified_accepted = row.job_id.is_some() && options.current_job.is_none();
                    let mut lines = vec![
                        data(&batch.name),
                        msg(
                            language,
                            "links-tui-entry-identity",
                            &[
                                ("id", liquid_i18n::Arg::Text(&batch.id.to_string())),
                                (
                                    "revision",
                                    liquid_i18n::Arg::Text(&batch.revision.to_string()),
                                ),
                                ("entry", liquid_i18n::Arg::Number(row.id)),
                            ],
                        ),
                    ];
                    if let Some(id) = row.job_id {
                        lines.push(msg(
                            language,
                            "links-tui-job-id",
                            &[("id", liquid_i18n::Arg::Text(&id.to_string()))],
                        ));
                    }
                    if let Some(placement) = options.placement {
                        lines.extend([
                            value_line(
                                language,
                                "links-tui-applied-queue",
                                &placement.queue_id.to_string(),
                            ),
                            value_line(
                                language,
                                "links-tui-priority",
                                &liquid_i18n::priority(
                                    crate::downloads::locale(language),
                                    placement.priority,
                                ),
                            ),
                            value_line(
                                language,
                                "links-tui-policy",
                                &liquid_i18n::option_origin(
                                    crate::downloads::locale(language),
                                    placement.policy_origin,
                                ),
                            ),
                            value_line(
                                language,
                                "links-tui-directory",
                                &liquid_i18n::option_origin(
                                    crate::downloads::locale(language),
                                    options.directory_origin.expect("known placement origin"),
                                ),
                            ),
                        ]);
                        if let Some(origins) = &placement.policy_origins {
                            lines.extend(liquid_i18n::source_lines(
                                crate::downloads::locale(language),
                                origins,
                            ));
                        }
                    }
                    if unverified_accepted {
                        lines.push(value_line(
                            language,
                            "links-tui-captured-destination",
                            &data(&row.destination.to_string_lossy()),
                        ));
                        lines.push(value_line(
                            language,
                            "links-tui-captured-origin",
                            &data(&row.source),
                        ));
                        lines.push(tr(
                            language,
                            "links-tui-previous-applied-options-are-not-verifiable-from",
                        ));
                    } else {
                        lines.push(data(&options.destination.to_string_lossy()));
                    }
                    if let Some(receipt) = &row.retired_record {
                        lines.push(msg(
                            language,
                            "links-tui-retired-record",
                            &[
                                (
                                    "label",
                                    liquid_i18n::Arg::Message(&tr(
                                        language,
                                        "links-tui-retired-acceptance",
                                    )),
                                ),
                                ("id", liquid_i18n::Arg::Text(&receipt.id.to_string())),
                                (
                                    "revision",
                                    liquid_i18n::Arg::Text(&receipt.revision.to_string()),
                                ),
                            ],
                        ));
                        lines.push(tr(
                            language,
                            "links-tui-original-capture-data-not-current-job-options",
                        ));
                    } else if let Some(job) = options.current_job {
                        lines.push(tr(
                            language,
                            "links-tui-accepted-actual-job-options-j-opens-effective",
                        ));
                        lines.push(policy_line(language, job.policy()));
                    } else if unverified_accepted {
                        lines.push(tr(
                            language,
                            "links-tui-refresh-batch-or-press-j-to-inspect",
                        ));
                    } else if let Some(placement) = &batch.placement {
                        lines.push(msg(
                            language,
                            "links-tui-queue-policy-snapshot",
                            &[
                                (
                                    "revision",
                                    liquid_i18n::Arg::Text(&placement.queue_revision.to_string()),
                                ),
                                (
                                    "policy",
                                    liquid_i18n::Arg::Message(&policy_line(
                                        language,
                                        &placement.policy,
                                    )),
                                ),
                            ],
                        ));
                    }
                    if let Some(problem) = &row.problem {
                        lines.extend(public_problem_lines(language, problem));
                    }
                    if let Some(problem) = batch
                        .last_submission
                        .as_ref()
                        .and_then(|submission| {
                            submission
                                .results
                                .iter()
                                .find(|result| result.entry_id == row.id)
                        })
                        .and_then(|result| result.problem.as_ref())
                    {
                        lines.extend(public_problem_lines(language, problem));
                    }
                    frame.render_widget(
                        Paragraph::new(
                            lines
                                .into_iter()
                                .map(|line| Line::from(present(&line, ascii)))
                                .collect::<Vec<_>>(),
                        )
                        .wrap(Wrap { trim: false })
                        .scroll((self.options_scroll, 0)),
                        body,
                    );
                }
            }
            Page::New => {
                let [queue_line, body] = Layout::vertical([
                    Constraint::Length(u16::from(self.capture_queue.is_some())),
                    Constraint::Min(1),
                ])
                .areas(body);
                if let Some(binding) = &self.capture_queue {
                    frame.render_widget(
                        Paragraph::new(present(
                            &msg(
                                language,
                                "links-tui-queue-creation",
                                &[
                                    ("name", liquid_i18n::Arg::Message(&data(&binding.name))),
                                    (
                                        "revision",
                                        liquid_i18n::Arg::Text(
                                            &binding
                                                .options
                                                .selection
                                                .expected_revision
                                                .to_string(),
                                        ),
                                    ),
                                ],
                            ),
                            ascii,
                        ))
                        .style(theme.muted),
                        queue_line,
                    );
                }
                let [text, directory, name, button, import] = Layout::vertical([
                    Constraint::Min(2),
                    Constraint::Length(2),
                    Constraint::Length(2),
                    Constraint::Length(1),
                    Constraint::Length(1),
                ])
                .areas(body);
                Self::text_box(
                    frame,
                    text,
                    &self.text,
                    tr(language, "links-tui-links-one-per-line-64kib"),
                    self.focus == 0,
                    (theme, ascii),
                );
                self.field(
                    frame,
                    directory,
                    &self.directory,
                    if self
                        .capture_queue
                        .as_ref()
                        .is_some_and(|q| q.inherit_directory)
                    {
                        tr(language, "links-tui-inherited-directory-field-unused")
                    } else {
                        tr(language, "links-tui-directory")
                    },
                    self.focus == 1,
                    (theme, ascii),
                );
                self.field(
                    frame,
                    name,
                    &self.name,
                    tr(language, "links-tui-package-batch"),
                    self.focus == 2,
                    (theme, ascii),
                );
                frame.render_widget(
                    Paragraph::new(tr(language, "links-tui-create-review-no-transfer")).style(
                        if self.focus == 3 {
                            theme.selected
                        } else {
                            theme.accent
                        },
                    ),
                    button,
                );
                frame.render_widget(
                    Paragraph::new(tr(language, "links-tui-import-files")).style(
                        if self.focus == 4 {
                            theme.selected
                        } else {
                            theme.accent
                        },
                    ),
                    import,
                );
            }
            Page::Import => {
                let [paths, append, replace, back] = Layout::vertical([
                    Constraint::Min(2),
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                ])
                .areas(body);
                Self::text_box(
                    frame,
                    paths,
                    &self.import_paths,
                    tr(language, "links-tui-utf-8-files-up-to8-one-per"),
                    self.focus == 0 && self.import_pending.is_none(),
                    (theme, ascii),
                );
                if self.import_pending.is_some() {
                    frame.render_widget(
                        Paragraph::new(tr(language, "links-tui-reading-files-capture-is-kept"))
                            .style(theme.muted),
                        append,
                    );
                    frame.render_widget(
                        Paragraph::new(tr(language, "links-tui-esc-cancel-read"))
                            .style(theme.accent),
                        replace,
                    );
                    frame.render_widget(
                        Paragraph::new(tr(language, "links-tui-d-downloads-read-in-background"))
                            .style(theme.muted),
                        back,
                    );
                } else {
                    for (index, area, key) in [
                        (1, append, "links-tui-append-capture"),
                        (2, replace, "links-tui-replace-capture"),
                        (3, back, "links-tui-back-without-reading"),
                    ] {
                        frame.render_widget(
                            Paragraph::new(tr(language, key)).style(if self.focus == index {
                                theme.selected
                            } else {
                                theme.accent
                            }),
                            area,
                        );
                    }
                }
            }
            Page::List => {
                if snapshot.batches.is_empty() {
                    frame.render_widget(
                        Paragraph::new(tr(language, "links-tui-no-batches-n-new-or-paste-links"))
                            .wrap(Wrap { trim: true }),
                        body,
                    );
                } else {
                    self.list_index = self.list_index.min(snapshot.batches.len() - 1);
                    self.table.select(Some(self.list_index));
                    let rows = snapshot.batches.iter().map(|batch| {
                        Row::new(vec![
                            Cell::from(present(&data(&batch.name), ascii)),
                            Cell::from(present(
                                &msg(
                                    language,
                                    "links-tui-selection-count",
                                    &[
                                        ("selected", liquid_i18n::Arg::Number(batch.selected)),
                                        ("entries", liquid_i18n::Arg::Number(batch.entries)),
                                    ],
                                ),
                                ascii,
                            )),
                            Cell::from(batch.accepted.to_string()),
                        ])
                    });
                    frame.render_stateful_widget(
                        Table::new(
                            rows,
                            [
                                Constraint::Min(8),
                                Constraint::Length(9),
                                Constraint::Length(5),
                            ],
                        )
                        .header(Row::new(vec![
                            tr(language, "links-tui-batch"),
                            tr(language, "links-tui-selected"),
                            tr(language, "links-tui-jobs"),
                        ]))
                        .row_highlight_style(theme.selected),
                        body,
                        &mut self.table,
                    );
                }
            }
            Page::Edit => {
                let [destination, url, help, button] = Layout::vertical([
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Min(0),
                    Constraint::Length(1),
                ])
                .areas(body);
                self.field(
                    frame,
                    destination,
                    &self.edit_destination,
                    tr(language, "links-tui-full-destination-name"),
                    self.focus == 0,
                    (theme, ascii),
                );
                self.field(
                    frame,
                    url,
                    &self.edit_url,
                    tr(language, "links-tui-new-url-blank-keeps"),
                    self.focus == 1,
                    (theme, ascii),
                );
                frame.render_widget(
                    Paragraph::new(tr(
                        language,
                        "links-tui-stored-url-stays-private-change-destination-to",
                    ))
                    .wrap(Wrap { trim: true })
                    .style(theme.muted),
                    help,
                );
                frame.render_widget(
                    Paragraph::new(tr(language, "links-tui-apply-revision")).style(
                        if self.focus == 2 {
                            theme.selected
                        } else {
                            theme.accent
                        },
                    ),
                    button,
                );
            }
            Page::Review => self.draw_review(frame, body, snapshot, language, theme, ascii),
            Page::Confirm(_) | Page::Remove => {
                if let Some(batch) = &self.batch {
                    let removing = matches!(self.page, Page::Remove);
                    let mode = match self.page {
                        Page::Confirm(mode) => mode,
                        _ => StartMode::Held,
                    };
                    let rows = batch.entries.iter().filter(|row| row.selected).count();
                    let warnings = batch
                        .entries
                        .iter()
                        .filter(|row| row.selected && !row.duplicates.is_empty())
                        .count();
                    let action = if removing {
                        tr(language, "links-tui-remove-batch-only")
                    } else if mode == StartMode::Held {
                        tr(language, "links-tui-save-selected")
                    } else {
                        tr(language, "links-tui-start-selected")
                    };
                    let description = if removing {
                        tr(language, "links-tui-jobs-and-files-are-preserved")
                    } else {
                        tr(
                            language,
                            "links-tui-duplicates-are-literal-evidence-not-identity-go",
                        )
                    };
                    frame.render_widget(
                        Paragraph::new(present(
                            &msg(
                                language,
                                "links-tui-confirmation",
                                &[
                                    ("action", liquid_i18n::Arg::Message(&action)),
                                    ("name", liquid_i18n::Arg::Message(&data(&batch.name))),
                                    (
                                        "revision",
                                        liquid_i18n::Arg::Text(&batch.revision.to_string()),
                                    ),
                                    ("rows", liquid_i18n::Arg::Text(&rows.to_string())),
                                    ("warnings", liquid_i18n::Arg::Text(&warnings.to_string())),
                                    ("description", liquid_i18n::Arg::Message(&description)),
                                ],
                            ),
                            ascii,
                        ))
                        .wrap(Wrap { trim: true }),
                        body,
                    );
                }
            }
        }
        if ascii {
            // Change only rendered cells. Raw URLs, path identities, cursor
            // offsets and idempotency input remain untouched, as in App.clean.
            let buffer = frame.buffer_mut();
            for y in area.y..area.bottom() {
                for x in area.x..area.right() {
                    let cell = &mut buffer[(x, y)];
                    if !cell.symbol().is_ascii() {
                        let shown: String = cell
                            .symbol()
                            .chars()
                            .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
                            .map(|c| crate::tui::terminal_char(c, true))
                            .collect();
                        cell.set_symbol(&shown);
                    }
                }
            }
        }
    }
    fn field(
        &self,
        frame: &mut Frame,
        area: Rect,
        field: &Field,
        label: impl AsRef<str>,
        focused: bool,
        appearance: (Theme, bool),
    ) {
        let (theme, ascii) = appearance;
        let label = label.as_ref();
        // The same title/value layout and display-column viewport as
        // App::draw_field. Labels never consume editable path width.
        let [title, value] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(area);
        let display = |text: &str| -> String {
            safe_text(text)
                .chars()
                .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
                .map(|c| crate::tui::terminal_char(c, ascii))
                .collect()
        };
        frame.render_widget(
            Paragraph::new(format!(
                "{} {}",
                if focused { ">" } else { " " },
                display(label)
            ))
            .style(if focused { theme.accent } else { theme.muted }),
            title,
        );
        let cursor_columns = Line::from(display(&field.value[..field.cursor])).width();
        let scroll = cursor_columns
            .saturating_sub(value.width.saturating_sub(1) as usize)
            .min(u16::MAX as usize) as u16;
        frame.render_widget(
            Paragraph::new(display(&field.value))
                .scroll((0, scroll))
                .style(if focused { theme.selected } else { theme.base }),
            value,
        );
        if focused && value.width > 0 && value.height > 0 {
            frame.set_cursor_position((
                value.x
                    + (cursor_columns.saturating_sub(scroll as usize) as u16).min(value.width - 1),
                value.y,
            ));
        }
    }
    fn text_box(
        frame: &mut Frame,
        area: Rect,
        text: &Text,
        label: impl AsRef<str>,
        focused: bool,
        (theme, ascii): (Theme, bool),
    ) {
        let label = label.as_ref();
        let display = |value: &str| {
            value
                .chars()
                .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
                .map(|c| {
                    if c == '\n' {
                        c
                    } else if c.is_control() {
                        ' '
                    } else {
                        crate::tui::terminal_char(c, ascii)
                    }
                })
                .collect::<String>()
        };
        let prefix = &text.value[..text.cursor];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let column = Line::from(display(prefix.rsplit('\n').next().unwrap_or(""))).width();
        let vertical = line.saturating_sub(usize::from(area.height.saturating_sub(1)));
        let horizontal = column.saturating_sub(usize::from(area.width.saturating_sub(1)));
        frame.render_widget(
            Paragraph::new(format!("{}\n{}", display(label), display(&text.value)))
                .scroll((
                    vertical.min(usize::from(u16::MAX)) as u16,
                    horizontal.min(usize::from(u16::MAX)) as u16,
                ))
                .style(if focused { theme.selected } else { theme.base }),
            area,
        );
        if focused && area.width > 0 && area.height > 0 {
            frame.set_cursor_position((
                area.x + (column - horizontal).min(usize::from(area.width - 1)) as u16,
                area.y + (line - vertical).min(usize::from(area.height - 1)) as u16,
            ));
        }
    }
    fn draw_review(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        snapshot: &Snapshot,
        language: Language,
        theme: Theme,
        ascii: bool,
    ) {
        let Some(batch) = &self.batch else { return };
        let [heading, table, detail] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(if area.height >= 12 { 5 } else { 3 }),
        ])
        .areas(area);
        frame.render_widget(
            Paragraph::new(present(
                &msg(
                    language,
                    "links-tui-review-heading",
                    &[
                        ("name", liquid_i18n::Arg::Message(&data(&batch.name))),
                        (
                            "revision",
                            liquid_i18n::Arg::Text(&batch.revision.to_string()),
                        ),
                        (
                            "size",
                            liquid_i18n::Arg::Message(&tr(language, "links-tui-size-unknown")),
                        ),
                    ],
                ),
                ascii,
            ))
            .style(theme.accent),
            heading,
        );
        self.row = self.row.min(batch.entries.len().saturating_sub(1));
        self.table
            .select((!batch.entries.is_empty()).then_some(self.row));
        let rows = batch.entries.iter().map(|row| {
            let state = if row.retired_record.is_some() {
                tr(language, "links-tui-retired")
            } else if row.problem.is_some() {
                tr(language, "links-tui-error")
            } else if let Some(job) = liquid_protocol::batch::current_job(row, snapshot) {
                liquid_i18n::job_state(crate::downloads::locale(language), job.state())
            } else if row.job_id.is_some() {
                tr(language, "links-tui-reload")
            } else if !row.duplicates.is_empty() {
                tr(language, "links-tui-warning")
            } else {
                tr(language, "links-tui-ready")
            };
            Row::new(vec![
                Cell::from(if row.selected { "[x]" } else { "[ ]" }),
                Cell::from(present(
                    &msg(
                        language,
                        "links-tui-row-name",
                        &[
                            ("entry", liquid_i18n::Arg::Number(row.id)),
                            ("name", liquid_i18n::Arg::Message(&data(&row.name))),
                        ],
                    ),
                    ascii,
                )),
                Cell::from(present(&state, ascii)),
            ])
        });
        frame.render_stateful_widget(
            Table::new(
                rows,
                [
                    Constraint::Length(3),
                    Constraint::Min(5),
                    Constraint::Length(12),
                ],
            )
            .row_highlight_style(theme.selected),
            table,
            &mut self.table,
        );
        if let Some(row) = batch.entries.get(self.row) {
            let options = entry_options(row, snapshot);
            let mut lines = vec![
                Line::from(present(
                    &data(&options.destination.to_string_lossy()),
                    ascii,
                )),
                Line::from(present(&data(&row.source), ascii)),
            ];
            if let Some(reference) = &row.metalink {
                lines.push(Line::from(present(
                    &liquid_i18n::metalink_summary(crate::downloads::locale(language), reference),
                    ascii,
                )));
            }
            if let Some(receipt) = &row.retired_record {
                lines.insert(
                    0,
                    Line::from(present(
                        &msg(
                            language,
                            "links-tui-retired-record",
                            &[
                                (
                                    "label",
                                    liquid_i18n::Arg::Message(&tr(
                                        language,
                                        "links-tui-retired-acceptance-original-capture",
                                    )),
                                ),
                                ("id", liquid_i18n::Arg::Text(&receipt.id.to_string())),
                                (
                                    "revision",
                                    liquid_i18n::Arg::Text(&receipt.revision.to_string()),
                                ),
                            ],
                        ),
                        ascii,
                    )),
                );
            }
            if let Some(problem) = &row.problem {
                lines.push(Line::from(Span::styled(
                    present(
                        &liquid_i18n::batch_problem(crate::downloads::locale(language), problem),
                        ascii,
                    ),
                    theme.error,
                )));
            }
            for evidence in &row.duplicates {
                let duplicate =
                    liquid_i18n::batch_duplicate(crate::downloads::locale(language), evidence);
                lines.push(Line::from(present(&duplicate, ascii)));
            }
            if let Some(result) = batch.last_submission.as_ref().and_then(|submission| {
                submission
                    .results
                    .iter()
                    .find(|result| result.entry_id == row.id)
            }) {
                lines.push(Line::from(present(
                    &msg(
                        language,
                        "links-tui-submission-result",
                        &[
                            (
                                "status",
                                liquid_i18n::Arg::Message(&liquid_i18n::batch_entry_status(
                                    crate::downloads::locale(language),
                                    result.status,
                                )),
                            ),
                            (
                                "problem",
                                liquid_i18n::Arg::Message(
                                    &result
                                        .problem
                                        .as_ref()
                                        .map(|problem| {
                                            liquid_i18n::batch_problem(
                                                crate::downloads::locale(language),
                                                problem,
                                            )
                                        })
                                        .unwrap_or_default(),
                                ),
                            ),
                        ],
                    ),
                    ascii,
                )));
            }
            frame.render_widget(
                Paragraph::new(lines)
                    .wrap(Wrap { trim: true })
                    .style(theme.muted),
                detail,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::batch::DuplicateKind;

    #[test]
    fn review_confirmation_buffer_transitions_keep_exact_name_revision_and_no_fluent_isolate_cells()
    {
        use ratatui::{Terminal, backend::TestBackend};
        let mut captured = batch();
        captured.name = "captura-café-ñ-es".into();
        captured.revision = 513;
        captured.entries[0].name = "archivo-café-ñ.bin".into();
        let original = serde_json::to_value(&captured).unwrap();
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            for (width, height) in [(40, 14), (120, 30)] {
                let mut screen = Screen {
                    page: Page::Review,
                    batch: Some(captured.clone()),
                    ..Default::default()
                };
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                let expected_name = if ascii {
                    "captura-caf?-?-es"
                } else {
                    "captura-café-ñ-es"
                };
                // Reuse one real terminal buffer so draws apply incremental
                // updates over Review, rather than rendering isolated screens.
                for stage in 0..4 {
                    if stage != 0 {
                        let event = if stage % 2 == 1 {
                            KeyCode::Char('h')
                        } else {
                            KeyCode::Esc
                        };
                        assert!(matches!(
                            screen.handle(key(event), &Snapshot::default(), 0),
                            Action::None
                        ));
                    }
                    terminal
                        .draw(|frame| {
                            screen.draw(
                                frame,
                                frame.area(),
                                &Snapshot::default(),
                                language,
                                Theme::detect(true),
                                ascii,
                            )
                        })
                        .unwrap();
                    let buffer = terminal.backend().buffer();
                    assert!(
                        buffer.content.iter().all(|cell| !cell
                            .symbol()
                            .chars()
                            .any(|c| matches!(c, '\u{2066}'..='\u{2069}'))),
                        "isolation controls reached terminal cells at stage {stage}"
                    );
                    let lines = buffer
                        .content
                        .chunks(usize::from(width))
                        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
                        .collect::<Vec<_>>();
                    let confirming = stage % 2 == 1;
                    let caption_row = usize::from(confirming);
                    assert!(
                        lines[caption_row].contains(expected_name),
                        "incremental caption lost a character: {:?}",
                        lines[caption_row]
                    );
                    assert!(lines[if confirming { 2 } else { 0 }].contains("r513"));
                    if confirming {
                        assert!(lines[0].contains(&tr(language, "links-tui-save-selected")));
                        assert!(
                            lines.iter().all(|line| !line.contains('\u{fffd}')),
                            "trusted confirmation description lost its paragraph separators"
                        );
                        if ascii {
                            assert!(
                                lines.iter().skip(4).all(|line| !line.contains('?')),
                                "English confirmation description contains a substituted control"
                            );
                        }
                    }
                    if ascii {
                        assert!(lines.iter().all(|line| line.is_ascii()));
                    }
                    assert_eq!(
                        serde_json::to_value(screen.batch.as_ref().unwrap()).unwrap(),
                        original,
                        "presentation must preserve Unicode capture/selection/DTO"
                    );
                }
            }
        }
    }

    fn coherent_general_snapshot() -> Snapshot {
        let mut state = super::super::tests::defaults_snapshot(true);
        let resolved = state.queues[0].resolved.as_ref().unwrap().clone();
        state.transfer_defaults.policy = resolved.policy.clone();
        state.transfer_defaults.directory = resolved.directory.clone();
        state.queues[0].policy_origin = resolved.origins.summary();
        state.transfer_defaults.validate().unwrap();
        state.queues[0].queue.config.validate().unwrap();
        assert_eq!(
            resolved.stamp.global_revision,
            state.transfer_defaults.revision
        );
        assert_eq!(resolved.stamp.queue, state.queues[0].queue.selection());
        state
    }

    #[test]
    fn general_capture_adopts_only_a_current_observation_and_keeps_dirty_or_frozen_intentions() {
        let state = coherent_general_snapshot();
        let mut screen = Screen::default();
        screen.adopt_defaults(&state, false);
        screen.handle(key(KeyCode::Char('n')), &state, 0);
        assert!(screen.defaults_pending);
        assert!(screen.capture_queue.is_none());
        assert!(screen.directory.value.is_empty());
        let key_id = screen.create_key;
        screen.adopt_defaults(&state, false);
        assert!(screen.defaults_pending);
        screen.adopt_defaults(&state, true);
        assert!(screen.capture_queue.as_ref().unwrap().inherit_directory);
        assert!(!screen.defaults_pending);
        assert_eq!(screen.create_key, key_id);
        let binding = screen.capture_queue.clone();
        screen.adopt_defaults(&Snapshot::default(), false);
        assert_eq!(screen.capture_queue, binding);
        let mut dirty = Screen::default();
        dirty.adopt_defaults(&state, false);
        dirty.handle(key(KeyCode::Char('n')), &state, 0);
        dirty.handle(
            Event::Paste("https://example.test/niño?key=%2F".into()),
            &state,
            0,
        );
        dirty.adopt_defaults(&state, true);
        assert!(dirty.capture_queue.is_none());
        assert_eq!(dirty.text.value, "https://example.test/niño?key=%2F");
    }

    #[test]
    fn localized_capture_keeps_unknown_or_typed_failure_and_exact_retry_key_across_foreign_receipts()
     {
        use ratatui::{Terminal, backend::TestBackend};
        let input = "https://example.test/niño?key=%2F\r\nhttps://example.test/文件\n";
        let mut screen = Screen::default();
        assert!(screen.paste_new(input, Some(std::env::temp_dir())));
        screen.name = crate::tui::configuration::field("Paquete-café-文件".into());
        screen.focus = 3;
        let nonce = screen.create_key;
        let Action::Send(command) = screen.handle(key(KeyCode::Enter), &Snapshot::default(), 10)
        else {
            panic!("explicit review creation")
        };
        for (key_id, sequence) in [(Uuid::new_v4(), 11), (nonce, 10)] {
            screen.reconcile(Some(&BatchOutcome {
                completed_command: sequence,
                operation: BatchOperation::Create { key: key_id },
                result: Err(ControlFailure::transport("foreign or old reply")),
            }));
            assert!(screen.pending.is_some());
            assert!(screen.error.is_none());
        }
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 11,
            operation: BatchOperation::Create { key: nonce },
            result: Err(ControlFailure::transport("reply lost")),
        }));
        assert!(
            matches!(&screen.error, Some(LinksError::Failure(failure)) if failure.indeterminate && failure.problem.is_none())
        );
        let initial_retry = serde_json::to_value(screen.retry.as_ref().unwrap()).unwrap();
        screen.reconcile(None);
        let apparent = Snapshot {
            batches: vec![liquid_protocol::batch::BatchSummary {
                id: Uuid::new_v4(),
                revision: 1,
                name: screen.name.value.clone(),
                entries: 2,
                selected: 2,
                accepted: 0,
            }],
            ..Default::default()
        };
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            for (width, height) in [(40, 14), (120, 30)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        screen.draw(
                            frame,
                            frame.area(),
                            &apparent,
                            language,
                            Theme::detect(true),
                            ascii,
                        )
                    })
                    .unwrap();
                let rendered = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert!(rendered.contains(&tr(language, "links-tui-create-review-no-transfer")));
                assert!(!rendered.contains("links-tui-"));
                if ascii {
                    assert!(rendered.is_ascii());
                }
            }
            assert!(
                matches!(screen.page, Page::New),
                "a matching-looking summary cannot confirm creation"
            );
            assert_eq!(screen.text.value, input);
            assert_eq!(screen.name.value, "Paquete-café-文件");
            assert_eq!(screen.create_key, nonce);
            assert_eq!(screen.focus, 3);
            assert_eq!(
                serde_json::to_value(screen.retry.as_ref().unwrap()).unwrap(),
                initial_retry
            );
        }
        let Action::Send(retry) = screen.handle(key(KeyCode::Enter), &apparent, 11) else {
            panic!("explicit same intent")
        };
        assert_eq!(
            serde_json::to_value(retry).unwrap(),
            serde_json::to_value(command).unwrap()
        );
        let problem = liquid_protocol::Problem::new(
            "batch_capacity",
            "PUBLIC_CAPACITY_MESSAGE",
            "PUBLIC_CAPACITY_ACTION",
        );
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 12,
            operation: BatchOperation::Create { key: nonce },
            result: Err(ControlFailure::from_problem(problem.clone(), false)),
        }));
        assert!(
            matches!(&screen.error, Some(LinksError::Failure(failure)) if failure.problem.as_ref() == Some(&problem) && !failure.indeterminate)
        );
        assert_eq!(screen.create_key, nonce);
        assert_eq!(screen.text.value, input);
    }

    #[test]
    fn localized_import_error_keeps_typed_file_index_capture_identity_and_cancellation_owner() {
        use ratatui::{Terminal, backend::TestBackend};
        let state = Snapshot::default();
        let mut screen = Screen::default();
        let input = "https://example.test/original?sig=%2f\r\n";
        screen.paste_new(input, Some(std::env::temp_dir()));
        screen.name = crate::tui::configuration::field("Captura-café-文件".into());
        let nonce = screen.create_key;
        screen.focus = 4;
        screen.handle(key(KeyCode::Enter), &state, 4);
        screen
            .import_paths
            .insert("C:/fixture/café.txt\nC:/fixture/second.txt");
        screen.handle(key(KeyCode::Tab), &state, 4);
        let Action::ReadFiles { request_id, .. } = screen.handle(key(KeyCode::Enter), &state, 4)
        else {
            panic!("owned import")
        };
        let error = BatchInputError {
            kind: BatchInputErrorKind::InvalidUtf8,
            file_index: Some(2),
        };
        screen.reconcile_import(
            &FileImportOutcome {
                request_id: Uuid::new_v4(),
                result: Err(error),
            },
            Language::En,
        );
        assert!(screen.import_pending.is_some());
        screen.reconcile_import(
            &FileImportOutcome {
                request_id,
                result: Err(error),
            },
            Language::Es,
        );
        assert!(matches!(&screen.error, Some(LinksError::Input(actual)) if *actual == error));
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            for (width, height) in [(40, 14), (120, 30)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        screen.draw(
                            frame,
                            frame.area(),
                            &state,
                            language,
                            Theme::detect(true),
                            ascii,
                        )
                    })
                    .unwrap();
                let rendered = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert!(!rendered.contains("links-tui-"));
                if ascii {
                    assert!(rendered.is_ascii());
                }
            }
            let diagnostic = screen.error.as_ref().unwrap().render(language);
            assert!(diagnostic.contains('2'));
            assert!(!diagnostic.contains("C:/fixture"));
            assert_eq!(screen.text.value, input);
            assert_eq!(screen.create_key, nonce);
            assert_eq!(screen.name.value, "Captura-café-文件");
        }
        let Action::ReadFiles {
            request_id: cancelled,
            ..
        } = screen.handle(key(KeyCode::Enter), &state, 5)
        else {
            panic!("explicit import retry")
        };
        assert!(
            matches!(screen.handle(key(KeyCode::Esc), &state, 5), Action::CancelRead { request_id } if request_id == cancelled)
        );
        screen.reconcile_import(
            &imported(cancelled, "https://example.test/must-not-apply"),
            Language::En,
        );
        assert!(screen.import_pending.is_none());
        assert_eq!(screen.text.value, input);
        assert_eq!(screen.create_key, nonce);
    }

    #[test]
    fn localized_review_preserves_public_diagnostics_selection_and_large_cas_through_back_and_held_confirmation()
     {
        use ratatui::{Terminal, backend::TestBackend};
        let mut reviewed = batch();
        reviewed.revision = 9_007_199_254_740_993;
        reviewed.name = "Paquete-café-文件".into();
        reviewed.entries[0].problem = Some(liquid_protocol::Problem {
            code: "invalid_batch_edit".into(),
            message: format!("PUBLIC_LONG_MESSAGE {} MESSAGE_END", "M".repeat(300)),
            action: format!("PUBLIC_LONG_ACTION {} ACTION_END", "A".repeat(300)),
            abbreviated: true,
        });
        let original = serde_json::to_value(&reviewed).unwrap();
        let mut commands = Vec::new();
        for (language, ascii) in [(Language::Es, false), (Language::En, true)] {
            let mut screen = Screen {
                page: Page::Review,
                batch: Some(reviewed.clone()),
                ..Default::default()
            };
            let state = Snapshot::default();
            screen.handle(key(KeyCode::Char('v')), &state, 0);
            for (width, height) in [(40, 14), (120, 30)] {
                let mut visible = String::new();
                for scroll in (0..=48).step_by(4) {
                    screen.options_scroll = scroll;
                    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                    terminal
                        .draw(|frame| {
                            screen.draw(
                                frame,
                                frame.area(),
                                &state,
                                language,
                                Theme::detect(true),
                                ascii,
                            )
                        })
                        .unwrap();
                    let rendered = terminal
                        .backend()
                        .buffer()
                        .content
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>();
                    assert!(!rendered.contains("links-tui-"));
                    if ascii {
                        assert!(rendered.is_ascii());
                    }
                    visible.push_str(&rendered);
                }
                for marker in [
                    "PUBLIC_LONG_MESSAGE",
                    "MESSAGE_END",
                    "PUBLIC_LONG_ACTION",
                    "ACTION_END",
                ] {
                    assert!(
                        visible.contains(marker),
                        "full already-abbreviated public diagnostic lost: {marker}"
                    );
                }
            }
            screen.handle(key(KeyCode::Esc), &state, 0);
            screen.handle(key(KeyCode::Char('h')), &state, 0);
            for (width, height) in [(40, 14), (120, 30)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| {
                        screen.draw(
                            frame,
                            frame.area(),
                            &state,
                            language,
                            Theme::detect(true),
                            ascii,
                        )
                    })
                    .unwrap();
                let rendered = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>();
                assert!(rendered.contains(&tr(language, "links-tui-save-selected")));
            }
            screen.handle(key(KeyCode::Esc), &state, 0);
            assert_eq!(
                serde_json::to_value(screen.batch.as_ref().unwrap()).unwrap(),
                original
            );
            screen.handle(key(KeyCode::Char('h')), &state, 0);
            let Action::Send(command) = screen.handle(key(KeyCode::Char('h')), &state, 0) else {
                panic!("explicit Held confirmation")
            };
            assert!(
                matches!(&command, Command::SubmitBatch { id, expected_revision, start_mode: StartMode::Held }
                if *id == reviewed.id && *expected_revision == reviewed.revision)
            );
            commands.push(serde_json::to_value(command).unwrap());
            assert_eq!(
                serde_json::to_value(screen.batch.as_ref().unwrap()).unwrap(),
                original
            );
        }
        assert_eq!(commands[0], commands[1]);
    }
    #[test]
    fn accepted_projection_remains_current_without_snapshot_and_retirement_cannot_resurrect_it() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut reviewed = batch();
        let mut actual =
            super::super::tests::job("stored-projection.bin", liquid_protocol::JobState::Paused);
        actual.revision = 9;
        actual.destination = std::env::temp_dir().join("projection-current.bin");
        actual.policy.max_streams = 5;
        reviewed.entries[0].job_id = Some(actual.id);
        reviewed.entries[0].current_job = Some(liquid_protocol::batch::BatchJob::from(&actual));
        let capture = reviewed.entries[0].destination.clone();
        let empty = Snapshot::default();
        let options = entry_options(&reviewed.entries[0], &empty);
        assert_eq!(options.destination, actual.destination);
        assert_eq!(options.current_job.as_ref().unwrap().revision(), 9);
        assert_eq!(
            options.current_job.as_ref().unwrap().policy().max_streams,
            5
        );
        let mut screen = Screen {
            page: Page::Options,
            batch: Some(reviewed),
            ..Screen::default()
        };
        let mut terminal = Terminal::new(TestBackend::new(120, 22)).unwrap();
        terminal
            .draw(|frame| {
                screen.draw(
                    frame,
                    frame.area(),
                    &empty,
                    Language::En,
                    Theme::detect(true),
                    true,
                )
            })
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(rendered.contains("projection-current.bin"));
        assert!(rendered.contains("Accepted: actual job options"));
        assert!(!rendered.contains("Last inspection: job absent"));
        assert!(
            matches!(screen.handle(key(KeyCode::Char('j')), &empty, 0), Action::OpenJob(id) if id == actual.id)
        );
        assert_eq!(
            screen.batch.as_ref().unwrap().entries[0].destination,
            capture
        );
        let receipt = liquid_protocol::library::RetiredRecord {
            id: actual.id,
            previous_revision: actual.revision,
            revision: actual.revision + 1,
            sequence: 22,
        };
        screen.retire_reference(&receipt);
        let row = &screen.batch.as_ref().unwrap().entries[0];
        assert!(row.current_job.is_none());
        assert_eq!(row.destination, capture);
        let stale = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            jobs: vec![actual],
            ..Snapshot::default()
        };
        assert!(entry_options(row, &stale).current_job.is_none());
        assert!(matches!(
            screen.handle(key(KeyCode::Char('j')), &stale, 0),
            Action::None
        ));
    }
    use ratatui::{Terminal, backend::TestBackend};
    #[test]
    fn library_uppercase_shortcut_preserves_review_and_lowercase_h_still_saves_held() {
        let snapshot = Snapshot::default();
        let mut app = super::super::App::new(Language::En, true, true);
        app.mode = super::super::Mode::Links;
        app.links.batch = Some(batch());
        app.links.page = Page::Review;
        app.links.row = 1;
        let before = serde_json::to_value(app.links.batch.as_ref().unwrap()).unwrap();
        assert!(matches!(
            app.handle(key(KeyCode::Char('h')), &snapshot),
            super::super::Effect::None
        ));
        assert!(matches!(app.links.page, Page::Confirm(StartMode::Held)));
        app.handle(key(KeyCode::Esc), &snapshot);
        let super::super::Effect::Send(Command::ListLibrary { request_id, query }) =
            app.handle(key(KeyCode::Char('H')), &snapshot)
        else {
            panic!("uppercase library")
        };
        app.library.reconcile(
            Some(&liquid_protocol::client::LibraryOutcome {
                request_id,
                completed_command: 1,
                result: Ok(liquid_protocol::library::LibraryPage {
                    request_id,
                    query,
                    revision: 1,
                    total: 0,
                    entries: vec![],
                    offset: 0,
                    older: None,
                    newer: None,
                    retired_record: None,
                }),
            }),
            None,
            None,
        );
        app.handle(key(KeyCode::Esc), &snapshot);
        assert!(matches!(app.mode, super::super::Mode::Links));
        assert_eq!(app.links.row, 1);
        assert_eq!(
            serde_json::to_value(app.links.batch.as_ref().unwrap()).unwrap(),
            before
        );
    }
    #[test]
    fn retired_accepted_row_shows_original_capture_and_never_opens_a_missing_job() {
        let mut reviewed = batch();
        let id = Uuid::new_v4();
        let accepted_queue = Uuid::new_v4();
        let later_pending_queue = Uuid::new_v4();
        reviewed.entries[0].job_id = Some(id);
        let mut accepted =
            super::super::tests::job("accepted-in-X.bin", liquid_protocol::JobState::Completed);
        accepted.id = id;
        accepted.revision = 8;
        accepted.placement.queue_id = accepted_queue;
        reviewed.entries[0].current_job = Some(liquid_protocol::batch::BatchJob::from(&accepted));
        assert_eq!(
            entry_options(&reviewed.entries[0], &Snapshot::default())
                .placement
                .unwrap()
                .queue_id,
            accepted_queue
        );
        // Metadata fixture: B's later configuration may derive this placement
        // for A as well. It is not evidence of A's original applied settings.
        reviewed.placement = Some(liquid_protocol::batch::BatchPlacement {
            policy_origins: None,
            configuration_stamp: None,
            queue_id: later_pending_queue,
            queue_revision: 23,
            priority: liquid_protocol::queues::Priority::High,
            policy: TransferPolicy {
                max_streams: 17,
                ..TransferPolicy::default()
            },
            policy_origin: liquid_protocol::queues::OptionOrigin::Queue {
                id: later_pending_queue,
                revision: 23,
            },
        });
        reviewed.entries[0].placement.queue_id = later_pending_queue;
        reviewed.entries[0].placement.policy_origin =
            liquid_protocol::queues::OptionOrigin::Queue {
                id: later_pending_queue,
                revision: 23,
            };
        reviewed.entries[0].current_job = None;
        reviewed.entries[0].retired_record = Some(liquid_protocol::library::RetiredRecord {
            id,
            previous_revision: 8,
            revision: 9,
            sequence: 44,
        });
        let original = serde_json::to_value(&reviewed).unwrap();
        let mut screen = Screen {
            batch: Some(reviewed),
            page: Page::Review,
            ..Screen::default()
        };
        let snapshot = Snapshot::default();
        assert!(matches!(
            screen.handle(key(KeyCode::Char('j')), &snapshot, 0),
            Action::None
        ));
        screen.handle(key(KeyCode::Char('v')), &snapshot, 0);
        assert!(matches!(
            screen.handle(key(KeyCode::Char('j')), &snapshot, 0),
            Action::None
        ));
        let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
        terminal
            .draw(|frame| {
                screen.draw(
                    frame,
                    frame.area(),
                    &snapshot,
                    Language::En,
                    Theme::detect(true),
                    true,
                )
            })
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(rendered.contains("Retired acceptance"));
        assert!(rendered.contains("Captured destination"));
        assert!(rendered.contains("Captured origin"));
        assert!(rendered.contains("Previous applied options are not verifiable"));
        assert!(!rendered.contains(&later_pending_queue.to_string()));
        assert!(!rendered.contains(&accepted_queue.to_string()));
        assert!(!rendered.contains("Original capture queue"));
        assert!(!rendered.contains("Applied queue:"));
        assert!(!rendered.contains("Priority:"));
        assert!(!rendered.contains("Policy:"));
        assert!(!rendered.contains("Queue snapshot"));
        assert!(!rendered.contains("actual job options"));
        assert!(!rendered.contains("Last inspection: job absent"));
        assert_eq!(
            serde_json::to_value(screen.batch.as_ref().unwrap()).unwrap(),
            original
        );
    }
    #[test]
    fn settings_preserve_pending_review_identity_row_selection_and_capture_name_commas() {
        let mut app = super::super::App::new(Language::En, true, true);
        let state = queue_snapshot();
        let mut reviewed = batch();
        reviewed.entries[1].selected = false;
        let id = reviewed.id;
        let revision = reviewed.revision;
        let original = serde_json::to_value(&reviewed).unwrap();
        app.links = Screen {
            page: Page::Review,
            row: 1,
            batch: Some(reviewed),
            staged_queue: Some((id, revision, binding(&state))),
            ..Screen::default()
        };
        app.mode = super::super::Mode::Links;
        app.handle(key(KeyCode::Char(',')), &state);
        assert!(matches!(app.mode, super::super::Mode::SettingsHome));
        app.handle(key(KeyCode::End), &state);
        app.handle(key(KeyCode::Enter), &state);
        app.handle(key(KeyCode::Esc), &state);
        app.handle(key(KeyCode::Esc), &state);
        assert!(matches!(app.mode, super::super::Mode::Links));
        assert!(matches!(app.links.page, Page::Review));
        assert_eq!(app.links.row, 1);
        assert_eq!(
            serde_json::to_value(app.links.batch.as_ref().unwrap()).unwrap(),
            original
        );
        assert_eq!(app.links.staged_queue.as_ref().unwrap().0, id);
        app.links = Screen {
            page: Page::New,
            focus: 2,
            name: Field {
                value: "package".into(),
                cursor: 7,
            },
            ..Screen::default()
        };
        app.mode = super::super::Mode::Links;
        app.handle(key(KeyCode::Char(',')), &state);
        assert!(matches!(app.mode, super::super::Mode::Links));
        assert_eq!(app.links.name.value, "package,");
        app.handle(key(KeyCode::Tab), &state);
        app.handle(key(KeyCode::Char(',')), &state);
        assert!(matches!(app.mode, super::super::Mode::SettingsHome));
        app.handle(key(KeyCode::Esc), &state);
        assert!(matches!(app.links.page, Page::New));
        assert_eq!(app.links.focus, 3);
        assert_eq!(app.links.name.value, "package,");
    }
    #[test]
    fn clean_link_capture_uses_general_daemon_defaults_and_dirty_late_snapshot_is_preserved() {
        let state = coherent_general_snapshot();
        let mut screen = Screen::default();
        screen.adopt_defaults(&state, true);
        screen.handle(key(KeyCode::Char('n')), &state, 0);
        let binding = screen.capture_queue.as_ref().unwrap();
        assert!(binding.inherit_directory);
        assert!(binding.options.fields.as_ref().unwrap().is_empty());
        assert_eq!(
            binding
                .options
                .configuration_stamp
                .as_ref()
                .unwrap()
                .global_revision,
            4
        );
        assert_eq!(binding.resolved.as_ref().unwrap().policy.max_streams, 2);
        screen.handle(Event::Paste("https://example.test/a".into()), &state, 0);
        screen.focus = 3;
        let Action::Send(Command::CreateBatchToQueue {
            options, directory, ..
        }) = screen.handle(key(KeyCode::Enter), &state, 0)
        else {
            panic!("default capture")
        };
        assert!(matches!(directory, BatchDirectory::Inherited));
        assert_eq!(options.configuration_stamp.unwrap().global_revision, 4);
        let empty = Snapshot::default();
        let mut dirty = Screen::default();
        dirty.handle(key(KeyCode::Char('n')), &empty, 0);
        dirty.handle(Event::Paste("https://example.test/kept".into()), &empty, 0);
        dirty.adopt_defaults(&state, true);
        assert_eq!(dirty.text.value, "https://example.test/kept");
        assert!(dirty.capture_queue.is_none());
        let mut clean = Screen::default();
        clean.handle(key(KeyCode::Char('n')), &empty, 0);
        clean.adopt_defaults(&state, true);
        assert!(clean.capture_queue.as_ref().unwrap().inherit_directory);
    }
    use liquid_protocol::batch::{
        BatchEntryResult, BatchSubmission, DuplicateEvidence, DuplicateTarget,
    };
    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }
    fn batch() -> Batch {
        Batch {
            placement: None,
            directory_origin: Default::default(),
            id: Uuid::new_v4(),
            revision: 7,
            name: "Review package".into(),
            directory: PathBuf::from("C:/downloads"),
            entries: vec![
                BatchEntry {
                    metalink: None,
                    current_job: None,
                    retired_record: None,
                    placement: Default::default(),
                    directory_origin: Default::default(),
                    id: 1,
                    name: "same.bin".into(),
                    source: "https://example.test".into(),
                    destination: "C:/downloads/same.bin".into(),
                    selected: true,
                    job_id: None,
                    problem: None,
                    duplicates: vec![DuplicateEvidence {
                        kind: DuplicateKind::SameInputUrl,
                        target: DuplicateTarget::Entry { entry_id: 2 },
                    }],
                    total: None,
                },
                BatchEntry {
                    metalink: None,
                    current_job: None,
                    retired_record: None,
                    placement: Default::default(),
                    directory_origin: Default::default(),
                    id: 2,
                    name: "other.bin".into(),
                    source: "https://example.test".into(),
                    destination: "C:/downloads/other.bin".into(),
                    selected: false,
                    job_id: None,
                    problem: None,
                    duplicates: vec![],
                    total: None,
                },
            ],
            last_submission: None,
        }
    }
    fn queue_snapshot() -> Snapshot {
        let mut queue = liquid_protocol::queues::Queue::general();
        queue.config.directory = Some(std::env::temp_dir());
        Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            queues: vec![liquid_protocol::queues::QueueSummary {
                resolved: None,
                effective_policy: queue.effective_policy(),
                policy_origin: queue.policy_origin(),
                queue,
                active: 0,
                waiting: 0,
                held: 0,
            }],
            ..Snapshot::default()
        }
    }
    #[test]
    fn package_editor_and_grouped_submission_are_reachable_in_a_small_terminal() {
        use super::super::{App, Effect, Mode};
        use liquid_protocol::{
            Reply,
            client::ClientView,
            packages::{PackageDetail, PackageLabel, PackageOutcome, PackageRow},
        };
        for (language, ascii) in [(Language::En, true), (Language::Es, false)] {
            let mut app = App::new(language, true, ascii);
            let b = batch();
            let snapshot = Snapshot {
                batches: vec![liquid_protocol::batch::BatchSummary {
                    id: b.id,
                    revision: b.revision,
                    name: b.name.clone(),
                    entries: 2,
                    selected: 1,
                    accepted: 0,
                }],
                ..Default::default()
            };
            let mut view = ClientView {
                connected: true,
                snapshot: snapshot.clone(),
                ..Default::default()
            };
            app.mode = Mode::Links;
            app.links.batch = Some(b.clone());
            app.links.page = Page::Review;
            let render = |app: &mut App| -> String {
                let mut t = Terminal::new(TestBackend::new(40, 14)).unwrap();
                t.draw(|f| app.draw(f, &snapshot, true, None)).unwrap();
                t.backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect()
            };
            let Effect::Send(read) = app.handle(key(KeyCode::Char('P')), &snapshot) else {
                panic!("packages")
            };
            let receipt = |read: &Command, seq: u64| {
                let Command::InspectPackages { request_id, .. } = read else {
                    panic!()
                };
                let label = PackageLabel {
                    id: 2,
                    name: "Fotos".into(),
                };
                let d = PackageDetail {
                    request_id: *request_id,
                    batch_id: b.id,
                    revision: b.revision,
                    packages: vec![label.clone()],
                    rows: vec![
                        PackageRow {
                            entry_id: 1,
                            accepted: false,
                            legacy: false,
                            package: Some(label),
                        },
                        PackageRow {
                            entry_id: 2,
                            accepted: false,
                            legacy: false,
                            package: None,
                        },
                    ],
                };
                PackageOutcome::from_reply(read, seq, &Ok(Reply::Packages(d)))
            };
            view.last_packages = receipt(&read, 1);
            app.packages.observe(&view);
            app.issued_commands = 1;
            let panel = render(&mut app);
            assert!(panel.contains("Fotos") && panel.contains("F5"), "{panel}");
            app.handle(key(KeyCode::Char(' ')), &snapshot);
            app.handle(key(KeyCode::Right), &snapshot);
            app.handle(key(KeyCode::Char('a')), &snapshot);
            app.handle(key(KeyCode::PageDown), &snapshot);
            let scope = render(&mut app);
            assert!(scope.contains("[1]"), "{scope}");
            app.handle(key(KeyCode::Esc), &snapshot);
            app.handle(key(KeyCode::Esc), &snapshot);
            app.handle(key(KeyCode::Char('h')), &snapshot);
            assert!(app.packages.is_submission());
            assert!(matches!(
                app.handle(key(KeyCode::Char('h')), &snapshot),
                Effect::None
            ));
            let read = app.automatic_command(&view).unwrap();
            view.last_packages = receipt(&read, 2);
            app.packages.observe(&view);
            app.issued_commands = 2;
            let panel = render(&mut app);
            assert!(
                panel.contains(if ascii {
                    "Save selected"
                } else {
                    "Guardar seleccionadas"
                }),
                "{panel}"
            );
            let Effect::Send(Command::SubmitBatch {
                id,
                expected_revision,
                start_mode: StartMode::Held,
            }) = app.handle(key(KeyCode::Char('h')), &snapshot)
            else {
                panic!("submit after group review")
            };
            assert_eq!((id, expected_revision), (b.id, b.revision));
        }
    }
    fn binding(snapshot: &Snapshot) -> BatchQueue {
        BatchQueue {
            resolved: None,
            options: BatchQueueOptions {
                fields: None,
                configuration_stamp: None,
                patch: None,
                selection: snapshot.queues[0].queue.selection(),
                priority: liquid_protocol::queues::Priority::High,
                policy_override: None,
            },
            name: "General".into(),
            inherit_directory: true,
        }
    }
    fn ctrl(c: char) -> Event {
        Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL))
    }
    #[test]
    fn inherited_capture_creates_only_on_review_and_import_preserves_binding() {
        let snapshot = queue_snapshot();
        let binding = binding(&snapshot);
        let mut screen = Screen::default();
        screen.paste_from_add(
            "https://example.test/a",
            Some(std::env::temp_dir()),
            Some(binding.clone()),
        );
        screen.name = Field {
            value: "Kept batch".into(),
            cursor: 10,
        };
        let request = Uuid::new_v4();
        screen.import_pending = Some(PendingImport {
            request_id: request,
            mode: ImportMode::Append,
            original_text: screen.text.value.clone(),
        });
        screen.reconcile_import(
            &FileImportOutcome {
                request_id: request,
                result: Ok(liquid_protocol::batch_input::ImportedLinks {
                    text: "https://example.test/b".into(),
                    files: 1,
                }),
            },
            Language::En,
        );
        assert_eq!(screen.capture_queue, Some(binding.clone()));
        assert_eq!(screen.name.value, "Kept batch");
        let request = Uuid::new_v4();
        screen.import_pending = Some(PendingImport {
            request_id: request,
            mode: ImportMode::Replace,
            original_text: screen.text.value.clone(),
        });
        screen.reconcile_import(
            &FileImportOutcome {
                request_id: request,
                result: Ok(liquid_protocol::batch_input::ImportedLinks {
                    text: "https://example.test/c".into(),
                    files: 1,
                }),
            },
            Language::En,
        );
        assert_eq!(screen.capture_queue, Some(binding.clone()));
        assert_eq!(screen.name.value, "Kept batch");
        screen.focus = 3;
        let Action::Send(Command::CreateBatchToQueue {
            directory,
            options,
            text,
            idempotency_key,
            ..
        }) = screen.handle(key(KeyCode::Enter), &snapshot, 4)
        else {
            panic!("queued capture")
        };
        assert!(matches!(directory, BatchDirectory::Inherited));
        assert_eq!(options, binding.options);
        assert_eq!(text, "https://example.test/c");
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 5,
            operation: BatchOperation::Create {
                key: idempotency_key,
            },
            result: Err(ControlFailure::transport("timeout")),
        }));
        let Action::Send(Command::CreateBatchToQueue {
            idempotency_key: retry,
            options: retry_options,
            ..
        }) = screen.retry(5)
        else {
            panic!("same intent")
        };
        assert_eq!(retry, idempotency_key);
        assert_eq!(retry_options, options);
    }
    #[test]
    fn configuring_batch_queue_requires_named_scope_and_exact_ack_and_keeps_draft_on_error() {
        let snapshot = queue_snapshot();
        let mut reviewed = batch();
        reviewed.entries[0].job_id = Some(Uuid::new_v4());
        let (id, revision) = (reviewed.id, reviewed.revision);
        let mut screen = Screen {
            page: Page::Review,
            batch: Some(reviewed.clone()),
            ..Screen::default()
        };
        assert!(liquid_protocol::queues::configuration_snapshot_valid(
            &snapshot
        ));
        screen.adopt_defaults(&snapshot, true);
        screen.handle(ctrl('g'), &snapshot, 0);
        for _ in 0..3 {
            screen.handle(key(KeyCode::Tab), &snapshot, 0);
        }
        screen.handle(key(KeyCode::Char(' ')), &snapshot, 0);
        screen.handle(key(KeyCode::Tab), &snapshot, 0);
        let Action::Send(preview) = screen.handle(key(KeyCode::Enter), &snapshot, 0) else {
            panic!("preview pending batch fields")
        };
        assert!(matches!(preview, Command::PreviewBatchOptions { .. }));
        screen.reconcile_options(Some(&super::super::queues::test_preview(
            &preview, &snapshot, 1,
        )));
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &snapshot, 0),
            Action::None
        ));
        assert!(matches!(screen.page, Page::ConfigureQueue));
        assert!(matches!(
            screen.handle(ctrl('g'), &snapshot, 0),
            Action::None
        ));
        assert!(screen.pending.is_none());
        assert_eq!(
            screen.batch.as_ref().unwrap().entries[0].job_id,
            reviewed.entries[0].job_id
        );
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &snapshot, 0),
            Action::None
        ));
        assert!(matches!(screen.page, Page::Review));
        screen.handle(ctrl('g'), &snapshot, 0);
        for _ in 0..4 {
            screen.handle(key(KeyCode::Tab), &snapshot, 0);
        }
        let Action::Send(preview) = screen.handle(key(KeyCode::Enter), &snapshot, 0) else {
            panic!("preview unchanged staged fields")
        };
        screen.reconcile_options(Some(&super::super::queues::test_preview(
            &preview, &snapshot, 1,
        )));
        screen.handle(key(KeyCode::Enter), &snapshot, 0);
        let Action::Send(Command::ConfigureBatchQueue {
            id: sent_id,
            expected_revision,
            inherit_directory,
            options,
        }) = screen.handle(key(KeyCode::Char('g')), &snapshot, 0)
        else {
            panic!("scope confirmed")
        };
        assert_eq!((sent_id, expected_revision), (id, revision));
        assert!(inherit_directory);
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 1,
            operation: BatchOperation::ConfigureQueue {
                id: Uuid::new_v4(),
                revision,
            },
            result: Ok(Some(reviewed.clone())),
        }));
        assert!(screen.pending.is_some());
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 1,
            operation: BatchOperation::ConfigureQueue { id, revision },
            result: Err(ControlFailure::transport("revision conflict")),
        }));
        assert!(screen.pending.is_none());
        assert_eq!(screen.staged_queue.as_ref().unwrap().2.options, options);
        let Action::Send(Command::ConfigureBatchQueue {
            expected_revision: retry_revision,
            options: retry_options,
            ..
        }) = screen.handle(key(KeyCode::Char('g')), &snapshot, 1)
        else {
            panic!("same scope retry")
        };
        assert_eq!(retry_revision, revision);
        assert_eq!(retry_options, options);
    }
    #[test]
    fn queue_scope_and_actual_entry_provenance_remain_readable_in_small_ascii_terminals() {
        use ratatui::{Terminal, backend::TestBackend};
        let snapshot = queue_snapshot();
        let mut reviewed = batch();
        let applied_id = Uuid::new_v4();
        reviewed.entries[0].job_id = Some(Uuid::new_v4());
        reviewed.entries[0].placement.queue_id = applied_id;
        reviewed.entries[0].placement.policy_origin =
            liquid_protocol::queues::OptionOrigin::Queue {
                id: applied_id,
                revision: 2,
            };
        let mut actual = super::super::tests::job("accepted.bin", liquid_protocol::JobState::Held);
        actual.id = reviewed.entries[0].job_id.unwrap();
        actual.placement = reviewed.entries[0].placement.clone();
        actual.destination = reviewed.entries[0].destination.clone();
        reviewed.entries[0].current_job = Some(liquid_protocol::batch::BatchJob::from(&actual));
        let batch_id = reviewed.id;
        let mut screen = Screen {
            page: Page::ConfigureQueue,
            staged_queue: Some((reviewed.id, reviewed.revision, binding(&snapshot))),
            batch: Some(reviewed),
            ..Screen::default()
        };
        let mut terminal = Terminal::new(TestBackend::new(40, 9)).unwrap();
        terminal
            .draw(|frame| {
                screen.draw(
                    frame,
                    frame.area(),
                    &snapshot,
                    Language::En,
                    Theme::detect(true),
                    true,
                )
            })
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(rendered.is_ascii());
        assert!(rendered.contains("ALL pending, including edited paths."));
        assert!(rendered.contains("accepted entries preserved"));
        assert!(rendered.contains(&batch_id.to_string()));
        screen.page = Page::Review;
        screen.handle(key(KeyCode::Char('v')), &snapshot, 0);
        assert!(matches!(screen.page, Page::Options));
        let mut found_applied_queue = false;
        for _ in 0..8 {
            terminal
                .draw(|frame| {
                    screen.draw(
                        frame,
                        frame.area(),
                        &snapshot,
                        Language::En,
                        Theme::detect(true),
                        true,
                    )
                })
                .unwrap();
            let rendered: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            let packed: String = rendered.chars().filter(|c| !c.is_whitespace()).collect();
            found_applied_queue |= packed.contains(&applied_id.to_string());
            screen.handle(key(KeyCode::Down), &snapshot, 0);
        }
        assert!(found_applied_queue);
        assert!(matches!(
            screen.handle(key(KeyCode::Char('j')), &snapshot, 0),
            Action::OpenJob(_)
        ));
    }
    #[test]
    fn multiline_buffer_is_bounded_literal_and_create_requires_its_button() {
        let mut screen = Screen::default();
        screen.paste_new(
            "https://example.test/a\r\nq\nc",
            Some(std::env::current_dir().unwrap()),
        );
        assert!(matches!(
            screen.handle(key(KeyCode::Char('i')), &Snapshot::default(), 0),
            Action::None
        ));
        assert!(screen.text.value.ends_with("\nci"));
        screen.focus = 3;
        let Action::Send(Command::CreateBatch { text, .. }) =
            screen.handle(key(KeyCode::Enter), &Snapshot::default(), 0)
        else {
            panic!("create button")
        };
        assert_eq!(text, "https://example.test/a\r\nq\nci");
        assert!(screen.pending.is_some());
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &Snapshot::default(), 0),
            Action::None
        ));
        let mut text = Text::default();
        assert!(text.insert(&"x".repeat(MAX_BATCH_TEXT_BYTES)));
        assert!(!text.insert("z"));
        assert!(!Text::default().insert("\u{1b}[2J"));
    }
    #[cfg(windows)]
    #[test]
    fn direct_paste_appends_atomically_and_never_replaces_an_existing_capture() {
        let state = queue_snapshot();
        let mut screen = Screen::default();
        assert!(screen.accepts_new_capture());
        let original = "https://example.test/kept";
        let directory = std::env::temp_dir().join("kept");
        assert!(screen.paste_new(original, Some(directory.clone())));
        screen.capture_queue = Some(binding(&state));
        screen.page = Page::List;
        let queue = screen.capture_queue.clone();
        let id = screen.create_key;
        assert_eq!(screen.paste_target(), Some(id));
        assert!(!screen.accepts_new_capture());
        let next = "https://example.test/é界💧\r\nq\r\nc";
        assert!(screen.append_clipboard(next, &state));
        assert!(matches!(screen.page, Page::New));
        assert_eq!(screen.text.value, format!("{original}\n{next}"));
        assert_eq!(screen.text.cursor, screen.text.value.len());
        let saved = screen.text.value.clone();
        assert!(!screen.append_clipboard(&"x".repeat(MAX_BATCH_TEXT_BYTES), &state));
        assert_eq!(screen.text.value, saved);
        assert_eq!(screen.directory.value, directory.to_string_lossy());
        assert_eq!(screen.capture_queue, queue);
        assert_eq!(screen.create_key, id);
        assert!(screen.pending.is_none());
    }

    #[test]
    fn invalid_new_paste_is_atomic_and_keeps_prior_capture_binding_and_staged_patch() {
        let snapshot = queue_snapshot();
        let mut original_binding = binding(&snapshot);
        original_binding.options.patch = Some(liquid_protocol::options::PolicyPatch {
            bytes_per_second: Some(liquid_protocol::options::Override::Set(None)),
            ..Default::default()
        });
        let batch_id = Uuid::new_v4();
        let mut incoming = original_binding.clone();
        incoming.options.priority = liquid_protocol::queues::Priority::Low;
        let directory = std::env::temp_dir().join("kept-capture");
        let mut screen = Screen::default();
        assert!(screen.paste_new(
            "https://example.test/old\nhttps://example.test/kept",
            Some(directory.clone())
        ));
        screen.text.cursor = 3;
        screen.capture_queue = Some(original_binding.clone());
        screen.staged_queue = Some((batch_id, 7, original_binding.clone()));
        screen.page = Page::ConfigureQueue;
        screen.focus = 2;
        screen.name = Field {
            value: "Kept name".into(),
            cursor: 9,
        };
        let key = screen.create_key;
        let text = screen.text.value.clone();
        for invalid in [
            "https://example.test/new\n\0".to_owned(),
            "https://example.test/new\n\u{1b}[2J".to_owned(),
            "https://example.test/new\n\t".to_owned(),
            "x".repeat(MAX_BATCH_TEXT_BYTES + 1),
        ] {
            assert!(!screen.paste_from_add(
                &invalid,
                Some(std::env::temp_dir().join("new-directory")),
                Some(incoming.clone())
            ));
            assert_eq!(screen.text.value, text);
            assert_eq!(screen.text.cursor, 3);
            assert_eq!(screen.capture_queue, Some(original_binding.clone()));
            let (id, revision, patch) = screen.staged_queue.as_ref().unwrap();
            assert_eq!((*id, *revision), (batch_id, 7));
            assert_eq!(patch, &original_binding);
            assert_eq!(screen.directory.value, directory.to_string_lossy());
            assert_eq!(screen.name.value, "Kept name");
            assert_eq!(screen.focus, 2);
            assert!(matches!(screen.page, Page::ConfigureQueue));
            assert_eq!(screen.create_key, key);
            assert!(
                screen
                    .paste_error(Language::En)
                    .unwrap()
                    .contains("Invalid paste")
            );
            assert!(!screen.paste_new(&invalid, None));
            assert_eq!(screen.text.value, text);
        }
    }
    #[test]
    fn invalid_list_paste_does_not_initialize_defaults_or_change_an_add_draft() {
        let snapshot = super::super::tests::defaults_snapshot(true);
        let mut screen = Screen::default();
        assert!(matches!(
            screen.handle(Event::Paste("bad\n\0".into()), &snapshot, 0),
            Action::None
        ));
        assert!(matches!(screen.page, Page::List));
        assert!(screen.text.value.is_empty());
        assert!(screen.capture_queue.is_none());
        assert!(screen.defaults_pending);
        let mut app = super::super::App::new(Language::En, true, true);
        app.links.paste_new("https://example.test/kept", None);
        app.mode = super::super::Mode::Add(super::super::AddForm {
            url: Field {
                value: "https://example.test/current".into(),
                cursor: 28,
            },
            ..Default::default()
        });
        assert!(matches!(
            app.handle(
                Event::Paste("https://example.test/new\n\0".into()),
                &Snapshot::default()
            ),
            super::super::Effect::None
        ));
        let super::super::Mode::Add(form) = &app.mode else {
            panic!("add draft kept")
        };
        assert_eq!(form.url.value, "https://example.test/current");
        assert_eq!(app.links.text.value, "https://example.test/kept");
        assert!(app.error.as_ref().unwrap().contains("Invalid paste"));
        assert!(app.pending_add.is_none());
    }
    #[test]
    fn accepted_entry_options_follow_current_job_snapshot_without_mutating_batch_defaults() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut reviewed = batch();
        let cached_queue = Uuid::new_v4();
        let job_id = Uuid::new_v4();
        reviewed.entries[0].job_id = Some(job_id);
        reviewed.entries[0].placement.queue_id = cached_queue;
        reviewed.entries[0].placement.policy_origin =
            liquid_protocol::queues::OptionOrigin::Queue {
                id: cached_queue,
                revision: 2,
            };
        reviewed.entries[0].directory_origin = liquid_protocol::queues::OptionOrigin::Queue {
            id: cached_queue,
            revision: 2,
        };
        let actual:liquid_protocol::Job=serde_json::from_value(serde_json::json!({"id":job_id,"revision":9,"generation":1,"name":"same.bin","source":"https://example.test","destination":std::env::temp_dir().join("actual.bin"),"state":"completed","received":1,"total":1,"local_sha256":null,"problem":null})).unwrap();
        let snapshot = Snapshot {
            catalog: Default::default(),
            storage: Default::default(),
            metadata_limits: Default::default(),
            storage_budget: Default::default(),
            jobs: vec![actual],
            ..Snapshot::default()
        };
        let options = entry_options(&reviewed.entries[0], &snapshot);
        assert_eq!(
            options.placement.unwrap().queue_id,
            liquid_protocol::queues::GENERAL_QUEUE_ID
        );
        assert_eq!(
            options.placement.unwrap().policy_origin,
            liquid_protocol::queues::OptionOrigin::Explicit
        );
        assert_eq!(
            options.directory_origin,
            Some(liquid_protocol::queues::OptionOrigin::Explicit)
        );
        let mut screen = Screen {
            page: Page::Options,
            batch: Some(reviewed),
            ..Screen::default()
        };
        let mut terminal = Terminal::new(TestBackend::new(120, 22)).unwrap();
        terminal
            .draw(|frame| {
                screen.draw(
                    frame,
                    frame.area(),
                    &snapshot,
                    Language::En,
                    Theme::detect(true),
                    true,
                )
            })
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(rendered.contains(&liquid_protocol::queues::GENERAL_QUEUE_ID.to_string()));
        assert!(!rendered.contains(&cached_queue.to_string()));
        assert!(rendered.contains("Custom"));
        assert!(rendered.contains("actual.bin"));
        assert_eq!(
            screen.batch.as_ref().unwrap().entries[0].placement.queue_id,
            cached_queue
        );
        assert!(screen.batch.as_ref().unwrap().placement.is_none());
        assert!(screen.staged_queue.is_none());
        terminal
            .draw(|frame| {
                screen.draw(
                    frame,
                    frame.area(),
                    &Snapshot::default(),
                    Language::En,
                    Theme::detect(true),
                    true,
                )
            })
            .unwrap();
        let rendered: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(rendered.contains("Previous applied options are not verifiable"));
        assert!(rendered.contains("Captured destination"));
        assert!(!rendered.contains("Last inspected queue"));
        assert!(!rendered.contains(&cached_queue.to_string()));
        assert!(!rendered.contains("Applied queue:"));
        assert!(!rendered.contains("Accepted: actual job options"));
    }
    #[test]
    fn batch_ack_matches_operation_and_sequence_and_ambiguous_create_reuses_key() {
        let mut screen = Screen::default();
        screen.paste_new(
            "https://example.test/a",
            Some(std::env::current_dir().unwrap()),
        );
        screen.focus = 3;
        let Action::Send(Command::CreateBatch {
            idempotency_key: key,
            ..
        }) = screen.handle(key(KeyCode::Enter), &Snapshot::default(), 4)
        else {
            panic!("create")
        };
        let wrong = BatchOutcome {
            completed_command: 5,
            operation: BatchOperation::Create {
                key: Uuid::new_v4(),
            },
            result: Ok(Some(batch())),
        };
        screen.reconcile(Some(&wrong));
        assert!(screen.pending.is_some());
        let stale = BatchOutcome {
            completed_command: 4,
            operation: BatchOperation::Create { key },
            result: Ok(Some(batch())),
        };
        screen.reconcile(Some(&stale));
        assert!(screen.pending.is_some());
        let uncertain = BatchOutcome {
            completed_command: 5,
            operation: BatchOperation::Create { key },
            result: Err(ControlFailure::transport("IPC timeout")),
        };
        screen.reconcile(Some(&uncertain));
        assert!(screen.pending.is_none());
        let Action::Send(Command::CreateBatch {
            idempotency_key: replay,
            ..
        }) = screen.retry(5)
        else {
            panic!("retry")
        };
        assert_eq!(key, replay);
        let mut partial = batch();
        partial.last_submission = Some(BatchSubmission {
            expected_revision: 6,
            start_mode: StartMode::Held,
            results: vec![BatchEntryResult {
                entry_id: 1,
                status: BatchEntryStatus::Rejected,
                job_id: None,
                problem: None,
            }],
        });
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 6,
            operation: BatchOperation::Create { key },
            result: Ok(Some(partial)),
        }));
        assert!(matches!(screen.page, Page::Review));
        assert!(
            present(&screen.notice.as_ref().unwrap().render(Language::En), true)
                .contains("rejected:1")
        );
    }
    #[test]
    fn accepted_capture_closes_its_key_and_identical_paste_creates_a_new_intention() {
        let input = "https://example.test/same";
        let directory = std::env::current_dir().unwrap();
        let mut screen = Screen::default();
        screen.paste_new(input, Some(directory.clone()));
        screen.focus = 3;
        let Action::Send(Command::CreateBatch {
            idempotency_key: first_key,
            ..
        }) = screen.handle(key(KeyCode::Enter), &Snapshot::default(), 0)
        else {
            panic!("first create")
        };
        let captured_name = screen.name.value.clone();
        let captured_directory = screen.directory.value.clone();
        let accepted = batch();
        let id = accepted.id;
        let revision = accepted.revision;
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 1,
            operation: BatchOperation::Create { key: first_key },
            result: Ok(Some(accepted)),
        }));
        assert!(screen.submitted_create.is_none());
        assert_ne!(screen.create_key, first_key);
        assert_eq!(screen.text.value, input);
        assert_eq!(screen.name.value, captured_name);
        assert_eq!(screen.directory.value, captured_directory);
        screen.pending = Some((BatchOperation::Remove { id, revision }, 1));
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 2,
            operation: BatchOperation::Remove { id, revision },
            result: Ok(None),
        }));
        screen.paste_new(input, Some(directory));
        screen.focus = 3;
        let Action::Send(Command::CreateBatch {
            idempotency_key: second_key,
            ..
        }) = screen.handle(key(KeyCode::Enter), &Snapshot::default(), 2)
        else {
            panic!("second capture")
        };
        assert_ne!(first_key, second_key);
        screen.reconcile(Some(&BatchOutcome {
            completed_command: 3,
            operation: BatchOperation::Create { key: second_key },
            result: Err(ControlFailure::transport("IPC timeout")),
        }));
        assert_eq!(screen.create_key, second_key);
        assert!(screen.submitted_create.is_some());
        let Action::Send(Command::CreateBatch {
            idempotency_key: retry_key,
            ..
        }) = screen.retry(3)
        else {
            panic!("retry ambiguous capture")
        };
        assert_eq!(retry_key, second_key);
    }
    #[test]
    fn inspecting_or_modifying_a_batch_does_not_change_an_unfinished_capture() {
        let capture_key = Uuid::new_v4();
        let draft = (
            "https://example.test/draft".to_owned(),
            std::env::current_dir().unwrap(),
            "Draft".to_owned(),
            None,
        );
        let mut screen = Screen {
            create_key: capture_key,
            submitted_create: Some(draft.clone()),
            ..Default::default()
        };
        let reviewed = batch();
        let id = reviewed.id;
        let revision = reviewed.revision;
        for operation in [
            BatchOperation::Inspect { id },
            BatchOperation::Patch { id, revision },
            BatchOperation::Submit { id, revision },
        ] {
            screen.pending = Some((operation, 0));
            screen.reconcile(Some(&BatchOutcome {
                completed_command: 1,
                operation,
                result: Ok(Some(reviewed.clone())),
            }));
            assert_eq!(screen.create_key, capture_key);
            assert_eq!(screen.submitted_create.as_ref(), Some(&draft));
        }
    }
    #[test]
    fn selection_edit_and_submit_are_explicit_revision_bound_actions() {
        let mut screen = Screen {
            batch: Some(batch()),
            page: Page::Review,
            ..Default::default()
        };
        let id = screen.batch.as_ref().unwrap().id;
        let Action::Send(Command::PatchBatch {
            expected_revision,
            entries,
            ..
        }) = screen.handle(key(KeyCode::Char('*')), &Snapshot::default(), 0)
        else {
            panic!("select all")
        };
        assert_eq!(expected_revision, 7);
        assert!(entries.iter().all(|row| row.selected == Some(true)));
        screen.pending = None;
        screen.handle(key(KeyCode::Char('e')), &Snapshot::default(), 1);
        assert!(screen.edit_url.value.is_empty());
        let destination = std::env::temp_dir().join("distinct.bin");
        screen.edit_destination.value = destination.to_string_lossy().into_owned();
        screen.focus = 2;
        let Action::Send(Command::PatchBatch { entries, .. }) =
            screen.handle(key(KeyCode::Enter), &Snapshot::default(), 1)
        else {
            panic!("edit")
        };
        assert!(entries[0].url.is_none());
        assert_eq!(entries[0].destination.as_ref(), Some(&destination));
        screen.pending = None;
        screen.page = Page::Review;
        assert!(matches!(
            screen.handle(key(KeyCode::Char('i')), &Snapshot::default(), 2),
            Action::None
        ));
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &Snapshot::default(), 2),
            Action::None
        ));
        let Action::Send(Command::SubmitBatch {
            id: submitted,
            expected_revision,
            start_mode,
        }) = screen.handle(key(KeyCode::Char('i')), &Snapshot::default(), 2)
        else {
            panic!("confirmed start")
        };
        assert_eq!(submitted, id);
        assert_eq!(expected_revision, 7);
        assert_eq!(start_mode, StartMode::Immediate);
    }
    #[test]
    fn links_review_and_new_form_keep_actions_visible_at_40_by_14() {
        use super::super::{App, Mode};
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = App::new(Language::En, true, true);
        app.mode = Mode::Links;
        app.links = Screen {
            batch: Some(batch()),
            page: Page::Review,
            ..Default::default()
        };
        let mut terminal = Terminal::new(TestBackend::new(40, 14)).unwrap();
        terminal
            .draw(|frame| app.draw(frame, &Snapshot::default(), true, None))
            .unwrap();
        let render = |terminal: &Terminal<TestBackend>| {
            terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
        };
        let text = render(&terminal);
        for expected in ["Links", "h save", "i start", "e edit", "x remove"] {
            assert!(text.contains(expected), "{expected}: {text}");
        }
        app.links.paste_new("https://example.test/a\nq\nc", None);
        terminal
            .draw(|frame| app.draw(frame, &Snapshot::default(), true, None))
            .unwrap();
        let text = render(&terminal);
        assert!(text.contains("Create review"));
        assert!(text.contains("Directory"));
        assert!(text.contains("Batch"));
    }
    #[test]
    fn remove_is_named_metadata_only_and_open_job_preserves_identity() {
        let id = Uuid::new_v4();
        let mut screen = Screen {
            batch: Some(batch()),
            page: Page::Review,
            ..Default::default()
        };
        screen.batch.as_mut().unwrap().entries[0].job_id = Some(id);
        assert!(
            matches!(screen.handle(key(KeyCode::Char('j')),&Snapshot::default(),0),Action::OpenJob(opened) if opened==id)
        );
        screen.handle(key(KeyCode::Char('x')), &Snapshot::default(), 0);
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &Snapshot::default(), 0),
            Action::None
        ));
        assert!(matches!(
            screen.handle(key(KeyCode::Char('x')), &Snapshot::default(), 0),
            Action::Send(Command::RemoveBatch {
                expected_revision: 7,
                ..
            })
        ));
    }
    #[test]
    fn ascii_render_substitutes_only_presentation_and_preserves_unicode_identity() {
        use super::super::{App, Mode};
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = App::new(Language::En, true, true);
        app.mode = Mode::Links;
        let mut original = batch();
        original.name = "Paquete café".into();
        original.entries[0].name = "é界.bin".into();
        original.entries[0].destination = PathBuf::from("C:/descargas/é界.bin");
        let destination = original.entries[0].destination.clone();
        let id = original.id;
        app.links = Screen {
            batch: Some(original),
            page: Page::Review,
            ..Default::default()
        };
        let mut terminal = Terminal::new(TestBackend::new(40, 14)).unwrap();
        terminal
            .draw(|frame| app.draw(frame, &Snapshot::default(), true, None))
            .unwrap();
        assert!(
            terminal
                .backend()
                .buffer()
                .content
                .iter()
                .all(|cell| cell.symbol().is_ascii())
        );
        assert_eq!(app.links.batch.as_ref().unwrap().id, id);
        assert_eq!(
            app.links.batch.as_ref().unwrap().entries[0].destination,
            destination
        );
        assert!(app.links.batch.as_ref().unwrap().entries[0].selected);
        app.links.paste_new(
            "https://example.test/é界\nq\nc",
            Some(PathBuf::from("C:/descargas/é界")),
        );
        let text = app.links.text.value.clone();
        let directory = app.links.directory.value.clone();
        let create_key = app.links.create_key;
        terminal
            .draw(|frame| app.draw(frame, &Snapshot::default(), true, None))
            .unwrap();
        assert!(
            terminal
                .backend()
                .buffer()
                .content
                .iter()
                .all(|cell| cell.symbol().is_ascii())
        );
        assert_eq!(app.links.text.value, text);
        assert_eq!(app.links.directory.value, directory);
        assert_eq!(app.links.create_key, create_key);
    }
    #[test]
    fn hidden_pending_batch_cannot_replace_an_add_draft_with_a_second_paste() {
        use super::super::{App, Effect, Mode};
        let snapshot = Snapshot::default();
        let mut app = App::new(Language::En, true, false);
        app.mode = Mode::Links;
        app.links.paste_new(
            "https://example.test/old",
            Some(std::env::current_dir().unwrap()),
        );
        app.links.focus = 3;
        let Effect::Send(Command::CreateBatch {
            idempotency_key: old_key,
            ..
        }) = app.handle(key(KeyCode::Enter), &snapshot)
        else {
            panic!("old create")
        };
        app.issued_commands = 1;
        assert!(matches!(
            app.handle(key(KeyCode::Esc), &snapshot),
            Effect::None
        ));
        assert!(matches!(app.mode, Mode::Downloads));
        app.handle(key(KeyCode::Char('a')), &snapshot);
        let Mode::Add(form) = &mut app.mode else {
            panic!("Add")
        };
        form.url.value = "https://example.test/preserved".into();
        form.url.cursor = form.url.value.len();
        let add_key = form.idempotency_key;
        let old_text = app.links.text.value.clone();
        assert!(matches!(
            app.handle(
                Event::Paste("https://example.test/new\nq\nc".into()),
                &snapshot
            ),
            Effect::None
        ));
        let Mode::Add(form) = &app.mode else {
            panic!("pending batch must not navigate away from Add")
        };
        assert_eq!(form.url.value, "https://example.test/preserved");
        assert_eq!(form.idempotency_key, add_key);
        assert!(app.draft.is_none());
        assert_eq!(app.links.text.value, old_text);
        assert!(app.links.pending.is_some());
        assert!(app.error.as_deref().unwrap().contains("pending Links"));
        assert!(!app.links.paste_new("another\npaste", None));
        assert_eq!(app.links.text.value, old_text);
        app.links.reconcile(Some(&BatchOutcome {
            completed_command: 1,
            operation: BatchOperation::Create { key: old_key },
            result: Ok(Some(batch())),
        }));
        assert!(app.links.pending.is_none());
        let Mode::Add(form) = &app.mode else {
            panic!("an unrelated batch ACK must not close Add")
        };
        assert_eq!(form.url.value, "https://example.test/preserved");
        assert_eq!(form.idempotency_key, add_key);
    }
    #[test]
    fn long_unicode_destination_scrolls_with_cursor_without_changing_input() {
        use ratatui::{Terminal, backend::TestBackend};
        for width in [40, 80] {
            for ascii in [false, true] {
                let screen = Screen::default();
                let original = format!("C:/{}é界-final.bin", "a-long-directory/".repeat(10));
                let mut field = Field {
                    value: original.clone(),
                    cursor: original.len(),
                };
                let theme = Theme::detect(true);
                let mut terminal = Terminal::new(TestBackend::new(width, 3)).unwrap();
                terminal
                    .draw(|frame| {
                        screen.field(
                            frame,
                            frame.area(),
                            &field,
                            "Full destination/name",
                            true,
                            (theme, ascii),
                        )
                    })
                    .unwrap();
                let line: String = (0..width)
                    .map(|x| terminal.backend().buffer()[(x, 1)].symbol())
                    .collect();
                // Wide glyph continuation cells are blank in TestBackend.
                let visible: String = line.chars().filter(|c| !c.is_whitespace()).collect();
                assert!(
                    visible.contains(if ascii {
                        "??-final.bin"
                    } else {
                        "é界-final.bin"
                    }),
                    "{line:?}"
                );
                assert_eq!(terminal.backend().cursor_position(), (width - 1, 1).into());
                assert_eq!(field.value, original);
                field.key(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
                terminal
                    .draw(|frame| {
                        screen.field(
                            frame,
                            frame.area(),
                            &field,
                            "Full destination/name",
                            true,
                            (theme, ascii),
                        )
                    })
                    .unwrap();
                let line: String = (0..width)
                    .map(|x| terminal.backend().buffer()[(x, 1)].symbol())
                    .collect();
                assert!(line.starts_with("C:/"));
                assert_eq!(terminal.backend().cursor_position(), (0, 1).into());
                field.cursor = original.find('界').unwrap();
                field.key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
                assert!(field.value.is_char_boundary(field.cursor));
                terminal
                    .draw(|frame| {
                        screen.field(
                            frame,
                            frame.area(),
                            &field,
                            "Full destination/name",
                            true,
                            (theme, ascii),
                        )
                    })
                    .unwrap();
                let cursor = terminal.backend().cursor_position();
                assert!(cursor.x < width && cursor.y == 1);
                assert_eq!(field.value, original);
            }
        }
    }

    fn imported(request_id: Uuid, text: &str) -> FileImportOutcome {
        FileImportOutcome {
            request_id,
            result: Ok(liquid_protocol::batch_input::ImportedLinks {
                text: text.into(),
                files: 2,
            }),
        }
    }

    #[test]
    fn import_append_preserves_capture_identity_and_requires_explicit_create() {
        let snapshot = Snapshot::default();
        let mut screen = Screen::default();
        let directory = std::env::current_dir().unwrap();
        let original = "https://example.test/original?sig=%2f&b=1\r\n";
        assert!(screen.paste_new(original, Some(directory.clone())));
        screen.name.value = "Preserved batch name".into();
        screen.submitted_create =
            Some((original.into(), directory, screen.name.value.clone(), None));
        let submitted = screen.submitted_create.clone();
        let create_key = screen.create_key;
        let destination = screen.directory.value.clone();
        screen.focus = 4;
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &snapshot, 19),
            Action::None
        ));
        assert!(matches!(screen.page, Page::Import));
        screen.handle(
            Event::Paste("\"C:/lists/a.txt\"\r\nC:/lists/b.txt".into()),
            &snapshot,
            19,
        );
        screen.handle(key(KeyCode::Tab), &snapshot, 19);
        let Action::ReadFiles { request_id, paths } =
            screen.handle(key(KeyCode::Enter), &snapshot, 19)
        else {
            panic!("Append must request a local read")
        };
        assert_eq!(
            paths,
            vec![
                PathBuf::from("C:/lists/a.txt"),
                PathBuf::from("C:/lists/b.txt")
            ]
        );
        assert!(screen.pending.is_none());
        assert!(!screen.paste_new("https://example.test/replacement", None));
        screen.handle(Event::Paste("must not edit paths".into()), &snapshot, 19);
        assert_eq!(
            screen.import_paths.value,
            "\"C:/lists/a.txt\"\r\nC:/lists/b.txt"
        );
        screen.reconcile_import(&imported(Uuid::new_v4(), "wrong"), Language::En);
        assert_eq!(screen.text.value, original);
        assert!(screen.import_pending.is_some());
        screen.reconcile_import(
            &imported(request_id, "https://example.test/new?b=2&a=%2B\r\n"),
            Language::En,
        );
        assert_eq!(
            screen.text.value,
            format!("{original}\nhttps://example.test/new?b=2&a=%2B\r\n")
        );
        assert_eq!(screen.directory.value, destination);
        assert_eq!(screen.name.value, "Preserved batch name");
        assert_eq!(screen.create_key, create_key);
        assert_eq!(screen.submitted_create, submitted);
        assert!(screen.pending.is_none());
        assert!(screen.import_pending.is_none());
        assert!(matches!(screen.page, Page::New));
        assert!(
            screen
                .notice
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("no download was started")
        );
        assert!(matches!(
            screen.handle(key(KeyCode::Enter), &snapshot, 19),
            Action::None
        ));
        assert!(
            screen.pending.is_none(),
            "loaded capture is not automatically created"
        );
    }

    #[test]
    fn import_replace_is_explicit_and_errors_never_partially_replace_capture() {
        let mut screen = Screen::default();
        screen.paste_new("https://example.test/kept", None);
        screen.begin_import_form();
        screen.import_paths.insert("list.txt");
        let key_before = screen.create_key;
        for kind in [
            BatchInputErrorKind::ReadFailed,
            BatchInputErrorKind::InvalidUtf8,
            BatchInputErrorKind::Cancelled,
            BatchInputErrorKind::Busy,
        ] {
            let Action::ReadFiles { request_id, .. } = screen.begin_import(ImportMode::Replace)
            else {
                panic!("local read")
            };
            screen.reconcile_import(
                &FileImportOutcome {
                    request_id,
                    result: Err(BatchInputError {
                        kind,
                        file_index: Some(1),
                    }),
                },
                Language::En,
            );
            assert_eq!(screen.text.value, "https://example.test/kept");
            assert_eq!(screen.import_paths.value, "list.txt");
            assert_eq!(screen.create_key, key_before);
            assert!(screen.pending.is_none());
            assert!(screen.error.is_some());
        }
        for invalid in [
            "x".repeat(MAX_BATCH_TEXT_BYTES + 1),
            "https://example.test/a\n".repeat(129),
        ] {
            let Action::ReadFiles { request_id, .. } = screen.begin_import(ImportMode::Append)
            else {
                panic!("local read")
            };
            screen.reconcile_import(&imported(request_id, &invalid), Language::En);
            assert_eq!(screen.text.value, "https://example.test/kept");
            assert!(matches!(screen.page, Page::Import));
            assert!(screen.error.is_some());
        }
        let Action::ReadFiles { request_id, .. } = screen.begin_import(ImportMode::Replace) else {
            panic!("local read")
        };
        screen.reconcile_import(
            &imported(request_id, "https://example.test/replaced?x=%2F&x=1"),
            Language::En,
        );
        assert_eq!(screen.text.value, "https://example.test/replaced?x=%2F&x=1");
        assert_eq!(screen.create_key, key_before);
        assert!(screen.pending.is_none());
    }

    #[test]
    fn import_cancel_releases_editing_and_ignores_old_results_during_a_new_read() {
        let snapshot = Snapshot::default();
        let mut screen = Screen::default();
        screen.paste_new("https://example.test/kept", None);
        screen.begin_import_form();
        screen.import_paths.insert("list.txt");
        let Action::ReadFiles {
            request_id: old, ..
        } = screen.begin_import(ImportMode::Replace)
        else {
            panic!("read")
        };
        assert!(
            matches!(screen.handle(key(KeyCode::Esc), &snapshot, 3), Action::CancelRead { request_id } if request_id == old)
        );
        assert!(screen.import_pending.is_none());
        screen.reconcile_import(&imported(old, "obsolete"), Language::En);
        assert_eq!(screen.text.value, "https://example.test/kept");
        screen.focus = 0;
        screen.handle(Event::Paste(".updated".into()), &snapshot, 3);
        assert_eq!(screen.import_paths.value, "list.txt.updated");
        let Action::ReadFiles {
            request_id: current,
            ..
        } = screen.begin_import(ImportMode::Append)
        else {
            panic!("second read")
        };
        assert_ne!(old, current);
        screen.import_failed(
            old,
            BatchInputError::new(BatchInputErrorKind::Busy),
            Language::En,
        );
        screen.reconcile_import(&imported(old, "obsolete"), Language::En);
        assert_eq!(screen.import_pending.as_ref().unwrap().request_id, current);
        screen.import_failed(
            current,
            BatchInputError::new(BatchInputErrorKind::Busy),
            Language::En,
        );
        assert!(screen.import_pending.is_none());
        assert_eq!(screen.text.value, "https://example.test/kept");
        let Action::ReadFiles {
            request_id: current,
            ..
        } = screen.begin_import(ImportMode::Replace)
        else {
            panic!("retry after draining")
        };
        screen.text.value = "capture changed elsewhere".into();
        screen.reconcile_import(&imported(current, "obsolete too"), Language::En);
        assert_eq!(screen.text.value, "capture changed elsewhere");
        assert!(
            screen
                .error
                .as_ref()
                .unwrap()
                .render(Language::En)
                .contains("capture changed")
        );
    }

    #[test]
    fn import_paths_require_one_to_eight_files_and_back_preserves_capture() {
        let snapshot = Snapshot::default();
        let mut screen = Screen::default();
        screen.paste_new("https://example.test/kept", None);
        let original_key = screen.create_key;
        screen.focus = 4;
        screen.handle(key(KeyCode::Enter), &snapshot, 0);
        assert!(matches!(
            screen.begin_import(ImportMode::Append),
            Action::None
        ));
        assert!(screen.error.is_some());
        screen.import_paths.insert(
            &(0..=MAX_IMPORT_FILES)
                .map(|index| format!("{index}.txt"))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        assert!(matches!(
            screen.begin_import(ImportMode::Append),
            Action::None
        ));
        assert!(screen.import_pending.is_none());
        screen.handle(key(KeyCode::Esc), &snapshot, 0);
        assert!(matches!(screen.page, Page::New));
        assert_eq!(screen.text.value, "https://example.test/kept");
        assert_eq!(screen.create_key, original_key);
        screen.page = Page::List;
        screen.handle(key(KeyCode::Char('f')), &snapshot, 0);
        assert!(matches!(screen.page, Page::Import));
        screen.handle(key(KeyCode::Esc), &snapshot, 0);
        assert!(matches!(screen.page, Page::List));
        screen.page = Page::Review;
        screen.handle(key(KeyCode::Char('f')), &snapshot, 0);
        assert!(matches!(screen.page, Page::Import));
        screen.handle(key(KeyCode::Esc), &snapshot, 0);
        assert!(matches!(screen.page, Page::Review));
    }

    #[test]
    fn import_forms_keep_actions_cursor_and_raw_unicode_at_small_terminal_sizes() {
        use super::super::{App, Mode};
        use ratatui::{Terminal, backend::TestBackend};
        for (width, height) in [(40, 14), (80, 24)] {
            for ascii in [false, true] {
                let mut app = App::new(Language::En, true, ascii);
                app.mode = Mode::Links;
                app.links.begin_import_form();
                let raw = format!("C:/{}é界-final.txt", "long-path/".repeat(15));
                app.links.import_paths.insert(&raw);
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|frame| app.draw(frame, &Snapshot::default(), true, None))
                    .unwrap();
                let render = |terminal: &Terminal<TestBackend>| {
                    terminal
                        .backend()
                        .buffer()
                        .content
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>()
                };
                let shown = render(&terminal);
                for expected in [
                    "Append to capture",
                    "Replace capture",
                    "Back without reading",
                    "final.txt",
                ] {
                    assert!(shown.contains(expected), "{expected}: {shown}");
                }
                let cursor = terminal.backend().cursor_position();
                assert!(cursor.x < width && cursor.y < height);
                assert_eq!(app.links.import_paths.value, raw);
                if ascii {
                    assert!(shown.is_ascii());
                }
                let Action::ReadFiles { .. } = app.links.begin_import(ImportMode::Append) else {
                    panic!("local read")
                };
                terminal
                    .draw(|frame| app.draw(frame, &Snapshot::default(), true, None))
                    .unwrap();
                let shown = render(&terminal);
                for expected in ["Reading files", "Esc Cancel read", "d: Downloads"] {
                    assert!(shown.contains(expected), "{expected}: {shown}");
                }
                assert_eq!(app.links.import_paths.value, raw);
                if ascii {
                    assert!(shown.is_ascii());
                }
            }
        }
    }
}
