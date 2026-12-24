//! Presentation of explicit UUID/revision stamps, including indeterminate receipts.
use crate::{
    Arg, Locale, control_failure, control_kind, display_value, format, job_state, problem, text,
};
use liquid_protocol::{
    Problem, Uuid,
    controls::{ControlFailure, ControlKind},
    selection::{SelectionAction, SelectionRow, SelectionTarget},
};

pub fn selection_action(locale: Locale, action: SelectionAction) -> String {
    control_kind(
        locale,
        match action {
            SelectionAction::Start => ControlKind::Start,
            SelectionAction::Pause => ControlKind::Pause,
            SelectionAction::Resume => ControlKind::Resume,
            SelectionAction::Cancel => ControlKind::Cancel,
        },
    )
}
pub fn selection_operation(locale: Locale, action: SelectionAction, request_id: Uuid) -> String {
    format(
        locale,
        "downloads-selection-operation",
        &[
            ("action", Arg::Message(&selection_action(locale, action))),
            ("request", Arg::Text(&request_id.to_string())),
        ],
    )
}
pub fn selection_scope(locale: Locale, count: usize) -> String {
    format(
        locale,
        "downloads-selection-scope",
        &[(
            "count",
            Arg::Number(u16::try_from(count).unwrap_or(u16::MAX)),
        )],
    )
}
pub fn selection_target(locale: Locale, target: &SelectionTarget) -> String {
    format(
        locale,
        "downloads-selection-target",
        &[
            ("id", Arg::Text(&target.id.to_string())),
            ("revision", Arg::Text(&target.revision.to_string())),
        ],
    )
}
fn detail(locale: Locale, value: &Problem) -> String {
    format(
        locale,
        "library-common-public-diagnostic",
        &[
            ("guidance", Arg::Message(&problem(locale, value))),
            ("message", Arg::Message(&display_value(&value.message))),
            ("action", Arg::Message(&display_value(&value.action))),
            (
                "notice",
                Arg::Message(&if value.abbreviated {
                    text(locale, "links-common-diagnostic-abbreviated")
                } else {
                    String::new()
                }),
            ),
        ],
    )
}
pub fn selection_row(locale: Locale, row: &SelectionRow) -> String {
    let target = selection_target(locale, &row.target);
    match &row.result {
        Ok(ack) => format(
            locale,
            "downloads-selection-accepted",
            &[
                ("target", Arg::Message(&target)),
                ("state", Arg::Message(&job_state(locale, &ack.state))),
                ("revision", Arg::Text(&ack.revision.to_string())),
            ],
        ),
        Err(value) => format!("{target}\n{}", detail(locale, value)),
    }
}
pub fn selection_failure(locale: Locale, value: &ControlFailure) -> String {
    value
        .problem
        .as_ref()
        .map_or_else(|| control_failure(locale, value), |p| detail(locale, p))
}
#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{JobState, selection::SelectionAck};
    #[test]
    fn reports_keep_exact_stamps_and_public_diagnostics_in_both_languages() {
        let target = SelectionTarget {
            id: Uuid::from_u128(7),
            revision: u64::MAX - 1,
        };
        let row = SelectionRow {
            target,
            result: Ok(SelectionAck {
                state: JobState::Pausing,
                revision: u64::MAX,
            }),
        };
        for (locale, one, many, uncertain, not_attempted) in [
            (
                Locale::En,
                "1 marked download",
                "2 marked downloads",
                "Result unconfirmed",
                "was not acted on",
            ),
            (
                Locale::Es,
                "1 descarga marcada",
                "2 descargas marcadas",
                "Resultado sin confirmar",
                "No se actuó",
            ),
        ] {
            assert_eq!(selection_scope(locale, 1), one);
            assert_eq!(
                selection_scope(locale, 2).replace(['\u{2068}', '\u{2069}'], ""),
                many
            );
            let ack = selection_row(locale, &row);
            for value in [
                target.id.to_string(),
                target.revision.to_string(),
                u64::MAX.to_string(),
                job_state(locale, &JobState::Pausing),
            ] {
                assert!(ack.contains(&value), "{ack}");
            }
            for (code, expected) in [
                ("selection_row_uncertain", uncertain),
                ("selection_not_attempted", not_attempted),
            ] {
                let public_action = format!("{}TAIL", "a".repeat(480));
                let row = SelectionRow {
                    target,
                    result: Err(Problem::new(code, "\x1bpublic", &public_action)),
                };
                let detail = selection_row(locale, &row);
                for value in [code, expected, "public", &public_action] {
                    assert!(detail.contains(value), "{detail}");
                }
                assert!(!detail.contains('\x1b'));
            }
        }
    }
}
