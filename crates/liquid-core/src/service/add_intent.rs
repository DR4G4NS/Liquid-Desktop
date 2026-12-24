//! A legacy replay is reconciled before filesystem, new UUIDs, order or workers.
use super::*;
use crate::{legacy_add::Intent, store::LegacyAddProbe};

impl Actor {
    pub(super) async fn add_legacy(
        &mut self,
        start_mode: StartMode,
        url: String,
        destination: PathBuf,
        key: Uuid,
        expected_sha256: Option<String>,
        policy: TransferPolicy,
    ) -> Result<Reply, Problem> {
        let intent = Intent::new(start_mode, url, destination, expected_sha256, policy)?;
        let known = match self.store.probe_legacy_add(key, intent.clone()).await? {
            LegacyAddProbe::Replay { record, cursor } => {
                return self.legacy_reply(*record, cursor, false);
            }
            LegacyAddProbe::Retired { receipt, cursor } => {
                return Ok(self.retired_reply(receipt, cursor));
            }
            LegacyAddProbe::Missing => None,
            LegacyAddProbe::NeedsCanonical { job_id } => Some(job_id),
        };
        if known.is_none() {
            intent.validate_new_metadata()?;
            self.store.begin_acceptance(key).await?;
        }
        let needs_ticket = known.is_none();
        let result = async {
            let destination = intent.destination().to_path_buf();
            let canonical = tokio::task::spawn_blocking(move || normalize_destination(destination))
                .await
                .map_err(|_| disk_problem())?;
            let canonical = match canonical {
                Ok(path) => path,
                Err(problem) => {
                    return Err(known
                        .map(crate::legacy_add::unverifiable)
                        .unwrap_or(problem));
                }
            };
            let prepared = if known.is_none() {
                // Do not consume admission order before the transaction commits.
                let order = self
                    .enqueue_order
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                let (mut record, _) = intent.prepare(canonical.clone())?;
                record.job.placement.order = order;
                Some(record)
            } else {
                None
            };
            self.store
                .commit_legacy_add(key, intent, canonical, prepared)
                .await
        }
        .await;
        // Commit consumes its own ticket. Any preparation error releases the
        // durable pending credit before another command can reserve it.
        if needs_ticket {
            self.store.release_acceptance(key).await?;
        }
        let committed = result?;
        match committed.outcome {
            crate::store::RetainedJob::Job(record) => {
                self.legacy_reply(*record, committed.cursor, committed.created)
            }
            crate::store::RetainedJob::Retired(receipt) => {
                Ok(self.retired_reply(receipt, committed.cursor))
            }
        }
    }

    fn legacy_reply(
        &mut self,
        record: StoredJob,
        cursor: u64,
        created: bool,
    ) -> Result<Reply, Problem> {
        self.cursor = cursor;
        if created {
            self.enqueue_order = self.enqueue_order.max(record.job.placement.order);
        }
        // The actor's live snapshot may contain newer telemetry than SQLite.
        // A replay must not overwrite it, revert policy or restart execution.
        let job = self
            .records
            .iter()
            .find(|hot| hot.job.id == record.job.id && hot.job.revision >= record.job.revision)
            .map_or(record.job.clone(), |hot| hot.job.clone());
        Ok(Reply::Job(job))
    }
}
