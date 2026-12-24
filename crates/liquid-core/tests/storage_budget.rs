//! Real HTTP and actor boundaries for logical quotas; no benchmark/native claim.
mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{
    Command, GlobalLimits, Job, JobState, Reply, StartMode, TransferMode, TransferPolicy, Uuid,
    Verification, storage::StorageQuotas,
};
use sha2::{Digest, Sha256};
use std::{path::Path, time::Duration};
use tokio::time::{sleep, timeout};

fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected Job, got {other:?}"),
    }
}
async fn snapshot(service: &Service) -> liquid_protocol::Snapshot {
    match service.call(Command::List).await {
        Reply::Snapshot(value) => value,
        other => panic!("snapshot: {other:?}"),
    }
}
fn add(url: &str, output: &Path, key: Uuid, mode: StartMode, rate: Option<u64>) -> Command {
    Command::Add {
        start_mode: mode,
        url: url.into(),
        destination: output.into(),
        idempotency_key: key,
        expected_sha256: None,
        policy: TransferPolicy {
            mode: TransferMode::Sequential,
            bytes_per_second: rate,
            ..Default::default()
        },
    }
}
async fn wait(service: &Service, id: Uuid, predicate: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(20), async {
        loop {
            let current = job(service.call(Command::Inspect { id }).await);
            if predicate(&current) {
                return current;
            }
            assert!(
                !matches!(current.state, JobState::Failed | JobState::Interrupted),
                "unexpected terminal state: {current:?}"
            );
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap()
}
async fn quotas(service: &Service, value: StorageQuotas) {
    let before = snapshot(service).await;
    match service
        .call(Command::SetStorageQuotas {
            quotas: value.clone(),
            expected_revision: before.storage_budget.revision,
        })
        .await
    {
        Reply::StorageQuotas { quotas, revision } => {
            assert_eq!(quotas, value);
            assert_eq!(revision, before.storage_budget.revision + 1);
        }
        other => panic!("set quotas: {other:?}"),
    }
}

#[tokio::test]
async fn lowered_quotas_keep_active_credit_and_a_waiting_head_does_not_write_in_a_loop() {
    timeout(Duration::from_secs(60), async {
        let size = 1024 * 1024;
        let fixture = support::Fixture::start(size).await;
        let directory = tempfile::tempdir().unwrap();
        let database = directory.path().join("state.sqlite");
        let store = Store::open(&database).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        assert!(matches!(
            service
                .call(Command::SetLimits {
                    limits: GlobalLimits {
                        active_jobs: 1,
                        ..Default::default()
                    },
                    expected_revision: 0
                })
                .await,
            Reply::Limits { .. }
        ));
        let key = Uuid::new_v4();
        let original = add(
            &fixture.url,
            &directory.path().join("first.bin"),
            key,
            StartMode::Immediate,
            Some(256 * 1024),
        );
        let first = job(service.call(original.clone()).await);
        let second = job(service
            .call(add(
                &fixture.url,
                &directory.path().join("second.bin"),
                Uuid::new_v4(),
                StartMode::Held,
                None,
            ))
            .await);
        for name in ["third.bin", "fourth.bin"] {
            assert_eq!(
                job(service
                    .call(add(
                        &fixture.url,
                        &directory.path().join(name),
                        Uuid::new_v4(),
                        StartMode::Held,
                        None
                    ))
                    .await)
                .state,
                JobState::Held
            );
        }
        job(service
            .call(Command::Start {
                id: second.id,
                expected_revision: Some(second.revision),
            })
            .await);
        let transferring = wait(&service, first.id, |job| {
            job.state == JobState::Transferring && job.received >= 32 * 1024
        })
        .await;
        let before = snapshot(&service).await;
        assert_eq!(before.storage_budget.active_reservations, 1);
        quotas(
            &service,
            StorageQuotas {
                job_json_bytes: 65536,
                metadata_bytes: 65536,
                event_bytes: 65536,
                ..Default::default()
            },
        )
        .await;
        let reduced = snapshot(&service).await;
        assert!(reduced.storage_budget.over_quota(&reduced.storage).unwrap()[0]);
        assert_eq!(reduced.storage_budget.active_reservations, 1);
        assert_eq!(
            reduced.storage_budget.reserved,
            before.storage_budget.reserved
        );
        job(service
            .call(Command::Pause {
                id: first.id,
                expected_revision: Some(transferring.revision),
            })
            .await);
        let paused = wait(&service, first.id, |job| job.state == JobState::Paused).await;
        assert!(paused.durable_bytes > 0 && paused.durable_bytes < size as u64);
        let waiting = wait(&service, second.id, |job| {
            job.state == JobState::Queued
                && job
                    .problem
                    .as_ref()
                    .is_some_and(|problem| problem.code == "storage_quota_exceeded")
        })
        .await;
        assert_eq!(waiting.generation, 0);
        assert!(!second.destination.exists());
        let stable = snapshot(&service).await;
        sleep(Duration::from_millis(650)).await; // More than two actual250ms actor ticks.
        let later = snapshot(&service).await;
        assert_eq!(later.cursor, stable.cursor);
        assert_eq!(later.storage.revision, stable.storage.revision);
        let replay = job(service.call(original).await);
        assert_eq!(replay.id, first.id);
        assert_eq!(replay.state, JobState::Paused);
        let rejected = service
            .call(add(
                &fixture.url,
                &directory.path().join("absent-parent").join("new.bin"),
                Uuid::new_v4(),
                StartMode::Held,
                None,
            ))
            .await;
        assert!(
            matches!(rejected, Reply::Error(problem) if problem.code == "storage_quota_exceeded")
        );
        assert_eq!(snapshot(&service).await.cursor, stable.cursor);
        quotas(&service, StorageQuotas::default()).await;
        let second_done = wait(&service, second.id, |job| job.state == JobState::Completed).await;
        job(service
            .call(Command::Resume {
                id: first.id,
                expected_revision: Some(paused.revision),
            })
            .await);
        let first_done = wait(&service, first.id, |job| job.state == JobState::Completed).await;
        assert_eq!(first_done.generation, 2);
        let expected = support::payload(0, size);
        let digest = Sha256::digest(&expected)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        for completed in [first_done, second_done] {
            assert_eq!(
                tokio::fs::read(&completed.destination).await.unwrap(),
                expected
            );
            assert_eq!(completed.local_sha256.as_deref(), Some(digest.as_str()));
            assert_eq!(completed.verification, Verification::NotRequested);
        }
        assert_eq!(
            snapshot(&service).await.storage_budget.active_reservations,
            0
        );
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
        store.close().await.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_manual_ledger_denial_precedes_the_probe_body_and_any_temporary_file() {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
        sync::oneshot,
    };
    timeout(Duration::from_secs(20), async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/virtual.bin", listener.local_addr().unwrap());
        let (release, released) = oneshot::channel();
        let fixture = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0; 1];
                assert_eq!(socket.read(&mut byte).await.unwrap(), 1);
                request.push(byte[0]); assert!(request.len() <= 16 * 1024);
            }
            assert!(String::from_utf8(request).unwrap().to_ascii_lowercase().contains("range: bytes=0-0\r\n"));
            socket.write_all(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-0/3221225472\r\nContent-Length: 1\r\nETag: \"budget-fixture\"\r\n\r\n").await.unwrap();
            // Withhold the body until the actor has reported a terminal refusal.
            let _ = released.await;
        });
        let directory = tempfile::tempdir().unwrap();
        let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        quotas(&service, StorageQuotas { ledger_bytes: 65536, ..Default::default() }).await;
        let created = job(service.call(Command::Add { start_mode: StartMode::Immediate, url,
            destination: directory.path().join("virtual.bin"), idempotency_key: Uuid::new_v4(), expected_sha256: None,
            policy: TransferPolicy { mode: TransferMode::Manual, max_streams: 2, ..Default::default() } }).await);
        let failed = wait(&service, created.id, |job| job.state == JobState::Failed).await;
        assert_eq!(failed.problem.unwrap().code, "storage_quota_exceeded");
        assert_eq!(failed.received, 0); assert_eq!(failed.durable_bytes, 0);
        assert_eq!(failed.generation, 1);
        assert!(!failed.destination.exists());
        let retained = store.retained_job(created.id).await.unwrap().unwrap().into_job().unwrap();
        assert!(!retained.temporary.exists());
        let final_state = snapshot(&service).await;
        assert_eq!(final_state.storage.ledger_bytes, 0);
        assert_eq!(final_state.storage_budget.active_reservations, 0);
        release.send(()).unwrap(); fixture.await.unwrap();
        assert!(matches!(service.call(Command::Shutdown).await, Reply::Accepted));
        task.await.unwrap().unwrap(); store.close().await.unwrap();
    }).await.unwrap();
}
