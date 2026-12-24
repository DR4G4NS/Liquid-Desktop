//! Marked jobs use the same durable transitions as the single-job controls.
use super::*;
use liquid_protocol::selection::{SelectionAck, SelectionReport, SelectionRow, SelectionTarget};

impl Actor {
    pub(super) async fn control_selection(
        &mut self,
        request_id: Uuid,
        action: SelectionAction,
        targets: Vec<SelectionTarget>,
    ) -> Result<Reply, Problem> {
        // Validate the entire scope before the first mutation. No catalog,
        // queue or filter expansion and no implicit observation of a fresh revision.
        liquid_protocol::selection::validate(request_id, &targets)?;
        let mut rows = Vec::with_capacity(targets.len());
        let mut uncertain = false;
        for target in targets {
            let result = if uncertain {
                Err(Problem::new(
                    "selection_not_attempted",
                    "No se intentó esta acción",
                    "Inspecciona los resultados anteriores antes de preparar otra selección",
                ))
            } else {
                match self
                    .control_job(action, target.id, Some(target.revision))
                    .await
                {
                    Ok(Reply::Job(job)) if job.id == target.id => Ok(SelectionAck {
                        state: job.state,
                        revision: job.revision,
                    }),
                    Err(mut problem)
                        if matches!(
                            problem.code.as_str(),
                            "invalid_state"
                                | "revision_conflict"
                                | "not_found"
                                | "record_retired"
                                | "resume_unavailable"
                        ) =>
                    {
                        crate::metadata::project_problem(&mut problem);
                        Err(problem)
                    }
                    _ => {
                        // A late persistence/read error can follow committed rows.
                        // Do not continue issuing commands or claim rollback.
                        uncertain = true;
                        Err(Problem::new(
                            "selection_row_uncertain",
                            "El resultado de este control no está confirmado",
                            "Inspecciona este UUID y su revisión; no repitas el control automáticamente",
                        ))
                    }
                }
            };
            rows.push(SelectionRow { target, result });
        }
        Ok(Reply::Selection(SelectionReport {
            request_id,
            action,
            rows,
        }))
    }
    pub(super) async fn control_job(
        &mut self,
        action: SelectionAction,
        id: Uuid,
        expected_revision: Option<u64>,
    ) -> Result<Reply, Problem> {
        match action {
            SelectionAction::Start => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if self.active.contains_key(&id) {
                    return Err(invalid_state());
                }
                if record.job.state == JobState::Queued {
                    return Ok(Reply::Job(
                        self.selected_record(record.job.id, None).await?.job,
                    ));
                }
                if record.job.state != JobState::Held {
                    return Err(invalid_state());
                }
                record.job.state = JobState::Queued;
                record.job.revision = record
                    .job
                    .revision
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                self.save(record.clone()).await?;
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            SelectionAction::Pause => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if matches!(record.job.state, JobState::Paused | JobState::Pausing) {
                    // Even an idempotent individual pause owns its intention;
                    // a later profile Continue must not undo it.
                    self.store.forget_profile_member(id).await?;
                    return Ok(Reply::Job(
                        self.selected_record(record.job.id, None).await?.job,
                    ));
                }
                if !matches!(record.job.state, JobState::Queued | JobState::Transferring) {
                    return Err(invalid_state());
                }
                self.store.forget_profile_member(id).await?;
                record.job.state = if self.active.contains_key(&id) {
                    JobState::Pausing
                } else {
                    JobState::Paused
                };
                if record.job.generation == 0 {
                    record.job.resumable = true;
                }
                record.job.revision = record
                    .job
                    .revision
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                self.save_quiescent(record.clone()).await?;
                if let Some(active) = self.active.get(&id) {
                    active.cancel.cancel();
                }
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            SelectionAction::Resume => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if !matches!(
                    record.job.state,
                    JobState::Paused | JobState::Interrupted | JobState::Failed
                ) || self.active.contains_key(&id)
                {
                    return Err(invalid_state());
                }
                if !record.job.resumable {
                    return Err(Problem::new(
                        "resume_unavailable",
                        "No hay un checkpoint con identidad suficiente",
                        "Reinicia desde cero; se conserva el temporal anterior",
                    ));
                }
                record.resume_pending = record.checkpoint.is_some();
                record.job.state = JobState::Queued;
                record.job.problem = None;
                record.job.revision = record
                    .job
                    .revision
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                self.save(record.clone()).await?;
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            SelectionAction::Cancel => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if matches!(
                    record.job.state,
                    JobState::Completed | JobState::Cancelled | JobState::Finalizing
                ) {
                    return Ok(Reply::Job(
                        self.selected_record(record.job.id, None).await?.job,
                    ));
                }
                record.job.revision = record
                    .job
                    .revision
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                record.job.state = if self.active.contains_key(&id) {
                    JobState::Cancelling
                } else {
                    JobState::Cancelled
                };
                self.save_quiescent(record.clone()).await?;
                if let Some(active) = self.active.get(&id) {
                    active.cancel.cancel();
                }
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
        }
    }
}
