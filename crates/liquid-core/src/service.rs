//! Single authority over job state and worker generations.
use crate::{
    batch::{self, BatchPlannedEntry, BatchSubmissionPlan, StoredBatch},
    checkpoint::{CheckpointSink, CheckpointUpdate, LedgerReservation},
    engine::{Engine, Progress, QueuePayloadCaps, TransferRequest},
    store::{Attempt, AttemptReason, PublicationArtifact, Store, StoredJob},
};
#[cfg(test)]
use liquid_protocol::Job;
use liquid_protocol::queues::{OptionOrigin, Queue, QueueConfig, QueueSummary};
use liquid_protocol::selection::SelectionAction;
use liquid_protocol::{
    Command, GlobalLimits, JobState, Problem, Reply, Snapshot, StartMode, TransferMetrics,
    TransferPolicy, Uuid, Verification, normalize_sha256,
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::{
    sync::{mpsc, oneshot, watch},
    task::JoinSet,
};
use tokio_util::sync::CancellationToken;
use url::Url;
mod add_intent;
mod browser_capture;
mod library;
mod packages;
mod schedule;
mod selection;
mod tools;
mod transfer_options;

pub const MAX_JOBS: usize = liquid_protocol::storage::MAX_RETAINED_JOBS;

#[derive(Clone)]
pub struct Service {
    tools: Arc<tools::ProfileTools>,
    store: Store,
    sender: mpsc::Sender<Call>,
}
struct Call {
    command: Command,
    binding: Option<crate::providers::RenewalBinding>,
    response: oneshot::Sender<Reply>,
}
struct Active {
    cancel: CancellationToken,
    progress: watch::Receiver<Progress>,
    metrics: watch::Receiver<TransferMetrics>,
}
#[derive(Clone, PartialEq, Eq)]
struct BudgetStamp {
    policy_revision: u64,
    commitment: [u64; 3],
}
struct BudgetWait {
    stamp: BudgetStamp,
    revision: u64,
    generation: u64,
}
impl BudgetWait {
    fn still_blocked(&self, current: &BudgetStamp, head: &crate::store::CatalogCandidate) -> bool {
        self.revision == head.revision
            && self.generation == head.generation
            && self.stamp.policy_revision == current.policy_revision
            && current
                .commitment
                .iter()
                .zip(self.stamp.commitment)
                .all(|(current, previous)| *current >= previous)
    }
}
enum Completion {
    Transfer(Result<crate::engine::TransferOutcome, Problem>),
    Prepared(Result<Option<PublicationArtifact>, Problem>),
    Publication(Result<crate::file_identity::LocalFileIdentity, Problem>),
}
struct Finished {
    id: Uuid,
    generation: u64,
    completion: Completion,
}

impl Service {
    pub async fn start(
        store: Store,
    ) -> Result<(Self, tokio::task::JoinHandle<Result<(), Problem>>), Problem> {
        let engine = Engine::new()?;
        Self::start_engine(store, engine).await
    }
    #[cfg(any(test, feature = "bench-fixtures"))]
    pub async fn start_with_engine(
        store: Store,
        engine: Engine,
    ) -> Result<(Self, tokio::task::JoinHandle<Result<(), Problem>>), Problem> {
        Self::start_engine(store, engine).await
    }
    async fn start_engine(
        store: Store,
        engine: Engine,
    ) -> Result<(Self, tokio::task::JoinHandle<Result<(), Problem>>), Problem> {
        Self::start_engine_clock(store, engine, crate::clock::Clock::System).await
    }
    #[cfg(any(test, feature = "bench-fixtures"))]
    pub async fn start_with_test_clock(
        store: Store,
        engine: Engine,
        now_ms: std::sync::Arc<std::sync::atomic::AtomicI64>,
    ) -> Result<(Self, tokio::task::JoinHandle<Result<(), Problem>>), Problem> {
        Self::start_engine_clock(store, engine, crate::clock::Clock::Controlled(now_ms)).await
    }
    async fn start_engine_clock(
        store: Store,
        engine: Engine,
        clock: crate::clock::Clock,
    ) -> Result<(Self, tokio::task::JoinHandle<Result<(), Problem>>), Problem> {
        // The daemon holds its profile lock; an abandoned pre-acceptance ticket
        // has no worker or accepted identity and can now be released safely.
        store.clear_pending_acceptance().await?;
        let startup = store.startup_catalog().await?;
        let batches = store.load_batches().await?;
        let queues = store.load_queues().await?;
        let options = crate::options::Catalog {
            defaults: store.transfer_defaults().await?,
            profiles: store.load_transfer_profiles().await?,
        };
        for queue in &queues {
            options.resolve(queue, &Default::default(), OptionOrigin::Explicit)?;
        }
        let enqueue_order = startup.max_enqueue_order;
        let (limits, limits_revision) = store.limits().await?;
        let profile_admission_paused = store.profile_control().await?.admission_paused;
        let schedule = store.schedule().await?;
        engine.set_limits(&limits)?;
        engine.set_queue_caps(QueuePayloadCaps::new(
            queues
                .iter()
                .map(|q| (q.id, q.config.aggregate_bytes_per_second)),
        )?);
        let (sender, receiver) = mpsc::channel(64);
        let (checkpoint_sender, checkpoints) = mpsc::channel(8);
        let (reservation_sender, reservations) = mpsc::channel(8);
        let tools = Arc::new(tools::ProfileTools::new(
            store.profile_dir.clone(),
            store.database_path.clone(),
            engine.clone(),
        ));
        tools
            .set_transfers_paused(
                profile_admission_paused
                    || (schedule.enabled
                        && schedule.last_result
                            == liquid_protocol::schedule::ScheduleResult::NeedsReview),
            )
            .await?;
        tools.restore().await?;
        let service_store = store.clone();
        let actor = Actor {
            tools: tools.clone(),
            clock,
            schedule_enabled: schedule.enabled,
            schedule_blocks_admission: schedule.enabled
                && schedule.last_result == liquid_protocol::schedule::ScheduleResult::NeedsReview,
            next_schedule_check: tokio::time::Instant::now(),
            profile_admission_paused,
            store,
            engine,
            records: Vec::new(),
            recovery_after: None,
            recovery_pending: startup.recovery_pending,
            recovering_ids: Default::default(),
            recovery_exhausted: startup.recovery_pending == 0,
            batches,
            queues,
            options,
            admission: crate::queues::Admission::default(),
            enqueue_order,
            cursor: startup.cursor,
            receiver,
            active: HashMap::new(),
            tasks: JoinSet::new(),
            stopping: false,
            checkpoint_sender,
            checkpoints,
            reservation_sender,
            reservations,
            reservations_reconciled: false,
            budget_waits: HashMap::new(),
            limits,
            limits_revision,
        };
        let draining = tools.clone();
        let task = tokio::spawn(async move {
            let result = actor.run().await;
            draining.shutdown().await;
            result
        });
        let service = Self {
            sender,
            tools,
            store: service_store,
        };
        tools::ProfileTools::start_background(&service);
        Ok((service, task))
    }
    pub async fn call(&self, command: Command) -> Reply {
        match command {
            Command::Workflow(_)
            | Command::SetAppearance { .. }
            | Command::Automation(_)
            | Command::Torrent(_)
            | Command::FileTransfer(_)
            | Command::Upload(_)
            | Command::Sharing(_)
            | Command::Provider(_)
            | Command::Discover(_)
            | Command::Media(_) => self.tools.call(self, command).await,
            Command::Shutdown => {
                self.tools.close_admission();
                self.call_job(command).await
            }
            _ => self.call_job(command).await,
        }
    }
    pub(crate) async fn call_job(&self, command: Command) -> Reply {
        self.call_job_bound(command, None).await
    }
    pub(crate) async fn renewal_binding(
        &self,
        id: Uuid,
    ) -> Result<crate::providers::RenewalBinding, Problem> {
        match self.store.retained_job(id).await?.ok_or_else(not_found)? {
            crate::store::RetainedJob::Retired(_) => Err(library::retired_problem(id)),
            crate::store::RetainedJob::Job(record) => record.renewal_binding.ok_or_else(|| {
                Problem::new(
                    "provider_binding_missing",
                    "No hay una fuente de renovación registrada",
                    "Revisa una fuente de renovación para este trabajo",
                )
            }),
        }
    }
    pub(crate) async fn call_job_bound(
        &self,
        command: Command,
        binding: Option<crate::providers::RenewalBinding>,
    ) -> Reply {
        let (response, receive) = oneshot::channel();
        if self
            .sender
            .send(Call {
                command,
                binding,
                response,
            })
            .await
            .is_err()
        {
            return unavailable();
        }
        project_reply(receive.await.unwrap_or_else(|_| unavailable()))
    }
}
fn project_reply(mut reply: Reply) -> Reply {
    let projected = (|| -> Result<(), Problem> {
        match &mut reply {
            Reply::Job(job) => *job = crate::metadata::project_job(job)?,
            Reply::Snapshot(snapshot) => {
                for job in &mut snapshot.jobs {
                    *job = crate::metadata::project_job(job)?;
                }
            }
            Reply::Error(problem) => crate::metadata::project_problem(problem),
            Reply::Batch(batch) => {
                for entry in &mut batch.entries {
                    if let Some(problem) = &mut entry.problem {
                        crate::metadata::project_problem(problem);
                    }
                }
                if let Some(submission) = &mut batch.last_submission {
                    for result in &mut submission.results {
                        if let Some(problem) = &mut result.problem {
                            crate::metadata::project_problem(problem);
                        }
                    }
                }
            }
            _ => (), // Store projects Jobs, Library and Events before returning them.
        }
        Ok(())
    })();
    match projected {
        Ok(()) => reply,
        Err(problem) => Reply::Error(problem),
    }
}
fn unavailable() -> Reply {
    Reply::Error(Problem::new(
        "daemon_stopping",
        "El servicio se está cerrando",
        "Vuelve a conectar cuando termine",
    ))
}
fn profile_control_indeterminate() -> Problem {
    Problem::new(
        "profile_control_indeterminate",
        "La solicitud global se guardó, pero falló una operación posterior de almacenamiento",
        "El daemon está cerrando sus trabajadores; conserva la solicitud y consulta el mismo perfil al reiniciar antes de repetirla",
    )
}

struct Actor {
    tools: Arc<tools::ProfileTools>,
    clock: crate::clock::Clock,
    schedule_enabled: bool,
    schedule_blocks_admission: bool,
    next_schedule_check: tokio::time::Instant,
    /// Loaded from durable profile control before any ordinary admission.
    profile_admission_paused: bool,
    limits: GlobalLimits,
    limits_revision: u64,
    checkpoint_sender: mpsc::Sender<CheckpointUpdate>,
    checkpoints: mpsc::Receiver<CheckpointUpdate>,
    reservation_sender: mpsc::Sender<LedgerReservation>,
    reservations: mpsc::Receiver<LedgerReservation>,
    reservations_reconciled: bool,
    /// At most the96 current queue/priority heads. Never hydrate the catalog.
    budget_waits: HashMap<Uuid, BudgetWait>,
    store: Store,
    engine: Engine,
    records: Vec<StoredJob>,
    recovery_after: Option<u64>,
    recovery_pending: u64,
    recovering_ids: std::collections::HashSet<Uuid>,
    recovery_exhausted: bool,
    batches: Vec<StoredBatch>,
    queues: Vec<Queue>,
    options: crate::options::Catalog,
    admission: crate::queues::Admission,
    enqueue_order: u64,
    cursor: u64,
    receiver: mpsc::Receiver<Call>,
    active: HashMap<Uuid, Active>,
    tasks: JoinSet<Finished>,
    stopping: bool,
}
impl Actor {
    async fn pause_profile(
        &mut self,
        request_id: Uuid,
        expected_revision: u64,
    ) -> Result<Reply, Problem> {
        let owners = self.profile_owners();
        let accepted = self
            .store
            .pause_profile_at(request_id, expected_revision, owners, self.clock.now_ms()?)
            .await?;
        self.next_schedule_check = tokio::time::Instant::now();
        // Persisted admission fencing precedes every cancellation. A retry of
        // the same intention can complete any stop whose prior save failed.
        self.profile_admission_paused = accepted.admission_paused;
        self.tools
            .set_transfers_paused(self.profile_admission_paused || self.schedule_blocks_admission)
            .await?;
        match self.stop_profile_owners().await {
            Ok(control) => Ok(Reply::ProfileControl(control)),
            Err(_) => {
                self.stop();
                Err(profile_control_indeterminate())
            }
        }
    }
    fn profile_owners(&self) -> Vec<crate::store::ProfileOwner> {
        self.records
            .iter()
            .filter(|record| {
                self.active.contains_key(&record.job.id)
                    && matches!(
                        record.job.state,
                        JobState::Transferring
                            | JobState::Finalizing
                            | JobState::Pausing
                            | JobState::Cancelling
                    )
            })
            .map(|record| crate::store::ProfileOwner {
                id: record.job.id,
                generation: record.job.generation,
                revision: record.job.revision,
                publishing: record.job.state == JobState::Finalizing,
                individually_stopping: matches!(
                    record.job.state,
                    JobState::Pausing | JobState::Cancelling
                ),
            })
            .collect()
    }
    async fn stop_profile_owners(&mut self) -> Result<liquid_protocol::ProfileControl, Problem> {
        let ids: Vec<_> = self
            .records
            .iter()
            .filter(|record| {
                self.active.contains_key(&record.job.id)
                    && record.job.state == JobState::Transferring
            })
            .map(|record| record.job.id)
            .collect();
        for id in ids {
            let mut record = self.selected_record(id, None).await?;
            record.job.state = JobState::Pausing;
            record.job.revision = record
                .job
                .revision
                .checked_add(1)
                .ok_or_else(invalid_state)?;
            self.save_quiescent(record).await?;
            if let Some(active) = self.active.get(&id) {
                active.cancel.cancel();
            }
        }
        // This can still be Pausing. Only finished(), after disk/commit/close,
        // changes cohort members to Paused; the actor never waits on itself.
        self.store.profile_control().await
    }
    async fn continue_profile(
        &mut self,
        request_id: Uuid,
        expected_revision: u64,
    ) -> Result<Reply, Problem> {
        if self.profile_admission_paused && !self.active.is_empty() {
            return Err(Problem::new(
                "profile_control_pending",
                "La pausa todavía espera escrituras o publicación pendientes",
                "Espera la barrera indicada y vuelve a continuar; no se inician nuevas transferencias",
            ));
        }
        let control = self
            .store
            .continue_profile_at(request_id, expected_revision, self.clock.now_ms()?)
            .await?;
        self.profile_admission_paused = control.admission_paused;
        self.tools
            .set_transfers_paused(self.profile_admission_paused || self.schedule_blocks_admission)
            .await?;
        self.next_schedule_check = tokio::time::Instant::now();
        // The bounded transaction may have requeued cold cohort members.
        // Keep live owners only; never overlay those durable rows with an old
        // unowned cache entry or reuse a pre-transaction FIFO counter.
        self.records
            .retain(|record| self.active.contains_key(&record.job.id));
        let startup = match self.store.startup_catalog().await {
            Ok(startup) => startup,
            Err(_) => {
                self.stop();
                return Err(profile_control_indeterminate());
            }
        };
        self.enqueue_order = self.enqueue_order.max(startup.max_enqueue_order);
        self.cursor = startup.cursor;
        Ok(Reply::ProfileControl(control))
    }
    fn selected_queue(&self, id: Uuid, revision: u64) -> Result<Queue, Problem> {
        let queue = self
            .queues
            .iter()
            .find(|queue| queue.id == id)
            .cloned()
            .ok_or_else(crate::queues::missing)?;
        if queue.revision != revision {
            return Err(crate::queues::conflict());
        }
        Ok(queue)
    }
    // Prepare the complete bounded policy before SQLite commits. Only an
    // accepted mutation publishes it, synchronously before its acknowledgement.
    fn updated_queue_caps(
        &self,
        id: Uuid,
        config: Option<&QueueConfig>,
    ) -> Result<QueuePayloadCaps, Problem> {
        QueuePayloadCaps::new(
            self.queues
                .iter()
                .filter(|q| q.id != id)
                .map(|q| (q.id, q.config.aggregate_bytes_per_second))
                .chain(config.map(|c| (id, c.aggregate_bytes_per_second))),
        )
    }
    fn install_queue(&mut self, queue: Queue) {
        if let Some(old) = self.queues.iter_mut().find(|old| old.id == queue.id) {
            *old = queue;
        } else {
            self.queues.push(queue);
        }
    }
    async fn queue_summaries(&self) -> Result<Vec<QueueSummary>, Problem> {
        let counts = self.store.catalog_queue_counts().await?;
        self.queues
            .iter()
            .map(|queue| {
                let resolved =
                    self.options
                        .resolve(queue, &Default::default(), OptionOrigin::Explicit)?;
                let owners: Vec<_> = self
                    .records
                    .iter()
                    .filter(|r| {
                        r.job.placement.queue_id == queue.id && self.active.contains_key(&r.job.id)
                    })
                    .collect();
                let counted = counts.iter().find(|count| count.queue_id == queue.id);
                let queued_owners = u64::try_from(
                    owners
                        .iter()
                        .filter(|record| record.job.state == JobState::Queued)
                        .count(),
                )
                .map_err(|_| invalid_state())?;
                let waiting = counted
                    .map_or(0, |count| count.queued)
                    .checked_sub(queued_owners)
                    .ok_or_else(invalid_state)?;
                Ok(QueueSummary {
                    queue: queue.clone(),
                    active: u16::try_from(owners.len()).map_err(|_| invalid_state())?,
                    waiting: u16::try_from(waiting).map_err(|_| invalid_state())?,
                    held: u16::try_from(counted.map_or(0, |count| count.held))
                        .map_err(|_| invalid_state())?,
                    effective_policy: resolved.policy.clone(),
                    policy_origin: resolved.origins.summary(),
                    resolved: Some(resolved),
                })
            })
            .collect()
    }
    async fn save(&mut self, record: StoredJob) -> Result<(), Problem> {
        self.save_with_scope(record, false).await
    }
    async fn save_quiescent(&mut self, record: StoredJob) -> Result<(), Problem> {
        self.save_with_scope(record, true).await
    }
    async fn save_with_scope(
        &mut self,
        mut record: StoredJob,
        quiescent: bool,
    ) -> Result<(), Problem> {
        if record.job.state == JobState::Queued
            && self
                .store
                .retained_job(record.job.id)
                .await?
                .and_then(|old| old.into_job())
                .is_some_and(|old| old.job.state != JobState::Queued)
        {
            record.job.placement.order = self
                .enqueue_order
                .checked_add(1)
                .ok_or_else(invalid_state)?;
        }
        if !has_transfer_activity(&record.job.state) {
            record.job.metrics = TransferMetrics::default();
        }
        let (record, cursor) = if quiescent {
            self.store.update_quiescent(record).await?
        } else {
            self.store.update(record).await?
        };
        self.enqueue_order = self.enqueue_order.max(record.job.placement.order);
        self.cursor = cursor;
        if let Some(existing) = self
            .records
            .iter_mut()
            .find(|item| item.job.id == record.job.id)
        {
            *existing = record;
        }
        Ok(())
    }
    async fn recover(&mut self) -> Result<(), Problem> {
        if self.recovery_exhausted || self.active.len() >= usize::from(self.limits.active_jobs) {
            return Ok(());
        }
        let page = self.store.recovery_page(self.recovery_after).await?;
        let mut processed_all = true;
        for entry in page.entries {
            if self.active.len() >= usize::from(self.limits.active_jobs) {
                processed_all = false;
                break;
            }
            let mut record = entry.record;
            self.recovery_after = Some(entry.ordinal);
            // Runtime telemetry never survives a daemon restart. It describes
            // current workers, not the speed or policy of a previous attempt.
            let had_metrics = record.job.metrics != TransferMetrics::default();
            record.job.metrics = TransferMetrics::default();
            if record.job.state == JobState::Finalizing {
                self.pin(record.clone())?;
                self.recovering_ids.insert(record.job.id);
                self.spawn_publication(record, true);
                continue;
            } else if matches!(
                record.job.state,
                JobState::Transferring | JobState::Cancelling | JobState::Pausing
            ) {
                record.job.state = JobState::Interrupted;
                record.job.revision += 1;
                record.job.received = record.checkpoint.as_ref().map_or(0, |p| p.durable_bytes);
                record.job.durable_bytes = record.job.received;
                record.job.resumable = record
                    .checkpoint
                    .as_ref()
                    .is_some_and(|p| p.representation.is_some());
                record.job.problem = Some(Problem::new(
                    "interrupted",
                    "La transferencia se interrumpió",
                    "Reanuda si existe un checkpoint compatible, o reinicia conservando el temporal anterior",
                ));
                self.save_quiescent(record).await?;
            } else if had_metrics {
                // Also sanitize already-paused/terminal legacy records, without
                // changing their control revision or pretending to resume them.
                self.save(record).await?;
            }
            self.recovery_pending = self
                .recovery_pending
                .checked_sub(1)
                .ok_or_else(invalid_state)?;
        }
        if processed_all && page.next.is_none() {
            self.recovery_exhausted = true;
        }
        if self.recovery_exhausted && self.recovering_ids.is_empty() {
            self.recovery_pending = 0;
        }
        Ok(())
    }
    async fn run(mut self) -> Result<(), Problem> {
        let result = self.run_loop().await;
        // A failed SQLite commit or worker panic must not drop/abort another
        // transfer while its non-cancellable disk worker is still writing.
        self.stop();
        // Do not deadlock a disk worker waiting for an actor that exited its loop.
        crate::checkpoint::reject_pending(&mut self.checkpoints).await;
        crate::checkpoint::reject_reservations(&mut self.reservations).await;
        while let Some(joined) = self.tasks.join_next().await {
            if let Ok(finished) = joined {
                let _ = self.finished(finished).await;
            }
        }
        result
    }
    async fn run_loop(&mut self) -> Result<(), Problem> {
        let mut tick = tokio::time::interval(Duration::from_millis(250));
        loop {
            if !self.stopping && self.recovery_pending > 0 {
                self.recover().await?;
            }
            if !self.stopping && self.recovery_pending == 0 {
                if !self.reservations_reconciled {
                    self.store.reconcile_reservations().await?;
                    self.reservations_reconciled = true;
                }
                if self.schedule_enabled && tokio::time::Instant::now() >= self.next_schedule_check
                {
                    self.reconcile_schedule().await?;
                }
                self.admit().await?;
            }
            if self.stopping && self.active.is_empty() {
                break;
            }
            tokio::select! {
                Some(reservation) = self.reservations.recv() => {
                    let result = if !self.stopping && self.active.contains_key(&reservation.id)
                        && self.records.iter().any(|record| record.job.id == reservation.id && record.job.generation == reservation.generation)
                    {
                        self.store.reserve_ledger(reservation.id, reservation.generation, reservation.total).await
                    } else {
                        Err(invalid_state())
                    };
                    let _ = reservation.ack.send(result);
                }
                Some(update) = self.checkpoints.recv() => {
                    let result = self.commit_checkpoint(update.id, update.generation, update.point, &update.blocks, update.reset_blocks).await;
                    let fatal = result.as_ref().err().filter(|error| error.code != "checkpoint_rejected").cloned();
                    let _ = update.ack.send(result);
                    if let Some(error) = fatal { return Err(error); }
                }
                message = self.receiver.recv(), if !self.stopping => {
                    match message {
                        Some(Call { command, binding, response }) => {
                            let result = self.command_with_binding(command,binding).await.unwrap_or_else(Reply::Error);
                            let _ = response.send(result);
                        }
                        None => self.stop(),
                    }
                }
                joined = self.tasks.join_next(), if !self.tasks.is_empty() => {
                    match joined {
                        Some(Ok(finished)) => {
                            self.finished(finished).await?;
                            self.next_schedule_check = tokio::time::Instant::now();
                        }
                        Some(Err(_)) => { self.stop(); return Err(Problem::new("worker_panic", "Un worker terminó inesperadamente", "Reinicia Liquid para reconciliar el trabajo")); }
                        None => (),
                    }
                }
                _ = tick.tick() => self.sample(),
            }
        }
        Ok(())
    }
    fn sample(&mut self) {
        let waits = self.engine.payload_waits();
        for record in &mut self.records {
            if has_transfer_activity(&record.job.state)
                && let Some(active) = self.active.get(&record.job.id)
            {
                let progress = active.progress.borrow();
                record.job.received = progress.received.max(record.job.durable_bytes);
                record.job.total = progress.total;
                record.job.metrics = active.metrics.borrow().clone();
                if let Some(wait) = waits.get(&record.job.id) {
                    record.job.metrics.reason = wait.code().into();
                }
            } else {
                record.job.metrics = TransferMetrics::default();
            }
        }
    }
    fn stop(&mut self) {
        self.stopping = true;
        for active in self.active.values() {
            active.cancel.cancel();
        }
    }
    async fn commit_checkpoint(
        &mut self,
        id: Uuid,
        generation: u64,
        point: crate::checkpoint::Checkpoint,
        blocks: &[crate::store::BlockRecord],
        reset_blocks: bool,
    ) -> Result<(), Problem> {
        let rejected = || {
            Problem::new(
                "checkpoint_rejected",
                "Checkpoint incompatible con la generación activa",
                "Conserva el estado para diagnóstico",
            )
        };
        let mut record = self
            .records
            .iter()
            .find(|r| r.job.id == id)
            .cloned()
            .ok_or_else(rejected)?;
        let reset = reset_blocks
            && point.segmented
            && point.durable_bytes == 0
            && point.ledger_generation == Some(generation)
            && point.recovery_generation
                == record
                    .checkpoint
                    .as_ref()
                    .and_then(|old| old.recovery_generation.or(old.ledger_generation))
            && record
                .checkpoint
                .as_ref()
                .is_none_or(|old| old.ledger_generation != Some(generation));
        let final_segmented_hash = point.segmented
            && point.recovery_generation.is_none()
            && point
                .representation
                .as_ref()
                .is_some_and(|r| point.durable_bytes == r.metadata.total);
        if record.job.generation != generation
            || !self.active.contains_key(&id)
            || !matches!(
                record.job.state,
                JobState::Transferring | JobState::Pausing | JobState::Cancelling
            )
            || point.prefix_sha256.len() != 64
            || (reset_blocks && !reset)
            || (point.segmented && point.ledger_generation != Some(generation))
            || (!point.segmented
                && (!blocks.is_empty() || reset_blocks || point.recovery_generation.is_some()))
            || !point.prefix_sha256.bytes().all(|c| c.is_ascii_hexdigit())
            || point
                .representation
                .as_ref()
                .is_some_and(|r| point.durable_bytes > r.metadata.total)
            || record.checkpoint.as_ref().is_some_and(|old| {
                (!reset && point.durable_bytes < old.durable_bytes)
                    || (!reset
                        && point.recovery_generation.is_some()
                        && point.recovery_generation != old.recovery_generation)
                    || (point.durable_bytes == old.durable_bytes
                        && point.prefix_sha256 != old.prefix_sha256
                        && !final_segmented_hash
                        && !reset)
                    || point.file_identity != old.file_identity
                    || point.representation != old.representation
            })
        {
            return Err(rejected());
        }
        record.job.durable_bytes = point.durable_bytes;
        record.job.received = if reset {
            0
        } else {
            record.job.received.max(point.durable_bytes)
        };
        record.job.resumable = point.representation.is_some();
        if let Some(identity) = &point.representation {
            record.job.total = Some(identity.metadata.total);
        }
        record.representation = point.representation.clone();
        let segmented = point.segmented;
        record.checkpoint = Some(point);
        // A checkpoint advances the durable event cursor, not the control
        // revision. Otherwise ordinary progress races every Pause/Cancel from
        // a 4-Hz snapshot. State, configuration and generation changes still
        // invalidate stale user intentions through the control revision.
        if segmented {
            let (record, cursor) = self
                .store
                .update_blocks(record, blocks.to_vec(), reset_blocks)
                .await?;
            self.cursor = cursor;
            if let Some(existing) = self.records.iter_mut().find(|item| item.job.id == id) {
                *existing = record;
            }
            Ok(())
        } else {
            self.save(record).await
        }
    }
    async fn selected_record(&self, id: Uuid, revision: Option<u64>) -> Result<StoredJob, Problem> {
        let stored = match self.store.retained_job(id).await?.ok_or_else(not_found)? {
            crate::store::RetainedJob::Retired(_) => return Err(library::retired_problem(id)),
            crate::store::RetainedJob::Job(record) => *record,
        };
        let record = self
            .records
            .iter()
            .find(|record| record.job.id == id && record.job.revision >= stored.job.revision)
            .cloned()
            .unwrap_or(stored);
        if revision.is_some_and(|revision| revision != record.job.revision) {
            return Err(Problem::new(
                "revision_conflict",
                "El trabajo cambió desde la selección",
                "Actualiza la vista y vuelve a intentarlo",
            ));
        }
        Ok(record)
    }
    fn pin(&mut self, record: StoredJob) -> Result<(), Problem> {
        if let Some(existing) = self
            .records
            .iter_mut()
            .find(|old| old.job.id == record.job.id)
        {
            *existing = record;
        } else {
            if self.records.len() >= liquid_protocol::catalog::MAX_HOT_JOBS {
                return Err(Problem::new(
                    "resident_capacity",
                    "Los trabajadores residentes están ocupados",
                    "Espera sus barreras; ningún propietario se expulsa",
                ));
            }
            self.records.push(record);
        }
        Ok(())
    }
    fn selected_batch(&self, id: Uuid) -> Result<StoredBatch, Problem> {
        self.batch_ref(id).cloned()
    }
    fn batch_ref(&self, id: Uuid) -> Result<&StoredBatch, Problem> {
        self.batches
            .iter()
            .find(|batch| batch.id == id)
            .ok_or_else(|| {
                batch::problem(
                    "batch_not_found",
                    "El lote no está disponible",
                    "Actualiza la lista de Enlaces; no se han borrado sus trabajos",
                )
            })
    }
    fn install_batch(&mut self, batch: StoredBatch) {
        if let Some(previous) = self.batches.iter_mut().find(|old| old.id == batch.id) {
            *previous = batch;
        } else {
            self.batches.push(batch);
        }
    }
    async fn replay_batch_creation(
        &mut self,
        key: Uuid,
        fingerprint: &str,
    ) -> Result<Option<Reply>, Problem> {
        let Some(previous) = self.store.batch_by_create_key(key).await? else {
            return Ok(None);
        };
        if previous.create_fingerprint != fingerprint {
            return Err(batch::problem(
                "idempotency_conflict",
                "La clave pertenece a otro lote",
                "Repite los mismos parámetros o crea una intención con otra clave",
            ));
        }
        if previous.removed {
            return Err(batch::problem(
                "batch_removed",
                "El lote fue retirado",
                "Crea una nueva intención; sus trabajos anteriores siguen separados",
            ));
        }
        let reply = Reply::Batch(self.batch_view(&previous).await?);
        self.install_batch(previous);
        Ok(Some(reply))
    }
    #[cfg(test)]
    async fn command(&mut self, command: Command) -> Result<Reply, Problem> {
        self.command_with_binding(command, None).await
    }
    async fn command_with_binding(
        &mut self,
        command: Command,
        binding: Option<crate::providers::RenewalBinding>,
    ) -> Result<Reply, Problem> {
        if self.recovery_pending > 0
            && !matches!(
                &command,
                Command::List
                    | Command::GetProfileControl
                    | Command::GetSchedule
                    | Command::PreviewSchedule { .. }
                    | Command::ListJobs { .. }
                    | Command::ListLibrary { .. }
                    | Command::Inspect { .. }
                    | Command::InspectBatch { .. }
                    | Command::InspectPackages { .. }
                    | Command::InspectBatchOrigin { .. }
                    | Command::ArtifactTarget { .. }
                    | Command::Observe { .. }
                    | Command::Shutdown
            )
        {
            return Err(Problem::new(
                "recovering",
                "El perfil está reconciliando trabajos anteriores",
                "Espera la recuperación indicada en Descargas; puedes consultar registros o cerrar el daemon sin repetir la operación",
            ));
        }
        if matches!(
            &command,
            Command::ListLibrary { .. }
                | Command::RetireRecord { .. }
                | Command::ArtifactTarget { .. }
        ) {
            return self.library_command(command).await;
        }
        self.sample();
        match command {
            Command::Workflow(_)
            | Command::SetAppearance { .. }
            | Command::Automation(_)
            | Command::Torrent(_)
            | Command::FileTransfer(_)
            | Command::Upload(_)
            | Command::Sharing(_)
            | Command::Provider(_)
            | Command::Discover(_)
            | Command::Media(_) => Err(Problem::new(
                "invalid_route",
                "Operación fuera de la cola HTTP",
                "Actualiza el cliente y el daemon",
            )),
            Command::BrowserCapture { identity, action } => {
                self.browser_capture(identity, action).await
            }
            Command::ControlSelection {
                request_id,
                action,
                targets,
            } => self.control_selection(request_id, action, targets).await,
            Command::GetSchedule => Ok(Reply::Schedule(self.store.schedule().await?)),
            Command::PreviewSchedule {
                request_id,
                spec,
                limit,
            } => Ok(Reply::SchedulePreview(
                self.store
                    .preview_schedule(request_id, spec, self.clock.now_ms()?, limit)
                    .await?,
            )),
            Command::UpdateSchedule {
                request_id,
                expected_revision,
                change,
            } => {
                self.update_schedule(request_id, expected_revision, change)
                    .await
            }
            Command::GetProfileControl => {
                Ok(Reply::ProfileControl(self.store.profile_control().await?))
            }
            Command::PauseProfile {
                request_id,
                expected_revision,
            } => self.pause_profile(request_id, expected_revision).await,
            Command::ContinueProfile {
                request_id,
                expected_revision,
            } => self.continue_profile(request_id, expected_revision).await,
            command @ (Command::CreateTransferProfile { .. }
            | Command::PatchTransferProfile { .. }
            | Command::RemoveTransferProfile { .. }
            | Command::SetTransferDefaults { .. }
            | Command::PreviewOptions { .. }
            | Command::PreviewJobOptions { .. }
            | Command::PreviewBatchOptions { .. }
            | Command::ApplyJobOptions { .. }) => self.transfer_command(command).await,
            Command::CreateBatchToQueue {
                text,
                directory,
                name,
                idempotency_key,
                options,
            } => {
                let input = (
                    text.clone(),
                    directory.clone(),
                    name.clone(),
                    options.clone(),
                );
                let (fingerprint, legacy) = tokio::task::spawn_blocking(move || {
                    Ok::<_, Problem>((
                        batch::configured_fingerprint(&input.0, &input.1, &input.2, &input.3)?,
                        batch::configured_legacy_fingerprint(
                            &input.0, &input.1, &input.2, &input.3,
                        )?,
                    ))
                })
                .await
                .map_err(|_| disk_problem())??;
                let replay = match self
                    .replay_batch_creation(idempotency_key, &fingerprint)
                    .await
                {
                    Err(problem) if problem.code == "idempotency_conflict" && legacy.is_some() => {
                        self.replay_batch_creation(
                            idempotency_key,
                            &legacy.expect("checked projection"),
                        )
                        .await?
                    }
                    result => result?,
                };
                if let Some(reply) = replay {
                    return Ok(reply);
                }
                let queue = self.selected_queue(
                    options.selection.queue_id,
                    options.selection.expected_revision,
                )?;
                if options.patch.is_some()
                    || (options.fields.is_some() && options.policy_override.is_some())
                {
                    return Err(invalid_state());
                }
                let resolved = if let Some(fields) = &options.fields {
                    self.options
                        .validate_stamp(&queue, options.configuration_stamp.as_ref())?;
                    Some(
                        self.options
                            .resolve(&queue, fields, OptionOrigin::Explicit)?,
                    )
                } else {
                    if self.options.requires_fields(&queue) {
                        return Err(crate::options::preview_required());
                    }
                    None
                };
                let prepared = tokio::task::spawn_blocking(move || {
                    if let Some(resolved) = resolved {
                        batch::create_to_queue_resolved(
                            text,
                            directory,
                            name,
                            idempotency_key,
                            options,
                            resolved,
                            fingerprint,
                        )
                    } else {
                        batch::create_to_queue(
                            text,
                            directory,
                            name,
                            idempotency_key,
                            options,
                            queue,
                            fingerprint,
                        )
                    }
                })
                .await
                .map_err(|_| disk_problem())??;
                let saved = self.store.create_batch(prepared).await?;
                let reply = Reply::Batch(self.batch_view(&saved).await?);
                self.install_batch(saved);
                Ok(reply)
            }
            Command::ConfigureBatchQueue {
                id,
                expected_revision,
                options,
                inherit_directory,
            } => {
                let current = self.selected_batch(id)?;
                if current.revision != expected_revision {
                    return Err(batch::revision_conflict());
                }
                let queue = self.selected_queue(
                    options.selection.queue_id,
                    options.selection.expected_revision,
                )?;
                if (options.fields.is_some() && options.patch.is_some())
                    || ((options.fields.is_some() || options.patch.is_some())
                        && options.policy_override.is_some())
                {
                    return Err(invalid_state());
                }
                let resolved = if options.fields.is_some() || options.patch.is_some() {
                    self.options
                        .validate_stamp(&queue, options.configuration_stamp.as_ref())?;
                    Some(self.options.resolve(
                        &queue,
                        options.fields.as_ref().unwrap_or(&Default::default()),
                        OptionOrigin::Explicit,
                    )?)
                } else {
                    if self.options.requires_fields(&queue) {
                        return Err(crate::options::preview_required());
                    }
                    None
                };
                let changed = tokio::task::spawn_blocking(move || {
                    if let Some(resolved) = resolved {
                        batch::configure_queue_resolved(
                            current,
                            options,
                            inherit_directory,
                            resolved,
                        )
                    } else {
                        batch::configure_queue(current, options, inherit_directory, queue)
                    }
                })
                .await
                .map_err(|_| disk_problem())??;
                let saved = self.store.save_batch(changed, expected_revision).await?;
                let reply = Reply::Batch(self.batch_view(&saved).await?);
                self.install_batch(saved);
                Ok(reply)
            }
            Command::CreateQueue {
                config,
                idempotency_key,
            } => {
                let (fingerprint, legacy) = transfer_options::queue_fingerprints(&config)?;
                let replay = match self
                    .store
                    .queue_by_create_key(idempotency_key, fingerprint.clone())
                    .await
                {
                    Err(problem) if problem.code == "idempotency_conflict" && legacy.is_some() => {
                        self.store
                            .queue_by_create_key(
                                idempotency_key,
                                legacy.expect("checked projection"),
                            )
                            .await?
                    }
                    result => result?,
                };
                if let Some(saved) = replay {
                    return Ok(Reply::Queue(saved));
                }
                let config = tokio::task::spawn_blocking(move || prepare_queue_config(config))
                    .await
                    .map_err(|_| disk_problem())??;
                let id = Uuid::new_v4();
                let caps = self.updated_queue_caps(id, Some(&config))?;
                let saved = self
                    .store
                    .create_queue(
                        Queue {
                            id,
                            revision: 1,
                            config,
                        },
                        idempotency_key,
                        fingerprint,
                    )
                    .await?;
                self.engine.set_queue_caps(caps);
                self.install_queue(saved.clone());
                Ok(Reply::Queue(saved))
            }
            Command::PatchQueue {
                id,
                expected_revision,
                config,
            } => {
                self.selected_queue(id, expected_revision)?;
                let config = tokio::task::spawn_blocking(move || prepare_queue_config(config))
                    .await
                    .map_err(|_| disk_problem())??;
                let caps = self.updated_queue_caps(id, Some(&config))?;
                let saved = self
                    .store
                    .save_queue(
                        Queue {
                            id,
                            revision: expected_revision.checked_add(1).ok_or_else(invalid_state)?,
                            config,
                        },
                        expected_revision,
                    )
                    .await?;
                self.engine.set_queue_caps(caps);
                self.install_queue(saved.clone());
                Ok(Reply::Queue(saved))
            }
            Command::RemoveQueue {
                id,
                expected_revision,
            } => {
                let caps = self.updated_queue_caps(id, None)?;
                self.store.remove_queue(id, expected_revision).await?;
                self.engine.set_queue_caps(caps);
                self.queues.retain(|queue| queue.id != id);
                Ok(Reply::QueueRemoved { id })
            }
            Command::AddToQueue {
                start_mode,
                url,
                idempotency_key,
                expected_sha256,
                options,
            } => {
                let copy = (url.clone(), expected_sha256.clone(), options.clone());
                let (fingerprint, legacy_fingerprint) = tokio::task::spawn_blocking(move || {
                    let reference = copy.1.as_deref().map(normalize_sha256).transpose()?;
                    // The revision is an optimistic precondition, not a new
                    // intention. CLI may freshly observe it on a lost-ACK retry.
                    let requested = copy.2;
                    let old = |policy: &Option<TransferPolicy>| -> Result<String, Problem> {
                        Ok(format!(
                            "queue-add-v1:{}",
                            hex_digest(
                                &serde_json::to_vec(&(
                                    start_mode,
                                    &copy.0,
                                    &reference,
                                    requested.selection.queue_id,
                                    requested.priority,
                                    &requested.destination,
                                    policy
                                ))
                                .map_err(|_| invalid_state())?
                            )
                        ))
                    };
                    if let Some(fields) = &requested.fields {
                        if requested.policy_override.is_some() {
                            return Err(invalid_state());
                        }
                        let legacy = crate::options::legacy_policy(fields)
                            .map(|policy| old(&policy))
                            .transpose()?;
                        let encoded = serde_json::to_vec(&(
                            start_mode,
                            &copy.0,
                            &reference,
                            requested.selection.queue_id,
                            requested.priority,
                            &requested.destination,
                            fields,
                        ))
                        .map_err(|_| invalid_state())?;
                        Ok((
                            format!("queue-add-fields-v1:{}", hex_digest(&encoded)),
                            legacy,
                        ))
                    } else {
                        Ok::<_, Problem>((old(&requested.policy_override)?, None))
                    }
                })
                .await
                .map_err(|_| disk_problem())??;
                // Resolve durable intent before reading a newer configuration or filesystem.
                let replay = match self
                    .store
                    .job_by_key(idempotency_key, fingerprint.clone())
                    .await
                {
                    Err(problem)
                        if problem.code == "idempotency_conflict"
                            && legacy_fingerprint.is_some() =>
                    {
                        self.store
                            .job_by_key(
                                idempotency_key,
                                legacy_fingerprint.expect("checked projection"),
                            )
                            .await?
                    }
                    result => result?,
                };
                if let Some(record) = replay {
                    return match record {
                        crate::store::RetainedJob::Job(record) => Ok(Reply::Job(
                            self.selected_record(record.job.id, None).await?.job,
                        )),
                        crate::store::RetainedJob::Retired(receipt) => {
                            Ok(Reply::RetiredRecord(receipt))
                        }
                    };
                }
                let queue = self.selected_queue(
                    options.selection.queue_id,
                    options.selection.expected_revision,
                )?;
                let resolved = if let Some(fields) = &options.fields {
                    self.options
                        .validate_stamp(&queue, options.configuration_stamp.as_ref())?;
                    Some(
                        self.options
                            .resolve(&queue, fields, OptionOrigin::Explicit)?,
                    )
                } else {
                    if self.options.requires_fields(&queue) {
                        return Err(crate::options::preview_required());
                    }
                    None
                };
                validate_new_url(&url)?;
                self.store.begin_acceptance(idempotency_key).await?;
                let prepared = async {
                    let order = self
                        .enqueue_order
                        .checked_add(1)
                        .ok_or_else(invalid_state)?;
                    let (record, _) = tokio::task::spawn_blocking(move || {
                        let (destination, policy, placement) = if let Some(resolved) = resolved {
                            let (destination, directory_origin) =
                                crate::queues::destination(&options.destination, &resolved)?;
                            let placement = liquid_protocol::queues::QueuePlacement {
                                queue_id: queue.id,
                                priority: options.priority,
                                order,
                                policy_origin: resolved.origins.summary(),
                                policy_origins: Some(resolved.origins),
                                directory_origin,
                            };
                            (destination, resolved.policy, placement)
                        } else {
                            crate::queues::resolve(&queue, &options, order)?
                        };
                        let (mut record, legacy_fingerprint) =
                            prepare_add(start_mode, url, destination, expected_sha256, policy)?;
                        record.job.placement = placement;
                        Ok::<_, Problem>((record, legacy_fingerprint))
                    })
                    .await
                    .map_err(|_| disk_problem())??;
                    self.store
                        .insert(record, idempotency_key, fingerprint)
                        .await
                }
                .await;
                self.store.release_acceptance(idempotency_key).await?;
                let (record, cursor) = prepared?;
                self.cursor = cursor;
                self.enqueue_order = self.enqueue_order.max(record.job.placement.order);
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            Command::SetJobQueue {
                id,
                expected_revision,
                selection,
                priority,
                inherit_policy,
            } => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if self.active.contains_key(&id)
                    || !matches!(
                        record.job.state,
                        JobState::Held
                            | JobState::Queued
                            | JobState::Paused
                            | JobState::Interrupted
                            | JobState::Failed
                            | JobState::Completed
                            | JobState::Cancelled
                    )
                    || (inherit_policy
                        && matches!(record.job.state, JobState::Completed | JobState::Cancelled))
                {
                    return Err(invalid_state());
                }
                let queue = self.selected_queue(selection.queue_id, selection.expected_revision)?;
                if inherit_policy && self.options.requires_fields(&queue) {
                    return Err(Problem::new(
                        "options_preview_required",
                        "La herencia por campo requiere vista previa",
                        "Mueve conservando la política y aplica o restablece campos desde Opciones",
                    ));
                }
                record.job.placement.queue_id = queue.id;
                record.job.placement.priority = priority;
                record.job.placement.order = self
                    .enqueue_order
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                if inherit_policy {
                    record.job.policy = queue.effective_policy();
                    record.job.placement.policy_origin = queue.policy_origin();
                    record.job.placement.policy_origins = None;
                }
                record.job.revision += 1;
                self.save(record.clone()).await?;
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            Command::CreateBatch {
                text,
                directory,
                name,
                idempotency_key,
            } => {
                if text.len() > liquid_protocol::batch::MAX_BATCH_TEXT_BYTES
                    || name.len() > liquid_protocol::batch::MAX_BATCH_NAME_BYTES
                {
                    return Err(batch::problem(
                        "invalid_batch",
                        "El lote excede el límite de entrada",
                        "Usa hasta64KiB de texto y128 bytes en el nombre",
                    ));
                }
                let fingerprint = batch::fingerprint(&text, &directory, &name);
                if let Some(reply) = self
                    .replay_batch_creation(idempotency_key, &fingerprint)
                    .await?
                {
                    return Ok(reply);
                }
                let prepared = tokio::task::spawn_blocking(move || {
                    batch::create(text, directory, name, idempotency_key)
                })
                .await
                .map_err(|_| disk_problem())??;
                let saved = self.store.create_batch(prepared).await?;
                let reply = Reply::Batch(self.batch_view(&saved).await?);
                self.install_batch(saved);
                Ok(reply)
            }
            command @ (Command::InspectPackages { .. }
            | Command::EditPackages { .. }
            | Command::InspectBatchOrigin { .. }) => self.package_command(command).await,
            Command::InspectBatch { id } => Ok(Reply::Batch(
                self.batch_view(&self.selected_batch(id)?).await?,
            )),
            Command::PatchBatch {
                id,
                expected_revision,
                entries,
            } => {
                let current = self.selected_batch(id)?;
                if current.revision != expected_revision {
                    return Err(batch::revision_conflict());
                }
                let changed = tokio::task::spawn_blocking(move || batch::patch(current, entries))
                    .await
                    .map_err(|_| disk_problem())??;
                let saved = self.store.save_batch(changed, expected_revision).await?;
                let reply = Reply::Batch(self.batch_view(&saved).await?);
                self.install_batch(saved);
                Ok(reply)
            }
            Command::SubmitBatch {
                id,
                expected_revision,
                start_mode,
            } => {
                let current = self.selected_batch(id)?;
                // Replay is resolved by the store before selection, revision or
                // filesystem validation. Never reinterpret a stale intention.
                let replay = current
                    .last_submission
                    .as_ref()
                    .is_some_and(|last| last.expected_revision == expected_revision)
                    || current.revision != expected_revision;
                let funding = if replay {
                    None
                } else {
                    Some(
                        self.store
                            .begin_batch_acceptance(id, expected_revision, start_mode)
                            .await?,
                    )
                };
                let planned = async {
                    let mut plan = if replay {
                        BatchSubmissionPlan {
                            id,
                            expected_revision,
                            start_mode,
                            entries: Vec::new(),
                        }
                    } else {
                        let funding = funding.as_ref().ok_or_else(invalid_state)?;
                        let quota_rejected: HashMap<_, _> =
                            funding.rejected.iter().cloned().collect();
                        if current.entries.iter().any(|entry| {
                            entry.selected
                                && entry.job_id.is_none()
                                && !funding.funded.contains(&entry.id)
                                && !quota_rejected.contains_key(&entry.id)
                        }) {
                            return Err(invalid_state());
                        }
                        let references = self
                            .store
                            .batch_references(
                                current
                                    .entries
                                    .iter()
                                    .filter_map(|entry| entry.job_id)
                                    .collect(),
                            )
                            .await?;
                        let jobs: Vec<_> = references
                            .into_iter()
                            .filter_map(crate::store::RetainedJob::into_job)
                            .collect();
                        let probes = current
                            .entries
                            .iter()
                            .map(|entry| crate::store::LiteralProbe {
                                entry_id: entry.id,
                                url: entry.url.clone(),
                                destination: entry.destination.clone(),
                                exclude_job_id: entry.job_id,
                            })
                            .collect();
                        let blocked = self
                            .store
                            .literal_matches(probes)
                            .await?
                            .into_iter()
                            .filter(|found| found.destination_blocker.is_some())
                            .map(|found| found.entry_id)
                            .collect();
                        tokio::task::spawn_blocking(move || {
                            batch::plan_with_constraints(
                                &current,
                                &jobs,
                                expected_revision,
                                start_mode,
                                &blocked,
                                &quota_rejected,
                            )
                        })
                        .await
                        .map_err(|_| disk_problem())??
                    };
                    let mut order = self.enqueue_order;
                    for entry in &mut plan.entries {
                        if let BatchPlannedEntry::New { record, .. }
                        | BatchPlannedEntry::Start { record, .. } = entry
                        {
                            order = order.checked_add(1).ok_or_else(invalid_state)?;
                            record.job.placement.order = order;
                        }
                    }
                    self.store.submit_batch(plan).await
                }
                .await;
                if !replay {
                    self.store.release_acceptance(id).await?;
                }
                let committed = planned?;
                self.cursor = committed.cursor;
                for mut record in committed.jobs {
                    self.enqueue_order = self.enqueue_order.max(record.job.placement.order);
                    if let Some(old) = self
                        .records
                        .iter_mut()
                        .find(|old| old.job.id == record.job.id)
                    {
                        if old.job.generation > record.job.generation
                            || old.job.revision > record.job.revision
                        {
                            continue;
                        }
                        if old.job.generation == record.job.generation
                            && old.job.revision == record.job.revision
                        {
                            record.job.received = record.job.received.max(old.job.received);
                            if has_transfer_activity(&record.job.state) {
                                record.job.metrics = old.job.metrics.clone();
                            }
                        }
                        *old = record;
                    }
                }
                let reply = Reply::Batch(self.batch_view(&committed.batch).await?);
                self.install_batch(committed.batch);
                Ok(reply)
            }
            Command::RemoveBatch {
                id,
                expected_revision,
            } => {
                self.store.remove_batch(id, expected_revision).await?;
                self.batches.retain(|batch| batch.id != id);
                Ok(Reply::BatchRemoved { id })
            }
            Command::ListLibrary { .. }
            | Command::RetireRecord { .. }
            | Command::ArtifactTarget { .. } => {
                unreachable!("library commands are dispatched above")
            }
            Command::ListJobs { request_id, query } => {
                Ok(Reply::Jobs(self.store.job_page(request_id, query).await?))
            }
            Command::List => {
                let counts = self.store.catalog_counts().await?;
                Ok(Reply::Snapshot(Snapshot {
                    appearance: self.tools.appearance(),
                    background: self.engine.background.counts().ok_or_else(invalid_state)?,
                    schedule: self.store.schedule().await?,
                    profile_control: self.store.profile_control().await?,
                    storage_budget: self.store.storage_budget().await?,
                    metadata_limits: Default::default(),
                    storage: self.store.storage_usage().await?,
                    catalog: liquid_protocol::catalog::CatalogStatus {
                        total: counts.records,
                        resident: u16::try_from(self.records.len()).map_err(|_| invalid_state())?,
                        active: u16::try_from(self.active.len()).map_err(|_| invalid_state())?,
                        recovering: self.recovery_pending > 0,
                        recovery_pending: self.recovery_pending,
                        epochs: counts.epochs,
                    },
                    queues: self.queue_summaries().await?,
                    transfer_defaults: self.options.defaults.clone(),
                    transfer_profiles: self.options.summaries()?,
                    batches: self.batches.iter().map(batch::summary).collect(),
                    limits: self.limits.clone(),
                    limits_revision: self.limits_revision,
                    cursor: self.cursor,
                    jobs: self
                        .records
                        .iter()
                        .filter(|record| self.active.contains_key(&record.job.id))
                        .map(|record| record.job.clone())
                        .collect(),
                }))
            }
            Command::SetLimits {
                limits,
                expected_revision,
            } => {
                limits.validate()?;
                let revision = self
                    .store
                    .set_limits(limits.clone(), expected_revision)
                    .await?;
                self.engine.set_limits(&limits)?;
                self.limits = limits.clone();
                self.limits_revision = revision;
                Ok(Reply::Limits { limits, revision })
            }
            Command::SetStorageQuotas {
                quotas,
                expected_revision,
            } => {
                quotas.validate()?;
                let (quotas, revision) = self
                    .store
                    .set_storage_quotas(quotas, Some(expected_revision))
                    .await?;
                Ok(Reply::StorageQuotas { quotas, revision })
            }
            Command::SetPolicy {
                id,
                policy,
                expected_revision,
            } => {
                policy.validate()?;
                let mut record = self.selected_record(id, expected_revision).await?;
                if self.active.contains_key(&id)
                    || !matches!(
                        record.job.state,
                        JobState::Held
                            | JobState::Queued
                            | JobState::Paused
                            | JobState::Failed
                            | JobState::Interrupted
                            | JobState::Cancelled
                    )
                {
                    return Err(invalid_state());
                }
                record.job.policy = policy;
                record.job.placement.policy_origin = OptionOrigin::Explicit;
                record.job.placement.policy_origins = None;
                record.job.revision += 1;
                self.save(record.clone()).await?;
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            Command::SetMirrors {
                id,
                urls,
                expected_revision,
            } => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if self.active.contains_key(&id)
                    || !matches!(
                        record.job.state,
                        JobState::Held
                            | JobState::Paused
                            | JobState::Failed
                            | JobState::Interrupted
                            | JobState::Cancelled
                    )
                {
                    return Err(invalid_state());
                }
                if urls.len() > 4 || (!urls.is_empty() && record.job.expected_sha256.is_none()) {
                    return Err(Problem::new(
                        "mirror_reference_required",
                        "Los mirrors requieren referencia SHA-256 y un máximo de cuatro enlaces",
                        "Añade la descarga con una referencia fiable; cada alternativa se descarga desde cero y se compara antes de publicar",
                    ));
                }
                let mut validated = Vec::new();
                let mut origins = Vec::new();
                for candidate in urls {
                    let (url, origin) = validate_new_url(&candidate)?;
                    if !validated.contains(&url) {
                        validated.push(url);
                        origins.push(origin);
                    }
                }
                record.mirrors = validated;
                record.mirror_index = 0;
                record.job.mirror_origins = origins;
                record.job.revision += 1;
                self.save(record.clone()).await?;
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            Command::Inspect { id } => self.inspect_retained(id).await,
            Command::Observe { after } => {
                let (cursor, reset_required, events) = self.store.events(after).await?;
                Ok(Reply::Events {
                    cursor,
                    reset_required,
                    events,
                })
            }
            Command::Shutdown => {
                self.stop();
                Ok(Reply::Accepted)
            }
            Command::Add {
                start_mode,
                url,
                destination,
                idempotency_key,
                expected_sha256,
                policy,
            } => {
                self.add_legacy(
                    start_mode,
                    url,
                    destination,
                    idempotency_key,
                    expected_sha256,
                    policy,
                )
                .await
            }
            Command::Start {
                id,
                expected_revision,
            } => {
                self.control_job(SelectionAction::Start, id, expected_revision)
                    .await
            }
            Command::Pause {
                id,
                expected_revision,
            } => {
                self.control_job(SelectionAction::Pause, id, expected_revision)
                    .await
            }
            Command::Resume {
                id,
                expected_revision,
            } => {
                self.control_job(SelectionAction::Resume, id, expected_revision)
                    .await
            }
            Command::Retry {
                id,
                expected_revision,
            } => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if !matches!(
                    record.job.state,
                    JobState::Paused
                        | JobState::Interrupted
                        | JobState::Failed
                        | JobState::Cancelled
                ) || self.active.contains_key(&id)
                {
                    return Err(invalid_state());
                }
                let next = record
                    .job
                    .generation
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                record.temporary = record
                    .job
                    .destination
                    .with_file_name(format!(".liquid-{id}-{next}.part"));
                record.checkpoint = None;
                record.publication = None;
                record.representation = None;
                record.resume_pending = false;
                record.job.durable_bytes = 0;
                record.job.received = 0;
                record.job.total = None;
                record.job.resumable = false;
                record.job.local_sha256 = None;
                record.job.verification = if record.job.expected_sha256.is_some() {
                    Verification::Pending
                } else {
                    Verification::NotRequested
                };
                record.job.problem = None;
                record.job.state = JobState::Queued;
                record.job.revision += 1;
                self.save(record.clone()).await?;
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            Command::RenewSource {
                id,
                new_url,
                expected_revision,
            } => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if !matches!(
                    record.job.state,
                    JobState::Paused | JobState::Interrupted | JobState::Failed
                ) || self.active.contains_key(&id)
                {
                    return Err(invalid_state());
                }
                let point = record
                    .checkpoint
                    .as_ref()
                    .filter(|point| point.representation.is_some())
                    .filter(|_| record.job.resumable)
                    .ok_or_else(|| {
                        Problem::new(
                            "resume_unavailable",
                            "No hay un checkpoint con identidad suficiente",
                            "Reinicia con el enlace nuevo; se conserva el temporal anterior",
                        )
                    })?;
                let offset = point.durable_bytes;
                if let Some(binding) = binding {
                    binding.install_in(&mut record)?;
                }
                let (url, source) = validate_new_url(&new_url)?;
                let next = record
                    .job
                    .generation
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                record.url = url;
                record.job.source = source;
                record.resume_pending = true;
                record.job.state = JobState::Queued;
                record.job.problem = None;
                record.job.revision += 1;
                record.attempts.push(Attempt {
                    generation: next,
                    start_offset: offset,
                    reason: AttemptReason::SourceRenewed,
                });
                if record.attempts.len() > 32 {
                    record.attempts.remove(0);
                }
                self.save(record.clone()).await?;
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            Command::ReplaceSource {
                id,
                new_url,
                expected_revision,
            } => {
                let mut record = self.selected_record(id, expected_revision).await?;
                if !matches!(
                    record.job.state,
                    JobState::Paused
                        | JobState::Interrupted
                        | JobState::Failed
                        | JobState::Cancelled
                ) || self.active.contains_key(&id)
                {
                    return Err(invalid_state());
                }
                if let Some(binding) = binding {
                    binding.install_in(&mut record)?;
                }
                let (url, source) = validate_new_url(&new_url)?;
                let next = record
                    .job
                    .generation
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                record.url = url;
                record.job.source = source;
                record.temporary = record
                    .job
                    .destination
                    .with_file_name(format!(".liquid-{id}-{next}.part"));
                record.checkpoint = None;
                record.publication = None;
                record.representation = None;
                record.resume_pending = false;
                record.job.durable_bytes = 0;
                record.job.received = 0;
                record.job.total = None;
                record.job.resumable = false;
                record.job.local_sha256 = None;
                record.job.verification = if record.job.expected_sha256.is_some() {
                    Verification::Pending
                } else {
                    Verification::NotRequested
                };
                record.job.problem = None;
                record.job.state = JobState::Queued;
                record.job.revision += 1;
                record.attempts.push(Attempt {
                    generation: next,
                    start_offset: 0,
                    reason: AttemptReason::SourceReplaced,
                });
                if record.attempts.len() > 32 {
                    record.attempts.remove(0);
                }
                self.save(record.clone()).await?;
                Ok(Reply::Job(
                    self.selected_record(record.job.id, None).await?.job,
                ))
            }
            Command::Cancel {
                id,
                expected_revision,
            } => {
                self.control_job(SelectionAction::Cancel, id, expected_revision)
                    .await
            }
        }
    }
    async fn budget_stamp(&self) -> Result<BudgetStamp, Problem> {
        let usage = self.store.storage_usage().await?;
        let budget = self.store.storage_budget().await?;
        budget.validate(&usage)?;
        let committed = budget.commitment(&usage).ok_or_else(invalid_state)?;
        Ok(BudgetStamp {
            policy_revision: budget.revision,
            commitment: [
                committed.job_json_bytes,
                committed.metadata_bytes,
                committed.ledger_bytes,
            ],
        })
    }
    async fn admit(&mut self) -> Result<(), Problem> {
        if !self.tools.volume_available()
            || self.recovery_pending > 0
            || self.profile_admission_paused
            || self.schedule_blocks_admission
        {
            return Ok(());
        }
        // A lower limit fences new admissions. Existing transfer/publication
        // owners retain their resources through their write and commit barriers.
        while self.active.len() < usize::from(self.limits.active_jobs) {
            if self.records.len() >= liquid_protocol::catalog::MAX_HOT_JOBS {
                break;
            }
            let active_ids: Vec<_> = self.active.keys().copied().collect();
            let mut heads = self.store.catalog_candidates_excluding(active_ids).await?;
            self.budget_waits
                .retain(|id, _| heads.iter().any(|head| head.id == *id));
            if !self.budget_waits.is_empty() {
                let current = self.budget_stamp().await?;
                heads.retain(|head| {
                    self.budget_waits
                        .get(&head.id)
                        .is_none_or(|wait| !wait.still_blocked(&current, head))
                });
            }
            let mut owners = HashMap::<Uuid, usize>::new();
            for id in self.active.keys() {
                let record = self
                    .records
                    .iter()
                    .find(|record| &record.job.id == id)
                    .ok_or_else(invalid_state)?;
                *owners.entry(record.job.placement.queue_id).or_default() += 1;
            }
            let next = self.admission.next_indexed(&self.queues, &heads, &owners);
            let Some(id) = next else { break };
            let head = heads
                .iter()
                .find(|head| head.id == id)
                .ok_or_else(invalid_state)?;
            let mut record = self.selected_record(id, Some(head.revision)).await?;
            if record.job.generation != head.generation || record.job.state != JobState::Queued {
                return Err(invalid_state());
            }
            if record
                .job
                .problem
                .as_ref()
                .is_some_and(|problem| problem.code == "storage_quota_exceeded")
            {
                record.job.problem = None;
            }
            // Refuse oversized legacy execution metadata before generation,
            // ownership, disk or network effects. Keep it available to inspect,
            // replace, cancel and retire through the same control plane.
            if let Err(problem) = crate::metadata::check_execution_base(&record) {
                record.job.state = JobState::Failed;
                record.job.revision += 1;
                record.job.problem = Some(problem);
                self.save_quiescent(record).await?;
                continue;
            }
            // Check collision on the bounded disk pool before spending network bytes.
            let path = record.job.destination.clone();
            if tokio::task::spawn_blocking(move || path.try_exists())
                .await
                .map_err(|_| disk_problem())?
                .map_err(|_| disk_problem())?
            {
                record.job.state = JobState::Failed;
                record.job.revision += 1;
                record.job.problem = Some(collision());
                self.save_quiescent(record).await?;
                continue;
            }
            record.job.generation = record
                .job
                .generation
                .checked_add(1)
                .ok_or_else(invalid_state)?;
            let resume = record
                .resume_pending
                .then(|| record.checkpoint.clone())
                .flatten();
            record.resume_pending = false;
            if record
                .attempts
                .last()
                .is_none_or(|attempt| attempt.generation != record.job.generation)
            {
                record.attempts.push(Attempt {
                    generation: record.job.generation,
                    start_offset: resume.as_ref().map_or(0, |p| p.durable_bytes),
                    reason: if resume.is_some() {
                        AttemptReason::Resume
                    } else if record.job.generation == 1 {
                        AttemptReason::Initial
                    } else {
                        AttemptReason::Restart
                    },
                });
            }
            if record.attempts.len() > 32 {
                record.attempts.remove(0);
            }
            record.job.revision += 1;
            record.job.state = JobState::Transferring;
            let (record, cursor) = match self.store.admit_reserved(record).await {
                Ok(saved) => saved,
                Err(problem) if problem.code == "storage_quota_exceeded" => {
                    let (waiting, cursor) = self
                        .store
                        .note_admission_wait(id, head.revision, problem)
                        .await?;
                    self.cursor = cursor;
                    let stamp = self.budget_stamp().await?;
                    self.budget_waits.insert(
                        id,
                        BudgetWait {
                            stamp,
                            revision: waiting.job.revision,
                            generation: waiting.job.generation,
                        },
                    );
                    continue;
                }
                Err(problem) => return Err(problem),
            };
            self.cursor = cursor;
            self.pin(record.clone())?;
            let cancel = CancellationToken::new();
            let (progress, receive) = watch::channel(Progress {
                received: record.job.durable_bytes,
                total: record.job.total,
            });
            let (metrics, metric_receive) = watch::channel(TransferMetrics::default());
            self.active.insert(
                record.job.id,
                Active {
                    cancel: cancel.clone(),
                    progress: receive,
                    metrics: metric_receive,
                },
            );
            let engine = self.engine.clone();
            let store = Some(self.store.clone());
            let checkpoints = Some(CheckpointSink {
                sender: self.checkpoint_sender.clone(),
                reservation_sender: Some(self.reservation_sender.clone()),
                id: record.job.id,
                generation: record.job.generation,
            });
            self.tasks.spawn(async move {
                let id = record.job.id;
                let generation = record.job.generation;
                #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
                let fresh = resume.is_none();
                let result = engine
                    .transfer(
                        TransferRequest {
                            queue_id: record.job.placement.queue_id,
                            policy: record.job.policy.clone(),
                            store,
                            metrics: Some(metrics),
                            resume,
                            checkpoints,
                            id,
                            generation,
                            url: record.url,
                            temporary: record.temporary,
                        },
                        cancel,
                        progress,
                    )
                    .await;
                #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
                let result = crate::store02_fixture::drained(result, fresh, id, generation).await;
                Finished {
                    id,
                    generation,
                    completion: Completion::Transfer(result),
                }
            });
        }
        Ok(())
    }
    async fn finished(&mut self, finished: Finished) -> Result<(), Problem> {
        let Some(mut record) = self
            .records
            .iter()
            .find(|record| record.job.id == finished.id)
            .cloned()
        else {
            if self.active.contains_key(&finished.id) {
                return Err(Problem::new(
                    "owner_record_missing",
                    "Falta el registro fijado de un trabajador activo",
                    "Reinicia el daemon para reconciliar el perfil; no se admiten nuevas generaciones ni se ignora la barrera",
                ));
            }
            return Ok(());
        };
        if record.job.generation != finished.generation {
            return Ok(());
        }
        self.active.remove(&finished.id);
        // Finished follows the writer/commit/handle-close barrier. No current
        // throughput, ETA, streams or adaptive decision remain after it.
        record.job.metrics = TransferMetrics::default();
        record.job.revision += 1;
        match finished.completion {
            Completion::Prepared(result) => match result {
                Ok(artifact) => {
                    if artifact.is_some() {
                        record.publication = artifact;
                    }
                    self.save_quiescent(record.clone()).await?;
                    self.spawn_publication(record, false);
                }
                Err(problem) => {
                    apply_publication(&mut record, Err(problem));
                    self.save_quiescent(record).await?;
                }
            },
            Completion::Publication(result) => match result {
                Ok(published) => {
                    apply_publication(&mut record, Ok(()));
                    self.save_quiescent(record.clone()).await?;
                    cleanup_record(&record, published).await;
                }
                Err(problem) => {
                    apply_publication(&mut record, Err(problem));
                    self.save_quiescent(record).await?;
                }
            },
            Completion::Transfer(result) => match result {
                Err(problem) => {
                    if !self.stopping
                        && record.job.state == JobState::Transferring
                        && record.job.expected_sha256.is_some()
                        && matches!(
                            problem.code.as_str(),
                            "connection_failed"
                                | "header_timeout"
                                | "body_timeout"
                                | "body_incomplete"
                                | "resource_unavailable"
                        )
                        && let Some(next_url) = record.mirrors.get(record.mirror_index).cloned()
                    {
                        let (url, source) = match validate_new_url(&next_url) {
                            Ok(validated) => validated,
                            Err(problem) => {
                                // A previously accepted mirror can exceed a
                                // newer policy. Its refusal belongs to this
                                // job, after the old worker's close barrier.
                                record.job.state = JobState::Failed;
                                record.job.problem = Some(problem);
                                self.save_quiescent(record).await?;
                                self.release_finished(finished.id, finished.generation)
                                    .await?;
                                return Ok(());
                            }
                        };
                        let next = record
                            .job
                            .generation
                            .checked_add(1)
                            .ok_or_else(invalid_state)?;
                        record.mirror_index += 1;
                        record.url = url;
                        record.job.source = source;
                        record.temporary = record
                            .job
                            .destination
                            .with_file_name(format!(".liquid-{}-{next}.part", record.job.id));
                        record.checkpoint = None;
                        record.publication = None;
                        record.representation = None;
                        record.resume_pending = false;
                        record.job.received = 0;
                        record.job.durable_bytes = 0;
                        record.job.total = None;
                        record.job.local_sha256 = None;
                        record.job.resumable = false;
                        record.job.verification = Verification::Pending;
                        record.job.state = JobState::Queued;
                        record.job.problem = Some(Problem::new(
                            "mirror_restart",
                            "La fuente falló; se probará la siguiente alternativa desde cero",
                            "Se conserva el parcial anterior; el resultado debe coincidir con la referencia SHA-256",
                        ));
                        record.attempts.push(Attempt {
                            generation: next,
                            start_offset: 0,
                            reason: AttemptReason::MirrorRestart,
                        });
                        if record.attempts.len() > 32 {
                            record.attempts.remove(0);
                        }
                        self.save(record).await?;
                        self.release_finished(finished.id, finished.generation)
                            .await?;
                        return Ok(());
                    }
                    record.job.state = if self.stopping {
                        JobState::Interrupted
                    } else {
                        JobState::Failed
                    };
                    record.job.problem = Some(problem);
                    self.save_quiescent(record).await?;
                }
                Ok(outcome) => {
                    record.representation = outcome.representation;
                    record.job.received = outcome.received;
                    record.job.total = outcome.total;
                    if outcome.cancelled
                        || matches!(record.job.state, JobState::Cancelling | JobState::Pausing)
                        || self.stopping
                    {
                        record.job.state = if record.job.state == JobState::Pausing {
                            JobState::Paused
                        } else if self.stopping {
                            JobState::Interrupted
                        } else {
                            JobState::Cancelled
                        };
                        self.save_quiescent(record.clone()).await?;
                        // Cancel keeps the partial file for explicit later cleanup/recovery; no published file is removed.
                    } else {
                        if !record.checkpoint.as_ref().is_some_and(|point| {
                            point.recovery_generation.is_none()
                                && point.durable_bytes == outcome.received
                                && point.prefix_sha256 == outcome.local_sha256
                        }) {
                            record.job.state = JobState::Failed;
                            record.job.problem = Some(Problem::new(
                                "completion_without_checkpoint",
                                "El contenido no tiene un checkpoint final confirmado",
                                "Conserva el temporal y reintenta la recuperación",
                            ));
                            self.save_quiescent(record).await?;
                            self.release_finished(finished.id, finished.generation)
                                .await?;
                            return Ok(());
                        }
                        record.job.local_sha256 = Some(outcome.local_sha256);
                        record.job.state = JobState::Finalizing;
                        self.save_quiescent(record.clone()).await?;
                        self.spawn_publication(record, true);
                    }
                }
            },
        }
        self.release_finished(finished.id, finished.generation)
            .await?;
        Ok(())
    }
    async fn release_finished(&mut self, id: Uuid, generation: u64) -> Result<(), Problem> {
        if !self.active.contains_key(&id) {
            // Transfer→Prepared→Publication retains its funded owner. The last
            // phase has now closed handles and completed its commit barrier.
            self.store.release_execution(id, generation).await?;
            self.records.retain(|record| record.job.id != id);
            if self.recovering_ids.remove(&id) {
                self.recovery_pending = self
                    .recovery_pending
                    .checked_sub(1)
                    .ok_or_else(invalid_state)?;
            }
        }
        Ok(())
    }
    fn spawn_publication(&mut self, record: StoredJob, prepare: bool) {
        let (_, progress) = watch::channel(Progress {
            received: record.job.received,
            total: record.job.total,
        });
        let (_, metrics) = watch::channel(TransferMetrics::default());
        self.active.insert(
            record.job.id,
            Active {
                cancel: CancellationToken::new(),
                progress,
                metrics,
            },
        );
        self.tasks.spawn(async move {
            let id = record.job.id;
            let generation = record.job.generation;
            let completion = if prepare {
                Completion::Prepared(
                    tokio::task::spawn_blocking(move || prepare_publication(&record))
                        .await
                        .unwrap_or_else(|_| Err(disk_problem())),
                )
            } else {
                Completion::Publication(
                    tokio::task::spawn_blocking(move || publish(&record))
                        .await
                        .unwrap_or_else(|_| Err(disk_problem())),
                )
            };
            Finished {
                id,
                generation,
                completion,
            }
        });
    }
}

fn has_transfer_activity(state: &JobState) -> bool {
    matches!(
        state,
        JobState::Transferring | JobState::Pausing | JobState::Cancelling
    )
}

fn not_found() -> Problem {
    Problem::new(
        "not_found",
        "No existe el trabajo",
        "Actualiza la lista del perfil",
    )
}
fn invalid_state() -> Problem {
    Problem::new(
        "invalid_state",
        "La operación no corresponde a la fase actual",
        "Actualiza el trabajo y espera a que termine la operación pendiente",
    )
}
fn disk_problem() -> Problem {
    Problem::new(
        "disk_failure",
        "No se pudo completar la operación de archivo",
        "Comprueba permisos, espacio y disponibilidad del destino",
    )
}
fn collision() -> Problem {
    Problem::new(
        "destination_exists",
        "El destino ya existe; no se ha sobrescrito",
        "Elige otro nombre o mueve el archivo existente",
    )
}
fn invalid_destination() -> Problem {
    Problem::new(
        "invalid_destination",
        "El destino no es una ruta de archivo válida",
        "Elige una carpeta existente y un nombre sin caracteres reservados",
    )
}

pub fn validate_url(input: &str) -> Result<(String, String), Problem> {
    let invalid = || {
        Problem::new(
            "invalid_url",
            "Se requiere una URL HTTP o HTTPS sin credenciales incrustadas",
            "Pega el enlace completo del archivo",
        )
    };
    if input.len() > 8192 {
        return Err(invalid());
    }
    let parsed = Url::parse(input).map_err(|_| invalid())?;
    if !["http", "https"].contains(&parsed.scheme())
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(invalid());
    }
    crate::engine::validate_fragment(&parsed)?;
    let source = parsed.origin().ascii_serialization();
    if source.len() > 256 {
        return Err(invalid());
    }
    Ok((input.to_owned(), source)) // Preserve the supplied query order and escapes.
}

/// New acceptances must bound both supplied and canonical URL bytes. Legacy
/// idempotency lookup intentionally uses validate_url before this stricter rule.
pub fn validate_new_url(input: &str) -> Result<(String, String), Problem> {
    let result = validate_url(input)?;
    if Url::parse(input)
        .map_err(|_| invalid_state())?
        .as_str()
        .len()
        > liquid_protocol::storage::MAX_HTTP_URL_BYTES
    {
        return Err(liquid_protocol::storage::metadata_limit());
    }
    Ok(result)
}

fn hex_digest(input: &[u8]) -> String {
    Sha256::digest(input)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn prepare_queue_config(mut config: QueueConfig) -> Result<QueueConfig, Problem> {
    config.validate()?;
    config.overrides = transfer_options::prepare_overrides(config.overrides)?;
    if let Some(directory) = &config.directory {
        let path = normalize_destination(directory.join(".liquid-queue-validation"))?;
        config.directory = Some(path.parent().ok_or_else(invalid_destination)?.to_path_buf());
    }
    Ok(config)
}

pub(crate) fn prepare_add(
    start_mode: StartMode,
    url: String,
    destination: PathBuf,
    expected_sha256: Option<String>,
    policy: TransferPolicy,
) -> Result<(StoredJob, String), Problem> {
    let intent = crate::legacy_add::Intent::new(
        start_mode,
        url,
        destination.clone(),
        expected_sha256,
        policy,
    )?;
    let canonical = normalize_destination(destination)?;
    intent.prepare(canonical)
}

pub(crate) fn normalize_destination(path: PathBuf) -> Result<PathBuf, Problem> {
    if !path.is_absolute() || path.to_string_lossy().len() > 512 {
        return Err(invalid_destination());
    }
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(invalid_destination)?;
    if name.is_empty() || name.len() > 255 || name.chars().any(|c| c.is_control()) {
        return Err(invalid_destination());
    }
    #[cfg(windows)]
    {
        if name.ends_with(['.', ' '])
            || name.contains(['<', '>', ':', '"', '|', '?', '*'])
            || liquid_protocol::file_identity::is_windows_reserved_name(name)
        {
            return Err(invalid_destination());
        }
    }
    let parent = path.parent().ok_or_else(invalid_destination)?;
    for ancestor in parent.ancestors() {
        let metadata = std::fs::symlink_metadata(ancestor).map_err(|_| invalid_destination())?;
        if metadata.file_type().is_symlink() {
            return Err(invalid_destination());
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err(invalid_destination());
            }
        }
    }
    let parent = parent.canonicalize().map_err(|_| invalid_destination())?;
    if !parent.is_dir() {
        return Err(invalid_destination());
    }
    let normalized = parent.join(name);
    if normalized.to_string_lossy().len() > 1024 {
        return Err(invalid_destination());
    }
    Ok(normalized)
}

fn apply_publication(record: &mut StoredJob, result: Result<(), Problem>) {
    record.job.verification = if record.job.expected_sha256.is_some() {
        Verification::Pending
    } else {
        Verification::NotRequested
    };
    match result {
        Ok(()) => {
            record.job.state = JobState::Completed;
            record.job.resumable = false;
            record.job.problem = None;
            if record.job.expected_sha256.is_some() {
                record.job.verification = Verification::Matched;
            }
        }
        Err(problem) => {
            record.job.state = JobState::Failed;
            if problem.code == "checksum_mismatch" {
                record.job.verification = Verification::Mismatch;
                record.job.resumable = false;
            }
            record.job.problem = Some(problem);
        }
    }
}

fn prepare_publication(record: &StoredJob) -> Result<Option<PublicationArtifact>, Problem> {
    if record.publication.is_some() || record.temporary.parent() == record.job.destination.parent()
    {
        return Ok(None);
    }
    let expected = record.job.local_sha256.as_ref().ok_or_else(disk_problem)?;
    let mut source = verify_local(
        &record.temporary,
        record.job.received,
        expected,
        record.checkpoint.as_ref().map(|point| &point.file_identity),
    )?;
    verify_reference(record, expected)?;
    // Unique create_new staging: a pre-commit crash leaves recoverable material,
    // never an unjournaled candidate which a later attempt might adopt.
    let path = record.job.destination.with_file_name(format!(
        ".liquid-{}-{}-{}.publish",
        record.job.id,
        record.job.generation,
        Uuid::new_v4()
    ));
    #[cfg(windows)]
    let mut target =
        crate::publication_windows::open_stage(&path, true).map_err(|_| disk_problem())?;
    #[cfg(not(windows))]
    let mut target = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .read(true)
        .open(&path)
        .map_err(|_| disk_problem())?;
    source
        .seek(SeekFrom::Start(0))
        .map_err(|_| disk_problem())?;
    let mut source = source.take(record.job.received);
    let mut buffer = [0; 128 * 1024];
    loop {
        let count = source.read(&mut buffer).map_err(|_| disk_problem())?;
        if count == 0 {
            break;
        }
        target
            .write_all(&buffer[..count])
            .map_err(|_| disk_problem())?;
    }
    target.sync_all().map_err(|_| disk_problem())?;
    let identity = crate::file_identity::identify(&target).map_err(|_| disk_problem())?;
    drop(target);
    let _guard = verify_local(&path, record.job.received, expected, Some(&identity))?;
    #[cfg(unix)]
    std::fs::File::open(path.parent().ok_or_else(disk_problem)?)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| disk_problem())?;
    Ok(Some(PublicationArtifact { path, identity }))
}

fn verify_reference(record: &StoredJob, expected: &str) -> Result<(), Problem> {
    if let Some(reference) = &record.job.expected_sha256
        && normalize_sha256(reference)? != expected
    {
        return Err(Problem::new(
            "checksum_mismatch",
            "El archivo no coincide con la referencia SHA-256",
            "El temporal está conservado. Comprueba la fuente y la referencia; añade otra descarga si debes corregirla",
        ));
    }
    Ok(())
}

fn publish(record: &StoredJob) -> Result<crate::file_identity::LocalFileIdentity, Problem> {
    // Hard-link publication is atomic and refuses replacement on all supported APIs.
    // Temporary lives in the same destination directory. Unsupported FS fails explicitly.
    let expected = record.job.local_sha256.as_ref().ok_or_else(disk_problem)?;
    let (source, identity) = match &record.publication {
        Some(artifact) => (&artifact.path, Some(&artifact.identity)),
        None => (
            &record.temporary,
            record.checkpoint.as_ref().map(|point| &point.file_identity),
        ),
    };
    let source_guard = verify_local(source, record.job.received, expected, identity)?;
    // The complete file has just been read and hashed on this held handle.
    // Never publish on a reference comparison against progress or a prefix.
    verify_reference(record, expected)?;
    let held_identity =
        crate::file_identity::identify(&source_guard).map_err(|_| disk_problem())?;
    #[cfg(target_os = "linux")]
    let linked = crate::publication_linux::link_verified(&source_guard, &record.job.destination);
    #[cfg(windows)]
    let linked = crate::publication_windows::link_verified(&source_guard, &record.job.destination);
    #[cfg(not(any(windows, target_os = "linux")))]
    let linked = std::fs::hard_link(source, &record.job.destination);
    #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
    let just_linked = linked.is_ok();
    match linked {
        Ok(()) => {
            #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
            crate::store02_fixture::publication("link-created-before-directory-sync", &record.job)?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            // Only reconcile an already-published link to THIS temporary, never adopt
            // a different pre-existing file just because it has the same hash.
            if !same_file(&source_guard, &record.job.destination)? {
                return Err(collision());
            }
            // Windows keeps an exclusive writer on the exact file just
            // rehashed. Reopen its other name for identity only, then flush
            // any link metadata left pending by the previous attempt.
            #[cfg(windows)]
            source_guard.sync_all().map_err(|_| disk_problem())?;
            #[cfg(not(windows))]
            let _ = verify_local(
                &record.job.destination,
                record.job.received,
                expected,
                Some(&held_identity),
            )?;
        }
        Err(_) => {
            return Err(Problem::new(
                "publication_unsupported",
                "No se pudo publicar sin reemplazar archivos",
                "Usa un volumen local compatible con hard links; el temporal está conservado",
            ));
        }
    }
    #[cfg(unix)]
    std::fs::File::open(record.job.destination.parent().ok_or_else(disk_problem)?)
        .and_then(|file| file.sync_all())
        .map_err(|_| disk_problem())?;
    #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
    if just_linked {
        crate::store02_fixture::publication("directory-synced-before-completion", &record.job)?;
    }
    Ok(held_identity)
}
fn verify_local(
    path: &Path,
    size: u64,
    expected: &str,
    identity: Option<&crate::file_identity::LocalFileIdentity>,
) -> Result<std::fs::File, Problem> {
    #[cfg(windows)]
    let mut file =
        crate::publication_windows::open_stage(path, false).map_err(|_| disk_problem())?;
    #[cfg(unix)]
    let mut file = {
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)
            .map_err(|_| disk_problem())?
    };
    if !file.metadata().map_err(|_| disk_problem())?.is_file() {
        return Err(disk_problem());
    }
    if let Some(identity) = identity
        && &crate::file_identity::identify(&file).map_err(|_| disk_problem())? != identity
    {
        return Err(Problem::new(
            "local_file_replaced",
            "El archivo temporal fue sustituido",
            "Conserva los archivos e inicia una descarga nueva",
        ));
    }
    if file.metadata().map_err(|_| disk_problem())?.len() != size {
        return Err(disk_problem());
    }
    let mut hasher = Sha256::new();
    let mut buffer = [0; 128 * 1024];
    let mut bounded = (&mut file).take(size);
    while bounded.limit() != 0 {
        let count = bounded.read(&mut buffer).map_err(|_| disk_problem())?;
        if count == 0 {
            return Err(disk_problem());
        }
        hasher.update(&buffer[..count]);
    }
    if file.metadata().map_err(|_| disk_problem())?.len() != size {
        return Err(disk_problem());
    }
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if actual != *expected {
        return Err(Problem::new(
            "local_content_changed",
            "El temporal cambió antes de publicarse",
            "Conserva el archivo para diagnóstico y vuelve a descargar",
        ));
    }
    Ok(file)
}
fn same_file(left: &std::fs::File, right: &Path) -> Result<bool, Problem> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let a = left.metadata().map_err(|_| disk_problem())?;
        let b = std::fs::symlink_metadata(right).map_err(|_| disk_problem())?;
        Ok(a.ino() == b.ino() && a.dev() == b.dev())
    }
    #[cfg(windows)]
    {
        use crate::file_identity::identify;
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        let other = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(right)
            .map_err(|_| disk_problem())?;
        Ok(crate::publication_windows::regular(&other).is_ok()
            && identify(left).map_err(|_| disk_problem())?
                == identify(&other).map_err(|_| disk_problem())?)
    }
}

async fn cleanup_record(record: &StoredJob, published: crate::file_identity::LocalFileIdentity) {
    let temporary = record.temporary.clone();
    let staging = record
        .publication
        .as_ref()
        .map(|artifact| artifact.path.clone());
    let original = record
        .checkpoint
        .as_ref()
        .map(|point| point.file_identity.clone());
    let _ = tokio::task::spawn_blocking(move || {
        if let Some(staging) = staging {
            // Legacy staged records may lack an identity for the original.
            // Retain that path: matching bytes do not prove file ownership.
            if let Some(id) = original {
                cleanup_if_owned(&temporary, &id);
            }
            cleanup_if_owned(&staging, &published);
        } else {
            cleanup_if_owned(&temporary, &published);
        }
    })
    .await;
}

#[cfg(windows)]
fn cleanup_if_owned(path: &Path, expected: &crate::file_identity::LocalFileIdentity) {
    let _ = crate::publication_windows::remove_verified(path, expected);
}

#[cfg(unix)]
fn cleanup_if_owned(path: &Path, expected: &crate::file_identity::LocalFileIdentity) {
    use std::os::unix::fs::MetadataExt;
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return;
    };
    if meta.is_file()
        && *expected
            == (crate::file_identity::LocalFileIdentity::Unix {
                device: meta.dev(),
                inode: meta.ino(),
            })
    {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
#[path = "../tests/support/inactive_metrics.rs"]
mod inactive_metrics_tests;
#[cfg(test)]
#[path = "../tests/support/lookup_actor.rs"]
mod lookup_tests;
#[cfg(test)]
#[path = "../tests/support/residency_actor.rs"]
mod residency_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn publication_cleanup_preserves_replacement_and_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let name = dir.path().join("temporary");
        let original = dir.path().join("original");
        std::fs::write(&name, b"same bytes").unwrap();
        let file = std::fs::File::open(&name).unwrap();
        let id = crate::file_identity::identify(&file).unwrap();
        std::fs::rename(&name, &original).unwrap();
        std::fs::write(&name, b"same bytes").unwrap();
        cleanup_if_owned(&name, &id);
        assert_eq!(std::fs::read(&name).unwrap(), b"same bytes");
        std::fs::remove_file(&name).unwrap();
        std::os::unix::fs::symlink(&original, &name).unwrap();
        cleanup_if_owned(&name, &id);
        assert!(name.is_symlink());
        cleanup_if_owned(&original, &id);
        assert!(!original.exists());
    }

    #[test]
    fn signed_url_is_preserved_but_snapshot_origin_is_redacted() {
        let input = "https://example.com/private/file?z=secret%2fvalue&a=1";
        let (url, origin) = validate_url(input).unwrap();
        assert_eq!(url, input);
        assert_eq!(origin, "https://example.com");
        assert!(validate_url("https://user:password@example.com/a").is_err());
        assert!(validate_url("file:///etc/passwd").is_err());
    }
    #[test]
    fn destination_rejects_relative_and_reserved_names() {
        assert!(normalize_destination("relative.bin".into()).is_err());
        #[cfg(windows)]
        assert!(normalize_destination("C:/NUL.txt".into()).is_err());
    }

    #[tokio::test]
    async fn checkpoint_and_completion_fences_preserve_new_generation_and_durable_journal() {
        use crate::{
            checkpoint::Checkpoint,
            file_identity::identify,
            representation::{ObservedRepresentation, Representation},
        };

        let directory = tempfile::tempdir().unwrap();
        let temporary = directory.path().join("generation-2.part");
        let content = b"0123456789abcdef";
        std::fs::write(&temporary, content).unwrap();
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&temporary)
            .unwrap();
        file.sync_all().unwrap();
        let identity = identify(&file).unwrap();
        drop(file);
        let hash = |length: usize| {
            Sha256::digest(&content[..length])
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        };
        let point = Checkpoint {
            recovery_generation: None,
            segmented: false,
            ledger_generation: None,
            file_identity: identity,
            durable_bytes: 8,
            prefix_sha256: hash(8),
            representation: Some(ObservedRepresentation {
                resource_url: "https://fixture.invalid/content".into(),
                metadata: Representation {
                    strong_etag: "\"fixture-v1\"".into(),
                    total: content.len() as u64,
                },
            }),
        };
        let id = Uuid::new_v4();
        let record = StoredJob {
            renewal_binding: None,
            batch_origin: None,
            mirrors: Vec::new(),
            mirror_index: 0,
            publication: None,
            checkpoint: None,
            resume_pending: false,
            attempts: Vec::new(),
            representation: None,
            job: Job {
                mirror_origins: Vec::new(),
                policy: Default::default(),
                metrics: Default::default(),
                expected_sha256: None,
                verification: Verification::NotRequested,
                id,
                revision: 1,
                generation: 2,
                name: "result.bin".into(),
                source: "https://fixture.invalid".into(),
                placement: Default::default(),
                destination: directory.path().join("result.bin"),
                state: JobState::Transferring,
                received: 0,
                durable_bytes: 0,
                resumable: false,
                total: None,
                local_sha256: None,
                problem: None,
            },
            url: "https://fixture.invalid/content".into(),
            temporary,
        };
        let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
        let (record, cursor) = store
            .insert(record, Uuid::new_v4(), "generation-fence-fixture".into())
            .await
            .unwrap();
        let (_, receiver) = mpsc::channel(1);
        let (checkpoint_sender, checkpoints) = mpsc::channel(1);
        let (reservation_sender, reservations) = mpsc::channel(1);
        let (_, progress) = watch::channel(Progress::default());
        let (_, metrics) = watch::channel(TransferMetrics::default());
        let mut actor = Actor {
            tools: Arc::new(tools::ProfileTools::new(
                store.profile_dir.clone(),
                store.database_path.clone(),
                Engine::new().unwrap(),
            )),
            clock: crate::clock::Clock::System,
            schedule_enabled: false,
            schedule_blocks_admission: false,
            next_schedule_check: tokio::time::Instant::now(),
            profile_admission_paused: false,
            recovery_after: None,
            recovery_pending: 0,
            recovering_ids: Default::default(),
            recovery_exhausted: true,
            options: Default::default(),
            queues: vec![Queue::general()],
            admission: crate::queues::Admission::default(),
            enqueue_order: 0,
            batches: Vec::new(),
            limits: GlobalLimits::default(),
            limits_revision: 0,
            checkpoint_sender,
            checkpoints,
            reservation_sender,
            reservations,
            reservations_reconciled: true,
            budget_waits: HashMap::new(),
            store: store.clone(),
            engine: Engine::new().unwrap(),
            records: vec![record],
            cursor,
            receiver,
            active: HashMap::from([(
                id,
                Active {
                    cancel: CancellationToken::new(),
                    progress,
                    metrics,
                },
            )]),
            tasks: JoinSet::new(),
            stopping: false,
        };

        let before = serde_json::to_vec(&store.load().await.unwrap()).unwrap();
        let control_revision = actor.records[0].job.revision;
        let error = actor
            .commit_checkpoint(id, 1, point.clone(), &[], false)
            .await
            .unwrap_err();
        assert_eq!(error.code, "checkpoint_rejected");
        actor
            .finished(Finished {
                id,
                generation: 1,
                completion: Completion::Transfer(Err(disk_problem())),
            })
            .await
            .unwrap();
        assert!(actor.active.contains_key(&id));
        assert_eq!(actor.cursor, cursor);
        assert_eq!(
            serde_json::to_vec(&store.load().await.unwrap()).unwrap(),
            before
        );
        assert!(store.events(cursor).await.unwrap().2.is_empty());

        actor
            .commit_checkpoint(id, 2, point.clone(), &[], false)
            .await
            .unwrap();
        let (records, accepted_cursor) = store.load().await.unwrap();
        assert_eq!(records[0].job.durable_bytes, 8);
        assert_eq!(records[0].job.revision, control_revision);
        assert_eq!(records[0].checkpoint.as_ref(), Some(&point));
        assert_eq!(accepted_cursor, cursor + 1);
        let accepted = serde_json::to_vec(&(records, accepted_cursor)).unwrap();

        let mut regressed = point.clone();
        regressed.durable_bytes = 7;
        regressed.prefix_sha256 = hash(7);
        let copied_path = directory.path().join("same-content-copy.part");
        std::fs::copy(&actor.records[0].temporary, &copied_path).unwrap();
        let mut replaced = point.clone();
        replaced.file_identity = identify(&std::fs::File::open(copied_path).unwrap()).unwrap();
        let mut changed_resource = point.clone();
        changed_resource
            .representation
            .as_mut()
            .unwrap()
            .metadata
            .strong_etag = "\"fixture-v2\"".into();
        let mut changed_hash = point.clone();
        changed_hash.prefix_sha256 = "0".repeat(64);
        for invalid in [regressed, replaced, changed_resource, changed_hash] {
            assert_eq!(
                actor
                    .commit_checkpoint(id, 2, invalid, &[], false)
                    .await
                    .unwrap_err()
                    .code,
                "checkpoint_rejected"
            );
            assert_eq!(actor.cursor, accepted_cursor);
            assert_eq!(
                serde_json::to_vec(&store.load().await.unwrap()).unwrap(),
                accepted
            );
            assert!(store.events(accepted_cursor).await.unwrap().2.is_empty());
        }
        let mut completed_prefix = point;
        completed_prefix.durable_bytes = content.len() as u64;
        completed_prefix.prefix_sha256 = hash(content.len());
        actor
            .commit_checkpoint(id, 2, completed_prefix.clone(), &[], false)
            .await
            .unwrap();
        let (records, final_cursor) = store.load().await.unwrap();
        assert_eq!(records[0].checkpoint.as_ref(), Some(&completed_prefix));
        assert_eq!(records[0].job.state, JobState::Transferring);
        assert_eq!(records[0].job.generation, 2);
        assert_eq!(final_cursor, accepted_cursor + 1);
        assert!(actor.active.contains_key(&id));
        // Two intervening durable checkpoints cannot make a still-current
        // pause intention stale. A competing control transition must do so.
        assert!(
            matches!(actor.command(Command::Pause { id, expected_revision: Some(control_revision) }).await.unwrap(), Reply::Job(job) if job.state == JobState::Pausing && job.revision == control_revision + 1)
        );
        assert_eq!(
            actor
                .command(Command::Cancel {
                    id,
                    expected_revision: Some(control_revision)
                })
                .await
                .unwrap_err()
                .code,
            "revision_conflict"
        );
        drop(actor);
        store.close().await.unwrap();
    }
}
