//! Presentation of accepted options. Inheritance is resolved by the daemon.
use crate::{Arg, Locale, display_value, format, text, transfer_mode};
use liquid_protocol::{
    options::{PolicyOrigins, ResolvedOptions},
    queues::{OptionOrigin, Priority},
};

pub fn bandwidth_cap(locale: Locale, value: Option<u64>) -> String {
    match value {
        Some(value) => crate::exact_rate(locale, value),
        None => text(locale, "forms-common-unlimited"),
    }
}

pub fn priority(locale: Locale, value: Priority) -> String {
    text(
        locale,
        match value {
            Priority::Low => "forms-common-priority-low",
            Priority::Normal => "forms-common-priority-normal",
            Priority::High => "forms-common-priority-high",
        },
    )
}

pub fn option_origin(locale: Locale, value: OptionOrigin) -> String {
    let (key, id, revision) = match value {
        OptionOrigin::Explicit => return text(locale, "forms-common-origin-custom"),
        OptionOrigin::Global => return text(locale, "forms-common-origin-global"),
        OptionOrigin::Mixed => return text(locale, "forms-common-origin-mixed"),
        OptionOrigin::GlobalRevision { revision } => {
            ("forms-common-origin-global-revision", None, revision)
        }
        OptionOrigin::Profile { id, revision } => {
            ("forms-common-origin-profile", Some(id), revision)
        }
        OptionOrigin::Batch { id, revision } => ("forms-common-origin-batch", Some(id), revision),
        OptionOrigin::Queue { id, revision } => ("forms-common-origin-queue", Some(id), revision),
    };
    let revision = revision.to_string();
    let mut args = vec![("revision", Arg::Text(revision.as_str()))];
    let id = id.map(|id| id.to_string());
    if let Some(id) = &id {
        args.push(("id", Arg::Text(id)));
    }
    format(locale, key, &args)
}

pub fn source_lines(locale: Locale, origins: &PolicyOrigins) -> Vec<String> {
    [
        ("forms-common-mode-source", origins.mode),
        ("forms-common-streams-source", origins.max_streams),
        ("forms-common-rate-source", origins.bytes_per_second),
    ]
    .into_iter()
    .map(|(key, origin)| {
        format(
            locale,
            key,
            &[("origin", Arg::Message(&option_origin(locale, origin)))],
        )
    })
    .collect()
}

pub fn resolved_lines(locale: Locale, value: &ResolvedOptions) -> Vec<String> {
    let directory = value
        .directory
        .as_ref()
        .map(|path| display_value(&path.to_string_lossy()))
        .unwrap_or_else(|| text(locale, "forms-common-no-directory"));
    [
        (
            "forms-common-mode-value",
            transfer_mode(locale, value.policy.mode),
            value.origins.mode,
        ),
        (
            "forms-common-streams-value",
            value.policy.max_streams.to_string(),
            value.origins.max_streams,
        ),
        (
            "forms-common-rate-value",
            bandwidth_cap(locale, value.policy.bytes_per_second),
            value.origins.bytes_per_second,
        ),
        (
            "forms-common-directory-value",
            directory,
            value.directory_origin,
        ),
    ]
    .into_iter()
    .map(|(key, field, origin)| {
        format(
            locale,
            key,
            &[
                ("value", Arg::Message(&field)),
                ("origin", Arg::Message(&option_origin(locale, origin))),
            ],
        )
    })
    .chain(std::iter::once(text(locale, "forms-common-aggregate-caps")))
    .collect()
}
