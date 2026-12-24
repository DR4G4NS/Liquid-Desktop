//! Production Service/SQLite/loopback tests for cold records. Recovery seeds
//! below are explicitly synthetic metadata, not physical power-loss evidence.
use super::*;
use liquid_protocol::{TransferMode, catalog::JobQuery};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
#[path = "mod.rs"]
mod network_fixture;

fn sequential() -> TransferPolicy {
    TransferPolicy {
        mode: TransferMode::Sequential,
        max_streams: 1,
        bytes_per_second: None,
    }
}
async fn call(service: &Service, command: Command) -> Reply {
    tokio::time::timeout(Duration::from_secs(5), service.call(command))
        .await
        .expect("bounded service command")
}
fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected Job: {other:?}"),
    }
}
async fn snapshot(service: &Service) -> Snapshot {
    match call(service, Command::List).await {
        Reply::Snapshot(snapshot) => snapshot,
        other => panic!("expected Snapshot: {other:?}"),
    }
}
async fn inspect(service: &Service, id: Uuid) -> Job {
    job(call(service, Command::Inspect { id }).await)
}
async fn wait(service: &Service, id: Uuid, predicate: impl Fn(&Job) -> bool) -> Job {
    tokio::time::timeout(Duration::from_secs(12), async {
        for _ in 0..600 {
            let current = inspect(service, id).await;
            if predicate(&current) {
                return current;
            }
            assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
            let status = snapshot(service).await;
            assert!(status.catalog.active <= 1 && status.catalog.resident <= 1);
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("bounded state polling exhausted")
    })
    .await
    .expect("bounded state wait")
}
async fn stop(service: Service, task: tokio::task::JoinHandle<Result<(), Problem>>, store: &Store) {
    assert!(matches!(
        call(&service, Command::Shutdown).await,
        Reply::Accepted
    ));
    drop(service);
    tokio::time::timeout(Duration::from_secs(12), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    store.close().await.unwrap();
}
async fn held(
    service: &Service,
    url: &str,
    destination: PathBuf,
    key: Uuid,
    reference: Option<String>,
) -> Job {
    job(call(
        service,
        Command::Add {
            start_mode: StartMode::Held,
            url: url.into(),
            destination,
            idempotency_key: key,
            expected_sha256: reference,
            policy: sequential(),
        },
    )
    .await)
}
fn digest_file(path: &Path) -> String {
    let mut file = std::fs::File::open(path).unwrap();
    let mut buffer = [0u8; 65536];
    let mut hash = Sha256::new();
    loop {
        let count = std::io::Read::read(&mut file, &mut buffer).unwrap();
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
fn fixture_digest(size: usize) -> String {
    let mut hash = Sha256::new();
    for offset in (0..size).step_by(65536) {
        hash.update(network_fixture::payload(offset, (size - offset).min(65536)));
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[tokio::test]
async fn real_service_keeps_160_held_jobs_cold_and_controls_an_off_page_job_without_gets() {
    let fixture = network_fixture::Fixture::start(1024 * 1024).await;
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let mut accepted = Vec::new();
    for n in 0..160 {
        let key = Uuid::new_v4();
        let destination = directory.path().join(format!("held-{n:03}.bin"));
        accepted.push((
            held(&service, &fixture.url, destination.clone(), key, None).await,
            key,
            destination,
        ));
    }
    let initial = snapshot(&service).await;
    assert_eq!(initial.catalog.total, 160);
    assert_eq!(initial.catalog.resident, 0);
    assert_eq!(initial.catalog.active, 0);
    assert!(initial.jobs.is_empty());
    let page = match call(
        &service,
        Command::ListJobs {
            request_id: Uuid::new_v4(),
            query: JobQuery::default(),
        },
    )
    .await
    {
        Reply::Jobs(page) => page,
        other => panic!("{other:?}"),
    };
    assert_eq!(page.total, 160);
    assert_eq!(page.entries.len(), 32);
    let (original, key, path) = accepted[0].clone();
    assert!(!page.entries.iter().any(|entry| entry.job.id == original.id));
    let policy = TransferPolicy {
        mode: TransferMode::Manual,
        max_streams: 2,
        bytes_per_second: Some(1024 * 1024),
    };
    let changed = job(call(
        &service,
        Command::SetPolicy {
            id: original.id,
            policy: policy.clone(),
            expected_revision: Some(original.revision),
        },
    )
    .await);
    let mut config = Queue::general().config;
    config.name = "Cold metadata queue".into();
    config.active_jobs = 1;
    let queue = match call(
        &service,
        Command::CreateQueue {
            config,
            idempotency_key: Uuid::new_v4(),
        },
    )
    .await
    {
        Reply::Queue(queue) => queue,
        other => panic!("{other:?}"),
    };
    let moved = job(call(
        &service,
        Command::SetJobQueue {
            id: original.id,
            expected_revision: Some(changed.revision),
            selection: queue.selection(),
            priority: liquid_protocol::queues::Priority::High,
            inherit_policy: false,
        },
    )
    .await);
    assert_eq!(moved.policy, policy);
    assert_eq!(moved.placement.queue_id, queue.id);
    assert_eq!(moved.generation, 0);
    assert_eq!(moved.destination, original.destination);
    let filtered = match call(
        &service,
        Command::ListJobs {
            request_id: Uuid::new_v4(),
            query: JobQuery {
                queue_id: Some(queue.id),
                ..Default::default()
            },
        },
    )
    .await
    {
        Reply::Jobs(page) => page,
        other => panic!("{other:?}"),
    };
    assert_eq!(filtered.total, 1);
    assert_eq!(filtered.entries[0].job.id, original.id);
    let before = snapshot(&service).await;
    let replay = held(&service, &fixture.url, path, key, None).await;
    assert_eq!((replay.id, replay.revision), (moved.id, moved.revision));
    let after = snapshot(&service).await;
    assert_eq!(after.cursor, before.cursor);
    assert_eq!(after.catalog.epochs, before.catalog.epochs);
    assert_eq!(after.catalog.total, 160);
    assert!(after.jobs.is_empty());
    assert_eq!(after.catalog.resident, 0);
    for (job, _, _) in &accepted {
        let record = store
            .retained_job(job.id)
            .await
            .unwrap()
            .unwrap()
            .into_job()
            .unwrap();
        assert_eq!(record.job.state, JobState::Held);
        assert_eq!(record.job.generation, 0);
        assert!(!record.job.destination.exists());
        assert!(!record.temporary.exists());
    }
    assert!(
        fixture.requests.lock().unwrap().is_empty(),
        "metadata controls and replay cannot perform a GET"
    );
    stop(service, task, &store).await;
}

#[tokio::test]
async fn cold_start_pause_resume_completion_and_cancel_retirement_use_real_barriers() {
    let size = 8 * 1024 * 1024;
    let fixture = network_fixture::Fixture::start(size).await;
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let (mut limits, revision) = store.limits().await.unwrap();
    limits.active_jobs = 1;
    store.set_limits(limits, revision).await.unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let reference = fixture_digest(size);
    let mut jobs = Vec::new();
    for n in 0..40 {
        jobs.push(
            held(
                &service,
                &fixture.url,
                directory.path().join(format!("transfer-{n:02}.bin")),
                Uuid::new_v4(),
                (n == 0).then(|| reference.clone()),
            )
            .await,
        );
    }
    let first_page = match call(
        &service,
        Command::ListJobs {
            request_id: Uuid::new_v4(),
            query: JobQuery::default(),
        },
    )
    .await
    {
        Reply::Jobs(page) => page,
        other => panic!("{other:?}"),
    };
    assert!(
        !first_page
            .entries
            .iter()
            .any(|entry| [jobs[0].id, jobs[1].id].contains(&entry.job.id))
    );
    assert!(fixture.requests.lock().unwrap().is_empty());
    job(call(
        &service,
        Command::Start {
            id: jobs[0].id,
            expected_revision: Some(jobs[0].revision),
        },
    )
    .await);
    let running = wait(&service, jobs[0].id, |job| {
        job.state == JobState::Transferring && job.received >= 65536
    })
    .await;
    let draining = job(call(
        &service,
        Command::Pause {
            id: running.id,
            expected_revision: Some(running.revision),
        },
    )
    .await);
    assert_eq!(draining.state, JobState::Pausing);
    let paused = wait(&service, running.id, |job| job.state == JobState::Paused).await;
    assert!(paused.durable_bytes >= 65536 && paused.resumable);
    assert_eq!(paused.received, paused.durable_bytes);
    assert_eq!(paused.generation, 1);
    let checkpoint = store
        .retained_job(paused.id)
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .unwrap();
    assert_eq!(
        std::fs::metadata(&checkpoint.temporary).unwrap().len(),
        paused.durable_bytes
    );
    let cold = snapshot(&service).await;
    assert!(cold.jobs.is_empty());
    assert_eq!((cold.catalog.total, cold.catalog.resident), (40, 0));
    job(call(
        &service,
        Command::Resume {
            id: paused.id,
            expected_revision: Some(paused.revision),
        },
    )
    .await);
    let completed = wait(&service, paused.id, |job| job.state == JobState::Completed).await;
    assert_eq!(completed.generation, 2);
    assert_eq!(completed.durable_bytes, size as u64);
    assert_eq!(completed.verification, Verification::Matched);
    assert_eq!(digest_file(&completed.destination), reference);
    let requests = fixture.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[1]
            .to_ascii_lowercase()
            .contains(&format!("range: bytes={}-", paused.durable_bytes))
    );
    let before_cancel = jobs[1].clone();
    job(call(
        &service,
        Command::Start {
            id: before_cancel.id,
            expected_revision: Some(before_cancel.revision),
        },
    )
    .await);
    let running = wait(&service, before_cancel.id, |job| {
        job.state == JobState::Transferring && job.received >= 65536
    })
    .await;
    let draining = job(call(
        &service,
        Command::Cancel {
            id: running.id,
            expected_revision: Some(running.revision),
        },
    )
    .await);
    assert_eq!(draining.state, JobState::Cancelling);
    let cancelled = wait(&service, running.id, |job| job.state == JobState::Cancelled).await;
    let partial = store
        .retained_job(cancelled.id)
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .unwrap()
        .temporary;
    let before = digest_file(&partial);
    let bytes = std::fs::metadata(&partial).unwrap().len();
    assert_eq!(bytes, cancelled.durable_bytes);
    assert!(bytes > 0);
    assert!(!cancelled.destination.exists());
    let receipt = match call(
        &service,
        Command::RetireRecord {
            id: cancelled.id,
            expected_revision: cancelled.revision,
        },
    )
    .await
    {
        Reply::RetiredRecord(receipt) => receipt,
        other => panic!("{other:?}"),
    };
    assert_eq!(digest_file(&partial), before);
    assert_eq!(std::fs::metadata(&partial).unwrap().len(), bytes);
    assert_eq!(receipt.previous_revision, cancelled.revision);
    assert!(
        matches!(call(&service,Command::Inspect{id:cancelled.id}).await,Reply::RetiredRecord(seen) if seen==receipt)
    );
    let end = snapshot(&service).await;
    assert!(end.jobs.is_empty());
    assert_eq!(
        (end.catalog.total, end.catalog.resident, end.catalog.active),
        (39, 0, 0)
    );
    assert_eq!(fixture.requests.lock().unwrap().len(), 3);
    stop(service, task, &store).await;
}

#[tokio::test]
async fn more_than_32_synthetic_recoveries_finish_before_the_oldest_queued_http_job_is_admitted() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let (mut limits, revision) = store.limits().await.unwrap();
    limits.active_jobs = 1;
    store.set_limits(limits, revision).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/recovery-order", listener.local_addr().unwrap());
    let size = 256 * 1024;
    let reference = fixture_digest(size);
    let (queued, fingerprint) = prepare_add(
        StartMode::Immediate,
        url,
        directory.path().join("after-recovery.bin"),
        Some(reference.clone()),
        sequential(),
    )
    .unwrap();
    let queued = store
        .insert(queued, Uuid::new_v4(), fingerprint)
        .await
        .unwrap()
        .0;
    let mut expected = Vec::new();
    for n in 0..70 {
        let (record, _) = prepare_add(
            StartMode::Held,
            "http://127.0.0.1:9/no-get".into(),
            directory.path().join(format!("synthetic-{n:02}.bin")),
            None,
            sequential(),
        )
        .unwrap();
        let mut record = record;
        let state = match n % 7 {
            0 => JobState::Transferring,
            1 => JobState::Pausing,
            2 => JobState::Cancelling,
            3 => JobState::Finalizing,
            4 => JobState::Held,
            5 => JobState::Completed,
            _ => JobState::Failed,
        };
        record.job.state = state.clone();
        record.job.generation = 3;
        record.job.revision = 7;
        record.job.metrics = TransferMetrics {
            useful_bytes_per_second: 1,
            eta_seconds: Some(1),
            active_streams: 1,
            reason: "synthetic legacy telemetry".into(),
        };
        let wanted = if has_transfer_activity(&state) {
            JobState::Interrupted
        } else if state == JobState::Finalizing {
            JobState::Failed
        } else {
            state.clone()
        };
        let revision = if state == JobState::Finalizing {
            9
        } else if has_transfer_activity(&state) {
            8
        } else {
            7
        };
        expected.push((record.job.id, wanted, revision));
        store
            .insert(record, Uuid::new_v4(), format!("synthetic-{n}"))
            .await
            .unwrap();
    }
    assert_eq!(store.startup_catalog().await.unwrap().recovery_pending, 70);
    let at_accept = store.clone();
    let captured = expected.clone();
    let server = tokio::spawn(async move {
        tokio::time::timeout(Duration::from_secs(10), async {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut header = Vec::new();
            for _ in 0..16384 {
                header.push(socket.read_u8().await.unwrap());
                if header.ends_with(b"\r\n\r\n") {
                    break;
                }
            }
            assert!(header.ends_with(b"\r\n\r\n"), "bounded fixture header");
            // This happens at the first actual GET, before sending any bytes.
            // The synthetic70 records must already have durable final recovery.
            let records = at_accept
                .batch_references(captured.iter().map(|(id, _, _)| *id).collect())
                .await
                .unwrap();
            assert_eq!(records.len(), 70);
            for (record, (id, state, revision)) in records.iter().zip(&captured) {
                let record = record.as_job().unwrap();
                assert_eq!(
                    (record.job.id, &record.job.state, record.job.revision),
                    (*id, state, *revision)
                );
                assert_eq!(record.job.generation, 3);
                assert_eq!(record.job.metrics, TransferMetrics::default());
            }
            socket
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n"
                    )
                    .as_bytes(),
                )
                .await
                .unwrap();
            for offset in (0..size).step_by(65536) {
                socket
                    .write_all(&network_fixture::payload(
                        offset,
                        (size - offset).min(65536),
                    ))
                    .await
                    .unwrap();
            }
        })
        .await
        .unwrap();
    });
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let initial = snapshot(&service).await;
    assert_eq!(initial.catalog.total, 71);
    assert!(initial.catalog.resident <= 1 && initial.catalog.active <= 1);
    if initial.catalog.recovering {
        assert!(initial.catalog.recovery_pending > 0);
    }
    tokio::time::timeout(Duration::from_secs(12), server)
        .await
        .unwrap()
        .unwrap();
    let done = wait(&service, queued.job.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert_eq!(digest_file(&done.destination), reference);
    assert_eq!(done.verification, Verification::Matched);
    let status = snapshot(&service).await;
    assert!(!status.catalog.recovering);
    assert_eq!(status.catalog.recovery_pending, 0);
    assert!(status.jobs.is_empty());
    assert_eq!(status.catalog.resident, 0);
    for (id, state, revision) in expected {
        let saved = store
            .retained_job(id)
            .await
            .unwrap()
            .unwrap()
            .into_job()
            .unwrap();
        assert_eq!((saved.job.state, saved.job.revision), (state, revision));
        assert_eq!(saved.job.metrics, TransferMetrics::default());
    }
    assert_eq!(store.startup_catalog().await.unwrap().recovery_pending, 0);
    stop(service, task, &store).await;
}
