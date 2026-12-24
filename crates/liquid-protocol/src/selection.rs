//! Reviewed controls over explicitly marked job revisions. Neither a filter nor
//! a page cursor is an executable selection. Request IDs correlate a response;
//! they do not authorize replay of a partially observed mutation.
use crate::{Command, JobState, Problem, Reply, Uuid, controls::ControlFailure};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{Error, SeqAccess, Visitor},
};
use std::{fmt, marker::PhantomData};

pub const MAX_SELECTION_TARGETS: usize = 32;

pub(crate) fn bounded_vec<'de, D, T>(de: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Bounded<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Bounded<T> {
        type Value = Vec<T>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "at most {MAX_SELECTION_TARGETS} selection rows")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut out =
                Vec::with_capacity(seq.size_hint().unwrap_or(0).min(MAX_SELECTION_TARGETS));
            while let Some(item) = seq.next_element()? {
                if out.len() == MAX_SELECTION_TARGETS {
                    return Err(A::Error::custom("selection exceeds its row limit"));
                }
                out.push(item);
            }
            Ok(out)
        }
    }
    de.deserialize_seq(Bounded(PhantomData))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionTarget {
    pub id: Uuid,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionAction {
    Start,
    Pause,
    Resume,
    Cancel,
}

fn invalid() -> Problem {
    Problem::new(
        "invalid_selection",
        "La selección no es válida",
        "Marca de 1 a 32 trabajos distintos con su UUID y revisión observada",
    )
}

pub fn validate(request_id: Uuid, targets: &[SelectionTarget]) -> Result<(), Problem> {
    if request_id.is_nil()
        || targets.is_empty()
        || targets.len() > MAX_SELECTION_TARGETS
        || targets.iter().enumerate().any(|(i, t)| {
            t.id.is_nil() || t.revision == 0 || targets[..i].iter().any(|p| p.id == t.id)
        })
    {
        return Err(invalid());
    }
    Ok(())
}

pub(crate) fn validate_command(command: &Command) -> Result<(), Problem> {
    if let Command::ControlSelection {
        request_id,
        targets,
        ..
    } = command
    {
        validate(*request_id, targets)?;
    }
    Ok(())
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JobSelection(Vec<SelectionTarget>);
impl JobSelection {
    pub fn targets(&self) -> &[SelectionTarget] {
        &self.0
    }
    pub fn contains(&self, id: Uuid) -> bool {
        self.0.iter().any(|t| t.id == id)
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
    /// Unmarking never silently refreshes the stamp. Re-mark explicitly to use
    /// another observed revision; preserve insertion order over page changes.
    pub fn toggle(&mut self, id: Uuid, revision: u64) -> Result<bool, Problem> {
        if let Some(index) = self.0.iter().position(|t| t.id == id) {
            self.0.remove(index);
            return Ok(false);
        }
        if id.is_nil() || revision == 0 {
            return Err(invalid());
        }
        if self.0.len() == MAX_SELECTION_TARGETS {
            return Err(Problem::new(
                "selection_full",
                "La selección ya contiene 32 trabajos",
                "Desmarca un trabajo antes de añadir otro",
            ));
        }
        self.0.push(SelectionTarget { id, revision });
        Ok(true)
    }
    pub fn command(&self, action: SelectionAction, request_id: Uuid) -> Result<Command, Problem> {
        validate(request_id, &self.0)?;
        Ok(Command::ControlSelection {
            request_id,
            action,
            targets: self.0.clone(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionAck {
    pub state: JobState,
    pub revision: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionRow {
    pub target: SelectionTarget,
    pub result: Result<SelectionAck, Problem>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionReport {
    pub request_id: Uuid,
    pub action: SelectionAction,
    #[serde(deserialize_with = "bounded_vec")]
    pub rows: Vec<SelectionRow>,
}
impl SelectionReport {
    pub fn matches(
        &self,
        request_id: Uuid,
        action: SelectionAction,
        targets: &[SelectionTarget],
    ) -> bool {
        let mut stopped = false;
        self.request_id == request_id
            && self.action == action
            && validate(request_id, targets).is_ok()
            && self.rows.len() == targets.len()
            && self.rows.iter().zip(targets).all(|(row, t)| {
                if row.target != *t {
                    return false;
                }
                match &row.result {
                    Err(p) if p.code == "selection_not_attempted" && stopped => {}
                    _ if stopped => return false,
                    Err(p) if p.code == "selection_row_uncertain" => stopped = true,
                    Err(p)
                        if !matches!(
                            p.code.as_str(),
                            "revision_conflict"
                                | "invalid_state"
                                | "not_found"
                                | "record_retired"
                                | "resume_unavailable"
                        ) =>
                    {
                        return false;
                    }
                    _ => {}
                }
                match &row.result {
                    Err(problem) => {
                        !problem.code.is_empty()
                            && problem.code.len() <= crate::storage::MAX_DIAGNOSTIC_CODE_BYTES
                            && problem.message.len() <= crate::storage::MAX_DIAGNOSTIC_TEXT_BYTES
                            && problem.action.len() <= crate::storage::MAX_DIAGNOSTIC_TEXT_BYTES
                    }
                    Ok(ack) => {
                        let changed = t.revision.checked_add(1) == Some(ack.revision);
                        let unchanged = t.revision == ack.revision;
                        use JobState::*;
                        match action {
                            SelectionAction::Start => (changed || unchanged) && ack.state == Queued,
                            SelectionAction::Resume => changed && ack.state == Queued,
                            SelectionAction::Pause => {
                                (changed || unchanged) && matches!(ack.state, Pausing | Paused)
                            }
                            SelectionAction::Cancel => {
                                (changed && matches!(ack.state, Cancelling | Cancelled))
                                    || (unchanged
                                        && matches!(ack.state, Completed | Finalizing | Cancelled))
                            }
                        }
                    }
                }
            })
    }
}

#[derive(Clone, Debug)]
pub struct SelectionOutcome {
    pub request_id: Uuid,
    pub action: SelectionAction,
    pub targets: Vec<SelectionTarget>,
    pub sequence: u64,
    pub result: Result<SelectionReport, ControlFailure>,
}
impl SelectionOutcome {
    pub fn from_reply(
        command: &Command,
        sequence: u64,
        reply: &Result<Reply, String>,
    ) -> Option<Self> {
        let Command::ControlSelection {
            request_id,
            action,
            targets,
        } = command
        else {
            return None;
        };
        validate(*request_id, targets).ok()?;
        let result = match reply {
            Ok(Reply::Selection(r)) if r.matches(*request_id, *action, targets) => Ok(r.clone()),
            Ok(Reply::Error(p)) => Err(ControlFailure::from_problem(
                p.clone(),
                !matches!(p.code.as_str(), "invalid_selection" | "recovering"),
            )),
            Err(e) => Err(ControlFailure::transport(e.clone())),
            _ => Err(ControlFailure::local(
                "Unconfirmed selection receipt; inspect each marked UUID before another operation.",
                true,
            )),
        };
        Some(Self {
            request_id: *request_id,
            action: *action,
            targets: targets.clone(),
            sequence,
            result,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(id: u128, revision: u64) -> SelectionTarget {
        SelectionTarget {
            id: Uuid::from_u128(id),
            revision,
        }
    }
    #[test]
    fn frozen_scope_outlives_marks_and_never_silently_refreshes_a_revision() {
        let mut marks = JobSelection::default();
        for n in 1..=32 {
            assert!(marks.toggle(t(n, 1).id, 1).unwrap());
        }
        assert_eq!(
            marks.toggle(t(33, 1).id, 1).unwrap_err().code,
            "selection_full"
        );
        let request = Uuid::new_v4();
        let frozen = marks.command(SelectionAction::Pause, request).unwrap();
        assert!(!marks.toggle(t(1, 9).id, 9).unwrap());
        assert!(marks.toggle(t(1, 9).id, 9).unwrap());
        assert_eq!(marks.targets().last(), Some(&t(1, 9)));
        marks.clear();
        assert!(marks.command(SelectionAction::Cancel, request).is_err());
        let Command::ControlSelection { targets, .. } = frozen else {
            panic!()
        };
        assert_eq!(targets[0], t(1, 1));
        assert_eq!(targets.len(), MAX_SELECTION_TARGETS);
    }
    #[test]
    fn receipt_must_match_every_frozen_coordinate_and_acknowledged_transition() {
        let request = Uuid::new_v4();
        let targets = [t(1, 1), t(2, 3)];
        let action = SelectionAction::Pause;
        let report = SelectionReport {
            request_id: request,
            action,
            rows: vec![
                SelectionRow {
                    target: targets[0],
                    result: Ok(SelectionAck {
                        state: JobState::Pausing,
                        revision: 2,
                    }),
                },
                SelectionRow {
                    target: targets[1],
                    result: Err(Problem::new("revision_conflict", "changed", "inspect")),
                },
            ],
        };
        assert!(report.matches(request, action, &targets));
        assert!(!report.matches(Uuid::new_v4(), action, &targets));
        assert!(!report.matches(request, SelectionAction::Cancel, &targets));
        assert!(!report.matches(request, action, &[targets[1], targets[0]]));
        assert!(!report.matches(request, action, &[targets[0], t(2, 4)]));
        let mut uncertain = report.clone();
        uncertain.rows[0].result = Err(Problem::new(
            "selection_row_uncertain",
            "unknown",
            "inspect",
        ));
        assert!(!uncertain.matches(request, action, &targets)); // second row attempted after stop
        uncertain.rows[1].result = Err(Problem::new(
            "selection_not_attempted",
            "stopped",
            "inspect",
        ));
        assert!(uncertain.matches(request, action, &targets));
        uncertain.rows[0].result = uncertain.rows[1].result.clone();
        assert!(!uncertain.matches(request, action, &targets)); // skipped without a cause
        let mut wrong = report.clone();
        wrong.rows[0].result.as_mut().unwrap().revision = 3;
        assert!(!wrong.matches(request, action, &targets));
        wrong.rows[0].result = Ok(SelectionAck {
            state: JobState::Completed,
            revision: 2,
        });
        assert!(!wrong.matches(request, action, &targets));
        let command = Command::ControlSelection {
            request_id: request,
            action,
            targets: targets.to_vec(),
        };
        for reply in [
            Ok(Reply::Accepted),
            Ok(Reply::Selection(wrong)),
            Err("dropped ACK".into()),
        ] {
            let outcome = SelectionOutcome::from_reply(&command, 7, &reply).unwrap();
            assert_eq!(outcome.targets, targets);
            assert_eq!(outcome.sequence, 7);
            assert!(outcome.result.unwrap_err().indeterminate);
        }
    }
    #[test]
    fn frame_decoder_rejects_overlong_lists_and_daemon_guard_rejects_duplicate_ids_or_invalid_stamps()
     {
        let request = Uuid::new_v4();
        let once = t(1, 1);
        for targets in [vec![], vec![once, t(1, 2)], vec![t(0, 1)], vec![t(1, 0)]] {
            assert!(validate(request, &targets).is_err());
        }
        assert!(validate(Uuid::nil(), &[once]).is_err());
        let oversized = Command::ControlSelection {
            request_id: request,
            action: SelectionAction::Start,
            targets: (1..=33).map(|i| t(i, 1)).collect(),
        };
        assert!(
            serde_json::from_slice::<Command>(&serde_json::to_vec(&oversized).unwrap()).is_err()
        );
        let oversized = Reply::Selection(SelectionReport {
            request_id: request,
            action: SelectionAction::Start,
            rows: (1..=33)
                .map(|i| SelectionRow {
                    target: t(i, 1),
                    result: Err(invalid()),
                })
                .collect(),
        });
        assert!(serde_json::from_slice::<Reply>(&serde_json::to_vec(&oversized).unwrap()).is_err());
    }
}
