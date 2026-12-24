//! Actor-level telemetry lifecycle tests. Worker completions are delivered
//! explicitly; real network/write/commit barriers have separate integration tests.
use super::*;

fn current_metrics() -> TransferMetrics {
    TransferMetrics {
        useful_bytes_per_second: 2_123_456,
        eta_seconds: Some(13),
        active_streams: 4,
        reason: "Exploring { from: 2, to: 4 }".into(),
    }
}

fn record(directory: &Path, state: JobState) -> StoredJob {
    let id = Uuid::new_v4();
    StoredJob {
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
            placement: Default::default(),
            mirror_origins: Vec::new(),
            policy: TransferPolicy::default(),
            metrics: current_metrics(),
            expected_sha256: None,
            verification: Verification::NotRequested,
            id,
            revision: 7,
            generation: 2,
            name: format!("{id}.bin"),
            source: "https://fixture.invalid".into(),
            destination: directory.join(format!("{id}.bin")),
            state,
            received: 8192,
            durable_bytes: 4096,
            resumable: false,
            total: Some(16384),
            local_sha256: None,
            problem: None,
        },
        url: "https://fixture.invalid/file".into(),
        temporary: directory.join(format!("{id}.part")),
    }
}

pub(super) async fn actor(store: &Store) -> Actor {
    // Explicit rehydrated unit fixture for attaching synthetic worker handles.
    // Production Service::start begins cold and never calls Store::load.
    let (records, cursor) = store.load().await.unwrap();
    let (_, receiver) = mpsc::channel(1);
    let (checkpoint_sender, checkpoints) = mpsc::channel(1);
    let (reservation_sender, reservations) = mpsc::channel(1);
    Actor {
        tools: Arc::new(crate::service::tools::ProfileTools::new(
            store.profile_dir.clone(),
            store.database_path.clone(),
            Engine::new().unwrap(),
        )),
        clock: crate::clock::Clock::System,
        schedule_enabled: false,
        schedule_blocks_admission: false,
        next_schedule_check: tokio::time::Instant::now(),
        profile_admission_paused: false,
        options: Default::default(),
        queues: vec![Queue::general()],
        admission: crate::queues::Admission::default(),
        enqueue_order: store.max_enqueue_order().await.unwrap(),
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
        records,
        recovery_after: None,
        recovery_pending: 0,
        recovering_ids: Default::default(),
        recovery_exhausted: true,
        cursor,
        receiver,
        active: HashMap::new(),
        tasks: JoinSet::new(),
        stopping: false,
    }
}

fn attach_worker(actor: &mut Actor, id: Uuid) -> watch::Sender<TransferMetrics> {
    let (_, progress) = watch::channel(Progress {
        received: 8192,
        total: Some(16384),
    });
    let (sender, metrics) = watch::channel(current_metrics());
    actor.active.insert(
        id,
        Active {
            cancel: CancellationToken::new(),
            progress,
            metrics,
        },
    );
    sender
}

#[tokio::test]
async fn pause_and_cancel_clear_current_telemetry_after_barrier_and_ignore_late_samples() {
    for pausing in [true, false] {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
        let record = record(directory.path(), JobState::Transferring);
        let id = record.job.id;
        store
            .insert(record, Uuid::new_v4(), "metric-fixture".into())
            .await
            .unwrap();
        let mut actor = actor(&store).await;
        let telemetry = attach_worker(&mut actor, id);
        actor.sample();
        let command = if pausing {
            Command::Pause {
                id,
                expected_revision: Some(7),
            }
        } else {
            Command::Cancel {
                id,
                expected_revision: Some(7),
            }
        };
        let Reply::Job(draining) = actor.command(command).await.unwrap() else {
            panic!()
        };
        assert_eq!(
            draining.state,
            if pausing {
                JobState::Pausing
            } else {
                JobState::Cancelling
            }
        );
        assert_eq!(
            draining.metrics,
            current_metrics(),
            "owned streams still drain before the barrier"
        );

        actor
            .finished(Finished {
                id,
                generation: 2,
                completion: Completion::Transfer(Ok(crate::engine::TransferOutcome {
                    received: 8192,
                    total: Some(16384),
                    local_sha256: "0".repeat(64),
                    cancelled: true,
                    representation: None,
                    checkpoint: None,
                })),
            })
            .await
            .unwrap();
        assert!(!actor.active.contains_key(&id));
        // An old producer can still retain a telemetry sender. Its late update
        // must not restore a current speed/reason after Finished removed ownership.
        telemetry.send_replace(current_metrics());
        actor.sample();
        let Reply::Job(stopped) = actor.command(Command::Inspect { id }).await.unwrap() else {
            panic!()
        };
        assert_eq!(
            stopped.state,
            if pausing {
                JobState::Paused
            } else {
                JobState::Cancelled
            }
        );
        assert_eq!(stopped.metrics, TransferMetrics::default());
        let Reply::Snapshot(snapshot) = actor.command(Command::List).await.unwrap() else {
            panic!()
        };
        assert!(
            snapshot.jobs.is_empty(),
            "the completed barrier releases its hot pin; absence is not a catalog deletion"
        );
        assert_eq!(snapshot.catalog.total, 1);
        assert_eq!(snapshot.catalog.resident, 0);
        let persisted = store
            .retained_job(id)
            .await
            .unwrap()
            .unwrap()
            .into_job()
            .unwrap();
        assert_eq!(persisted.job.metrics, TransferMetrics::default());
        let (_, _, events) = store.events(0).await.unwrap();
        assert_eq!(
            events.last().unwrap().job().unwrap().metrics,
            TransferMetrics::default()
        );
        drop(actor);
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn previous_generation_completion_cannot_clear_current_worker_telemetry() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let record = record(directory.path(), JobState::Transferring);
    let id = record.job.id;
    store
        .insert(record, Uuid::new_v4(), "metric-generation-fixture".into())
        .await
        .unwrap();
    let mut actor = actor(&store).await;
    let _telemetry = attach_worker(&mut actor, id);
    let cursor = actor.cursor;
    actor
        .finished(Finished {
            id,
            generation: 1,
            completion: Completion::Transfer(Err(disk_problem())),
        })
        .await
        .unwrap();
    actor.sample();
    assert!(actor.active.contains_key(&id));
    assert_eq!(actor.records[0].job.metrics, current_metrics());
    assert_eq!(actor.cursor, cursor);
    assert!(store.events(cursor).await.unwrap().2.is_empty());
    drop(actor);
    store.close().await.unwrap();
}

#[tokio::test]
async fn recovery_discards_persisted_runtime_metrics_without_resuming_inactive_jobs() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let states = [
        JobState::Held,
        JobState::Queued,
        JobState::Paused,
        JobState::Cancelled,
        JobState::Completed,
        JobState::Failed,
        JobState::Interrupted,
        JobState::Finalizing,
        JobState::Transferring,
        JobState::Pausing,
        JobState::Cancelling,
    ];
    let mut ids = Vec::new();
    for state in &states {
        let saved = store
            .insert(
                record(directory.path(), state.clone()),
                Uuid::new_v4(),
                Uuid::new_v4().to_string(),
            )
            .await
            .unwrap();
        ids.push(saved.0.job.id);
    }
    let mut actor = actor(&store).await;
    actor.records.clear();
    actor.recovery_pending = store.startup_catalog().await.unwrap().recovery_pending;
    actor.recovery_exhausted = false;
    tokio::time::timeout(Duration::from_secs(5), async {
        while actor.recovery_pending > 0 || !actor.tasks.is_empty() {
            actor.recover().await.unwrap();
            if let Some(finished) = if actor.tasks.is_empty() {
                None
            } else {
                actor.tasks.join_next().await
            } {
                actor.finished(finished.unwrap()).await.unwrap();
            } else {
                tokio::task::yield_now().await;
            }
        }
    })
    .await
    .unwrap();
    assert!(actor.active.is_empty());
    assert!(actor.tasks.is_empty());
    assert!(actor.records.is_empty());
    for (id, previous) in ids.iter().zip(&states) {
        let record = store
            .retained_job(*id)
            .await
            .unwrap()
            .unwrap()
            .into_job()
            .unwrap();
        let interrupted = has_transfer_activity(previous);
        let was_finalizing = *previous == JobState::Finalizing;
        assert_eq!(
            record.job.state,
            if interrupted {
                JobState::Interrupted
            } else if was_finalizing {
                JobState::Failed
            } else {
                previous.clone()
            }
        );
        assert_eq!(
            record.job.revision,
            // Recovery publication has two observed completions: a no-op
            // prepare on the same volume, then the failed publish. Each fences
            // its state with a revision; stale transfer recovery has one.
            if was_finalizing {
                9
            } else if interrupted {
                8
            } else {
                7
            }
        );
        assert_eq!(record.job.metrics, TransferMetrics::default());
    }
    let cursor = actor.cursor;
    actor.recover().await.unwrap();
    assert_eq!(
        actor.cursor, cursor,
        "a second recovery has no stale telemetry to persist"
    );
    drop(actor);
    store.close().await.unwrap();

    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.startup_catalog().await.unwrap().cursor, cursor);
    for id in ids {
        assert_eq!(
            reopened
                .retained_job(id)
                .await
                .unwrap()
                .unwrap()
                .into_job()
                .unwrap()
                .job
                .metrics,
            TransferMetrics::default()
        );
    }
    reopened.close().await.unwrap();
}
