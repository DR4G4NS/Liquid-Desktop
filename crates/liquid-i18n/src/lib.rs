//! Client presentation only. The daemon and HTTP byte path never depend on it.
mod browser;
mod tool_actions;
mod tool_errors;
pub use tool_actions::{FormAction, LoginContinuation, tool_reply_actions};
pub use tool_errors::tool_form_error;
mod configuration;
mod downloads;
mod forms;
mod library;
mod links;
mod packages;
mod queues;
pub use browser::{browser_diagnostic_error, browser_status_lines, setup_error, setup_lines};
pub use configuration::{configuration_failure, configuration_problem};
pub use library::{
    file_action, file_action_mode, file_action_result_lines, file_action_status, library_failure,
    library_filter, library_problem, library_problem_detail, library_recorded_at,
    retired_record_lines,
};
pub use links::{
    batch_duplicate, batch_entry_status, batch_failure, batch_input_error, batch_problem,
    batch_problem_detail, metalink_summary,
};
pub use packages::{
    package_detail_lines, package_group_lines, package_group_summary, package_label,
    package_origin, package_problem, package_row,
};
pub use queues::{
    parse_queue_rate_input, queue_aggregate_line, queue_config_lines, queue_failure, queue_problem,
    queue_problem_detail, queue_rate_input, queue_summary_line, refreshed_queue_rate_input,
};
mod domains;
pub use domains::{recent_caption, recent_parts, recent_title, transfer_phase};
mod profile;
mod resources;
mod selection;
mod tool_labels;
mod tool_picker;
pub use tool_picker::{FormReference, ReferenceEntry, ToolPicker};
mod units;
pub use downloads::{
    SectionLabel, control_failure, control_kind, control_phase, display_value, job_state,
    resume_description, section, segment_reason, transfer_mode, verification,
};
use fluent_bundle::{FluentArgs, FluentResource, concurrent::FluentBundle};
use fluent_syntax::ast::Entry;
pub use forms::{bandwidth_cap, option_origin, priority, resolved_lines, source_lines};
use liquid_protocol::{Problem, schedule::ScheduleTransition};
pub use profile::{profile_action, profile_failure, profile_phase, profile_problem};
pub use resources::{limits_lines, quota_lines, resource_failure, resource_problem};
pub use selection::{
    selection_action, selection_failure, selection_operation, selection_row, selection_scope,
    selection_target,
};
use std::{collections::BTreeSet, sync::OnceLock};
pub use tool_labels::{
    provider_family_label, running_tool_label, tool_catalog_lines, tool_label, tool_reply_lines,
};
pub use units::{compact_bytes, compact_rate, duration, exact_bytes, exact_rate};

pub const MAX_CATALOG_BYTES: usize = 64 * 1024;
pub const MAX_CATALOG_RESOURCES: usize = 16;
pub const MAX_LOCALE_BYTES: usize = 512 * 1024;
pub const MAX_RESOURCE_MESSAGES: usize = 512;
// Includes the command-line help catalog. The per-resource and byte budgets
// still apply independently.
pub const MAX_MESSAGES: usize = 3072;
pub const MAX_ARGUMENTS: usize = 8;
pub const MAX_ARGUMENT_BYTES: usize = 256;
pub const MAX_RENDERED_BYTES: usize = 8192;

/// Presentation only. Machine-readable output retains the protocol representation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
#[repr(u8)]
pub enum Locale {
    #[default]
    Es,
    En,
    #[value(name = "pt-BR", alias = "pt-br")]
    PtBr,
    Fr,
    De,
    It,
    Ja,
    Ko,
    #[value(name = "zh-Hans", aliases = ["zh-hans", "zh-CN", "zh-cn"])]
    ZhHans,
    Ar,
}
impl Locale {
    pub const ALL: [Self; 10] = [
        Self::Es,
        Self::En,
        Self::PtBr,
        Self::Fr,
        Self::De,
        Self::It,
        Self::Ja,
        Self::Ko,
        Self::ZhHans,
        Self::Ar,
    ];
    pub fn tag(self) -> &'static str {
        [
            "es", "en", "pt-BR", "fr", "de", "it", "ja", "ko", "zh-Hans", "ar",
        ][self as usize]
    }
    pub fn native_name(self) -> &'static str {
        [
            "Español",
            "English",
            "Português (Brasil)",
            "Français",
            "Deutsch",
            "Italiano",
            "日本語",
            "한국어",
            "简体中文",
            "العربية",
        ][self as usize]
    }
    pub fn is_rtl(self) -> bool {
        self == Self::Ar
    }
    /// Older two-language literals use the same fallback as Fluent.
    pub fn english(self) -> bool {
        self != Self::Es
    }
    pub fn text<'a>(self, spanish: &'a str, english: &'a str) -> &'a str {
        if self == Self::Es { spanish } else { english }
    }
}
impl From<bool> for Locale {
    fn from(english: bool) -> Self {
        if english { Self::En } else { Self::Es }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogError {
    Size,
    Parse,
    Duplicate,
    UnsupportedEntry,
    MessageLimit,
    InvalidId,
}
impl std::fmt::Display for CatalogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Liquid translation catalog: {self:?}")
    }
}
impl std::error::Error for CatalogError {}

#[derive(Clone, Copy)]
pub enum Arg<'a> {
    Text(&'a str),
    /// Already rendered presentation, never an unbounded raw diagnostic.
    Message(&'a str),
    Number(u16),
}
impl std::fmt::Debug for Arg<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(_) => f.write_str("Text([redacted])"),
            Self::Message(_) => f.write_str("Message([redacted])"),
            Self::Number(n) => f.debug_tuple("Number").field(n).finish(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderStatus {
    Translated,
    FallbackEnglish,
    Missing,
    InvalidArguments,
}
#[derive(PartialEq, Eq)]
pub struct Rendered {
    pub text: String,
    pub status: RenderStatus,
}
impl std::fmt::Debug for Rendered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Rendered")
            .field("text", &"[redacted]")
            .field("bytes", &self.text.len())
            .field("status", &self.status)
            .finish()
    }
}

pub struct Localizer {
    es: FluentBundle<FluentResource>,
    en: FluentBundle<FluentResource>,
    others: [OnceLock<Result<FluentBundle<FluentResource>, CatalogError>>; Locale::ALL.len() - 2],
}
static EMBEDDED: OnceLock<Result<Localizer, CatalogError>> = OnceLock::new();
// The fixed resource order also groups the built-in tools starting at index 9.
macro_rules! catalog {
    ($tag:literal) => {
        [
            include_str!(concat!("../locales/", $tag, "/schedule.ftl")),
            include_str!(concat!("../locales/", $tag, "/downloads.ftl")),
            include_str!(concat!("../locales/", $tag, "/forms.ftl")),
            include_str!(concat!("../locales/", $tag, "/resources.ftl")),
            include_str!(concat!("../locales/", $tag, "/configuration.ftl")),
            include_str!(concat!("../locales/", $tag, "/links.ftl")),
            include_str!(concat!("../locales/", $tag, "/queues.ftl")),
            include_str!(concat!("../locales/", $tag, "/library.ftl")),
            include_str!(concat!("../locales/", $tag, "/cli.ftl")),
            include_str!(concat!("../locales/", $tag, "/tools.ftl")),
            include_str!(concat!("../locales/", $tag, "/workflows.ftl")),
            include_str!(concat!("../locales/", $tag, "/automation.ftl")),
            include_str!(concat!("../locales/", $tag, "/torrents.ftl")),
            include_str!(concat!("../locales/", $tag, "/files.ftl")),
            include_str!(concat!("../locales/", $tag, "/uploads.ftl")),
            include_str!(concat!("../locales/", $tag, "/sharing.ftl")),
        ]
    };
}

const ES_RESOURCES: [&str; MAX_CATALOG_RESOURCES] = catalog!("es");
const EN_RESOURCES: [&str; MAX_CATALOG_RESOURCES] = catalog!("en");

fn resources_for(locale: Locale) -> &'static [&'static str] {
    match locale {
        Locale::Es => &ES_RESOURCES,
        Locale::En => &EN_RESOURCES,
        Locale::PtBr => &catalog!("pt-BR"),
        Locale::Fr => &catalog!("fr"),
        Locale::De => &catalog!("de"),
        Locale::It => &catalog!("it"),
        Locale::Ja => &catalog!("ja"),
        Locale::Ko => &catalog!("ko"),
        Locale::ZhHans => &catalog!("zh-Hans"),
        Locale::Ar => &catalog!("ar"),
    }
}

fn valid_id(id: &str, maximum: usize) -> bool {
    !id.is_empty()
        && id.len() <= maximum
        && id.as_bytes()[0].is_ascii_alphabetic()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn load(locale: Locale, sources: &[&str]) -> Result<FluentBundle<FluentResource>, CatalogError> {
    if sources.is_empty()
        || sources.len() > MAX_CATALOG_RESOURCES
        || sources
            .iter()
            .any(|source| source.len() > MAX_CATALOG_BYTES)
        || sources.iter().map(|source| source.len()).sum::<usize>() > MAX_LOCALE_BYTES
    {
        return Err(CatalogError::Size);
    }
    let mut ids = BTreeSet::new();
    let mut bundle = FluentBundle::new_concurrent(vec![
        locale.tag().parse().map_err(|_| CatalogError::InvalidId)?,
    ]);
    for source in sources {
        // Reject the partial resource on parse failure; never use its surviving AST.
        let resource =
            FluentResource::try_new((*source).to_owned()).map_err(|_| CatalogError::Parse)?;
        let mut resource_messages = 0;
        for entry in resource.entries() {
            match entry {
                Entry::Message(message) => {
                    if !valid_id(message.id.name, 96) {
                        return Err(CatalogError::InvalidId);
                    }
                    if !ids.insert(message.id.name.to_owned()) {
                        return Err(CatalogError::Duplicate);
                    }
                    resource_messages += 1;
                    if ids.len() > MAX_MESSAGES || resource_messages > MAX_RESOURCE_MESSAGES {
                        return Err(CatalogError::MessageLimit);
                    }
                }
                Entry::Comment(_) | Entry::GroupComment(_) | Entry::ResourceComment(_) => {}
                _ => return Err(CatalogError::UnsupportedEntry),
            }
        }
        bundle
            .add_resource(resource)
            .map_err(|_| CatalogError::Duplicate)?;
    }
    Ok(bundle)
}

impl Localizer {
    #[cfg(test)]
    fn from_sources(es: &str, en: &str) -> Result<Self, CatalogError> {
        Ok(Self {
            others: Default::default(),
            es: load(Locale::Es, &[es])?,
            en: load(Locale::En, &[en])?,
        })
    }
    pub fn load_embedded() -> Result<Self, CatalogError> {
        Ok(Self {
            others: Default::default(),
            es: load(Locale::Es, &ES_RESOURCES)?,
            en: load(Locale::En, &EN_RESOURCES)?,
        })
    }
    fn bundle(&self, locale: Locale) -> Option<&FluentBundle<FluentResource>> {
        match locale {
            Locale::Es => Some(&self.es),
            Locale::En => Some(&self.en),
            _ => self.others[locale as usize - 2]
                .get_or_init(|| load(locale, resources_for(locale)))
                .as_ref()
                .ok(),
        }
    }
    /// Per-call arguments are owned and bounded. Diagnostics never contain them.
    pub fn render(
        &self,
        locale: Locale,
        key: &'static str,
        values: &[(&'static str, Arg<'_>)],
    ) -> Rendered {
        if !valid_id(key, 96) || values.len() > MAX_ARGUMENTS {
            return rejected(key);
        }
        let mut args = FluentArgs::new();
        let mut names = BTreeSet::new();
        for (name, value) in values {
            if !valid_id(name, 32) || !names.insert(*name) {
                return rejected(key);
            }
            let maximum = match value {
                Arg::Message(_) => MAX_RENDERED_BYTES,
                _ => MAX_ARGUMENT_BYTES,
            };
            match value {
                Arg::Text(value) | Arg::Message(value) if value.len() <= maximum => {
                    // Data may not supply terminal controls or change bidi scope.
                    // Trusted FTL retains its own isolation markers after format.
                    let clean: String = value
                        .chars()
                        .filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
                        .map(|c| if c.is_control() { '�' } else { c })
                        .collect();
                    args.set(*name, clean);
                }
                Arg::Text(_) | Arg::Message(_) => return rejected(key),
                Arg::Number(value) => args.set(*name, *value),
            }
        }
        if let Some(text) = self
            .bundle(locale)
            .and_then(|bundle| formatted(bundle, key, &args))
        {
            return Rendered {
                text,
                status: RenderStatus::Translated,
            };
        }
        if locale != Locale::En
            && let Some(text) = formatted(&self.en, key, &args)
        {
            return Rendered {
                text,
                status: RenderStatus::FallbackEnglish,
            };
        }
        Rendered {
            text: fallback(key),
            status: RenderStatus::Missing,
        }
    }
}

fn fallback(key: &str) -> String {
    if valid_id(key, 96) {
        format!("[{key}]")
    } else {
        "[liquid-invalid-message]".into()
    }
}
fn rejected(key: &str) -> Rendered {
    Rendered {
        text: fallback(key),
        status: RenderStatus::InvalidArguments,
    }
}
fn formatted(
    bundle: &FluentBundle<FluentResource>,
    key: &str,
    args: &FluentArgs<'_>,
) -> Option<String> {
    let message = bundle.get_message(key)?;
    let pattern = message.value()?;
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, Some(args), &mut errors);
    (errors.is_empty() && text.len() <= MAX_RENDERED_BYTES).then(|| text.into_owned())
}

/// Applications call this before their event/render loop, not from disk or IPC.
pub fn initialize() -> Result<(), CatalogError> {
    EMBEDDED
        .get_or_init(Localizer::load_embedded)
        .as_ref()
        .map(|_| ())
        .map_err(|e| *e)
}
pub fn format(locale: Locale, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    match EMBEDDED.get_or_init(Localizer::load_embedded) {
        Ok(localizer) => localizer.render(locale, key, args).text,
        Err(_) => fallback(key),
    }
}
pub fn text(locale: Locale, key: &'static str) -> String {
    format(locale, key, &[])
}

/// Look up a label for a built-in command path or argument. A missing
/// path-specific message lets the caller use the shared argument label.
pub fn optional_text(locale: Locale, key: &str) -> Option<String> {
    if !valid_id(key, 96) {
        return None;
    }
    let localizer = EMBEDDED
        .get_or_init(Localizer::load_embedded)
        .as_ref()
        .ok()?;
    let args = FluentArgs::new();
    localizer
        .bundle(locale)
        .and_then(|bundle| formatted(bundle, key, &args))
        .or_else(|| formatted(&localizer.en, key, &args))
}

/// A bounded UTF-8 prefix for explicitly labelled technical diagnostics. The
/// complete typed failure stays in the SDK; this helper changes display only.
pub fn technical_detail(value: &str) -> &str {
    if value.len() <= MAX_ARGUMENT_BYTES {
        return value;
    }
    let mut end = MAX_ARGUMENT_BYTES;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}

const MONTHS: [&str; 12] = [
    "schedule-month-jan",
    "schedule-month-feb",
    "schedule-month-mar",
    "schedule-month-apr",
    "schedule-month-may",
    "schedule-month-jun",
    "schedule-month-jul",
    "schedule-month-aug",
    "schedule-month-sep",
    "schedule-month-oct",
    "schedule-month-nov",
    "schedule-month-dec",
];
fn human_date(locale: Locale, value: time::OffsetDateTime) -> String {
    let day = value.day().to_string();
    let month = text(locale, MONTHS[value.month() as usize - 1]);
    let year = format!("{:04}", value.year());
    let clock = format!(
        "{:02}:{:02}:{:02}.{:03}",
        value.hour(),
        value.minute(),
        value.second(),
        value.millisecond()
    );
    format(
        locale,
        "schedule-date",
        &[
            ("day", Arg::Text(&day)),
            ("month", Arg::Text(&month)),
            ("year", Arg::Text(&year)),
            ("clock", Arg::Text(&clock)),
        ],
    )
}
pub fn timestamp(locale: Locale, at_ms: i64) -> String {
    let Ok(date) = time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(at_ms) * 1_000_000)
    else {
        return text(locale, "schedule-date-unavailable");
    };
    if !(1..=9999).contains(&date.year()) {
        return text(locale, "schedule-date-unavailable");
    }
    format(
        locale,
        "schedule-date-utc",
        &[("date", Arg::Text(&human_date(locale, date)))],
    )
}
/// The daemon's UTC/offset are authoritative; its `local` string is not parsed.
pub fn transition_time(locale: Locale, edge: &ScheduleTransition) -> String {
    let Ok(utc) =
        time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(edge.at_ms) * 1_000_000)
    else {
        return text(locale, "schedule-date-unavailable");
    };
    if edge.validate_structural().is_err() {
        return text(locale, "schedule-date-unavailable");
    }
    let Some(local) = utc.checked_add(time::Duration::seconds(i64::from(edge.offset_seconds)))
    else {
        return timestamp(locale, edge.at_ms);
    };
    if !(1..=9999).contains(&local.year()) {
        return timestamp(locale, edge.at_ms);
    }
    let offset = edge.offset_seconds.unsigned_abs();
    let offset = format!(
        "UTC{}{:02}:{:02}:{:02}",
        if edge.offset_seconds < 0 { '-' } else { '+' },
        offset / 3600,
        offset % 3600 / 60,
        offset % 60
    );
    let local = human_date(locale, local);
    let canonical =
        liquid_protocol::schedule::format_schedule_timestamp_ms(edge.at_ms).unwrap_or_default();
    format(
        locale,
        "schedule-date-transition",
        &[
            ("local", Arg::Text(&local)),
            ("offset", Arg::Text(&offset)),
            ("utc", Arg::Text(&canonical)),
        ],
    )
}

/// Localize by exact canonical code. JSON remains the original Problem DTO.
pub fn problem(locale: Locale, value: &Problem) -> String {
    let key = match value.code.as_str() {
        "invalid_url" | "shared_link_invalid" => "downloads-link-invalid",
        "shared_link_folder" | "mega_file_required" => "downloads-link-single",
        "archive_file_required" => "downloads-link-archive-file",
        "gofile_direct_required" => "downloads-link-gofile",
        "onefichier_interaction" => "downloads-link-onefichier",
        "mega_link" => "downloads-link-mega-key",
        "shared_link_unavailable" | "shared_link_scope" | "access_denied" | "mega_unavailable" => {
            "downloads-link-private"
        }
        "mega_quota" | "rate_limited" => "downloads-link-quota",
        "mega_response" | "mega_busy" | "mega_application" => "downloads-link-temporary",
        "mega_integrity" => "downloads-link-integrity",
        "selection_row_uncertain" => "downloads-selection-uncertain-error",
        "selection_not_attempted" => "downloads-selection-not-attempted",
        "invalid_selection" => "downloads-selection-invalid",
        "selection_full" => "downloads-selection-full",
        "duplicate_selection_target" => "downloads-selection-duplicate",
        "revision_conflict" => "downloads-error-conflict",
        "invalid_state" => "downloads-error-state",
        "not_found" | "record_retired" => "downloads-error-not-found",
        "resume_unavailable" | "resume_pending" => "downloads-error-resume",
        "checksum_mismatch" | "local_content_changed" | "local_file_replaced" => {
            "downloads-error-integrity"
        }
        "header_timeout" | "body_timeout" | "connection_failed" | "body_incomplete" => {
            "downloads-error-network"
        }
        "resource_unavailable" => "downloads-error-resource-unavailable",
        "destination_exists" => "downloads-error-destination",
        "rate_scope_capacity" => "downloads-error-rate-scope-capacity",
        "rate_scope_in_use" => "downloads-error-rate-scope-in-use",
        "storage_failure" | "disk_failure" | "checkpoint_rejected" => "downloads-error-storage",
        "schedule_conflict" => "schedule-problem-conflict",
        "schedule_preview_stale" => "schedule-problem-stale",
        "schedule_indeterminate" | "schedule_outcome_unknown" => "schedule-problem-indeterminate",
        "schedule_owner_limit" => "schedule-problem-owner-limit",
        "schedule_not_configured" => "schedule-problem-not-configured",
        "storage_quota_exceeded" => "schedule-problem-quota",
        "schedule_automatic_request_conflict" => "schedule-problem-origin",
        "invalid_schedule_spec"
        | "invalid_schedule_time"
        | "invalid_schedule_request"
        | "invalid_schedule_preview_limit" => "schedule-problem-input",
        "schedule_calendar_window_invalid"
        | "schedule_calendar_out_of_range"
        | "schedule_calendar_horizon" => "schedule-problem-calendar",
        "schedule_state_invalid"
        | "invalid_schedule_state"
        | "invalid_schedule_transition"
        | "invalid_schedule_position"
        | "invalid_schedule_preview" => "schedule-problem-invalid-view",
        "unknown_schedule_zone" | "schedule_zone_unknown" => "schedule-problem-zone",
        _ => "schedule-problem-technical",
    };
    format(locale, key, &[("code", Arg::Text(&value.code))])
}

#[cfg(test)]
mod tests;
