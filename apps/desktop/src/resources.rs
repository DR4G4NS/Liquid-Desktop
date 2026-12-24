//! Live limits and logical storage observations, with separate command ownership.
use crate::{
    locale::Language,
    options::{self, LimitsDraft},
    theme::*,
};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::InputState,
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    Command, GlobalLimits,
    client::{
        AppliedLimits, AppliedStorageQuotas, ClientView, LimitsOutcome, StorageQuotasOutcome,
    },
    controls::ControlFailure,
    storage::{
        MAX_JOB_IDENTITIES, MAX_RETAINED_JOBS, MetadataLimits, StorageBudget, StorageQuotas,
        StorageUsage,
    },
};

fn locale(lang: Language) -> Locale {
    lang
}
fn rtext(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(lang), key)
}
fn rformat(lang: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(locale(lang), key, args)
}
/// Error owners stay separate; only canonical SDK failures carry a Problem.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ResourceError {
    Local(&'static str),
    Control(ControlFailure),
    Technical(String),
}
impl ResourceError {
    fn text(&self, lang: Language) -> String {
        match self {
            Self::Local(key) => rtext(lang, key),
            Self::Control(failure) => liquid_i18n::resource_failure(locale(lang), failure),
            Self::Technical(value) => {
                liquid_i18n::control_failure(locale(lang), &ControlFailure::local(value, false))
            }
        }
    }
}

actions!(liquid_resources, [SaveResources]);
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "ctrl-enter",
        SaveResources,
        Some("LiquidResources"),
    )]);
}
#[derive(Clone)]
pub enum ResourcesEvent {
    Send(Box<Command>),
    Back,
}

#[derive(Clone)]
struct PendingLimits {
    expected_revision: u64,
    limits: GlobalLimits,
    after: Option<u64>,
}
impl PendingLimits {
    fn observe(&self, view: &ClientView) -> Option<Result<AppliedLimits, ResourceError>> {
        view.last_limits
            .as_ref()
            .and_then(|outcome| self.outcome(outcome))
    }

    fn outcome(&self, outcome: &LimitsOutcome) -> Option<Result<AppliedLimits, ResourceError>> {
        (outcome.expected_revision == self.expected_revision
            && self
                .after
                .is_some_and(|after| outcome.completed_command > after))
        .then(|| {
            outcome
                .result
                .clone()
                .map_err(ResourceError::Control)
                .and_then(|applied| {
                    if self.expected_revision.checked_add(1) == Some(applied.revision)
                        && applied.limits == self.limits
                    {
                        Ok(applied)
                    } else {
                        Err(ResourceError::Local("resources-gui-limits-reply-mismatch"))
                    }
                })
        })
    }
}

#[derive(Clone)]
struct PendingQuotas {
    expected_revision: u64,
    quotas: StorageQuotas,
    after: Option<u64>,
}
impl PendingQuotas {
    fn observe(&self, view: &ClientView) -> Option<Result<AppliedStorageQuotas, ResourceError>> {
        let outcome = view.last_storage_quotas.as_ref()?;
        self.outcome(outcome)
    }
    fn outcome(
        &self,
        outcome: &StorageQuotasOutcome,
    ) -> Option<Result<AppliedStorageQuotas, ResourceError>> {
        (outcome.expected_revision == self.expected_revision
            && self.after.and_then(|after| after.checked_add(1)) == Some(outcome.completed_command))
        .then(|| {
            outcome
                .result
                .clone()
                .map_err(ResourceError::Control)
                .and_then(|applied| {
                    if self.expected_revision.checked_add(1) == Some(applied.revision)
                        && applied.quotas == self.quotas
                    {
                        Ok(applied)
                    } else {
                        Err(ResourceError::Local("resources-gui-quota-reply-mismatch"))
                    }
                })
        })
    }
}
struct QuotaDraft {
    fields: [Entity<InputState>; 4],
}
impl QuotaDraft {
    fn new(quotas: &StorageQuotas, window: &mut Window, cx: &mut App) -> Self {
        Self {
            fields: quotas
                .amounts()
                .values()
                .map(|value| options::input(value.to_string(), window, cx)),
        }
    }
    fn read(&self, cx: &App) -> Result<StorageQuotas, ()> {
        let values = self
            .fields
            .each_ref()
            .map(|field| field.read(cx).value().to_string());
        parse_quotas(values.each_ref().map(String::as_str))
    }
}
fn parse_quotas(values: [&str; 4]) -> Result<StorageQuotas, ()> {
    let values = values.map(|value| {
        let value = value.trim();
        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(());
        }
        value.parse::<u64>().map_err(|_| ())
    });
    let [job_json_bytes, metadata_bytes, ledger_bytes, event_bytes] = values;
    let quotas = StorageQuotas {
        job_json_bytes: job_json_bytes?,
        metadata_bytes: metadata_bytes?,
        ledger_bytes: ledger_bytes?,
        event_bytes: event_bytes?,
    };
    quotas.validate().map_err(|_| ())?;
    Ok(quotas)
}
fn quota_scope(lang: Language) -> String {
    rtext(
        lang,
        "resources-gui-four-logical-byte-quotas-from-65536-b-to-1",
    )
}
fn quota_rows(reading: &StorageReading, lang: Language) -> [String; 4] {
    let Some((usage, budget)) = reading
        .usage
        .as_ref()
        .zip(reading.budget.as_ref())
        .filter(|(usage, budget)| budget.validate(usage).is_ok())
    else {
        return std::array::from_fn(|_| rtext(lang, "resources-gui-n-a"));
    };
    let used = liquid_protocol::storage::StorageAmounts::from_usage(usage).values();
    let reserved = budget.reserved.values();
    let committed = budget.commitment(usage).expect("validated budget").values();
    let maximum = budget.quotas.amounts().values();
    let over = budget.over_quota(usage).expect("validated budget");
    std::array::from_fn(|i| {
        rformat(
            lang,
            if over[i] {
                "resources-gui-commitment-over"
            } else {
                "resources-gui-commitment"
            },
            &[
                ("used", Arg::Text(&used[i].to_string())),
                ("reserved", Arg::Text(&reserved[i].to_string())),
                ("committed", Arg::Text(&committed[i].to_string())),
                ("quota", Arg::Text(&maximum[i].to_string())),
            ],
        )
    })
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum ResourcesPane {
    #[default]
    Limits,
    Storage,
    Quotas,
}
impl ResourcesPane {
    fn allows_save(self) -> bool {
        self != Self::Storage
    }
}

/// A disconnected default Snapshot is not an observation, including at r0.
#[derive(Default)]
struct StorageReading {
    usage: Option<StorageUsage>,
    metadata_limits: Option<MetadataLimits>,
    budget: Option<StorageBudget>,
    connected: bool,
    current: bool,
    error: Option<ResourceError>,
}
impl StorageReading {
    fn observe(&mut self, view: &ClientView) -> bool {
        let validation = view
            .snapshot
            .storage
            .validate()
            .and_then(|()| view.snapshot.metadata_limits.validate())
            .and_then(|()| {
                view.snapshot
                    .storage_budget
                    .validate(&view.snapshot.storage)
            });
        let current = view.snapshot_current() && validation.is_ok();
        // Transport failures are presented by the application's reconnect banner.
        // A connected List failure belongs to this read-only observation.
        let error = if !current && view.connected {
            view.observation_error()
                .map(|value| ResourceError::Technical(value.to_owned()))
                .or_else(|| {
                    validation.err().map(|problem| {
                        ResourceError::Control(ControlFailure::from_problem(problem, false))
                    })
                })
        } else {
            None
        };
        let mut changed =
            self.connected != view.connected || self.current != current || self.error != error;
        self.connected = view.connected;
        self.current = current;
        self.error = error;
        if current
            && (self.usage.as_ref() != Some(&view.snapshot.storage)
                || self.metadata_limits.as_ref() != Some(&view.snapshot.metadata_limits)
                || self.budget.as_ref() != Some(&view.snapshot.storage_budget))
        {
            self.usage = Some(view.snapshot.storage.clone());
            self.metadata_limits = Some(view.snapshot.metadata_limits.clone());
            self.budget = Some(view.snapshot.storage_budget.clone());
            changed = true;
        }
        changed
    }

    fn values(&self) -> StorageValues {
        let Some(usage) = self.usage.as_ref().filter(|usage| usage.validate().is_ok()) else {
            return StorageValues::default();
        };
        StorageValues {
            pools: [
                Some(usage.job_json_bytes),
                Some(usage.metadata_bytes),
                Some(usage.ledger_bytes),
                Some(usage.event_bytes),
            ],
            total: usage.total_bytes(),
            counts: [
                usage.retained_jobs(),
                Some(usage.job_anchors),
                Some(usage.accepted_requests),
                Some(usage.retired_jobs),
                Some(usage.ledger_blocks),
                Some(usage.ledger_generations),
                Some(usage.events),
            ],
        }
    }

    fn invalid(&self) -> bool {
        self.usage
            .as_ref()
            .is_some_and(|usage| usage.validate().is_err())
    }

    fn status(&self, lang: Language) -> String {
        let Some(usage) = &self.usage else {
            return rtext(
                lang,
                if self.connected {
                    "resources-gui-no-valid-storage-observation-yet-the-daemon-will-be"
                } else {
                    "resources-gui-no-daemon-observation-yet-connect-the-profile-to-read"
                },
            );
        };
        if self.invalid() {
            return rtext(
                lang,
                "resources-gui-storage-observation-is-inconsistent-values-are-unavailable-reconnect-the",
            );
        }
        rformat(
            lang,
            if self.current {
                "resources-gui-storage-status-current"
            } else if !self.connected {
                "resources-gui-storage-status-offline"
            } else {
                "resources-gui-storage-status-stale"
            },
            &[("revision", Arg::Text(&usage.revision.to_string()))],
        )
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct StorageValues {
    pools: [Option<u64>; 4],
    total: Option<u64>,
    counts: [Option<u64>; 7],
}

fn storage_value(value: Option<u64>, bytes: bool, lang: Language) -> String {
    match value {
        Some(value) if bytes => liquid_i18n::exact_bytes(locale(lang), value),
        Some(value) => value.to_string(),
        None => rtext(lang, "resources-gui-n-a"),
    }
}

fn storage_scope(lang: Language) -> String {
    rtext(
        lang,
        "resources-gui-logical-profile-bytes-text-counts-its-original-utf-8",
    )
}

fn storage_capacity(lang: Language) -> String {
    rformat(
        lang,
        "resources-gui-count-capacity",
        &[
            ("records", Arg::Text(&MAX_RETAINED_JOBS.to_string())),
            ("anchors", Arg::Text(&MAX_JOB_IDENTITIES.to_string())),
            ("requests", Arg::Text(&MAX_JOB_IDENTITIES.to_string())),
        ],
    )
}

fn metadata_scope(lang: Language) -> String {
    rtext(
        lang,
        "resources-gui-read-only-individual-technical-limits-for-this-version-these",
    )
}

fn metadata_rows(
    limits: Option<&MetadataLimits>,
    lang: Language,
) -> [(&'static str, String, Option<u64>); 11] {
    let limits = limits.filter(|limits| limits.validate().is_ok());
    [
        (
            "metadata-http-url",
            rtext(lang, "resources-gui-http-url"),
            limits.map(|v| v.http_url_bytes),
        ),
        (
            "metadata-strong-etag",
            rtext(lang, "resources-gui-strong-etag"),
            limits.map(|v| v.strong_etag_bytes),
        ),
        (
            "metadata-job-json",
            rtext(lang, "resources-gui-job-json"),
            limits.map(|v| v.job_json_bytes),
        ),
        (
            "metadata-execution-base",
            rtext(lang, "resources-gui-execution-base-json"),
            limits.map(|v| v.execution_base_json_bytes),
        ),
        (
            "metadata-legacy-record",
            rtext(lang, "resources-gui-legacy-private-record"),
            limits.map(|v| v.legacy_record_bytes),
        ),
        (
            "metadata-transition",
            rtext(lang, "resources-gui-transition-growth"),
            limits.map(|v| v.transition_bytes),
        ),
        (
            "metadata-private-page",
            rtext(lang, "resources-gui-private-page"),
            limits.map(|v| v.private_page_bytes),
        ),
        (
            "metadata-public-job",
            rtext(lang, "resources-gui-public-job-dto"),
            limits.map(|v| v.public_job_bytes),
        ),
        (
            "metadata-diagnostic-text",
            rtext(lang, "resources-gui-diagnostic-text"),
            limits.map(|v| v.diagnostic_text_bytes),
        ),
        (
            "metadata-diagnostic-code",
            rtext(lang, "resources-gui-diagnostic-code"),
            limits.map(|v| v.diagnostic_code_bytes),
        ),
        (
            "metadata-metric-reason",
            rtext(lang, "resources-gui-metric-reason"),
            limits.map(|v| v.metric_reason_bytes),
        ),
    ]
}

fn storage_row(
    id: &'static str,
    label: String,
    value: String,
    lang: Language,
) -> impl IntoElement + use<> {
    let label = SharedString::from(label);
    let accessible = rformat(
        lang,
        "resources-gui-labelled-value",
        &[
            ("label", Arg::Message(label.as_ref())),
            ("value", Arg::Message(&value)),
        ],
    );
    div()
        .id(id)
        .role(Role::Label)
        .aria_value(accessible)
        .flex()
        .flex_wrap()
        .items_center()
        .when(lang.is_rtl(), |row| row.flex_row_reverse())
        .justify_between()
        .px_4()
        .py_3()
        .bg(color(PANEL))
        .rounded(px(8.))
        .gap_2()
        .child(div().min_w(px(0.)).whitespace_normal().child(label))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(value))
}

fn storage_panel(reading: &StorageReading, lang: Language) -> impl IntoElement + use<> {
    let values = reading.values();
    let status = reading.status(lang);
    let capacity = storage_capacity(lang);
    let pools = [
        (
            "storage-json",
            rtext(lang, "resources-gui-job-and-anchor-json"),
        ),
        (
            "storage-metadata",
            rtext(lang, "resources-gui-other-metadata"),
        ),
        ("storage-ledger", rtext(lang, "resources-gui-resume-ledger")),
        (
            "storage-events",
            rtext(lang, "resources-gui-retained-events"),
        ),
    ];
    let counts = [
        (
            "storage-retained",
            rtext(lang, "resources-gui-retained-records-2"),
        ),
        (
            "storage-anchors",
            rtext(lang, "resources-gui-job-anchors-2"),
        ),
        (
            "storage-requests",
            rtext(lang, "resources-gui-accepted-requests-2"),
        ),
        (
            "storage-retired",
            rtext(lang, "resources-gui-retired-records"),
        ),
        ("storage-blocks", rtext(lang, "resources-gui-ledger-blocks")),
        (
            "storage-generations",
            rtext(lang, "resources-gui-ledger-generations"),
        ),
        (
            "storage-event-count",
            rtext(lang, "resources-gui-retained-events"),
        ),
    ];
    div()
        .id("storage-observation")
        .role(Role::Region)
        .aria_label(rtext(lang, "resources-gui-logical-profile-storage-usage"))
        .flex()
        .flex_col()
        .gap_3()
        .min_w(px(0.))
        .child(
            div()
                .id("storage-status")
                .role(if reading.invalid() {
                    Role::Alert
                } else {
                    Role::Label
                })
                .aria_label(status.clone())
                .text_color(color(if reading.invalid() {
                    WARNING_TEXT
                } else {
                    TEXT_SECONDARY
                }))
                .whitespace_normal()
                .child(status),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .children(
                    pools
                        .into_iter()
                        .zip(values.pools)
                        .map(|((id, label), value)| {
                            storage_row(id, label, storage_value(value, true, lang), lang)
                        }),
                )
                .child(storage_row(
                    "storage-total",
                    rtext(lang, "resources-gui-logical-total"),
                    storage_value(values.total, true, lang),
                    lang,
                )),
        )
        .child(
            div()
                .id("storage-capacity")
                .role(Role::Label)
                .aria_value(capacity.clone())
                .text_color(color(TEXT_SECONDARY))
                .whitespace_normal()
                .child(capacity),
        )
        .child(div().flex().flex_col().gap_2().children(
            counts.into_iter().zip(values.counts).enumerate().map(
                |(index, ((id, label), value))| {
                    let value = match (index, value) {
                        (0, Some(value)) => rformat(
                            lang,
                            "resources-gui-count-value",
                            &[
                                ("value", Arg::Text(&value.to_string())),
                                ("maximum", Arg::Text(&MAX_RETAINED_JOBS.to_string())),
                            ],
                        ),
                        (1 | 2, Some(value)) => rformat(
                            lang,
                            "resources-gui-count-value",
                            &[
                                ("value", Arg::Text(&value.to_string())),
                                ("maximum", Arg::Text(&MAX_JOB_IDENTITIES.to_string())),
                            ],
                        ),
                        (_, value) => storage_value(value, false, lang),
                    };
                    storage_row(id, label, value, lang)
                },
            ),
        ))
        .child(
            div()
                .id("metadata-limits-heading")
                .role(Role::Heading)
                .aria_level(3)
                .font_weight(FontWeight::SEMIBOLD)
                .child(rtext(lang, "resources-gui-individual-metadata-limits")),
        )
        .child(
            div()
                .id("metadata-limits-scope")
                .role(Role::Label)
                .aria_value(metadata_scope(lang))
                .text_color(color(TEXT_SECONDARY))
                .whitespace_normal()
                .child(metadata_scope(lang)),
        )
        .children(
            metadata_rows(reading.metadata_limits.as_ref(), lang)
                .into_iter()
                .map(|(id, label, value)| {
                    storage_row(id, label, storage_value(value, true, lang), lang)
                }),
        )
}

pub struct ResourcesView {
    lang: Language,
    connected: bool,
    current: GlobalLimits,
    current_revision: u64,
    revision: u64,
    draft: Option<LimitsDraft>,
    pending: Option<PendingLimits>,
    quota_draft: Option<QuotaDraft>,
    quota_revision: u64,
    quota_baseline: Option<StorageQuotas>,
    quota_pending: Option<PendingQuotas>,
    quota_error: Option<ResourceError>,
    quota_notice: Option<&'static str>,
    error: Option<ResourceError>,
    notice: Option<&'static str>,
    pane: ResourcesPane,
    storage: StorageReading,
    focus: FocusHandle,
}
impl EventEmitter<ResourcesEvent> for ResourcesView {}
impl ResourcesView {
    pub fn new(lang: Language, cx: &mut Context<Self>) -> Self {
        Self {
            lang,
            connected: false,
            current: GlobalLimits::default(),
            current_revision: 0,
            revision: 0,
            draft: None,
            pending: None,
            quota_draft: None,
            quota_revision: 0,
            quota_baseline: None,
            quota_pending: None,
            quota_error: None,
            quota_notice: None,
            error: None,
            notice: None,
            pane: ResourcesPane::Limits,
            storage: StorageReading::default(),
            focus: cx.focus_handle().tab_stop(true),
        }
    }
    pub fn pending(&self) -> bool {
        self.pending.is_some() || self.quota_pending.is_some()
    }
    pub fn set_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        self.lang = lang;
        cx.notify();
    }
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }
    pub fn focus_target(&self) -> FocusHandle {
        self.focus.clone()
    }
    pub fn help_text(&self) -> String {
        if self.pane == ResourcesPane::Quotas {
            rtext(
                self.lang,
                "resources-gui-ctrl-enter-applies-quotas-tab-moves-through-four-fields",
            )
        } else if self.pane == ResourcesPane::Storage {
            rtext(
                self.lang,
                "resources-gui-storage-usage-is-read-only-tab-moves-through-panes",
            )
        } else {
            rtext(
                self.lang,
                "resources-gui-ctrl-enter-saves-resources-tab-moves-through-the-six",
            )
        }
    }
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ensure_draft(window, cx);
        if !self.connected {
            self.pane = ResourcesPane::Storage;
        }
        self.focus(window, cx);
        cx.notify();
    }
    fn ensure_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.draft.is_none() && self.storage.usage.is_some() {
            self.draft = Some(LimitsDraft::new(&self.current, window, cx));
            self.revision = self.current_revision;
        }
    }
    pub fn sync(&mut self, view: &ClientView, cx: &mut Context<Self>) {
        let storage_changed = self.storage.observe(view);
        let current = self.storage.current;
        let changed = self.connected != current
            || (current
                && (self.current_revision != view.snapshot.limits_revision
                    || self.current != view.snapshot.limits))
            || storage_changed;
        self.connected = current;
        if current {
            self.current = view.snapshot.limits.clone();
            self.current_revision = view.snapshot.limits_revision;
        }
        let result = self
            .pending
            .as_ref()
            .and_then(|pending| pending.observe(view));
        if let Some(result) = result {
            self.pending = None;
            match result {
                Ok(applied) => {
                    self.revision = applied.revision;
                    self.error = None;
                    self.notice =
                        Some("resources-gui-limits-saved-for-all-downloads-in-this-profile");
                }
                Err(error) => {
                    self.error = Some(error);
                    self.notice = None;
                }
            }
            cx.notify();
        }
        if let Some(result) = self
            .quota_pending
            .as_ref()
            .and_then(|pending| pending.observe(view))
        {
            self.quota_pending = None;
            match result {
                Ok(applied) => {
                    self.quota_revision = applied.revision;
                    self.quota_baseline = Some(applied.quotas);
                    self.quota_error = None;
                    self.quota_notice = Some("resources-gui-storage-quotas-saved-for-this-profile");
                }
                Err(error) => {
                    self.quota_error = Some(error);
                    self.quota_notice = None;
                }
            }
            cx.notify();
        }
        if changed {
            cx.notify();
        }
    }
    pub fn command_queued(&mut self, after: u64, cx: &mut Context<Self>) {
        if let Some(pending) = &mut self.pending {
            pending.after = Some(after);
        }
        if let Some(pending) = &mut self.quota_pending {
            pending.after = Some(after);
        }
        cx.notify();
    }
    pub fn command_failed(&mut self, error: String, cx: &mut Context<Self>) {
        if self.quota_pending.take().is_some() {
            self.quota_error = Some(ResourceError::Technical(error));
            cx.notify();
            return;
        }
        self.pending = None;
        self.error = Some(ResourceError::Technical(error));
        cx.notify();
    }
    pub fn reconnected(&mut self, cx: &mut Context<Self>) {
        self.quota_pending = None;
        self.quota_notice = Some(
            "resources-gui-reconnected-inspect-current-quotas-and-refresh-revision-before-retrying",
        );
        self.pending = None;
        self.notice =
            Some("resources-gui-reconnected-review-current-values-and-refresh-the-revision-before");
        cx.notify();
    }
    fn refresh_revision(&mut self, cx: &mut Context<Self>) {
        if self.pane == ResourcesPane::Quotas {
            if !self.pending()
                && self.connected
                && let Some(budget) = &self.storage.budget
            {
                self.quota_revision = budget.revision;
                self.quota_error = None;
                self.quota_notice = Some("resources-gui-revision-refreshed-four-fields-are-kept");
                cx.notify();
            }
            return;
        }
        if self.pending() || !self.connected {
            return;
        }
        self.revision = self.current_revision;
        self.error = None;
        self.notice =
            Some("resources-gui-revision-refreshed-edited-fields-are-kept-no-changes-were");
        cx.notify();
    }
    fn discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pane == ResourcesPane::Quotas {
            if !self.pending()
                && self.connected
                && let Some(budget) = &self.storage.budget
            {
                let budget = budget.clone();
                self.quota_draft = Some(QuotaDraft::new(&budget.quotas, window, cx));
                self.quota_revision = budget.revision;
                self.quota_baseline = Some(budget.quotas);
                self.quota_error = None;
                self.quota_notice = None;
                cx.notify();
            }
            return;
        }
        if self.pending() || !self.connected {
            return;
        }
        let draft = LimitsDraft::new(&self.current, window, cx);
        draft
            .active_jobs
            .read(cx)
            .focus_handle(cx)
            .focus(window, cx);
        self.draft = Some(draft);
        self.revision = self.current_revision;
        self.error = None;
        self.notice = Some("resources-gui-edit-discarded-all-six-fields-now-show-the-current");
        cx.notify();
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        if self.pane == ResourcesPane::Quotas {
            self.save_quotas(cx);
            return;
        }
        if !self.pane.allows_save() || self.pending() || !self.connected {
            return;
        }
        if self.revision != self.current_revision {
            self.error = Some(ResourceError::Local(
                "resources-gui-limits-changed-in-another-client-compare-current-values-and",
            ));
            cx.notify();
            return;
        }
        let Some(draft) = &self.draft else {
            return;
        };
        let limits = match draft.read(cx) {
            Ok(limits) => limits,
            Err(()) => {
                self.error = Some(ResourceError::Local("resources-gui-invalid-limits-help"));
                cx.notify();
                return;
            }
        };
        self.pending = Some(PendingLimits {
            expected_revision: self.revision,
            limits: limits.clone(),
            after: None,
        });
        self.error = None;
        self.notice = None;
        cx.emit(ResourcesEvent::Send(Box::new(Command::SetLimits {
            limits,
            expected_revision: self.revision,
        })));
        cx.notify();
    }
    pub fn back(&self, cx: &mut Context<Self>) {
        if !self.pending() {
            cx.emit(ResourcesEvent::Back);
        }
    }
    fn save_quotas(&mut self, cx: &mut Context<Self>) {
        if self.pending() || !self.connected {
            return;
        }
        let Some(budget) = &self.storage.budget else {
            return;
        };
        if self.quota_revision != budget.revision {
            self.quota_error = Some(ResourceError::Local(
                "resources-gui-quotas-changed-in-another-client-compare-current-values-and",
            ));
            cx.notify();
            return;
        }
        let Some(draft) = &self.quota_draft else {
            return;
        };
        let quotas = match draft.read(cx) {
            Ok(quotas) => quotas,
            Err(()) => {
                self.quota_error = Some(ResourceError::Local(
                    "resources-gui-use-whole-bytes-from-65536-to-1099511627776-per-pool",
                ));
                cx.notify();
                return;
            }
        };
        self.quota_pending = Some(PendingQuotas {
            expected_revision: self.quota_revision,
            quotas: quotas.clone(),
            after: None,
        });
        self.quota_error = None;
        self.quota_notice = None;
        cx.emit(ResourcesEvent::Send(Box::new(Command::SetStorageQuotas {
            quotas,
            expected_revision: self.quota_revision,
        })));
        cx.notify();
    }
    fn render_quotas(
        &self,
        mut panel: Stateful<Div>,
        columns: u16,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let busy = self.pending();
        let labels = [
            rtext(self.lang, "resources-gui-job-json-bytes"),
            rtext(self.lang, "resources-gui-metadata-bytes"),
            rtext(self.lang, "resources-gui-ledger-bytes"),
            rtext(self.lang, "resources-gui-events-b"),
        ];
        let current = self.storage.budget.as_ref();
        let current_revision = current.map_or_else(
            || rtext(self.lang, "resources-gui-n-a"),
            |budget| {
                rformat(
                    self.lang,
                    "resources-gui-revision-value",
                    &[("revision", Arg::Text(&budget.revision.to_string()))],
                )
            },
        );
        panel = panel
            .child(
                div()
                    .id("quotas-current-revision")
                    .role(Role::Status)
                    .whitespace_normal()
                    .child(rformat(
                        self.lang,
                        "resources-gui-quota-revisions",
                        &[
                            ("draft", Arg::Text(&self.quota_revision.to_string())),
                            ("current", Arg::Message(&current_revision)),
                        ],
                    )),
            )
            .child(
                div()
                    .text_color(color(TEXT_SECONDARY))
                    .whitespace_normal()
                    .child(self.storage.status(self.lang)),
            )
            .child(
                div()
                    .id("quotas-commitment-label")
                    .role(Role::Label)
                    .whitespace_normal()
                    .child(rtext(
                        self.lang,
                        "resources-gui-used-reserved-committed-quota-logical-bytes",
                    )),
            );
        for (index, value) in quota_rows(&self.storage, self.lang).into_iter().enumerate() {
            panel = panel.child(storage_row(
                [
                    "quotas-json-use",
                    "quotas-metadata-use",
                    "quotas-ledger-use",
                    "quotas-event-use",
                ][index],
                labels[index].clone(),
                value,
                self.lang,
            ));
        }
        if let Some(budget) = current {
            panel = panel.child(
                div()
                    .id("quotas-reservation-counts")
                    .role(Role::Label)
                    .whitespace_normal()
                    .child(rformat(
                        self.lang,
                        "resources-gui-reservation-counts",
                        &[
                            ("active", Arg::Text(&budget.active_reservations.to_string())),
                            (
                                "pending",
                                Arg::Text(&budget.pending_acceptances.to_string()),
                            ),
                            (
                                "transitions",
                                Arg::Text(&budget.legacy_transition_records.to_string()),
                            ),
                            (
                                "intents",
                                Arg::Text(&budget.legacy_intent_reservations.to_string()),
                            ),
                        ],
                    )),
            );
        }
        if let Some(draft) = &self.quota_draft {
            let baseline = self
                .quota_baseline
                .as_ref()
                .map(|quotas| quotas.amounts().values());
            let current = current.map(|budget| budget.quotas.amounts().values());
            let mut fields = field_grid(columns);
            for (index, label) in labels.iter().cloned().enumerate() {
                let value = |values: Option<[u64; 4]>| {
                    values.map_or_else(
                        || rtext(self.lang, "resources-gui-n-a"),
                        |values| storage_value(Some(values[index]), true, self.lang),
                    )
                };
                fields = fields.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .id([
                                    "quota-json-comparison",
                                    "quota-metadata-comparison",
                                    "quota-ledger-comparison",
                                    "quota-events-comparison",
                                ][index])
                                .role(Role::Label)
                                .text_color(color(TEXT_SECONDARY))
                                .whitespace_normal()
                                .child(rformat(
                                    self.lang,
                                    "resources-gui-quota-comparison",
                                    &[
                                        ("baseline", Arg::Message(&value(baseline))),
                                        ("current", Arg::Message(&value(current))),
                                    ],
                                )),
                        )
                        .child(field(
                            [
                                "quota-json",
                                "quota-metadata",
                                "quota-ledger",
                                "quota-events",
                            ][index],
                            label,
                            &draft.fields[index],
                            busy,
                        )),
                );
            }
            panel = panel.child(fields);
        }
        panel = panel
            .when_some(self.quota_error.clone(), |p, error| {
                let error = error.text(self.lang);
                p.child(
                    div()
                        .id("quotas-error")
                        .role(Role::Alert)
                        .aria_label(error.clone())
                        .text_color(color(ERROR_TEXT))
                        .whitespace_normal()
                        .child(error),
                )
            })
            .when_some(self.quota_notice, |p, notice| {
                let notice = rtext(self.lang, notice);
                p.child(
                    div()
                        .id("quotas-notice")
                        .role(Role::Status)
                        .aria_value(notice.clone())
                        .text_color(color(SUCCESS_TEXT))
                        .whitespace_normal()
                        .child(notice),
                )
            });
        panel.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new("save-storage-quotas")
                        .primary()
                        .label(rtext(self.lang, "resources-gui-apply-quotas"))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|this, _, _, cx| this.save_quotas(cx))),
                )
                .child(
                    Button::new("refresh-storage-quota-revision")
                        .ghost()
                        .label(rtext(
                            self.lang,
                            "resources-gui-refresh-revision-keep-fields",
                        ))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_revision(cx))),
                )
                .child(
                    Button::new("discard-storage-quota-draft")
                        .ghost()
                        .label(rtext(self.lang, "resources-gui-discard-edit"))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|this, _, window, cx| this.discard(window, cx))),
                )
                .child(
                    Button::new("close-storage-quotas")
                        .ghost()
                        .label(rtext(self.lang, "resources-gui-back-keep-drafts"))
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                ),
        )
    }
    fn show_pane(&mut self, pane: ResourcesPane, window: &mut Window, cx: &mut Context<Self>) {
        if pane == ResourcesPane::Limits {
            if self.storage.usage.is_none() {
                return;
            }
            self.ensure_draft(window, cx);
        }
        if pane == ResourcesPane::Quotas
            && self.quota_draft.is_none()
            && let Some(budget) = &self.storage.budget
        {
            let budget = budget.clone();
            self.quota_draft = Some(QuotaDraft::new(&budget.quotas, window, cx));
            self.quota_revision = budget.revision;
            self.quota_baseline = Some(budget.quotas);
        }
        self.pane = pane;
        self.focus(window, cx);
        cx.notify();
    }
}
fn field_grid(columns: u16) -> Div {
    div()
        .grid()
        .grid_cols(columns)
        .gap_4()
        .items_end()
        .flex_shrink_0()
        .w_full()
        .p_4()
        .rounded(px(12.))
        .bg(color(PANEL))
}

fn field(
    id: &'static str,
    label: impl Into<SharedString>,
    input: &Entity<InputState>,
    busy: bool,
) -> Div {
    let label = label.into();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .min_w_0()
        .child(
            div()
                .text_size(px(13.))
                .whitespace_normal()
                .text_color(color(TEXT_SECONDARY))
                .child(label.clone()),
        )
        .child(
            field_input(input)
                .id(id)
                .accessibility_id(id)
                .aria_label(label)
                .readonly(busy),
        )
}
fn summary(limits: &GlobalLimits, lang: Language) -> String {
    let rate = |value: Option<u64>| {
        value
            .map(|n| n.to_string())
            .unwrap_or_else(|| rtext(lang, "resources-gui-no-own-cap"))
    };
    rformat(
        lang,
        "resources-gui-limits-summary",
        &[
            ("active", Arg::Number(limits.active_jobs)),
            ("global", Arg::Number(limits.global_streams)),
            ("host", Arg::Number(limits.host_streams)),
            ("writers", Arg::Number(limits.volume_writers)),
            (
                "global-rate",
                Arg::Message(&rate(limits.global_bytes_per_second)),
            ),
            (
                "host-rate",
                Arg::Message(&rate(limits.host_bytes_per_second)),
            ),
        ],
    )
}
impl Render for ResourcesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let columns = if window.viewport_size().width >= px(760.) {
            2
        } else {
            1
        };
        let busy = self.pending();
        let current = rformat(
            self.lang,
            if self.connected {
                "resources-gui-current-limits"
            } else {
                "resources-gui-last-limits"
            },
            &[
                ("revision", Arg::Text(&self.current_revision.to_string())),
                ("summary", Arg::Message(&summary(&self.current, self.lang))),
            ],
        );
        let stale = rtext(
            self.lang,
            "resources-gui-the-revision-changed-fields-are-kept-refreshing-the-revision",
        );
        let scope = if self.pane == ResourcesPane::Limits {
            rtext(
                self.lang,
                "resources-gui-live-limits-for-all-downloads-in-this-profile-when",
            )
        } else if self.pane == ResourcesPane::Quotas {
            quota_scope(self.lang)
        } else {
            storage_scope(self.lang)
        };
        let draft_revision = rformat(
            self.lang,
            "resources-gui-draft-revision-value",
            &[("revision", Arg::Text(&self.revision.to_string()))],
        );
        let mut panel = div()
            .id("resources-editor")
            .role(Role::Region)
            .aria_label(rtext(self.lang, "resources-gui-resources"))
            .key_context("LiquidResources")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &SaveResources, _, cx| {
                if this.pane.allows_save() {
                    this.save(cx);
                }
            }))
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .p_5()
            .gap_3()
            .overflow_y_scroll()
            .child(
                div()
                    .id("resources-heading")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(rtext(self.lang, "resources-gui-shared-resources"))
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(rtext(self.lang, "resources-gui-shared-resources")),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        choice(
                            Button::new("resource-limits-pane"),
                            self.pane == ResourcesPane::Limits,
                        )
                        .icon(Glyph::SlidersHorizontal)
                        .h(px(34.))
                        .label(rtext(self.lang, "resources-gui-download-limits"))
                        .disabled(self.storage.usage.is_none())
                        .accessibility_label(rtext(
                            self.lang,
                            "resources-gui-view-download-limits-keep-fields",
                        ))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_pane(ResourcesPane::Limits, window, cx);
                        })),
                    )
                    .child(
                        choice(
                            Button::new("resource-storage-pane"),
                            self.pane == ResourcesPane::Storage,
                        )
                        .icon(Glyph::Gauge)
                        .h(px(34.))
                        .label(rtext(self.lang, "resources-gui-storage-usage"))
                        .accessibility_label(rtext(
                            self.lang,
                            "resources-gui-view-logical-storage-usage-keep-fields",
                        ))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_pane(ResourcesPane::Storage, window, cx);
                        })),
                    )
                    .child(
                        choice(
                            Button::new("resource-quotas-pane"),
                            self.pane == ResourcesPane::Quotas,
                        )
                        .icon(Glyph::Layers)
                        .h(px(34.))
                        .label(rtext(self.lang, "resources-gui-storage-quotas"))
                        .disabled(self.storage.budget.is_none())
                        .accessibility_label(rtext(
                            self.lang,
                            "resources-gui-view-storage-quotas-keep-both-drafts",
                        ))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_pane(ResourcesPane::Quotas, window, cx)
                        })),
                    ),
            )
            .child(
                div()
                    .id("resources-scope")
                    .text_size(px(13.))
                    .text_color(color(TEXT_SECONDARY))
                    .role(Role::Label)
                    .aria_value(scope.clone())
                    .whitespace_normal()
                    .child(scope),
            )
            .when(self.pane == ResourcesPane::Limits, |p| {
                p.child(
                    div()
                        .id("resources-current")
                        .text_size(px(13.))
                        .border_l_2()
                        .border_color(color(FOCUS_EDGE))
                        .pl_3()
                        .role(Role::Status)
                        .aria_label(current.clone())
                        .text_color(color(TEXT_SECONDARY))
                        .whitespace_normal()
                        .child(current),
                )
                .child(
                    div()
                        .id("resources-draft-revision")
                        .role(Role::Label)
                        .aria_value(draft_revision.clone())
                        .text_size(px(12.))
                        .text_color(color(TEXT_SECONDARY))
                        .child(draft_revision),
                )
                .when(self.revision != self.current_revision, |p| {
                    p.child(
                        div()
                            .id("resources-stale")
                            .role(Role::Alert)
                            .aria_label(stale.clone())
                            .text_color(color(WARNING_TEXT))
                            .whitespace_normal()
                            .child(stale),
                    )
                })
            })
            .when(busy, |p| {
                let waiting = rtext(
                    self.lang,
                    "resources-gui-waiting-for-resource-confirmation-you-can-view-the-panes",
                );
                p.child(
                    div()
                        .id("resources-pending")
                        .role(Role::Status)
                        .aria_label(waiting.clone())
                        .text_color(color(TEXT_SECONDARY))
                        .whitespace_normal()
                        .child(waiting),
                )
            })
            .when_some(self.storage.error.clone(), |p, error| {
                let message = rformat(
                    self.lang,
                    "resources-gui-observation-failed",
                    &[("error", Arg::Message(&error.text(self.lang)))],
                );
                p.child(
                    div()
                        .id("resources-observation-error")
                        .role(Role::Alert)
                        .aria_label(message.clone())
                        .text_color(color(WARNING_TEXT))
                        .whitespace_normal()
                        .child(message),
                )
            })
            .when_some(self.error.clone(), |p, error| {
                let error = error.text(self.lang);
                p.child(
                    div()
                        .id("resources-error")
                        .role(Role::Alert)
                        .aria_label(error.clone())
                        .text_color(color(ERROR_TEXT))
                        .whitespace_normal()
                        .child(error),
                )
            })
            .when_some(self.notice, |p, notice| {
                let notice = rtext(self.lang, notice);
                p.child(
                    div()
                        .id("resources-notice")
                        .role(Role::Status)
                        .aria_value(notice.clone())
                        .text_color(color(SUCCESS_TEXT))
                        .whitespace_normal()
                        .child(notice),
                )
            });
        if self.pane == ResourcesPane::Quotas {
            return self.render_quotas(panel, columns, cx);
        }
        if self.pane == ResourcesPane::Storage {
            return panel.child(storage_panel(&self.storage, self.lang)).child(
                div().flex().flex_wrap().gap_2().child(
                    Button::new("close-storage")
                        .ghost()
                        .label(rtext(self.lang, "resources-gui-back-keep-draft"))
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                ),
            );
        }
        if let Some(draft) = &self.draft {
            panel = panel.child(
                field_grid(columns)
                    .child(field(
                        "active-jobs",
                        rtext(self.lang, "resources-gui-active-jobs-1-64"),
                        &draft.active_jobs,
                        busy,
                    ))
                    .child(field(
                        "global-streams",
                        rtext(self.lang, "resources-gui-global-streams-1-64"),
                        &draft.global_streams,
                        busy,
                    ))
                    .child(field(
                        "host-streams",
                        rtext(self.lang, "resources-gui-streams-per-host-1-64"),
                        &draft.host_streams,
                        busy,
                    ))
                    .child(field(
                        "volume-writers",
                        rtext(self.lang, "resources-gui-writers-per-volume-1-64"),
                        &draft.writers,
                        busy,
                    ))
                    .child(field(
                        "global-rate",
                        rtext(
                            self.lang,
                            "resources-gui-global-speed-bytes-s-empty-or-0-for-no",
                        ),
                        &draft.global_rate,
                        busy,
                    ))
                    .child(field(
                        "host-rate",
                        rtext(
                            self.lang,
                            "resources-gui-speed-per-host-bytes-s-empty-or-0-for",
                        ),
                        &draft.host_rate,
                        busy,
                    )),
            );
        }
        panel.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new("save-settings")
                        .primary()
                        .icon(Glyph::Check)
                        .h(px(36.))
                        .px_4()
                        .label(rtext(
                            self.lang,
                            if busy {
                                "resources-gui-waiting-for-confirmation"
                            } else {
                                "resources-gui-save-resources"
                            },
                        ))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                )
                .child(
                    Button::new("refresh-resource-revision")
                        .ghost()
                        .icon(Glyph::RefreshCw)
                        .label(rtext(
                            self.lang,
                            "resources-gui-refresh-revision-keep-fields",
                        ))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_revision(cx))),
                )
                .child(
                    Button::new("discard-resource-draft")
                        .ghost()
                        .label(rtext(
                            self.lang,
                            "resources-gui-discard-edit-load-current-values",
                        ))
                        .disabled(busy || !self.connected)
                        .on_click(cx.listener(|this, _, window, cx| this.discard(window, cx))),
                )
                .child(
                    Button::new("close-settings")
                        .ghost()
                        .label(rtext(self.lang, "resources-gui-back-keep-draft"))
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PendingLimits, PendingQuotas, ResourceError, ResourcesPane, StorageReading, StorageValues,
        metadata_rows, metadata_scope, storage_capacity, storage_scope, storage_value,
    };
    use crate::locale::Language;
    use liquid_protocol::storage::{MAX_JOB_IDENTITIES, MAX_RETAINED_JOBS};
    use liquid_protocol::{
        Command, GlobalLimits, Problem,
        client::{AppliedLimits, ClientView, LimitsOutcome},
        controls::ControlFailure,
        storage::{MetadataLimits, StorageUsage},
    };

    fn plain(value: &str) -> String {
        value.replace(['\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}'], "")
    }
    fn conflict_failure() -> ControlFailure {
        ControlFailure::from_problem(
            Problem::new(
                "revision_conflict",
                "Synthetic unlocalized diagnostic",
                "Inspect the revision",
            ),
            false,
        )
    }

    #[test]
    fn typed_limits_failure_changes_language_without_changing_submitted_values_or_owner() {
        let limits = GlobalLimits {
            active_jobs: 3,
            global_streams: 17,
            host_streams: 5,
            volume_writers: 2,
            global_bytes_per_second: Some(7654321),
            host_bytes_per_second: Some(1234567),
        };
        let pending = PendingLimits {
            expected_revision: 9_007_199_254_740_993,
            limits: limits.clone(),
            after: Some(12),
        };
        let mut problem = Problem::new(
            "revision_conflict",
            "Diagnostic mentions invalid_storage_quotas; do not classify it",
            "Keep all six fields",
        );
        problem.abbreviated = true;
        let failure = ControlFailure::from_problem(problem.clone(), false);
        let outcome = LimitsOutcome {
            completed_command: 13,
            expected_revision: pending.expected_revision,
            result: Err(failure.clone()),
        };
        let error = pending.outcome(&outcome).unwrap().unwrap_err();
        let es = error.text(Language::Es);
        let en = error.text(Language::En);
        assert_ne!(es, en);
        for text in [&es, &en] {
            assert!(text.contains("revision_conflict"));
            assert!(!text.contains("invalid_storage_quotas"));
            assert!(!text.contains("[resources-"));
        }
        assert_eq!(error, ResourceError::Control(failure));
        let ResourceError::Control(retained) = &error else {
            panic!("canonical failure was flattened")
        };
        assert_eq!(retained.problem.as_ref(), Some(&problem));
        assert!(!retained.indeterminate);
        assert_eq!(pending.expected_revision, 9_007_199_254_740_993);
        assert_eq!(pending.after, Some(12));
        assert_eq!(pending.limits, limits);
        let Command::SetLimits {
            limits: submitted,
            expected_revision,
        } = (Command::SetLimits {
            limits: pending.limits.clone(),
            expected_revision: pending.expected_revision,
        })
        else {
            unreachable!()
        };
        assert_eq!(submitted, limits);
        assert_eq!(expected_revision, pending.expected_revision);
    }

    #[test]
    fn typed_quota_transport_failure_preserves_all_four_values_and_remains_indeterminate() {
        use liquid_protocol::{client::StorageQuotasOutcome, storage::StorageQuotas};
        let quotas = StorageQuotas {
            job_json_bytes: 65536,
            metadata_bytes: 131072,
            ledger_bytes: 262144,
            event_bytes: 1099511627776,
        };
        let pending = PendingQuotas {
            expected_revision: 7,
            quotas: quotas.clone(),
            after: Some(12),
        };
        let failure = ControlFailure::transport("Synthetic response timeout");
        let mut outcome = StorageQuotasOutcome {
            completed_command: 13,
            expected_revision: 7,
            result: Err(failure.clone()),
        };
        let error = pending.outcome(&outcome).unwrap().unwrap_err();
        assert_ne!(error.text(Language::Es), error.text(Language::En));
        assert_eq!(error, ResourceError::Control(failure));
        let ResourceError::Control(failure) = error else {
            panic!("transport failure lost")
        };
        assert!(failure.indeterminate && failure.problem.is_none());
        assert_eq!(pending.quotas, quotas);
        assert_eq!(pending.expected_revision, 7);
        assert_eq!(pending.after, Some(12));
        outcome.completed_command = 14;
        assert!(pending.outcome(&outcome).is_none());
    }

    #[test]
    fn exact_u64_presentation_does_not_create_an_observation_or_round_a_revision() {
        // Synthetic formatter boundaries; no real usage/capacity claim.
        let unknown = StorageReading::default();
        for lang in [Language::Es, Language::En] {
            for value in [0, 9_007_199_254_740_993, u64::MAX] {
                assert_eq!(
                    plain(&storage_value(Some(value), true, lang)),
                    format!("{value} B")
                );
                assert_eq!(storage_value(Some(value), false, lang), value.to_string());
            }
            let revision = 9_007_199_254_740_993_u64;
            assert_eq!(
                plain(&super::rformat(
                    lang,
                    "resources-gui-revision-value",
                    &[("revision", liquid_i18n::Arg::Text(&revision.to_string()))]
                )),
                format!("r{revision}")
            );
            assert_ne!(
                storage_value(None, true, lang),
                storage_value(Some(0), true, lang)
            );
            assert!(
                super::quota_rows(&unknown, lang)
                    .iter()
                    .all(|value| value == &storage_value(None, true, lang))
            );
        }
        assert!(unknown.usage.is_none() && unknown.budget.is_none() && !unknown.current);
        assert_eq!(unknown.values(), StorageValues::default());
    }

    #[test]
    fn local_resource_error_and_observation_diagnostic_keep_separate_meanings_across_locales() {
        let local = ResourceError::Local("resources-gui-limits-reply-mismatch");
        let technical =
            ResourceError::Technical("revision_conflict is text in an opaque observation".into());
        assert_ne!(local.text(Language::Es), local.text(Language::En));
        for lang in [Language::Es, Language::En] {
            let text = technical.text(lang);
            assert!(text.contains("revision_conflict is text"));
            assert!(text.contains("opaque observation"));
            assert!(!local.text(lang).contains("[resources-"));
        }
        assert_eq!(
            local,
            ResourceError::Local("resources-gui-limits-reply-mismatch")
        );
        assert!(matches!(technical, ResourceError::Technical(_)));
    }

    #[test]
    fn quota_ack_matches_its_exact_command_values_and_policy_revision_only() {
        use liquid_protocol::{
            client::{AppliedStorageQuotas, StorageQuotasOutcome},
            storage::{StorageAmounts, StorageQuotas},
        };
        let quotas = StorageQuotas {
            job_json_bytes: 65536,
            ..Default::default()
        };
        let pending = PendingQuotas {
            expected_revision: 7,
            quotas: quotas.clone(),
            after: Some(12),
        };
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = storage_usage();
        view.snapshot.storage_budget.quotas = quotas.clone();
        view.snapshot.storage_budget.revision = 8;
        view.snapshot.storage_budget.reserved = StorageAmounts {
            job_json_bytes: 131072,
            ..Default::default()
        };
        view.snapshot.storage_budget.active_reservations = 1;
        let mut reading = StorageReading::default();
        assert!(reading.observe(&view));
        assert!(
            pending.observe(&view).is_none(),
            "reservation and policy snapshots cannot acknowledge an edit"
        );
        view.last_limits = Some(LimitsOutcome {
            completed_command: 13,
            expected_revision: 7,
            result: Ok(AppliedLimits {
                limits: GlobalLimits::default(),
                revision: 8,
            }),
        });
        assert!(pending.observe(&view).is_none());
        let mut outcome = StorageQuotasOutcome {
            completed_command: 14,
            expected_revision: 7,
            result: Ok(AppliedStorageQuotas {
                quotas: quotas.clone(),
                revision: 8,
            }),
        };
        assert!(pending.outcome(&outcome).is_none());
        outcome.completed_command = 13;
        assert!(pending.outcome(&outcome).unwrap().is_ok());
        outcome.result.as_mut().unwrap().quotas.job_json_bytes = 131072;
        assert!(pending.outcome(&outcome).unwrap().is_err());
        outcome.result = Err(conflict_failure());
        assert_eq!(
            pending.outcome(&outcome).unwrap().unwrap_err(),
            ResourceError::Control(conflict_failure())
        );
        assert_eq!(pending.quotas, quotas);
        assert!(ResourcesPane::Quotas.allows_save());
    }

    #[test]
    fn invalid_budget_keeps_usage_metadata_and_reserved_credit_from_one_valid_observation() {
        use liquid_protocol::storage::{StorageAmounts, StorageQuotas};
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = storage_usage();
        view.snapshot.storage_budget.quotas = StorageQuotas {
            job_json_bytes: 65536,
            ..Default::default()
        };
        view.snapshot.storage_budget.reserved = StorageAmounts {
            job_json_bytes: 131072,
            ..Default::default()
        };
        view.snapshot.storage_budget.active_reservations = 1;
        let mut reading = StorageReading::default();
        reading.observe(&view);
        let usage = reading.usage.clone();
        let limits = reading.metadata_limits.clone();
        let budget = reading.budget.clone();
        assert!(
            plain(&super::quota_rows(&reading, Language::En)[0])
                .contains("2002 + 131072 = 133074 / 65536 B · OVER QUOTA")
        );
        view.snapshot.storage.job_json_bytes = 999;
        view.snapshot.storage_budget.reserved.job_json_bytes = u64::MAX;
        assert!(reading.observe(&view));
        assert!(!reading.current);
        assert_eq!(reading.usage, usage);
        assert_eq!(reading.metadata_limits, limits);
        assert_eq!(reading.budget, budget);
        view.snapshot.storage_budget = budget.clone().unwrap();
        view.snapshot.metadata_limits.http_url_bytes = 8191;
        reading.observe(&view);
        assert!(!reading.current);
        assert_eq!(reading.usage, usage);
        assert_eq!(reading.metadata_limits, limits);
        assert_eq!(reading.budget, budget);
        assert!(reading.error.is_some());
        assert!(reading.status(Language::En).contains("last known"));
        assert!(
            super::quota_rows(&StorageReading::default(), Language::En)
                .iter()
                .all(|value| value == "N/A")
        );
    }

    #[test]
    fn quota_editor_parses_exact_bytes_and_does_not_turn_lowering_into_revocation() {
        let q = super::parse_quotas(["65536", "131072", "262144", "1099511627776"]).unwrap();
        assert_eq!(q.amounts().values(), [65536, 131072, 262144, 1099511627776]);
        for value in ["0", "65535", "1099511627777", "", "1.5", "-1"] {
            assert!(super::parse_quotas([value, "65536", "65536", "65536"]).is_err());
        }
        assert!(
            super::quota_scope(Language::En)
                .contains("preserves reserved credit and active downloads")
        );
        assert!(super::quota_scope(Language::En).contains("without deleting their files"));
        assert!(super::quota_scope(Language::En).contains("540672 B JSON + 65536 B metadata"));
    }

    fn storage_usage() -> StorageUsage {
        StorageUsage {
            revision: 0,
            job_json_bytes: 2002,
            metadata_bytes: 1719,
            ledger_bytes: 368,
            event_bytes: 713,
            job_anchors: 3,
            accepted_requests: 4,
            retired_jobs: 1,
            ledger_blocks: 2,
            ledger_generations: 5,
            events: 6,
        }
    }

    #[test]
    fn storage_maps_all_four_pools_and_counts_from_one_observed_snapshot_exactly() {
        let mut reading = StorageReading::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = storage_usage();
        assert!(reading.observe(&view));
        assert_eq!(
            reading.values(),
            StorageValues {
                pools: [Some(2002), Some(1719), Some(368), Some(713)],
                total: Some(4802),
                counts: [
                    Some(2),
                    Some(3),
                    Some(4),
                    Some(1),
                    Some(2),
                    Some(5),
                    Some(6)
                ],
            }
        );
        assert!(plain(&reading.status(Language::Es)).contains("r0"));
        assert_eq!(
            plain(&storage_value(reading.values().total, true, Language::Es)),
            "4802 B"
        );
        assert!(!reading.observe(&view));
    }

    #[test]
    fn storage_distinguishes_no_observation_real_zero_and_offline_last_known_values() {
        let mut reading = StorageReading::default();
        let mut view = ClientView::default();
        assert!(!reading.observe(&view));
        assert_eq!(reading.values(), StorageValues::default());
        assert_eq!(
            storage_value(reading.values().total, true, Language::Es),
            "N/D"
        );
        assert!(
            reading
                .status(Language::En)
                .contains("No daemon observation")
        );
        view.connected = true;
        assert!(reading.observe(&view));
        assert_eq!(reading.values().total, Some(0));
        assert_eq!(
            plain(&storage_value(reading.values().total, true, Language::En)),
            "0 B"
        );
        view.snapshot.storage = storage_usage();
        assert!(reading.observe(&view));
        let known = reading.values();
        view.connected = false;
        view.snapshot.storage = StorageUsage::default();
        assert!(reading.observe(&view));
        assert_eq!(reading.values(), known);
        assert!(reading.status(Language::En).contains("offline; last known"));
        assert!(!reading.observe(&view));
    }

    #[test]
    fn storage_invalid_or_overflowing_observations_keep_the_last_valid_value_without_clamping_legacy_counts()
     {
        let mut reading = StorageReading::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = storage_usage();
        reading.observe(&view);
        let known = reading.values();
        for invalid in [
            StorageUsage {
                retired_jobs: 1,
                ..Default::default()
            },
            StorageUsage {
                job_json_bytes: u64::MAX,
                event_bytes: 1,
                ..Default::default()
            },
            StorageUsage {
                job_json_bytes: i64::MAX as u64,
                metadata_bytes: 1,
                ..Default::default()
            },
        ] {
            view.snapshot.storage = invalid;
            reading.observe(&view);
            assert!(!reading.current);
            assert!(reading.error.is_some());
            assert_eq!(reading.values(), known);
            assert!(
                reading
                    .status(Language::En)
                    .contains("last known observation")
            );
            let mut never = StorageReading::default();
            never.observe(&view);
            assert_eq!(never.values(), StorageValues::default());
            assert_eq!(
                storage_value(never.values().total, true, Language::En),
                "N/A"
            );
        }
        view.snapshot.storage = StorageUsage {
            job_anchors: 10001,
            accepted_requests: 11000,
            retired_jobs: 1,
            ..Default::default()
        };
        reading.observe(&view);
        assert!(!reading.invalid());
        assert_eq!(
            &reading.values().counts[..3],
            &[Some(10000), Some(10001), Some(11000)]
        );
    }

    #[test]
    fn individual_metadata_limits_are_observed_exactly_without_becoming_global_quotas() {
        let mut reading = StorageReading::default();
        assert!(
            metadata_rows(reading.metadata_limits.as_ref(), Language::En)
                .into_iter()
                .all(|(_, _, value)| value.is_none())
        );
        let view = ClientView {
            connected: true,
            ..Default::default()
        };
        reading.observe(&view);
        let expected = [
            8192, 8192, 524288, 393216, 8404992, 16384, 8404992, 16384, 512, 64, 256,
        ];
        assert_eq!(
            metadata_rows(reading.metadata_limits.as_ref(), Language::En)
                .map(|(_, _, value)| value),
            expected.map(Some)
        );
        assert_eq!(
            reading.metadata_limits.as_ref(),
            Some(&MetadataLimits::default())
        );
        assert_eq!(reading.values().total, Some(0));
        assert!(metadata_scope(Language::En).contains("not global quotas"));
        assert!(metadata_scope(Language::En).contains("Storage quotas"));
        assert!(metadata_scope(Language::Es).contains("Cuotas de almacenamiento"));
    }

    #[test]
    fn incompatible_smaller_metadata_limit_keeps_usage_and_limits_from_the_same_valid_observation()
    {
        let mut reading = StorageReading::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = storage_usage();
        reading.observe(&view);
        let s1 = reading.values();
        let limits = reading.metadata_limits.clone();
        view.snapshot.metadata_limits.strong_etag_bytes = 8191;
        view.snapshot.storage.job_json_bytes = 999;
        assert!(reading.observe(&view));
        assert!(!reading.current);
        assert_eq!(reading.values(), s1);
        assert_eq!(reading.metadata_limits, limits);
        assert!(
            matches!(&reading.error,Some(ResourceError::Control(failure)) if failure.code()==Some("incompatible_metadata_limits"))
        );
        assert!(
            reading
                .status(Language::En)
                .contains("last known observation")
        );
        view.snapshot.metadata_limits = MetadataLimits::default();
        assert!(reading.observe(&view));
        assert!(reading.current);
        assert_eq!(reading.values().pools[0], Some(999));
        assert!(reading.error.is_none());
    }

    #[test]
    fn storage_updates_and_panel_changes_cannot_ack_limits_or_replace_the_six_submitted_values() {
        let limits = GlobalLimits {
            active_jobs: 3,
            global_streams: 17,
            host_streams: 5,
            volume_writers: 2,
            global_bytes_per_second: Some(7654321),
            host_bytes_per_second: Some(1234567),
        };
        let pending = PendingLimits {
            expected_revision: 7,
            limits: limits.clone(),
            after: Some(12),
        };
        let mut reading = StorageReading::default();
        let mut view = ClientView {
            connected: true,
            ..Default::default()
        };
        view.snapshot.storage = storage_usage();
        view.snapshot.limits_revision = 7;
        view.snapshot.limits = limits.clone();
        assert!(reading.observe(&view));
        assert!(pending.observe(&view).is_none());
        assert!(!ResourcesPane::Storage.allows_save());
        view.snapshot.storage.revision = 8;
        view.snapshot.storage.metadata_bytes += 100;
        view.snapshot.limits_revision = 8;
        view.snapshot.limits.active_jobs = 8;
        assert!(reading.observe(&view));
        assert!(pending.observe(&view).is_none());
        view.last_limits = Some(LimitsOutcome {
            completed_command: 12,
            expected_revision: 7,
            result: Ok(AppliedLimits {
                revision: 8,
                limits: limits.clone(),
            }),
        });
        assert!(pending.observe(&view).is_none());
        view.last_limits.as_mut().unwrap().completed_command = 13;
        assert!(pending.observe(&view).unwrap().is_ok());
        assert_eq!(pending.expected_revision, 7);
        assert_eq!(pending.limits, limits);
        assert!(ResourcesPane::Limits.allows_save());
        view.last_limits.as_mut().unwrap().result = Err(conflict_failure());
        assert_eq!(
            pending.observe(&view).unwrap().unwrap_err(),
            ResourceError::Control(conflict_failure())
        );
        assert_eq!(pending.limits, limits);
    }

    #[test]
    fn storage_list_error_keeps_s1_until_s2_without_acknowledging_limits_or_clearing_owned_errors()
    {
        let limits = GlobalLimits {
            active_jobs: 3,
            global_streams: 17,
            host_streams: 5,
            volume_writers: 2,
            global_bytes_per_second: Some(7654321),
            host_bytes_per_second: Some(1234567),
        };
        let pending = PendingLimits {
            expected_revision: 7,
            limits: limits.clone(),
            after: Some(12),
        };
        let mut view = ClientView {
            connected: true,
            error: Some("owned command error".into()),
            ..Default::default()
        };
        view.snapshot.storage = storage_usage();
        let mut reading = StorageReading::default();
        assert!(reading.observe(&view));
        let s1 = reading.values();
        assert!(reading.current);
        assert!(reading.error.is_none());
        assert!(pending.observe(&view).is_none());

        view.snapshot_error = Some("storage accounting read failed".into());
        view.snapshot.storage = StorageUsage::default();
        assert!(reading.observe(&view));
        assert!(view.connected);
        assert!(!reading.current);
        assert_eq!(reading.values(), s1);
        assert!(
            matches!(&reading.error,Some(ResourceError::Technical(value)) if value=="storage accounting read failed")
        );
        assert!(
            reading
                .status(Language::En)
                .contains("last known observation")
        );
        assert!(!reading.status(Language::En).contains("offline"));
        assert!(!reading.observe(&view));
        assert!(pending.observe(&view).is_none());
        assert_eq!(pending.expected_revision, 7);
        assert_eq!(pending.limits, limits);

        view.snapshot_error = None;
        view.snapshot.storage = storage_usage();
        view.snapshot.storage.revision = 1;
        view.snapshot.storage.metadata_bytes += 16;
        assert!(reading.observe(&view));
        assert!(reading.current);
        assert!(reading.error.is_none());
        assert_eq!(reading.values().total, Some(4818));
        assert!(
            reading
                .status(Language::En)
                .contains("updated with daemon state")
        );
        assert_eq!(view.error.as_deref(), Some("owned command error"));
        assert!(pending.observe(&view).is_none());
        assert_eq!(pending.limits, limits);
        view.last_limits = Some(LimitsOutcome {
            completed_command: 13,
            expected_revision: 7,
            result: Ok(AppliedLimits {
                revision: 8,
                limits,
            }),
        });
        assert!(pending.observe(&view).unwrap().is_ok());
    }

    #[test]
    fn storage_copy_defines_logical_units_and_separate_shared_quantity_limits() {
        for lang in [Language::Es, Language::En] {
            let scope = storage_scope(lang);
            assert!(scope.contains("UTF-8"));
            assert!(scope.contains("INTEGER"));
            assert!(scope.contains("8 bytes"));
            assert!(scope.contains("WAL"));
            assert!(scope.contains("RSS"));
            let capacity = storage_capacity(lang);
            assert!(capacity.contains(&MAX_RETAINED_JOBS.to_string()));
            assert_eq!(capacity.matches(&MAX_JOB_IDENTITIES.to_string()).count(), 2);
        }
        assert!(storage_scope(Language::En).contains("does not measure physical"));
        assert!(
            storage_scope(Language::En).contains("Logical quotas and reservations are enforced")
        );
        assert!(storage_capacity(Language::En).contains("Desktop and terminal share"));
    }

    #[test]
    fn resource_ack_requires_matching_revision_sequence_and_applied_values() {
        let limits = GlobalLimits::default();
        let pending = PendingLimits {
            expected_revision: 4,
            limits: limits.clone(),
            after: Some(9),
        };
        let mut outcome = LimitsOutcome {
            expected_revision: 4,
            completed_command: 9,
            result: Ok(AppliedLimits {
                limits: limits.clone(),
                revision: 5,
            }),
        };
        assert!(pending.outcome(&outcome).is_none());
        outcome.completed_command = 10;
        outcome.expected_revision = 3;
        assert!(pending.outcome(&outcome).is_none());
        outcome.expected_revision = 4;
        assert!(pending.outcome(&outcome).unwrap().is_ok());
        outcome.result.as_mut().unwrap().revision = 4;
        assert!(pending.outcome(&outcome).unwrap().is_err());
        outcome.result.as_mut().unwrap().revision = 6;
        assert!(pending.outcome(&outcome).unwrap().is_err());
        outcome.result = Ok(AppliedLimits {
            limits: GlobalLimits {
                active_jobs: 2,
                ..limits
            },
            revision: 5,
        });
        assert!(pending.outcome(&outcome).unwrap().is_err());
        outcome.result = Err(conflict_failure());
        assert!(pending.outcome(&outcome).unwrap().is_err());
    }
    #[test]
    fn resource_conflict_retains_all_six_values_for_explicit_revision_refresh_and_retry() {
        let limits = GlobalLimits {
            active_jobs: 3,
            global_streams: 17,
            host_streams: 5,
            volume_writers: 2,
            global_bytes_per_second: Some(7654321),
            host_bytes_per_second: Some(1234567),
        };
        let pending = PendingLimits {
            expected_revision: 7,
            limits: limits.clone(),
            after: Some(12),
        };
        let conflict = LimitsOutcome {
            expected_revision: 7,
            completed_command: 13,
            result: Err(conflict_failure()),
        };
        assert_eq!(
            pending.outcome(&conflict).unwrap().unwrap_err(),
            ResourceError::Control(conflict_failure())
        );
        assert_eq!(pending.limits, limits);
        let retried = PendingLimits {
            expected_revision: 9,
            after: Some(13),
            ..pending
        };
        assert!(retried.outcome(&conflict).is_none());
        assert_eq!(retried.limits, limits);
        let success = LimitsOutcome {
            expected_revision: 9,
            completed_command: 14,
            result: Ok(AppliedLimits {
                limits,
                revision: 10,
            }),
        };
        assert!(retried.outcome(&success).unwrap().is_ok());
    }
    #[test]
    fn an_overflow_or_unsent_limits_intention_cannot_accept_an_ack() {
        let limits = GlobalLimits::default();
        let mut pending = PendingLimits {
            expected_revision: u64::MAX,
            limits: limits.clone(),
            after: None,
        };
        let outcome = LimitsOutcome {
            expected_revision: u64::MAX,
            completed_command: 2,
            result: Ok(AppliedLimits {
                limits,
                revision: 0,
            }),
        };
        assert!(pending.outcome(&outcome).is_none());
        pending.after = Some(1);
        assert!(pending.outcome(&outcome).unwrap().is_err());
    }
}
