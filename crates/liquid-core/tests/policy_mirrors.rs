#[path = "support/mod.rs"]
mod support;
use liquid_core::{
    service::Service,
    store::{AttemptReason, Store},
};
use liquid_protocol::{
    Command, GlobalLimits, Job, JobState, Reply, TransferMode, TransferPolicy, Uuid, Verification,
};
use sha2::{Digest, Sha256};
use std::{sync::atomic::Ordering, time::Duration};
use support::{Fixture, payload};
use tokio::time::{sleep, timeout};

fn job(reply: Reply) -> Job {
    if let Reply::Job(job) = reply {
        job
    } else {
        panic!("{reply:?}")
    }
}
async fn terminal(service: &Service, id: Uuid) -> Job {
    timeout(Duration::from_secs(20), async {
        loop {
            let current = job(service.call(Command::Inspect { id }).await);
            if current.state.is_terminal() {
                return current;
            }
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn persisted_limits_reject_stale_or_invalid_changes_without_overwriting() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let Reply::Snapshot(initial) = service.call(Command::List).await else {
        panic!()
    };
    let limits = GlobalLimits {
        active_jobs: 4,
        global_streams: 3,
        host_streams: 2,
        volume_writers: 1,
        global_bytes_per_second: Some(1_048_576),
        host_bytes_per_second: Some(524_288),
    };
    let Reply::Limits { revision, .. } = service
        .call(Command::SetLimits {
            limits: limits.clone(),
            expected_revision: initial.limits_revision,
        })
        .await
    else {
        panic!()
    };
    for proposed in [
        GlobalLimits::default(),
        GlobalLimits {
            global_streams: 65,
            ..limits.clone()
        },
    ] {
        assert!(matches!(
            service
                .call(Command::SetLimits {
                    limits: proposed,
                    expected_revision: initial.limits_revision
                })
                .await,
            Reply::Error(_)
        ));
    }
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
    let store = Store::open(&path).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let Reply::Snapshot(reopened) = service.call(Command::List).await else {
        panic!()
    };
    assert_eq!(reopened.limits, limits);
    assert_eq!(reopened.limits_revision, revision);
    service.call(Command::Shutdown).await;
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn mirror_failover_restarts_without_mixing_and_only_publishes_the_supplied_hash() {
    for correct_reference in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let size = 2 * 1024 * 1024;
        let broken = Fixture::start(size).await;
        broken.mode.store(4, Ordering::SeqCst);
        let alternative = Fixture::start(size).await;
        let bytes = payload(0, size);
        let reference: String = if correct_reference {
            Sha256::digest(&bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect()
        } else {
            "0".repeat(64)
        };
        let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let added = job(service
            .call(Command::Add {
                start_mode: liquid_protocol::StartMode::Immediate,
                policy: TransferPolicy {
                    mode: TransferMode::Sequential,
                    ..Default::default()
                },
                url: broken.url.clone(),
                destination: dir.path().join("result.bin"),
                idempotency_key: Uuid::new_v4(),
                expected_sha256: Some(reference),
            })
            .await);
        let failed = terminal(&service, added.id).await;
        assert_eq!(failed.state, JobState::Failed);
        let original = store.load().await.unwrap().0.remove(0);
        let original_bytes = std::fs::read(&original.temporary).unwrap();
        let configured = job(service
            .call(Command::SetMirrors {
                id: added.id,
                urls: vec![alternative.url.clone()],
                expected_revision: Some(failed.revision),
            })
            .await);
        assert!(
            !serde_json::to_string(&configured)
                .unwrap()
                .contains("fixture=private")
        );
        assert_eq!(configured.mirror_origins.len(), 1);
        job(service
            .call(Command::Retry {
                id: added.id,
                expected_revision: Some(configured.revision),
            })
            .await);
        let done = terminal(&service, added.id).await;
        assert_eq!(std::fs::read(&original.temporary).unwrap(), original_bytes);
        assert_eq!(alternative.requests.lock().unwrap().len(), 1);
        assert!(
            !alternative.requests.lock().unwrap()[0]
                .to_ascii_lowercase()
                .contains("range:")
        );
        let stored = store.load().await.unwrap().0.remove(0);
        assert_eq!(stored.mirror_index, 1);
        assert!(matches!(
            stored.attempts.last().unwrap().reason,
            AttemptReason::MirrorRestart
        ));
        assert_eq!(stored.attempts.last().unwrap().start_offset, 0);
        if correct_reference {
            assert_eq!(done.state, JobState::Completed);
            assert_eq!(done.verification, Verification::Matched);
            assert_eq!(std::fs::read(done.destination).unwrap(), bytes);
        } else {
            assert_eq!(done.state, JobState::Failed);
            assert_eq!(done.verification, Verification::Mismatch);
            assert!(!done.destination.exists());
            assert_eq!(std::fs::read(stored.temporary).unwrap(), bytes);
        }
        service.call(Command::Shutdown).await;
        task.await.unwrap().unwrap();
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn mirrors_without_reference_or_over_budget_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/gone", listener.local_addr().unwrap());
    drop(listener);
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let added = job(service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            policy: TransferPolicy::default(),
            url: url.clone(),
            destination: dir.path().join("result"),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: None,
        })
        .await);
    let failed = terminal(&service, added.id).await;
    for urls in [vec![url.clone()], vec![url; 5]] {
        let Reply::Error(problem) = service
            .call(Command::SetMirrors {
                id: added.id,
                urls,
                expected_revision: Some(failed.revision),
            })
            .await
        else {
            panic!()
        };
        assert_eq!(problem.code, "mirror_reference_required");
    }
    let unchanged = job(service.call(Command::Inspect { id: added.id }).await);
    assert_eq!(unchanged.revision, failed.revision);
    assert!(unchanged.mirror_origins.is_empty());
    service.call(Command::Shutdown).await;
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn aggregate_rate_cap_also_governs_sequential_jobs_and_survives_live_reduction() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let Reply::Snapshot(initial) = service.call(Command::List).await else {
        panic!()
    };
    let limits = GlobalLimits {
        global_bytes_per_second: Some(1_048_576),
        ..Default::default()
    };
    let Reply::Limits { revision, .. } = service
        .call(Command::SetLimits {
            limits: limits.clone(),
            expected_revision: initial.limits_revision,
        })
        .await
    else {
        panic!()
    };
    let fixtures = [
        Fixture::start(2 * 1024 * 1024).await,
        Fixture::start(2 * 1024 * 1024).await,
    ];
    let started = tokio::time::Instant::now();
    let mut jobs = Vec::new();
    for (i, fixture) in fixtures.iter().enumerate() {
        jobs.push(job(service
            .call(Command::Add {
                start_mode: liquid_protocol::StartMode::Immediate,
                policy: TransferPolicy {
                    mode: TransferMode::Sequential,
                    ..Default::default()
                },
                url: fixture.url.clone(),
                destination: dir.path().join(format!("cap-{i}.bin")),
                idempotency_key: Uuid::new_v4(),
                expected_sha256: None,
            })
            .await));
    }
    sleep(Duration::from_millis(300)).await;
    assert!(matches!(
        service
            .call(Command::SetLimits {
                limits: GlobalLimits {
                    global_bytes_per_second: Some(524_288),
                    ..limits
                },
                expected_revision: revision
            })
            .await,
        Reply::Limits { .. }
    ));
    for added in jobs {
        let done = terminal(&service, added.id).await;
        assert_eq!(done.state, JobState::Completed, "{:?}", done.problem);
        assert_eq!(
            std::fs::read(done.destination).unwrap(),
            payload(0, 2 * 1024 * 1024)
        );
    }
    // Even before accounting for the reduction, 4 MiB with an initial 1 MiB
    // burst cannot complete within 2.75 seconds at a 1 MiB/s global cap.
    assert!(
        started.elapsed() >= Duration::from_millis(2750),
        "aggregate limiter bypassed: {:?}",
        started.elapsed()
    );
    service.call(Command::Shutdown).await;
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}
