//! The daemon owns timers, civil time and the side effects following an atomic
//! scheduling transaction. Clients only submit intentions or ask for previews.
use super::*;
use liquid_protocol::schedule::{ScheduleChange, ScheduleResult, ScheduleState};

fn indeterminate() -> Problem {
    Problem::new(
        "schedule_indeterminate",
        "El horario pudo quedar aceptado, pero no pudo confirmarse su aplicación completa",
        "Conserva el identificador y la revisión; consulta el mismo perfil y reconcilia ese recibo antes de enviar otra intención",
    )
}

impl Actor {
    pub(super) async fn update_schedule(
        &mut self,
        request_id: Uuid,
        expected_revision: u64,
        change: ScheduleChange,
    ) -> Result<Reply, Problem> {
        let state = self
            .store
            .update_schedule(
                request_id,
                expected_revision,
                change,
                self.profile_owners(),
                self.clock.now_ms()?,
            )
            .await?;
        // Policy + gate + provenance have committed together. Any later error
        // has an unknown result for the caller and must drain existing writers.
        if self.apply_schedule_state(&state).await.is_err() {
            self.stop();
            return Err(indeterminate());
        }
        self.next_schedule_check = tokio::time::Instant::now() + self.clock.schedule_interval();
        Ok(Reply::Schedule(state))
    }

    pub(super) async fn reconcile_schedule(&mut self) -> Result<(), Problem> {
        let state = self
            .store
            .reconcile_schedule(self.profile_owners(), self.clock.now_ms()?)
            .await?;
        self.apply_schedule_state(&state).await?;
        self.next_schedule_check = tokio::time::Instant::now() + self.clock.schedule_interval();
        Ok(())
    }

    async fn apply_schedule_state(&mut self, state: &ScheduleState) -> Result<(), Problem> {
        self.schedule_enabled = state.enabled;
        self.schedule_blocks_admission =
            state.enabled && state.last_result == ScheduleResult::NeedsReview;
        let control = self.store.profile_control().await?;
        let was_paused = self.profile_admission_paused;
        self.profile_admission_paused = control.admission_paused;
        self.tools
            .set_transfers_paused(self.profile_admission_paused || self.schedule_blocks_admission)
            .await?;
        if control.admission_paused {
            self.stop_profile_owners().await?;
        } else if was_paused {
            // A Continue can requeue cold members in its atomic transaction.
            // Drop stale unowned cache rows before applying the durable FIFO.
            self.records
                .retain(|record| self.active.contains_key(&record.job.id));
            let startup = self.store.startup_catalog().await?;
            self.enqueue_order = self.enqueue_order.max(startup.max_enqueue_order);
            self.cursor = startup.cursor;
        }
        Ok(())
    }
}
