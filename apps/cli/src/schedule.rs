//! Schedule CLI and shared client presentation; civil-time decisions stay in the daemon.
use crate::{Language, emit_json, print_result, safe_text};
use clap::{Args, Subcommand};
use liquid_protocol::{
    Command, FoldPolicy, GapPolicy, MisfirePolicy, Problem, Reply, ScheduleChange,
    ScheduleEdgeKind, SchedulePreview, ScheduleResult, ScheduleState, Uuid, WeeklySchedule,
    client::Client, format_schedule_hhmm, parse_schedule_hhmm,
};

#[derive(Clone, Debug, Args)]
pub(crate) struct SpecArgs {
    #[arg(long, value_parser = parse_days, help = tr(Language::Es, "schedule-cli-help-days"))]
    days: u8,
    #[arg(long, value_parser = parse_clock, help = tr(Language::Es, "schedule-cli-help-start"))]
    start: u16,
    #[arg(long, value_parser = parse_clock, help = tr(Language::Es, "schedule-cli-help-end"))]
    end: u16,
    #[arg(
        long,
        help = tr(Language::Es, "schedule-cli-help-zone")
    )]
    zone: String,
}
impl SpecArgs {
    fn spec(self) -> WeeklySchedule {
        WeeklySchedule {
            days: self.days,
            start_minute: self.start,
            end_minute: self.end,
            zone: self.zone,
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        }
    }
}

#[derive(Clone, Debug, Args)]
pub(crate) struct MutationArgs {
    #[arg(
        long,
        requires = "revision",
        help = tr(Language::Es, "schedule-cli-help-request")
    )]
    request_id: Option<Uuid>,
    #[arg(
        long,
        help = tr(Language::Es, "schedule-cli-help-revision")
    )]
    revision: Option<u64>,
}

#[derive(Subcommand)]
pub(crate) enum Action {
    /// Consultar configuración, intervención manual y último resultado; no ejecuta efectos.
    #[command(about = tr(Language::Es, "schedule-cli-help-get"))]
    Get,
    /// Prever hasta cuatro transiciones; no guarda ni activa. Gap=SkipWindow, fold=Earlier, misfire=ReconcileLatest.
    #[command(about = tr(Language::Es, "schedule-cli-help-preview"))]
    Preview {
        #[command(flatten)]
        spec: SpecArgs,
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=4), default_value_t = 4)]
        limit: u8,
    },
    /// Guardar siempre desactivado. Desactiva un horario previo y conserva la pausa del perfil.
    #[command(about = tr(Language::Es, "schedule-cli-help-save"))]
    Save {
        #[command(flatten)]
        spec: SpecArgs,
        #[command(flatten)]
        mutation: MutationArgs,
    },
    /// Activar la franja actual con preview remoto y CAS del perfil; no inicia Held ni reintenta fallidos.
    #[command(about = tr(Language::Es, "schedule-cli-help-enable"))]
    Enable {
        #[arg(long, requires_all = ["revision", "profile_revision", "preview_stamp"], help = tr(Language::Es, "schedule-cli-help-request"))]
        request_id: Option<Uuid>,
        #[arg(long)]
        revision: Option<u64>,
        #[arg(long, requires = "preview_stamp")]
        profile_revision: Option<u64>,
        #[arg(long, requires = "profile_revision", value_parser = parse_stamp, help = tr(Language::Es, "schedule-cli-help-preview-stamp"))]
        preview_stamp: Option<String>,
    },
    /// Desactivar futuros efectos; nunca continúa una pausa del perfil.
    #[command(about = tr(Language::Es, "schedule-cli-help-disable"))]
    Disable {
        #[command(flatten)]
        mutation: MutationArgs,
    },
    /// Retirar la configuración; conserva trabajos, archivos y pausa actual.
    #[command(about = tr(Language::Es, "schedule-cli-help-remove"))]
    Remove {
        #[command(flatten)]
        mutation: MutationArgs,
    },
}

pub(crate) fn locale(language: Language) -> liquid_i18n::Locale {
    language
}
pub(crate) fn tr(language: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(language), key)
}
pub(crate) fn fmt(
    language: Language,
    key: &'static str,
    args: &[(&'static str, liquid_i18n::Arg<'_>)],
) -> String {
    liquid_i18n::format(locale(language), key, args)
}
pub(crate) fn failure_text(
    language: Language,
    failure: &liquid_protocol::controls::ControlFailure,
) -> String {
    match &failure.problem {
        Some(problem) => liquid_i18n::problem(locale(language), problem),
        None => fmt(
            language,
            "schedule-tui-technical-error",
            &[(
                "detail",
                liquid_i18n::Arg::Text(technical_detail(&failure.message)),
            )],
        ),
    }
}
fn technical_detail(value: &str) -> &str {
    if value.len() <= liquid_i18n::MAX_ARGUMENT_BYTES {
        return value;
    }
    let mut end = liquid_i18n::MAX_ARGUMENT_BYTES;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}
pub(crate) fn parse_days(value: &str) -> Result<u8, String> {
    parse_days_for(value, Language::Es)
}
fn parse_days_for(value: &str, language: Language) -> Result<u8, String> {
    let mut mask = 0_u8;
    for token in value.split(',') {
        let day = match token {
            "mon" => 0,
            "tue" => 1,
            "wed" => 2,
            "thu" => 3,
            "fri" => 4,
            "sat" => 5,
            "sun" => 6,
            _ => return Err(tr(language, "schedule-cli-error-days")),
        };
        let bit = 1_u8 << day;
        if mask & bit != 0 {
            return Err(tr(language, "schedule-cli-error-repeat-day"));
        }
        mask |= bit;
    }
    if mask == 0 {
        return Err(tr(language, "schedule-cli-error-empty-days"));
    }
    Ok(mask)
}
fn parse_clock(value: &str) -> Result<u16, String> {
    parse_clock_for(value, Language::Es)
}
fn parse_clock_for(value: &str, language: Language) -> Result<u16, String> {
    parse_schedule_hhmm(value).map_err(|problem| liquid_i18n::problem(locale(language), &problem))
}
fn parse_stamp(value: &str) -> Result<String, String> {
    parse_stamp_for(value, Language::Es)
}
fn parse_stamp_for(value: &str, language: Language) -> Result<String, String> {
    if value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        Ok(value.into())
    } else {
        Err(tr(language, "schedule-cli-error-stamp"))
    }
}
/// Root applies this to the derived whole CLI before parsing, after choosing
/// --lang. Only schedule's presentation and validators are replaced.
pub(crate) fn localize_help(command: clap::Command, language: Language) -> clap::Command {
    fn spec(command: clap::Command, language: Language) -> clap::Command {
        command
            .mut_arg("days", |arg| {
                arg.help(tr(language, "schedule-cli-help-days"))
                    .value_parser(move |value: &str| parse_days_for(value, language))
            })
            .mut_arg("start", |arg| {
                arg.help(tr(language, "schedule-cli-help-start"))
                    .value_parser(move |value: &str| parse_clock_for(value, language))
            })
            .mut_arg("end", |arg| {
                arg.help(tr(language, "schedule-cli-help-end"))
                    .value_parser(move |value: &str| parse_clock_for(value, language))
            })
            .mut_arg("zone", |arg| {
                arg.help(tr(language, "schedule-cli-help-zone"))
            })
    }
    fn mutation(command: clap::Command, language: Language) -> clap::Command {
        command
            .mut_arg("request_id", |arg| {
                arg.help(tr(language, "schedule-cli-help-request"))
            })
            .mut_arg("revision", |arg| {
                arg.help(tr(language, "schedule-cli-help-revision"))
            })
    }
    command
        .mut_arg("json", |arg| {
            arg.help(tr(language, "schedule-cli-help-json"))
        })
        .mut_arg("no_color", |arg| {
            arg.help(tr(language, "schedule-cli-help-no-color"))
        })
        .mut_arg("lang", |arg| {
            arg.help(tr(language, "schedule-cli-help-lang"))
        })
        .mut_arg("profile", |arg| {
            arg.help(tr(language, "schedule-cli-help-profile"))
        })
        .mut_subcommand("schedule", |command| {
            command
                .about(tr(language, "schedule-cli-help-about"))
                .after_help(tr(language, "schedule-cli-help-policies"))
                .mut_subcommand("get", |command| {
                    command.about(tr(language, "schedule-cli-help-get"))
                })
                .mut_subcommand("preview", |command| {
                    spec(
                        command.about(tr(language, "schedule-cli-help-preview")),
                        language,
                    )
                    .mut_arg("limit", |arg| {
                        arg.help(tr(language, "schedule-cli-help-limit"))
                    })
                })
                .mut_subcommand("save", |command| {
                    mutation(
                        spec(
                            command.about(tr(language, "schedule-cli-help-save")),
                            language,
                        ),
                        language,
                    )
                })
                .mut_subcommand("enable", |command| {
                    mutation(
                        command.about(tr(language, "schedule-cli-help-enable")),
                        language,
                    )
                    .mut_arg("profile_revision", |arg| {
                        arg.help(tr(language, "schedule-cli-help-profile-revision"))
                    })
                    .mut_arg("preview_stamp", |arg| {
                        arg.help(tr(language, "schedule-cli-help-preview-stamp"))
                            .value_parser(move |value: &str| parse_stamp_for(value, language))
                    })
                })
                .mut_subcommand("disable", |command| {
                    mutation(
                        command.about(tr(language, "schedule-cli-help-disable")),
                        language,
                    )
                })
                .mut_subcommand("remove", |command| {
                    mutation(
                        command.about(tr(language, "schedule-cli-help-remove")),
                        language,
                    )
                })
        })
}
pub(crate) fn days_text(mask: u8, language: Language) -> String {
    [
        "schedule-day-mon",
        "schedule-day-tue",
        "schedule-day-wed",
        "schedule-day-thu",
        "schedule-day-fri",
        "schedule-day-sat",
        "schedule-day-sun",
    ]
    .into_iter()
    .enumerate()
    .filter(|(day, _)| mask & (1 << day) != 0)
    .map(|(_, key)| tr(language, key))
    .collect::<Vec<_>>()
    .join(",")
}
pub(crate) fn timestamp(value: i64, language: Language) -> String {
    liquid_i18n::timestamp(locale(language), value)
}
pub(crate) fn result_text(result: ScheduleResult, language: Language) -> String {
    tr(
        language,
        match result {
            ScheduleResult::Idle => "schedule-result-idle",
            ScheduleResult::Saved => "schedule-result-saved",
            ScheduleResult::Disabled => "schedule-result-disabled",
            ScheduleResult::Removed => "schedule-result-removed",
            ScheduleResult::Paused => "schedule-result-paused",
            ScheduleResult::Continued => "schedule-result-continued",
            ScheduleResult::SkippedManual => "schedule-result-skipped-manual",
            ScheduleResult::WaitingBarrier => "schedule-result-waiting-barrier",
            ScheduleResult::DeferredQuota => "schedule-result-deferred-quota",
            ScheduleResult::ManualOverride => "schedule-result-manual-override",
            ScheduleResult::ClockBehind => "schedule-result-clock-behind",
            ScheduleResult::NeedsReview => "schedule-result-needs-review",
        },
    )
}
pub(crate) fn state_lines(state: &ScheduleState, language: Language) -> Vec<String> {
    use liquid_i18n::Arg;
    let revision = state.revision.to_string();
    let enabled = tr(
        language,
        if state.enabled {
            "schedule-enabled"
        } else {
            "schedule-disabled"
        },
    );
    let mut lines = vec![fmt(
        language,
        "schedule-cli-state-header",
        &[
            ("revision", Arg::Text(&revision)),
            ("enabled", Arg::Message(&enabled)),
        ],
    )];
    if let Some(spec) = &state.spec {
        let days = days_text(spec.days, language);
        let start = format_schedule_hhmm(spec.start_minute);
        let end = format_schedule_hhmm(spec.end_minute);
        let zone = safe_text(&spec.zone);
        lines.push(fmt(
            language,
            "schedule-cli-spec",
            &[
                ("days", Arg::Message(&days)),
                ("start", Arg::Text(&start)),
                ("end", Arg::Text(&end)),
                ("zone", Arg::Text(&zone)),
            ],
        ));
        if spec.end_minute < spec.start_minute {
            lines.push(tr(language, "schedule-cli-overnight"));
        }
    } else {
        lines.push(tr(language, "schedule-cli-empty"));
    }
    let result = result_text(state.last_result, language);
    lines.push(fmt(
        language,
        "schedule-cli-state-result",
        &[("result", Arg::Message(&result))],
    ));
    if admission_blocked(state) {
        lines.insert(0, tr(language, "schedule-cli-admission-blocked"));
    }
    if let Some(until) = state.override_until_ms {
        let time = timestamp(until, language);
        lines.push(fmt(
            language,
            "schedule-cli-state-override",
            &[("time", Arg::Message(&time))],
        ));
    }
    if let Some(edge) = &state.watermark {
        let time = liquid_i18n::transition_time(locale(language), edge);
        lines.push(fmt(
            language,
            "schedule-cli-state-transition",
            &[("time", Arg::Message(&time))],
        ));
    }
    if !state.tzdb_version.is_empty() {
        lines.push(fmt(
            language,
            "schedule-cli-tzdb",
            &[
                ("version", Arg::Text(&state.tzdb_version)),
                ("hash", Arg::Text(&state.tzdb_sha256)),
            ],
        ));
    }
    if let Some(request) = &state.last_request {
        let id = request.request_id.to_string();
        lines.push(fmt(
            language,
            "schedule-cli-state-receipt",
            &[
                ("request", Arg::Text(&id)),
                ("digest", Arg::Text(&request.intent_digest)),
            ],
        ));
    }
    lines
}
pub(crate) fn preview_lines(preview: &SchedulePreview, language: Language) -> Vec<String> {
    use liquid_i18n::Arg;
    let computed = timestamp(preview.computed_at_ms, language);
    let mut lines = vec![
        tr(language, "schedule-cli-preview-readonly"),
        tr(
            language,
            if preview.current.allowed {
                "schedule-cli-preview-current-open"
            } else {
                "schedule-cli-preview-current-close"
            },
        ),
        fmt(
            language,
            "schedule-cli-preview-computed",
            &[
                ("time", Arg::Message(&computed)),
                ("version", Arg::Text(&preview.tzdb_version)),
            ],
        ),
    ];
    for edge in &preview.next {
        let time = liquid_i18n::transition_time(locale(language), edge);
        lines.push(fmt(
            language,
            match edge.kind {
                ScheduleEdgeKind::Open => "schedule-cli-preview-open",
                ScheduleEdgeKind::Close => "schedule-cli-preview-close",
            },
            &[("time", Arg::Message(&time))],
        ));
    }
    lines.push(fmt(
        language,
        "schedule-cli-preview-omitted",
        &[("count", Arg::Number(preview.omitted_windows))],
    ));
    lines.push(tr(language, "schedule-cli-preview-policies"));
    lines.push(fmt(
        language,
        "schedule-cli-preview-stamp",
        &[("stamp", Arg::Text(&preview.stamp))],
    ));
    lines
}
pub(crate) fn intervention(state: &ScheduleState) -> bool {
    matches!(
        state.last_result,
        ScheduleResult::DeferredQuota | ScheduleResult::NeedsReview
    )
}
pub(crate) fn admission_blocked(state: &ScheduleState) -> bool {
    state.enabled && state.last_result == ScheduleResult::NeedsReview
}
fn input(problem: Problem, json: bool, language: Language) -> u8 {
    present(Ok(Reply::Error(problem)), json, language);
    2
}
fn present(result: Result<Reply, String>, json: bool, language: Language) -> u8 {
    if json {
        return print_result(result, json, language);
    }
    match result {
        Ok(Reply::Error(problem)) => {
            eprintln!("{}", liquid_i18n::problem(locale(language), &problem));
            1
        }
        Err(detail) => {
            eprintln!(
                "{}",
                fmt(
                    language,
                    "schedule-cli-transport-error",
                    &[("detail", liquid_i18n::Arg::Text(technical_detail(&detail)))]
                )
            );
            4
        }
        other => print_result(other, false, language),
    }
}
async fn read(client: &Client) -> Result<ScheduleState, Result<Reply, String>> {
    match client.call(Command::GetSchedule).await {
        Ok(Reply::Schedule(state)) => state
            .validate_structural()
            .map(|()| state)
            .map_err(|problem| Ok(Reply::Error(problem))),
        result @ (Err(_) | Ok(Reply::Error(_))) => Err(result),
        _ => Err(Err("Unexpected schedule response".into())),
    }
}
async fn forecast(
    client: &Client,
    spec: WeeklySchedule,
    limit: u8,
) -> Result<SchedulePreview, Result<Reply, String>> {
    let request_id = Uuid::new_v4();
    match client
        .call(Command::PreviewSchedule {
            request_id,
            spec: spec.clone(),
            limit,
        })
        .await
    {
        Ok(Reply::SchedulePreview(preview)) if preview.matches(request_id, &spec, limit) => {
            Ok(preview)
        }
        result @ (Err(_) | Ok(Reply::Error(_))) => Err(result),
        _ => Err(Err(
            "Unconfirmed schedule preview. No effect was requested.".into(),
        )),
    }
}
async fn revision(client: &Client, expected: Option<u64>) -> Result<u64, Result<Reply, String>> {
    if let Some(expected) = expected {
        return Ok(expected);
    }
    read(client).await.map(|state| state.revision)
}
async fn update(
    client: &Client,
    request_id: Option<Uuid>,
    expected_revision: u64,
    change: ScheduleChange,
    json: bool,
    language: Language,
) -> u8 {
    if let Err(problem) = change.validate_structural() {
        return input(problem, json, language);
    }
    let request_id = request_id.unwrap_or_else(Uuid::new_v4);
    let command = Command::UpdateSchedule {
        request_id,
        expected_revision,
        change: change.clone(),
    };
    match client.call(command.clone()).await {
        Ok(Reply::Schedule(state)) if state.acknowledges(&command) => {
            present(Ok(Reply::Schedule(state)), json, language)
        }
        Ok(Reply::Error(problem)) if problem.code != "schedule_indeterminate" => {
            present(Ok(Reply::Error(problem)), json, language)
        }
        result => {
            let (detail, problem) = match result {
                Err(error) => (error, None),
                Ok(Reply::Error(problem)) => (problem.to_string(), Some(problem)),
                _ => ("Unexpected schedule receipt".into(), None),
            };
            if json {
                let _ = emit_json(
                    &serde_json::json!({"schema_version":liquid_protocol::PROTOCOL_VERSION,
                    "error":{"code":"schedule_outcome_unknown","message":detail,"request_id":request_id,
                    "expected_revision":expected_revision,"change":change,"intent_digest":change.digest(expected_revision)}}),
                );
            } else {
                let human = problem.as_ref().map_or_else(
                    || {
                        fmt(
                            language,
                            "schedule-cli-transport-error",
                            &[("detail", liquid_i18n::Arg::Text(technical_detail(&detail)))],
                        )
                    },
                    |problem| liquid_i18n::problem(locale(language), problem),
                );
                eprintln!(
                    "{}",
                    fmt(
                        language,
                        "schedule-cli-unknown-detail",
                        &[("detail", liquid_i18n::Arg::Message(&human))]
                    )
                );
                eprintln!(
                    "{}",
                    fmt(
                        language,
                        "schedule-cli-unknown-intent",
                        &[
                            ("request", liquid_i18n::Arg::Text(&request_id.to_string())),
                            (
                                "revision",
                                liquid_i18n::Arg::Text(&expected_revision.to_string())
                            ),
                            (
                                "digest",
                                liquid_i18n::Arg::Text(&change.digest(expected_revision))
                            )
                        ]
                    )
                );
                eprintln!("{}", tr(language, "schedule-cli-unknown-guidance"));
                if let ScheduleChange::Enable {
                    expected_profile_revision,
                    preview_stamp,
                } = &change
                {
                    eprintln!(
                        "{}",
                        fmt(
                            language,
                            "schedule-cli-unknown-replay",
                            &[
                                (
                                    "revision",
                                    liquid_i18n::Arg::Text(&expected_profile_revision.to_string())
                                ),
                                ("stamp", liquid_i18n::Arg::Text(preview_stamp))
                            ]
                        )
                    );
                }
            }
            4
        }
    }
}
pub(crate) async fn execute(client: &Client, action: Action, json: bool, language: Language) -> u8 {
    match action {
        Action::Get => match read(client).await {
            Ok(state) => present(Ok(Reply::Schedule(state)), json, language),
            Err(result) => present(result, json, language),
        },
        Action::Preview { spec, limit } => {
            let spec = spec.spec();
            if let Err(problem) = spec.validate_structural() {
                return input(problem, json, language);
            }
            match forecast(client, spec, limit).await {
                Ok(value) => present(Ok(Reply::SchedulePreview(value)), json, language),
                Err(result) => present(result, json, language),
            }
        }
        Action::Save { spec, mutation } => {
            let spec = spec.spec();
            if let Err(problem) = spec.validate_structural() {
                return input(problem, json, language);
            }
            let expected = match revision(client, mutation.revision).await {
                Ok(value) => value,
                Err(result) => return present(result, json, language),
            };
            update(
                client,
                mutation.request_id,
                expected,
                ScheduleChange::Save { spec },
                json,
                language,
            )
            .await
        }
        Action::Disable { mutation } => {
            let expected = match revision(client, mutation.revision).await {
                Ok(value) => value,
                Err(result) => return present(result, json, language),
            };
            update(
                client,
                mutation.request_id,
                expected,
                ScheduleChange::Disable,
                json,
                language,
            )
            .await
        }
        Action::Remove { mutation } => {
            let expected = match revision(client, mutation.revision).await {
                Ok(value) => value,
                Err(result) => return present(result, json, language),
            };
            update(
                client,
                mutation.request_id,
                expected,
                ScheduleChange::Remove,
                json,
                language,
            )
            .await
        }
        Action::Enable {
            request_id,
            revision: expected,
            profile_revision,
            preview_stamp,
        } => {
            if let (Some(profile_revision), Some(preview_stamp)) = (profile_revision, preview_stamp)
            {
                let expected = match revision(client, expected).await {
                    Ok(value) => value,
                    Err(result) => return present(result, json, language),
                };
                return update(
                    client,
                    request_id,
                    expected,
                    ScheduleChange::Enable {
                        expected_profile_revision: profile_revision,
                        preview_stamp,
                    },
                    json,
                    language,
                )
                .await;
            }
            let state = match read(client).await {
                Ok(value) => value,
                Err(result) => return present(result, json, language),
            };
            let Some(spec) = state.spec else {
                return input(
                    Problem::new(
                        "schedule_not_configured",
                        "No hay una franja guardada",
                        "Guarda el horario desactivado y consulta su vista previa antes de activar",
                    ),
                    json,
                    language,
                );
            };
            let profile = match client.call(Command::GetProfileControl).await {
                Ok(Reply::ProfileControl(profile)) if profile.validate().is_ok() => profile,
                result @ (Err(_) | Ok(Reply::Error(_))) => {
                    return present(result, json, language);
                }
                _ => {
                    return present(
                        Err("Unexpected profile control response".into()),
                        json,
                        language,
                    );
                }
            };
            let preview = match forecast(client, spec, 4).await {
                Ok(value) => value,
                Err(result) => return present(result, json, language),
            };
            update(
                client,
                request_id,
                expected.unwrap_or(state.revision),
                ScheduleChange::Enable {
                    expected_profile_revision: profile.revision,
                    preview_stamp: preview.stamp,
                },
                json,
                language,
            )
            .await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, Parser};

    #[test]
    fn localized_schedule_help_and_parsers_keep_flags_and_replay_requirements() {
        for (language, tag, about, global, duplicate) in [
            (
                Language::En,
                "en",
                "Preview up to four transitions",
                "Versioned JSON output",
                "Repeated weekday",
            ),
            (
                Language::Es,
                "es",
                "Prever hasta cuatro transiciones",
                "Salida JSON versionada",
                "Día repetido",
            ),
        ] {
            let help = localize_help(crate::Args::command(), language)
                .try_get_matches_from(["liquid", "--lang", tag, "schedule", "preview", "--help"])
                .unwrap_err();
            assert_eq!(help.kind(), clap::error::ErrorKind::DisplayHelp);
            let text = help.to_string();
            assert!(text.contains(about), "{text}");
            assert!(text.contains(global), "{text}");
            for flag in [
                "--days",
                "--start",
                "--end",
                "--zone",
                "--limit",
                "--json",
                "--no-color",
            ] {
                assert!(text.contains(flag), "{text}");
            }
            let error = localize_help(crate::Args::command(), language)
                .try_get_matches_from([
                    "liquid", "--lang", tag, "schedule", "preview", "--days", "mon,mon", "--start",
                    "22:00", "--end", "06:00", "--zone", "Etc/UTC",
                ])
                .unwrap_err();
            assert!(error.to_string().contains(duplicate), "{error}");
            let id = Uuid::new_v4().to_string();
            let missing = localize_help(crate::Args::command(), language)
                .try_get_matches_from([
                    "liquid",
                    "schedule",
                    "enable",
                    "--request-id",
                    &id,
                    "--revision",
                    "1",
                ])
                .unwrap_err();
            assert_eq!(
                missing.kind(),
                clap::error::ErrorKind::MissingRequiredArgument
            );
        }
    }
    #[test]
    fn translated_preview_recomputes_local_time_without_displaying_untrusted_local_string() {
        use liquid_protocol::{SchedulePosition, ScheduleTransition};
        let spec = WeeklySchedule {
            days: 1,
            start_minute: 1320,
            end_minute: 360,
            zone: "Etc/UTC".into(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        };
        let edge = |at_ms, kind| ScheduleTransition {
            at_ms,
            kind,
            local: "UNTRUSTED_LOCAL_TEXT".into(),
            offset_seconds: -21600,
        };
        let preview = SchedulePreview {
            request_id: Uuid::new_v4(),
            spec_digest: spec.digest(),
            spec,
            tzdb_version: "2026f".into(),
            tzdb_sha256: "a".repeat(64),
            computed_at_ms: 0,
            current: SchedulePosition {
                allowed: false,
                last_transition: edge(0, ScheduleEdgeKind::Close),
            },
            next: (1..=4)
                .map(|i| {
                    edge(
                        i * 60000,
                        if i % 2 == 1 {
                            ScheduleEdgeKind::Open
                        } else {
                            ScheduleEdgeKind::Close
                        },
                    )
                })
                .collect(),
            stamp: "b".repeat(64),
            omitted_windows: 0,
        };
        preview.validate_structural().unwrap();
        let en = preview_lines(&preview, Language::En).join("\n");
        let es = preview_lines(&preview, Language::Es).join("\n");
        assert_ne!(en, es);
        for output in [en, es] {
            assert!(!output.contains("UNTRUSTED_LOCAL_TEXT"));
            assert!(output.contains("UTC-06:00:00"), "{output}");
            assert!(output.contains("1970-01-01T00:01:00.000Z"), "{output}");
            assert!(output.contains(&preview.stamp));
        }
    }
    #[test]
    fn weekday_selection_is_explicit_bounded_and_has_no_locale_or_whitespace_aliases() {
        assert_eq!(parse_days("mon,sun").unwrap(), 0b1000001);
        assert_eq!(parse_days("mon,tue,wed,thu,fri,sat,sun").unwrap(), 127);
        for value in ["", "mon,mon", "lun", "Mon", "mon, tue", "mon,", "8"] {
            assert!(parse_days(value).is_err(), "{value}");
        }
    }
    #[test]
    fn mutation_cli_requires_complete_replay_intent_and_keeps_json_global() {
        let id = Uuid::new_v4().to_string();
        let stamp = "a".repeat(64);
        assert!(
            crate::Args::try_parse_from([
                "liquid",
                "schedule",
                "save",
                "--days",
                "mon,sun",
                "--start",
                "22:00",
                "--end",
                "06:00",
                "--zone",
                "Etc/UTC",
                "--request-id",
                &id
            ])
            .is_err()
        );
        let parsed = crate::Args::try_parse_from([
            "liquid",
            "schedule",
            "save",
            "--days",
            "mon,sun",
            "--start",
            "22:00",
            "--end",
            "06:00",
            "--zone",
            "Etc/UTC",
            "--request-id",
            &id,
            "--revision",
            "8",
            "--json",
        ])
        .unwrap();
        assert!(parsed.json);
        let crate::Action::Schedule {
            action: Action::Save { spec, mutation },
        } = parsed.command
        else {
            panic!("save");
        };
        assert_eq!(spec.spec().days, 65);
        assert_eq!(mutation.request_id.unwrap().to_string(), id);
        assert_eq!(mutation.revision, Some(8));
        assert!(
            crate::Args::try_parse_from([
                "liquid",
                "schedule",
                "enable",
                "--request-id",
                &id,
                "--revision",
                "8",
                "--profile-revision",
                "11"
            ])
            .is_err()
        );
        assert!(
            crate::Args::try_parse_from([
                "liquid",
                "schedule",
                "enable",
                "--preview-stamp",
                &stamp
            ])
            .is_err()
        );
        let parsed = crate::Args::try_parse_from([
            "liquid",
            "schedule",
            "enable",
            "--request-id",
            &id,
            "--revision",
            "8",
            "--profile-revision",
            "11",
            "--preview-stamp",
            &stamp,
        ])
        .unwrap();
        let crate::Action::Schedule {
            action:
                Action::Enable {
                    request_id,
                    revision,
                    profile_revision,
                    preview_stamp,
                },
        } = parsed.command
        else {
            panic!("enable");
        };
        assert_eq!(request_id.unwrap().to_string(), id);
        assert_eq!(
            (revision, profile_revision, preview_stamp),
            (Some(8), Some(11), Some(stamp))
        );
        for verb in ["get", "disable", "remove"] {
            assert!(
                crate::Args::try_parse_from(["liquid", "schedule", verb, "--json"])
                    .unwrap()
                    .json
            );
        }
    }
    #[test]
    fn calendar_input_rejects_ambiguous_clock_and_excess_preview_before_contacting_daemon() {
        for value in ["9:00", "24:00", "12:60", " 09:00", "09:00Z"] {
            assert!(
                crate::Args::try_parse_from([
                    "liquid", "schedule", "preview", "--days", "mon", "--start", value, "--end",
                    "06:00", "--zone", "Etc/UTC"
                ])
                .is_err()
            );
        }
        for value in ["0", "5", "255"] {
            assert!(
                crate::Args::try_parse_from([
                    "liquid", "schedule", "preview", "--days", "mon", "--start", "22:00", "--end",
                    "06:00", "--zone", "Etc/UTC", "--limit", value
                ])
                .is_err()
            );
        }
        let parsed = crate::Args::try_parse_from([
            "liquid", "schedule", "preview", "--days", "mon", "--start", "06:00", "--end", "06:00",
            "--zone", "Etc/UTC",
        ])
        .unwrap();
        let crate::Action::Schedule {
            action: Action::Preview { spec, .. },
        } = parsed.command
        else {
            panic!("preview");
        };
        assert!(spec.spec().validate_structural().is_err());
    }
}
