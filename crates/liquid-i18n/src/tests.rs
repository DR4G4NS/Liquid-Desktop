use super::*;
use fluent_syntax::ast::{Expression, InlineExpression, Pattern, PatternElement};
use std::{collections::BTreeMap, sync::Arc};

fn variables_inline<'a>(expr: &'a InlineExpression<&'a str>, vars: &mut BTreeSet<&'a str>) {
    match expr {
        InlineExpression::VariableReference { id } => {
            vars.insert(id.name);
        }
        InlineExpression::Placeable { expression } => variables_expression(expression, vars),
        InlineExpression::StringLiteral { .. } | InlineExpression::NumberLiteral { .. } => {}
        _ => panic!("Embedded schedules use only variables, literals and plural selectors"),
    }
}
fn variables_expression<'a>(expr: &'a Expression<&'a str>, vars: &mut BTreeSet<&'a str>) {
    match expr {
        Expression::Inline(inline) => variables_inline(inline, vars),
        Expression::Select { selector, variants } => {
            variables_inline(selector, vars);
            for variant in variants {
                variables_pattern(&variant.value, vars);
            }
        }
    }
}
fn variables_pattern<'a>(pattern: &'a Pattern<&'a str>, vars: &mut BTreeSet<&'a str>) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            variables_expression(expression, vars);
        }
    }
}
fn signatures(source: &str) -> BTreeMap<String, BTreeSet<String>> {
    let resource = FluentResource::try_new(source.to_owned()).unwrap();
    let mut result = BTreeMap::new();
    for entry in resource.entries() {
        if let Entry::Message(message) = entry {
            assert!(message.attributes.is_empty());
            let mut variables = BTreeSet::new();
            variables_pattern(message.value.as_ref().unwrap(), &mut variables);
            assert!(variables.len() <= MAX_ARGUMENTS);
            assert!(
                result
                    .insert(
                        message.id.name.to_owned(),
                        variables.into_iter().map(str::to_owned).collect()
                    )
                    .is_none()
            );
        }
    }
    result
}
fn embedded_signatures(locale: Locale) -> BTreeMap<String, BTreeSet<String>> {
    let mut result = BTreeMap::new();
    for source in resources_for(locale) {
        for (key, vars) in signatures(source) {
            assert!(result.insert(key, vars).is_none());
        }
    }
    result
}

#[test]
fn embedded_catalogues_have_identical_ids_variables_and_valid_bounded_messages() {
    let localizer = Localizer::load_embedded().unwrap();
    let es = embedded_signatures(Locale::Es);
    let en = embedded_signatures(Locale::En);
    assert_eq!(es, en);
    assert!(es.len() > 200 && es.len() <= MAX_MESSAGES);
    // Each literal ID is borrowed from embedded sources, not caller data.
    for source in ES_RESOURCES.into_iter().chain(EN_RESOURCES) {
        for line in source.lines().filter(|line| {
            [
                "schedule-",
                "downloads-",
                "forms-",
                "resources-",
                "configuration-",
                "links-",
                "queues-",
                "library-",
                "pc-",
            ]
            .iter()
            .any(|prefix| line.starts_with(prefix))
        }) {
            let (id, _) = line.split_once('=').unwrap();
            let id = id.trim();
            let names = &es[id];
            let args: Vec<_> = names
                .iter()
                .map(|name| {
                    let value = if matches!(name.as_str(), "count" | "position" | "total") {
                        Arg::Number(2)
                    } else {
                        Arg::Text("exact-value")
                    };
                    // IDs/names here are bounded static catalogue data; leak is
                    // test-only and bounded by the same embedded message limits.
                    let name: &'static str = Box::leak(name.clone().into_boxed_str());
                    (name, value)
                })
                .collect();
            for locale in [Locale::Es, Locale::En] {
                let value = localizer.render(locale, id, &args);
                assert_eq!(value.status, RenderStatus::Translated, "{id}");
                assert!(value.text.len() <= MAX_RENDERED_BYTES);
            }
        }
    }
}

#[test]
fn every_presentation_catalogue_namespace_id_is_in_the_catalogue() {
    let ids = signatures(include_str!("../locales/en/schedule.ftl"));
    for (index, source) in [
        include_str!("../../../apps/cli/src/schedule.rs"),
        include_str!("../../../apps/cli/src/schedule_tui.rs"),
        include_str!("../../../apps/desktop/src/automations.rs"),
        include_str!("../../../apps/desktop/src/automations_model.rs"),
        include_str!("lib.rs"),
    ]
    .into_iter()
    .enumerate()
    {
        for value in source.split('"').skip(1).step_by(2) {
            // GPUI's stable control IDs use the old schedule-* namespace.
            // Presentation IDs have explicit gui/cli/tui or shared namespaces.
            let presentation = index == 4
                || [
                    "schedule-gui-",
                    "schedule-cli-",
                    "schedule-tui-",
                    "schedule-day-",
                    "schedule-result-",
                ]
                .iter()
                .any(|prefix| value.starts_with(prefix))
                || matches!(
                    value,
                    "schedule-enabled"
                        | "schedule-disabled"
                        | "schedule-not-set"
                        | "schedule-yes"
                        | "schedule-no"
                );
            if presentation && value.starts_with("schedule-") && valid_id(value, 96) {
                assert!(ids.contains_key(value), "Missing catalogue ID {value}");
            }
        }
    }
}

#[test]
fn parse_duplicates_size_and_message_limits_reject_partial_catalogues() {
    assert!(matches!(
        Localizer::from_sources("bad = {", "ok = ok"),
        Err(CatalogError::Parse)
    ));
    assert!(matches!(
        Localizer::from_sources("same = a\nsame = b", "ok = ok"),
        Err(CatalogError::Duplicate)
    ));
    assert!(matches!(
        Localizer::from_sources(&"a".repeat(MAX_CATALOG_BYTES + 1), "ok = ok"),
        Err(CatalogError::Size)
    ));
    let too_many: String = (0..=MAX_MESSAGES)
        .map(|n| format!("id-{n} = value\n"))
        .collect();
    assert!(matches!(
        Localizer::from_sources(&too_many, "ok = ok"),
        Err(CatalogError::MessageLimit)
    ));
}

#[test]
fn missing_no_value_and_format_errors_use_only_a_separate_english_fallback() {
    let l = Localizer::from_sources(
        "absent = otro\nbad = { $wrong }\nattr =\n    .title = título",
        "wanted = English\nbad = English fallback\nattr = English value",
    )
    .unwrap();
    for key in ["wanted", "bad", "attr"] {
        let rendered = l.render(Locale::Es, key, &[]);
        assert_eq!(rendered.status, RenderStatus::FallbackEnglish);
        assert!(rendered.text.starts_with("English"));
    }
    assert_eq!(
        l.render(Locale::Es, "unknown", &[]),
        Rendered {
            text: "[unknown]".into(),
            status: RenderStatus::Missing
        }
    );
}

#[test]
fn plurals_are_real_selectors_and_large_integers_stay_exact_text() {
    let l = Localizer::from_sources(
        "count = { $count ->\n    [one] uno\n   *[other] varios\n}\nexact = { $value }",
        "count = { $count ->\n    [one] one\n   *[other] many\n}\nexact = { $value }",
    )
    .unwrap();
    for n in [0u16, 1, 2, 65535] {
        assert_eq!(
            l.render(Locale::Es, "count", &[("count", Arg::Number(n))])
                .text,
            if n == 1 { "uno" } else { "varios" }
        );
        assert_eq!(
            l.render(Locale::En, "count", &[("count", Arg::Number(n))])
                .text,
            if n == 1 { "one" } else { "many" }
        );
    }
    assert_eq!(
        l.render(
            Locale::En,
            "exact",
            &[("value", Arg::Text("18446744073709551615"))]
        )
        .text,
        "18446744073709551615"
    );
}

#[test]
fn argument_bounds_controls_unicode_and_diagnostics_do_not_expose_secrets() {
    let l =
        Localizer::from_sources("value = valor { $value }", "value = value { $value }").unwrap();
    let unicode = "é e\u{301} العربية 中文";
    assert_eq!(
        l.render(Locale::En, "value", &[("value", Arg::Text(unicode))])
            .text,
        format!("value \u{2068}{unicode}\u{2069}")
    );
    let hostile = l.render(
        Locale::En,
        "value",
        &[("value", Arg::Text("a\u{202e}b\u{2069}\n\x1b"))],
    );
    assert_eq!(hostile.text, "value \u{2068}ab��\u{2069}");
    let secret = "https://example.invalid/?token=synthetic-secret";
    assert!(!format!("{:?}", Arg::Text(secret)).contains("synthetic-secret"));
    let successful = l.render(Locale::En, "value", &[("value", Arg::Text(secret))]);
    assert!(successful.text.contains("synthetic-secret"));
    assert!(!format!("{successful:?}").contains("synthetic-secret"));
    let oversized = "秘".repeat(86);
    assert_eq!(
        l.render(Locale::En, "value", &[("value", Arg::Text(&oversized))])
            .status,
        RenderStatus::InvalidArguments
    );
    assert_eq!(
        l.render(
            Locale::En,
            "value",
            &[("value", Arg::Text("a")), ("value", Arg::Text(secret))]
        )
        .text,
        "[value]"
    );
    assert!(
        !l.render(Locale::En, secret, &[])
            .text
            .contains("synthetic-secret")
    );
}

#[test]
fn composed_messages_have_a_separate_bound_and_technical_data_remains_bounded() {
    let l =
        Localizer::from_sources("outer = aviso { $detail }", "outer = notice { $detail }").unwrap();
    let translated = "mensaje ya traducido ".repeat(24);
    let rendered = l.render(
        Locale::Es,
        "outer",
        &[("detail", Arg::Message(&translated))],
    );
    assert_eq!(rendered.status, RenderStatus::Translated);
    assert!(rendered.text.contains(&translated));
    assert_eq!(
        l.render(Locale::Es, "outer", &[("detail", Arg::Text(&translated))])
            .status,
        RenderStatus::InvalidArguments
    );
    let oversized = "a".repeat(MAX_RENDERED_BYTES + 1);
    assert_eq!(
        l.render(Locale::Es, "outer", &[("detail", Arg::Message(&oversized))])
            .status,
        RenderStatus::InvalidArguments
    );
    let raw = "秘".repeat(512);
    assert_eq!(technical_detail(&raw).len(), 255);
    assert!(raw.starts_with(technical_detail(&raw)));
    assert_eq!(technical_detail("short"), "short");
    assert!(!format!("{:?}", Arg::Message("synthetic-secret")).contains("synthetic-secret"));
}

#[test]
fn formatting_is_deterministic_across_threads_without_shared_arguments() {
    let l = Arc::new(Localizer::load_embedded().unwrap());
    let mut workers = Vec::new();
    for locale in [Locale::Es, Locale::En].into_iter().cycle().take(8) {
        let l = l.clone();
        workers.push(std::thread::spawn(move || {
            for _ in 0..64 {
                assert_eq!(
                    l.render(locale, "schedule-enabled", &[]).status,
                    RenderStatus::Translated
                );
            }
        }));
    }
    for worker in workers {
        worker.join().unwrap();
    }
}

#[test]
fn dates_use_declared_offset_checked_calendar_and_explicit_utc() {
    let at_ms = 1_793_482_740_000;
    assert!(timestamp(Locale::Es, at_ms).contains("octubre"));
    assert!(timestamp(Locale::En, at_ms).contains("October"));
    let mut edge = ScheduleTransition {
        at_ms,
        kind: liquid_protocol::schedule::ScheduleEdgeKind::Open,
        local: "not the source of calendar truth".into(),
        offset_seconds: -6 * 3600,
    };
    let rendered = transition_time(Locale::En, &edge);
    assert!(rendered.contains("15:39:00.000"));
    assert!(rendered.contains("UTC-06:00:00"));
    assert!(rendered.contains("2026-10-31T21:39:00.000Z"));
    assert!(!rendered.contains("not the source"));
    assert!(!rendered.contains('�'));
    edge.at_ms = liquid_protocol::schedule::MAX_SCHEDULE_TIMESTAMP_MS;
    edge.offset_seconds = 86400;
    assert!(transition_time(Locale::En, &edge).ends_with(" UTC"));
    assert_eq!(
        timestamp(Locale::Es, i64::MAX),
        text(Locale::Es, "schedule-date-unavailable")
    );
    assert!(
        timestamp(
            Locale::En,
            liquid_protocol::schedule::MIN_SCHEDULE_TIMESTAMP_MS
        )
        .contains("0001")
    );
}

#[test]
fn only_canonical_problem_code_selects_translation_and_json_stays_canonical() {
    let mut p = Problem::new("schedule_conflict", "Spanish diagnostic", "Spanish action");
    let before = serde_json::to_string(&p).unwrap();
    assert!(problem(Locale::Es, &p).contains("otro cliente"));
    assert!(problem(Locale::En, &p).contains("Another client"));
    assert_eq!(serde_json::to_string(&p).unwrap(), before);
    p.code = "other_problem".into();
    p.message = "schedule_conflict".into();
    assert!(problem(Locale::En, &p).contains("Technical error"));
}

#[test]
fn all_download_presentation_namespaces_used_by_the_clients_and_shared_helpers_exist() {
    let ids = embedded_signatures(Locale::En);
    for source in [
        include_str!("downloads.rs"),
        include_str!("selection.rs"),
        include_str!("../../../apps/cli/src/jobs.rs"),
        include_str!("../../../apps/cli/src/selection_tui.rs"),
        include_str!("../../../apps/desktop/src/selection.rs"),
        include_str!("../../../apps/cli/src/downloads.rs"),
        include_str!("../../../apps/cli/src/tui.rs"),
        include_str!("../../../apps/desktop/src/app.rs"),
        include_str!("../../../apps/desktop/src/navigation.rs"),
        include_str!("lib.rs"),
    ] {
        for value in source.split('"').skip(1).step_by(2) {
            // Stable GPUI control IDs (for example downloads-search) predate
            // the catalogue. Only the explicit presentation namespaces apply.
            let presentation = [
                "downloads-cli-",
                "downloads-tui-",
                "downloads-gui-",
                "downloads-section-",
                "downloads-selection-",
                "downloads-state-",
                "downloads-control-",
                "downloads-phase-",
                "downloads-mode-",
                "downloads-verification-",
                "downloads-reason-",
                "downloads-resume-",
                "downloads-error-",
            ]
            .iter()
            .any(|prefix| value.starts_with(prefix));
            // These two existing native control IDs share the state's prefix;
            // neither is passed to the localizer.
            let native_control =
                matches!(value, "downloads-state-picker" | "downloads-state-options");
            if presentation && !native_control && !value.ends_with('-') && valid_id(value, 96) {
                assert!(
                    ids.contains_key(value),
                    "Missing download presentation ID {value}"
                );
            }
        }
    }
}

#[test]
fn catalogue_resources_reject_cross_file_duplicates_and_enforce_resource_and_total_limits() {
    assert!(matches!(
        load(Locale::En, &["same = one", "same = two"]),
        Err(CatalogError::Duplicate)
    ));
    assert!(matches!(
        load(Locale::En, &["x = x"; MAX_CATALOG_RESOURCES + 1]),
        Err(CatalogError::Size)
    ));
    let resources = (0..MAX_MESSAGES)
        .collect::<Vec<_>>()
        .chunks(MAX_RESOURCE_MESSAGES)
        .map(|numbers| {
            numbers
                .iter()
                .map(|n| format!("key-{n} = value\n"))
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    let mut sources = resources.iter().map(String::as_str).collect::<Vec<_>>();
    assert!(load(Locale::En, &sources).is_ok());
    sources.push("over = value");
    assert!(matches!(
        load(Locale::En, &sources),
        Err(CatalogError::MessageLimit)
    ));
    let resource_over = resources[0].clone() + "first-over = value\n";
    assert!(matches!(
        load(Locale::En, &[&resource_over]),
        Err(CatalogError::MessageLimit)
    ));
}

#[test]
fn human_download_values_preserve_states_and_do_not_promote_a_fingerprint_to_external_verification()
{
    use liquid_protocol::{
        JobState, TransferMode, Verification,
        controls::{ControlKind, ControlPhase},
    };
    for state in [
        JobState::Held,
        JobState::Queued,
        JobState::Transferring,
        JobState::Pausing,
        JobState::Paused,
        JobState::Cancelling,
        JobState::Finalizing,
        JobState::Completed,
        JobState::Cancelled,
        JobState::Failed,
        JobState::Interrupted,
    ] {
        for locale in [Locale::Es, Locale::En] {
            assert!(!job_state(locale, &state).starts_with('['));
        }
    }
    assert_eq!(job_state(Locale::En, &JobState::Held), "Saved in queue");
    assert!(verification(Locale::En, &Verification::NotRequested).contains("No external"));
    assert!(verification(Locale::En, &Verification::Matched).contains("supplied"));
    assert_eq!(transfer_mode(Locale::Es, TransferMode::Auto), "Automático");
    assert_eq!(control_kind(Locale::En, ControlKind::Resume), "Resume");
    assert!(control_phase(Locale::En, ControlPhase::Reconciled).contains("unproven"));
    assert_eq!(
        segment_reason(Locale::En, "Exploring { candidate: 4 }"),
        text(Locale::En, "downloads-reason-exploring")
    );
    assert_eq!(
        segment_reason(Locale::En, "unknownReason"),
        text(Locale::En, "downloads-reason-unknown")
    );
    assert_eq!(
        segment_reason(Locale::En, "Exploring [abbreviated]"),
        text(Locale::En, "downloads-reason-abbreviated")
    );
}

#[test]
fn display_only_long_unicode_values_are_bounded_and_never_modify_the_original_or_diagnostics() {
    let original = "秘".repeat(4096);
    let shown = display_value(&original);
    assert!(shown.len() <= 1024 && shown.ends_with("..."));
    assert!(original.starts_with(shown.strip_suffix("...").unwrap()));
    assert_eq!(original.len(), 12288);
    assert_eq!(display_value("x\n\x1b\u{202e}y\u{2069}"), "x  y");
    let failure =
        liquid_protocol::controls::ControlFailure::transport("long raw failure ".repeat(128));
    let shown = control_failure(Locale::En, &failure);
    assert!(shown.contains("possibly abbreviated"));
    assert!(!shown.starts_with('['));
    assert_eq!(failure.code(), None);
}

#[test]
fn every_form_presentation_id_used_by_clients_and_shared_options_exists() {
    let ids = embedded_signatures(Locale::En);
    for source in [
        include_str!("forms.rs"),
        include_str!("../../../apps/cli/src/main.rs"),
        include_str!("../../../apps/cli/src/configuration.rs"),
        include_str!("../../../apps/cli/src/tui.rs"),
        include_str!("../../../apps/desktop/src/app.rs"),
        include_str!("../../../apps/desktop/src/options.rs"),
        include_str!("../../../apps/desktop/src/field_options.rs"),
    ] {
        for value in source.split('"').skip(1).step_by(2) {
            if ["forms-common-", "forms-cli-", "forms-tui-", "forms-gui-"]
                .iter()
                .any(|prefix| value.starts_with(prefix))
                && !value.ends_with('-')
                && valid_id(value, 96)
            {
                assert!(
                    ids.contains_key(value),
                    "Missing form presentation ID {value}"
                );
            }
        }
    }
}

#[test]
fn accepted_option_provenance_and_u64_caps_are_exact_in_both_locales_without_mutation() {
    use liquid_protocol::{
        Uuid,
        options::PolicyOrigins,
        queues::{OptionOrigin, Priority},
    };
    let id = Uuid::from_u128(0x12345678_1234_4567_89ab_123456789abc);
    let origins = PolicyOrigins {
        mode: OptionOrigin::Profile {
            id,
            revision: u64::MAX,
        },
        max_streams: OptionOrigin::Queue { id, revision: 7 },
        bytes_per_second: OptionOrigin::GlobalRevision { revision: 9 },
    };
    let original = serde_json::to_string(&origins).unwrap();
    for locale in [Locale::Es, Locale::En] {
        let shown = bandwidth_cap(locale, Some(u64::MAX));
        assert!(shown.contains("18446744073709551615"));
        assert!(shown.ends_with(" B/s"));
        assert!(!bandwidth_cap(locale, None).starts_with('['));
        for origin in [
            OptionOrigin::Explicit,
            OptionOrigin::Global,
            OptionOrigin::Mixed,
            OptionOrigin::Batch {
                id,
                revision: u64::MAX,
            },
            origins.mode,
            origins.max_streams,
            origins.bytes_per_second,
        ] {
            assert!(!option_origin(locale, origin).starts_with('['));
        }
        let lines = source_lines(locale, &origins);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains(&id.to_string()));
        assert!(lines[0].contains("18446744073709551615"));
        for p in [Priority::Low, Priority::Normal, Priority::High] {
            assert!(!priority(locale, p).starts_with('['));
        }
    }
    assert_eq!(serde_json::to_string(&origins).unwrap(), original);
    assert_eq!(bandwidth_cap(Locale::Es, None), "Sin límite");
    assert_eq!(bandwidth_cap(Locale::En, None), "Unlimited");
}

#[test]
fn resource_presentation_ids_and_variables_exist_in_every_resource_client() {
    let ids = embedded_signatures(Locale::En);
    for source in [
        include_str!("resources.rs"),
        include_str!("../../../apps/cli/src/main.rs"),
        include_str!("../../../apps/cli/src/tui.rs"),
        include_str!("../../../apps/cli/src/settings.rs"),
        include_str!("../../../apps/cli/src/settings_hub.rs"),
        include_str!("../../../apps/cli/src/storage_usage.rs"),
        include_str!("../../../apps/cli/src/storage_quotas_tui.rs"),
        include_str!("../../../apps/desktop/src/app.rs"),
        include_str!("../../../apps/desktop/src/resources.rs"),
    ] {
        for value in source.split('"').skip(1).step_by(2) {
            if [
                "resources-common-",
                "resources-home-",
                "resources-tui-",
                "resources-gui-",
            ]
            .iter()
            .any(|prefix| value.starts_with(prefix))
                && !value.ends_with('-')
                && valid_id(value, 96)
            {
                assert!(
                    ids.contains_key(value),
                    "Missing resource presentation ID {value}"
                );
            }
        }
    }
}

#[test]
fn resource_views_keep_exact_revisions_and_canonical_problems_without_inventing_accounting() {
    use liquid_protocol::{GlobalLimits, controls::ControlFailure, storage::StorageQuotas};
    let limits = GlobalLimits::default();
    let quotas = StorageQuotas::default();
    let problem = Problem::new("revision_conflict", "raw diagnostic", "raw action");
    let before = serde_json::to_string(&(limits.clone(), quotas.clone(), problem.clone())).unwrap();
    for locale in [Locale::Es, Locale::En] {
        let shown = limits_lines(locale, &limits, u64::MAX);
        assert_eq!(shown.len(), 7);
        assert!(shown[0].contains("18446744073709551615"));
        assert_eq!(quota_lines(locale, &quotas, u64::MAX).len(), 5);
        assert!(quota_lines(locale, &quotas, u64::MAX)[0].contains("18446744073709551615"));
        assert!(!resource_problem(locale, &problem).contains("raw diagnostic"));
        assert_eq!(
            resource_failure(
                locale,
                &ControlFailure::from_problem(problem.clone(), false)
            ),
            resource_problem(locale, &problem)
        );
        assert!(
            resource_failure(locale, &ControlFailure::transport("revision_conflict"))
                .contains("revision_conflict")
        );
    }
    assert!(resource_problem(Locale::En, &problem).contains("resources"));
    assert_eq!(
        serde_json::to_string(&(limits, quotas, problem)).unwrap(),
        before
    );
}

#[test]
fn every_configuration_presentation_id_in_clients_and_shared_helpers_exists() {
    let ids = embedded_signatures(Locale::En);
    for source in [
        include_str!("configuration.rs"),
        include_str!("../../../apps/cli/src/configuration.rs"),
        include_str!("../../../apps/cli/src/configuration_tui.rs"),
        include_str!("../../../apps/cli/src/job_options_tui.rs"),
        include_str!("../../../apps/desktop/src/configuration.rs"),
    ] {
        for value in source.split('"').skip(1).step_by(2) {
            if [
                "configuration-common-",
                "configuration-cli-",
                "configuration-tui-",
                "configuration-gui-",
            ]
            .iter()
            .any(|prefix| value.starts_with(prefix))
                && !value.ends_with('-')
                && valid_id(value, 96)
            {
                assert!(
                    ids.contains_key(value),
                    "Missing configuration presentation ID {value}"
                );
            }
        }
    }
}

#[test]
fn configuration_guidance_uses_exact_problem_codes_and_preserves_machine_intentions() {
    use liquid_protocol::{Command, controls::ControlFailure, options::TransferDefaults};
    let command = Command::SetTransferDefaults {
        defaults: TransferDefaults::default(),
        expected_revision: u64::MAX,
    };
    let problem = Problem::new(
        "configuration_conflict",
        "raw diagnostic with options_preview_required",
        "raw action",
    );
    let before = serde_json::to_string(&(&command, &problem)).unwrap();
    for locale in [Locale::Es, Locale::En] {
        assert_eq!(
            configuration_failure(
                locale,
                &ControlFailure::from_problem(problem.clone(), false)
            ),
            configuration_problem(locale, &problem)
        );
        assert!(!configuration_problem(locale, &problem).contains("options_preview_required"));
        let opaque =
            configuration_failure(locale, &ControlFailure::transport("configuration_conflict"));
        assert!(opaque.contains("configuration_conflict"));
        assert_ne!(opaque, configuration_problem(locale, &problem));
        for code in [
            "options_preview_required",
            "job_options_busy",
            "invalid_transfer_profile",
            "transfer_profile_not_found",
            "destination_already_started",
        ] {
            assert!(
                !configuration_problem(locale, &Problem::new(code, "raw", "raw")).starts_with('[')
            );
        }
    }
    assert!(configuration_problem(Locale::En, &problem).contains("Configuration changed"));
    assert!(before.contains("18446744073709551615"));
    assert_eq!(
        serde_json::to_string(&(&command, &problem)).unwrap(),
        before
    );
}

#[test]
fn every_links_presentation_id_in_clients_and_shared_helpers_exists() {
    let ids = embedded_signatures(Locale::En);
    for source in [
        include_str!("links.rs"),
        include_str!("packages.rs"),
        include_str!("../../../apps/cli/src/links_packages.rs"),
        include_str!("../../../apps/cli/src/packages_tui.rs"),
        include_str!("../../../apps/desktop/src/links_packages.rs"),
        include_str!("../../../apps/cli/src/links.rs"),
        include_str!("../../../apps/cli/src/batch.rs"),
        include_str!("../../../apps/cli/src/main.rs"),
        include_str!("../../../apps/desktop/src/links.rs"),
    ] {
        for value in source.split('"').skip(1).step_by(2) {
            if [
                "links-common-",
                "links-cli-",
                "links-tui-",
                "links-gui-",
                "links-package-",
            ]
            .iter()
            .any(|prefix| value.starts_with(prefix))
                && !value.ends_with('-')
                && valid_id(value, 96)
            {
                assert!(
                    ids.contains_key(value),
                    "Missing links presentation ID {value}"
                );
            }
        }
    }
}

#[test]
fn links_guidance_preserves_problem_identity_import_index_and_literal_evidence() {
    use liquid_protocol::{
        batch::{BatchEntryStatus, DuplicateEvidence, DuplicateKind, DuplicateTarget},
        batch_input::{BatchInputError, BatchInputErrorKind},
        controls::ControlFailure,
    };
    let problem = Problem::new(
        "revision_conflict",
        "opaque batch_empty_selection",
        "opaque action",
    );
    let evidence = DuplicateEvidence {
        kind: DuplicateKind::SameInputUrl,
        target: DuplicateTarget::Entry { entry_id: 128 },
    };
    let error = BatchInputError {
        kind: BatchInputErrorKind::InvalidUtf8,
        file_index: Some(8),
    };
    let before = serde_json::to_string(&(&problem, &evidence)).unwrap();
    for locale in [Locale::Es, Locale::En] {
        assert_eq!(
            batch_failure(
                locale,
                &ControlFailure::from_problem(problem.clone(), false)
            ),
            batch_problem(locale, &problem)
        );
        assert!(!batch_problem(locale, &problem).contains("batch_empty_selection"));
        let technical = batch_failure(locale, &ControlFailure::transport("revision_conflict"));
        assert!(technical.contains("revision_conflict"));
        assert_ne!(technical, batch_problem(locale, &problem));
        let shown = batch_input_error(locale, &error);
        assert!(shown.contains('8') && shown.contains("UTF-8"));
        assert_eq!(error.file_index, Some(8));
        assert_eq!(error.code(), "link_input_invalid_utf8");
        let duplicate = batch_duplicate(locale, &evidence);
        assert!(duplicate.contains("128") && duplicate.contains("URL"));
        assert!(!duplicate.contains("SHA"));
        for status in [
            BatchEntryStatus::Accepted,
            BatchEntryStatus::Started,
            BatchEntryStatus::AlreadyAccepted,
            BatchEntryStatus::Rejected,
        ] {
            assert!(!batch_entry_status(locale, status).starts_with('['));
        }
        for kind in [
            BatchInputErrorKind::InvalidSelection,
            BatchInputErrorKind::PathTooLong,
            BatchInputErrorKind::NotRegularFile,
            BatchInputErrorKind::TooLarge,
            BatchInputErrorKind::InvalidUtf8,
            BatchInputErrorKind::UnsupportedControls,
            BatchInputErrorKind::TooManyEntries,
            BatchInputErrorKind::EmptyInput,
            BatchInputErrorKind::ReadFailed,
            BatchInputErrorKind::Cancelled,
            BatchInputErrorKind::Busy,
        ] {
            let input = BatchInputError::new(kind);
            assert!(!batch_input_error(locale, &input).starts_with('['));
        }
    }
    assert!(batch_duplicate(Locale::En, &evidence).contains("literal"));
    let mut diagnostic = Problem::new("future_problem", &"m".repeat(512), &"a".repeat(512));
    diagnostic.abbreviated = true;
    let diagnostic_json = serde_json::to_string(&diagnostic).unwrap();
    for locale in [Locale::Es, Locale::En] {
        let shown = batch_problem_detail(locale, &diagnostic);
        assert!(shown.contains(&diagnostic.message));
        assert!(shown.contains(&diagnostic.action));
        assert!(shown.contains("future_problem"));
        assert!(!shown.contains("[links-"));
    }
    assert!(batch_problem_detail(Locale::En, &diagnostic).contains("abbreviated"));
    assert_eq!(serde_json::to_string(&diagnostic).unwrap(), diagnostic_json);
    assert_eq!(
        serde_json::to_string(&(&problem, &evidence)).unwrap(),
        before
    );
}

#[test]
fn every_queue_presentation_id_in_clients_and_shared_helpers_exists() {
    let ids = embedded_signatures(Locale::En);
    for source in [
        include_str!("queues.rs"),
        include_str!("../../../apps/cli/src/queues.rs"),
        include_str!("../../../apps/cli/src/queue_tui.rs"),
        include_str!("../../../apps/cli/src/main.rs"),
        include_str!("../../../apps/desktop/src/queues.rs"),
    ] {
        for value in source.split('"').skip(1).step_by(2) {
            if [
                "queues-common-",
                "queues-cli-",
                "queues-tui-",
                "queues-gui-",
            ]
            .iter()
            .any(|prefix| value.starts_with(prefix))
                && !value.ends_with('-')
                && valid_id(value, 96)
            {
                assert!(
                    ids.contains_key(value),
                    "Missing queue presentation ID {value}"
                );
            }
        }
    }
}

#[test]
fn queue_presentation_preserves_exact_intent_revisions_and_public_recovery_without_resolving() {
    use liquid_protocol::{controls::ControlFailure, options::Override, queues::Queue};
    let mut queue = Queue::general();
    queue.revision = u64::MAX;
    queue.config.name = "café-文件".into();
    queue.config.aggregate_bytes_per_second = Some(1099511627776);
    queue.config.overrides.policy.bytes_per_second = Override::Set(None);
    queue.config.overrides.directory = Override::Set(None);
    let before = serde_json::to_string(&queue).unwrap();
    let mut failure = Problem::new("queue_in_use", &"m".repeat(512), &"a".repeat(512));
    failure.abbreviated = true;
    let original = serde_json::to_string(&failure).unwrap();
    for locale in [Locale::Es, Locale::En] {
        let shown = queue_config_lines(locale, &queue).join("\n");
        assert!(shown.contains("18446744073709551615") && shown.contains("café-文件"));
        assert!(!shown.contains("[queues-") && !shown.contains('\u{fffd}'));
        assert_eq!(
            queue_failure(
                locale,
                &ControlFailure::from_problem(failure.clone(), false)
            ),
            queue_problem(locale, &failure)
        );
        let detail = queue_problem_detail(locale, &failure);
        assert!(detail.contains(&failure.message) && detail.contains(&failure.action));
        assert!(!detail.contains('\u{fffd}'));
        let opaque = queue_failure(locale, &ControlFailure::transport("queue_protected"));
        assert!(opaque.contains("queue_protected"));
        assert_ne!(
            opaque,
            queue_problem(locale, &Problem::new("queue_protected", "raw", "raw"))
        );
    }
    let shown = queue_config_lines(Locale::En, &queue).join("\n");
    assert!(
        shown.contains("No directory")
            && shown.contains("Unlimited")
            && shown.contains("Inherited")
    );
    assert!(
        shown.contains("per job")
            && shown.contains("Shared queue rate:")
            && shown.contains("1099511627776 B/s")
    );
    assert_eq!(serde_json::to_string(&queue).unwrap(), before);
    assert_eq!(serde_json::to_string(&failure).unwrap(), original);
}

#[test]
fn queue_rate_editor_accepts_exact_dto_bounds_and_refresh_only_replaces_untouched_text() {
    for cap in [None, Some(1), Some(1099511627776)] {
        assert_eq!(parse_queue_rate_input(&queue_rate_input(cap)), Ok(cap));
    }
    for raw in [
        "",
        "1,5",
        "1.5",
        "-1",
        "1099511627777",
        "18446744073709551616",
        "inherit",
        "١٠",
    ] {
        assert!(parse_queue_rate_input(raw).is_err(), "{raw}");
    }
    assert_eq!(
        refreshed_queue_rate_input("512", Some(512), Some(1024)).as_deref(),
        Some("1024")
    );
    assert_eq!(refreshed_queue_rate_input("0", Some(512), Some(1024)), None);
    assert_eq!(refreshed_queue_rate_input("bad", Some(512), None), None);
}

#[test]
fn every_library_presentation_id_in_clients_and_shared_helpers_exists() {
    let ids = embedded_signatures(Locale::En);
    for source in [
        include_str!("library.rs"),
        include_str!("../../../apps/cli/src/library.rs"),
        include_str!("../../../apps/cli/src/library_tui.rs"),
        include_str!("../../../apps/desktop/src/library.rs"),
    ] {
        for value in source.split('"').skip(1).step_by(2) {
            if [
                "library-common-",
                "library-cli-",
                "library-tui-",
                "library-gui-",
            ]
            .iter()
            .any(|p| value.starts_with(p))
                && !value.ends_with('-')
                && valid_id(value, 96)
            {
                assert!(
                    ids.contains_key(value),
                    "Missing Library presentation ID {value}"
                );
            }
        }
    }
}
#[test]
fn library_presentation_preserves_receipt_and_probe_identity_and_distinguishes_missing_dates() {
    use liquid_protocol::{
        Uuid,
        controls::ControlFailure,
        library::{
            FileAction, FileActionMode, FileActionResult, FileActionStatus, LibraryFilter,
            RetiredRecord,
        },
    };
    let receipt = RetiredRecord {
        id: Uuid::new_v4(),
        previous_revision: 9_007_199_254_740_993,
        revision: 9_007_199_254_740_994,
        sequence: u64::MAX,
    };
    let result = FileActionResult {
        request_id: Uuid::new_v4(),
        id: receipt.id,
        revision: u64::MAX,
        action: FileAction::RevealFile,
        mode: FileActionMode::Probe,
        status: FileActionStatus::Validated,
        identity_checked: true,
        content_verified: false,
    };
    let mut diagnostic = Problem::new("artifact_changed", &"m".repeat(512), &"a".repeat(512));
    diagnostic.abbreviated = true;
    let before = serde_json::to_string(&(&receipt, &result, &diagnostic)).unwrap();
    let mut languages = Vec::new();
    for locale in [Locale::Es, Locale::En] {
        let rows = retired_record_lines(locale, &receipt).join("\n");
        assert!(
            rows.contains("9007199254740993")
                && rows.contains("9007199254740994")
                && rows.contains("18446744073709551615")
        );
        let probe = file_action_result_lines(locale, &result).join("\n");
        assert!(probe.contains(&result.id.to_string()) && probe.contains("18446744073709551615"));
        let full = library_problem_detail(locale, &diagnostic);
        assert!(
            full.contains(&"m".repeat(512))
                && full.contains(&"a".repeat(512))
                && full.contains("artifact_changed")
        );
        let missing = library_recorded_at(locale, None);
        let epoch = library_recorded_at(locale, Some(0));
        let invalid = library_recorded_at(locale, Some(u64::MAX));
        assert_ne!(missing, invalid);
        assert_ne!(epoch, missing);
        assert!(epoch.contains("1970") && epoch.contains("UTC"));
        let leap = library_recorded_at(locale, Some(1_709_164_800_000));
        assert!(leap.contains("2024"));
        assert_ne!(
            library_filter(locale, LibraryFilter::Completed),
            library_filter(locale, LibraryFilter::History)
        );
        let unknown = Problem::new(
            "future_library_code",
            "library_cursor_stale is opaque message text",
            "Keep the exact receipt",
        );
        assert_ne!(
            library_problem(locale, &unknown),
            library_problem(
                locale,
                &Problem::new("library_cursor_stale", "opaque", "opaque")
            )
        );
        let technical = library_failure(
            locale,
            &ControlFailure::transport("library_cursor_stale is opaque transport text"),
        );
        assert!(technical.contains("opaque transport text"));
        for value in [
            &rows, &probe, &full, &missing, &epoch, &invalid, &leap, &technical,
        ] {
            assert!(!value.contains("[library-") && !value.contains('\u{fffd}'));
        }
        languages.push((missing, probe));
    }
    assert_ne!(languages[0], languages[1]);
    assert_eq!(
        serde_json::to_string(&(&receipt, &result, &diagnostic)).unwrap(),
        before
    );
}

#[test]
fn every_supported_locale_directly_formats_the_entire_canonical_catalog() {
    let localizer = Localizer::load_embedded().unwrap();
    let canonical = embedded_signatures(Locale::En);
    let mut cases = Vec::with_capacity(canonical.len());
    for (key, names) in &canonical {
        // The fixture owns at most MAX_MESSAGES static IDs from the embedded catalogs.
        let name: &'static str = key.clone().leak();
        let args: Vec<_> = names
            .iter()
            .map(|arg| {
                let arg: &'static str = arg.clone().leak();
                (arg, Arg::Number(3))
            })
            .collect();
        cases.push((name, args));
    }
    for locale in Locale::ALL {
        let direct = embedded_signatures(locale);
        assert_eq!(canonical.len(), direct.len(), "{}", locale.tag());
        for (key, signature) in &canonical {
            assert_eq!(Some(signature), direct.get(key), "{}: {key}", locale.tag());
        }
        for (key, args) in &cases {
            let rendered = localizer.render(locale, key, args);
            assert_eq!(
                rendered.status,
                RenderStatus::Translated,
                "{}: {key}",
                locale.tag()
            );
            assert!(!rendered.text.trim().is_empty());
        }
    }
}

#[test]
fn locale_selection_uses_bcp47_tags_and_keeps_dates_and_user_data_distinct() {
    use clap::ValueEnum;
    assert_eq!(Locale::value_variants(), &Locale::ALL);
    for locale in Locale::ALL {
        assert_eq!(
            <Locale as ValueEnum>::from_str(locale.tag(), false).unwrap(),
            locale
        );
        assert_eq!(locale.is_rtl(), locale == Locale::Ar);
        // IME committed text includes combining marks and a supplementary-plane ideograph.
        let path = "/tmp/日本-한글-العربية-e\u{301}-𠮷.bin";
        let row = format(
            locale,
            "downloads-cli-field",
            &[("label", Arg::Text("SHA-256")), ("value", Arg::Text(path))],
        );
        assert!(row.contains(&format!("\u{2068}{path}\u{2069}")));
        let date = timestamp(locale, 0);
        assert!(date.contains("1970") && date.contains("UTC"), "{date}");
    }
    assert!(timestamp(Locale::Fr, 0).contains("janvier"));
    assert!(timestamp(Locale::Ja, 0).contains("1月"));
    assert!(timestamp(Locale::Ar, 0).contains("يناير"));
    assert!(compact_bytes(Locale::Ar, 1536).contains("1٫5"));
    for (count, word) in [
        (0, "أي تنزيل"),
        (1, "واحد"),
        (2, "تنزيلان"),
        (3, "تنزيلات"),
        (11, "تنزيلًا"),
        (100, "تنزيل محدد"),
    ] {
        let value = format(
            Locale::Ar,
            "downloads-selection-scope",
            &[("count", Arg::Number(count))],
        );
        assert!(value.contains(word), "{count}: {value}");
    }
}
