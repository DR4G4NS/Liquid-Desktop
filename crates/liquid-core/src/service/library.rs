//! History metadata and retirement run on the one profile actor. Retirement
//! never calls filesystem cleanup or starts any transfer.
use super::*;
use crate::store::RetainedJob;
use liquid_protocol::library::{ArtifactTarget, RetiredRecord, is_history, is_retirable};

pub(super) fn retired_problem(id: Uuid) -> Problem {
    Problem::new(
        "record_retired",
        &format!("El registro {id} ya fue retirado"),
        "Conserva el recibo y la clave anterior; prepara una intención nueva sólo si deseas otra descarga",
    )
}
impl Actor {
    pub(super) async fn inspect_retained(&self, id: Uuid) -> Result<Reply, Problem> {
        match self.store.retained_job(id).await?.ok_or_else(not_found)? {
            RetainedJob::Retired(receipt) => Ok(Reply::RetiredRecord(receipt)),
            RetainedJob::Job(record) => {
                let job = self
                    .records
                    .iter()
                    .find(|hot| hot.job.id == id && hot.job.revision >= record.job.revision)
                    .map_or(record.job.clone(), |hot| hot.job.clone());
                Ok(Reply::Job(job))
            }
        }
    }
    pub(super) async fn batch_view(
        &self,
        batch: &StoredBatch,
    ) -> Result<liquid_protocol::batch::Batch, Problem> {
        let mut view = batch::view(batch, &[])?;
        let probes = batch
            .entries
            .iter()
            .map(|entry| crate::store::LiteralProbe {
                entry_id: entry.id,
                url: entry.url.clone(),
                destination: entry.destination.clone(),
                exclude_job_id: entry.job_id,
            })
            .collect();
        let matches = self.store.literal_matches(probes).await?;
        for entry in &mut view.entries {
            let literal = matches
                .iter()
                .find(|found| found.entry_id == entry.id)
                .ok_or_else(not_found)?;
            for (kind, id) in [
                (
                    liquid_protocol::batch::DuplicateKind::SameInputUrl,
                    literal.same_url,
                ),
                (
                    liquid_protocol::batch::DuplicateKind::SameDestination,
                    literal.same_destination,
                ),
            ] {
                if let Some(job_id) = id {
                    entry
                        .duplicates
                        .push(liquid_protocol::batch::DuplicateEvidence {
                            kind,
                            target: liquid_protocol::batch::DuplicateTarget::Job { job_id },
                        });
                }
            }
        }
        let ids = batch
            .entries
            .iter()
            .filter_map(|entry| entry.job_id)
            .collect();
        let references = self.store.batch_references(ids).await?;
        let references: HashMap<_, _> = references
            .into_iter()
            .map(|record| (record.id(), record))
            .collect();
        for entry in &mut view.entries {
            if let Some(id) = entry.job_id {
                match references.get(&id).ok_or_else(not_found)? {
                    RetainedJob::Retired(receipt) => {
                        entry.current_job = None;
                        entry.retired_record = Some(receipt.clone());
                        entry.total = None;
                    }
                    RetainedJob::Job(record) => {
                        let job = self
                            .records
                            .iter()
                            .find(|hot| hot.job.id == id && hot.job.revision >= record.job.revision)
                            .map_or(&record.job, |hot| &hot.job);
                        entry.current_job = Some(liquid_protocol::batch::BatchJob::from(job));
                        entry.retired_record = None;
                        entry.total = job.total;
                    }
                }
            }
        }
        Ok(view)
    }
    pub(super) async fn library_command(&mut self, command: Command) -> Result<Reply, Problem> {
        match command {
            Command::ListLibrary { request_id, query } => {
                let mut page = self.store.library_page(request_id, query).await?;
                for entry in &mut page.entries {
                    entry.can_retire &= !self.active.contains_key(&entry.job.id);
                }
                Ok(Reply::Library(page))
            }
            Command::RetireRecord {
                id,
                expected_revision,
            } => {
                // An idempotent retry has no live Job to select. The store
                // validates the previous revision and returns its stable receipt.
                if !matches!(
                    self.store.retained_job(id).await?,
                    Some(RetainedJob::Retired(_))
                ) {
                    let record = self.selected_record(id, Some(expected_revision)).await?;
                    if self.active.contains_key(&id) || !is_retirable(&record.job.state) {
                        return Err(Problem::new(
                            "record_not_retirable",
                            "El trabajo aún conserva una ejecución o recuperación",
                            "Cancela primero y espera su confirmación; sólo se retiran registros completados o cancelados",
                        ));
                    }
                }
                let committed = self.store.retire_job(id, expected_revision).await?;
                self.cursor = self.cursor.max(committed.cursor);
                self.records.retain(|record| record.job.id != id);
                Ok(Reply::RetiredRecord(committed.receipt))
            }
            Command::ArtifactTarget {
                id,
                expected_revision,
            } => {
                let record = match self.store.retained_job(id).await?.ok_or_else(not_found)? {
                    RetainedJob::Retired(_) => return Err(retired_problem(id)),
                    RetainedJob::Job(record) => *record,
                };
                if record.job.revision != expected_revision {
                    return Err(Problem::new(
                        "revision_conflict",
                        "El trabajo cambió desde la revisión",
                        "Actualiza el registro antes de solicitar la acción local",
                    ));
                }
                if !is_history(&record.job.state) {
                    return Err(Problem::new(
                        "record_not_in_library",
                        "El trabajo no pertenece al historial actual",
                        "Espera a que termine o cancela y confirma la barrera antes de consultar su ubicación de Biblioteca",
                    ));
                }
                let published = record.job.state == JobState::Completed;
                let identity = if published {
                    record
                        .publication
                        .as_ref()
                        .map(|artifact| artifact.identity.clone())
                        .or_else(|| {
                            record
                                .checkpoint
                                .as_ref()
                                .map(|checkpoint| checkpoint.file_identity.clone())
                        })
                } else {
                    None
                };
                Ok(Reply::ArtifactTarget(ArtifactTarget {
                    id,
                    revision: record.job.revision,
                    destination: record.job.destination,
                    published,
                    identity,
                    length: published.then_some(record.job.received),
                }))
            }
            _ => Err(invalid_state()),
        }
    }
    pub(super) fn retired_reply(&mut self, receipt: RetiredRecord, cursor: u64) -> Reply {
        self.cursor = self.cursor.max(cursor);
        self.records.retain(|record| record.job.id != receipt.id);
        Reply::RetiredRecord(receipt)
    }
}
