//! Keep wire replies canonical and render retry guidance only at the client boundary.
use crate::{
    Language, ProfileControlAction,
    downloads::{locale, tr},
    emit_json, print_result,
};
use liquid_protocol::{
    Command, PROTOCOL_VERSION, Problem, ProfileControl, Reply, Uuid, client::Client,
    controls::ControlFailure,
};

pub(crate) fn localize_help(command: clap::Command, language: Language) -> clap::Command {
    command.mut_subcommand("profile-control", |mut c| {
        c = c.about(tr(language, "pc-term-help"));
        for (name, id) in [
            ("show", "pc-term-help-show"),
            ("pause", "pc-term-help-pause"),
            ("continue", "pc-term-help-continue"),
        ] {
            c = c.mut_subcommand(name, |sub| {
                sub.about(tr(language, id)).mut_args(|arg| {
                    let id = match arg.get_id().as_str() {
                        "request_id" => "pc-term-help-request-id",
                        "revision" => "pc-term-help-revision",
                        _ => return arg,
                    };
                    arg.help(tr(language, id))
                })
            });
        }
        c
    })
}

#[derive(Debug)]
enum Failure {
    Unexpected,
    Unconfirmed,
    Invalid(Problem),
    Remote(Problem),
    Transport(String),
}
impl Failure {
    fn exit(&self) -> u8 {
        if matches!(self, Self::Remote(problem) if problem.code != "profile_control_indeterminate")
        {
            1
        } else {
            4
        }
    }
    fn may_need_receipt(&self) -> bool {
        !matches!(self, Self::Remote(problem) if problem.code != "profile_control_indeterminate")
    }
    fn json(&self, retry: Option<(Uuid, u64)>) -> serde_json::Value {
        let mut value = if let Self::Remote(problem) = self {
            serde_json::json!({"schema_version": PROTOCOL_VERSION, "reply": Reply::Error(problem.clone())})
        } else {
            let message = match self {
                Self::Unexpected => "Unexpected profile control response",
                Self::Unconfirmed => "Unconfirmed profile operation",
                Self::Invalid(problem) => &problem.message,
                Self::Transport(reason) => reason,
                Self::Remote(_) => unreachable!(),
            };
            serde_json::json!({"schema_version": PROTOCOL_VERSION, "error":{"code":"daemon_unavailable","message":message}})
        };
        if let Some((id, revision)) = retry.filter(|_| self.may_need_receipt()) {
            value["reconcile"] = serde_json::json!({"request_id":id,"revision":revision});
        }
        value
    }
    fn human(&self, language: Language, retry: Option<(Uuid, u64)>) -> String {
        let locale = locale(language);
        let mut message = match self {
            Self::Unexpected => tr(language, "pc-term-unexpected"),
            Self::Unconfirmed => tr(language, "pc-term-unconfirmed"),
            Self::Invalid(problem) | Self::Remote(problem) => {
                liquid_i18n::profile_problem(locale, problem)
            }
            Self::Transport(reason) => {
                liquid_i18n::profile_failure(locale, &ControlFailure::transport(reason.clone()))
            }
        };
        if let Some((id, revision)) = retry.filter(|_| self.may_need_receipt()) {
            message.push('\n');
            message.push_str(&tr(language, "pc-term-reconcile"));
            // The last line is a copyable sequence of CLI tokens, outside Fluent.
            message.push_str(&format!("\n--request-id {id} --revision {revision}"));
        }
        message
    }
    fn report(&self, json: bool, language: Language, retry: Option<(Uuid, u64)>) -> u8 {
        if json {
            if emit_json(&self.json(retry)).is_err() {
                return 1;
            }
        } else {
            eprintln!("{}", self.human(language, retry));
        }
        self.exit()
    }
}
fn receive(
    result: Result<Reply, String>,
    operation: Option<&Command>,
) -> Result<ProfileControl, Failure> {
    match result {
        Ok(Reply::ProfileControl(control)) => {
            control.validate().map_err(Failure::Invalid)?;
            if operation.is_some_and(|intent| !control.acknowledges(intent)) {
                Err(Failure::Unconfirmed)
            } else {
                Ok(control)
            }
        }
        Ok(Reply::Error(problem)) => Err(Failure::Remote(problem)),
        Err(error) => Err(Failure::Transport(error)),
        _ => Err(Failure::Unexpected),
    }
}
pub(crate) async fn execute(
    client: &Client,
    action: ProfileControlAction,
    json: bool,
    language: Language,
) -> u8 {
    let (pausing, request_id, revision) = match action {
        ProfileControlAction::Show => {
            return match receive(client.call(Command::GetProfileControl).await, None) {
                Ok(control) => print_result(Ok(Reply::ProfileControl(control)), json, language),
                Err(error) => error.report(json, language, None),
            };
        }
        ProfileControlAction::Pause {
            request_id,
            revision,
        } => (true, request_id, revision),
        ProfileControlAction::Continue {
            request_id,
            revision,
        } => (false, request_id, revision),
    };
    let revision = match revision {
        Some(rev) => rev,
        None => match receive(client.call(Command::GetProfileControl).await, None) {
            Ok(control) => control.revision,
            Err(error) => return error.report(json, language, None),
        },
    };
    let request_id = request_id.unwrap_or_else(Uuid::new_v4);
    let command = if pausing {
        Command::PauseProfile {
            request_id,
            expected_revision: revision,
        }
    } else {
        Command::ContinueProfile {
            request_id,
            expected_revision: revision,
        }
    };
    match receive(client.call(command.clone()).await, Some(&command)) {
        Ok(control) => print_result(Ok(Reply::ProfileControl(control)), json, language),
        Err(error) => error.report(json, language, Some((request_id, revision))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uncertain_receipts_keep_original_problem_and_exact_machine_coordinates() {
        let id = Uuid::new_v4();
        let rev = (1u64 << 53) + 1;
        let operation = Command::PauseProfile {
            request_id: id,
            expected_revision: rev,
        };
        let problem = Problem::new(
            "profile_control_indeterminate",
            "Lectura parcial",
            "Prueba pública de acción",
        );
        let raw = serde_json::to_value(Reply::Error(problem.clone())).unwrap();
        for result in [
            Ok(Reply::Error(problem)),
            Ok(Reply::Accepted),
            Ok(Reply::ProfileControl(ProfileControl::default())),
            Err("pipe closed".into()),
        ] {
            let failure = receive(result, Some(&operation)).unwrap_err();
            let retry = Some((id, rev));
            let machine = failure.json(retry);
            assert_eq!(failure.exit(), 4);
            assert_eq!(machine["reconcile"]["request_id"], id.to_string());
            assert_eq!(machine["reconcile"]["revision"].as_u64(), Some(rev));
            if matches!(&failure, Failure::Remote(_)) {
                assert_eq!(machine["reply"], raw);
            }
            let es = failure.human(Language::Es, retry);
            let en = failure.human(Language::En, retry);
            assert!(
                es.contains("Consulta profile-control show")
                    && en.contains("Inspect profile-control show")
            );
            for human in [es, en] {
                use clap::Parser;
                let args = human.lines().last().unwrap();
                let parsed = crate::Args::try_parse_from(
                    ["liquid", "profile-control", "pause"]
                        .into_iter()
                        .chain(args.split_ascii_whitespace()),
                )
                .unwrap();
                assert!(
                    matches!(parsed.command, crate::Action::ProfileControl{action:ProfileControlAction::Pause{request_id:Some(request_id),revision:Some(revision)}} if request_id == id && revision == rev)
                );
            }
            assert_eq!(failure.json(retry), machine);
        }
        let rejection = receive(
            Ok(Reply::Error(Problem::new(
                "revision_conflict",
                "conflict",
                "refresh",
            ))),
            Some(&operation),
        )
        .unwrap_err();
        assert_eq!(rejection.exit(), 1);
        assert!(rejection.json(Some((id, rev))).get("reconcile").is_none());
        assert!(
            receive(Ok(Reply::Accepted), None)
                .unwrap_err()
                .json(None)
                .get("reconcile")
                .is_none()
        );
    }
}
