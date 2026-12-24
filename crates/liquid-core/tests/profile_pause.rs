//! Shared daemon profile controls against real HTTP, SQLite and partial files.
mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{
    Command, GlobalLimits, Job, JobState, Reply, StartMode, TransferMode, TransferPolicy, Uuid,
    profile_control::{ProfileControl, ProfileControlPhase},
    storage::StorageQuotas,
};
use std::{path::Path, time::Duration};
use tokio::time::{sleep, timeout};

fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("Job: {other:?}"),
    }
}
fn control(reply: Reply) -> ProfileControl {
    match reply {
        Reply::ProfileControl(value) => value,
        other => panic!("ProfileControl: {other:?}"),
    }
}
fn assert_job_unchanged(actual: Job, expected: &Job) {
    assert_eq!(
        serde_json::to_value(actual).unwrap(),
        serde_json::to_value(expected).unwrap()
    );
}
fn add(url: &str, destination: &Path, mode: StartMode) -> Command {
    Command::Add {
        url: url.into(),
        destination: destination.into(),
        start_mode: mode,
        idempotency_key: Uuid::new_v4(),
        expected_sha256: None,
        policy: TransferPolicy {
            mode: TransferMode::Sequential,
            bytes_per_second: Some(512 * 1024),
            ..Default::default()
        },
    }
}
async fn wait_job(service: &Service, id: Uuid, test: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(20), async {
        loop {
            let current = job(service.call(Command::Inspect { id }).await);
            if test(&current) {
                return current;
            }
            assert!(
                !matches!(current.state, JobState::Failed | JobState::Cancelled),
                "{current:?}"
            );
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("bounded job wait")
}
async fn paused(service: &Service) -> ProfileControl {
    timeout(Duration::from_secs(20), async {
        loop {
            let value = control(service.call(Command::GetProfileControl).await);
            if value.phase == ProfileControlPhase::Paused {
                return value;
            }
            assert!(value.admission_paused);
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("bounded profile barrier")
}
async fn stop(
    service: &Service,
    task: tokio::task::JoinHandle<Result<(), liquid_protocol::Problem>>,
) {
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    timeout(Duration::from_secs(15), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn durable_profile_pause_resumes_only_its_cohort_and_preserves_held_and_individual_pause() {
    let fixture = support::Fixture::start(1024 * 1024).await;
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("state.sqlite");
    let store = Store::open(&database).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    assert!(matches!(
        service
            .call(Command::SetLimits {
                limits: GlobalLimits {
                    active_jobs: 1,
                    ..Default::default()
                },
                expected_revision: 0,
            })
            .await,
        Reply::Limits { .. }
    ));
    let first = job(service
        .call(add(
            &fixture.url,
            &dir.path().join("first.bin"),
            StartMode::Immediate,
        ))
        .await);
    let manual = job(service
        .call(add(
            &fixture.url,
            &dir.path().join("manual.bin"),
            StartMode::Immediate,
        ))
        .await);
    let manual = job(service
        .call(Command::Pause {
            id: manual.id,
            expected_revision: Some(manual.revision),
        })
        .await);
    assert_eq!(manual.state, JobState::Paused);
    assert_eq!(manual.generation, 0);
    let held = job(service
        .call(add(
            &fixture.url,
            &dir.path().join("held.bin"),
            StartMode::Held,
        ))
        .await);
    wait_job(&service, first.id, |job| {
        job.state == JobState::Transferring && job.received >= 65536 && job.received < 1024 * 1024
    })
    .await;
    let request_id = Uuid::new_v4();
    let intent = control(
        service
            .call(Command::PauseProfile {
                request_id,
                expected_revision: 0,
            })
            .await,
    );
    assert_eq!(intent.phase, ProfileControlPhase::Pausing);
    assert_eq!(intent.pending, 1);
    let settled = paused(&service).await;
    assert_eq!(settled.revision, 1);
    assert_eq!(settled.paused, 1);
    let partial = job(service.call(Command::Inspect { id: first.id }).await);
    assert_eq!(partial.state, JobState::Paused);
    assert!(partial.resumable && partial.durable_bytes >= 65536);
    assert!(partial.durable_bytes < 1024 * 1024);
    assert!(!dir.path().join("first.bin").exists());
    // No new network or generation is admitted through the durable gate.
    let requests = fixture.requests.lock().unwrap().len();
    let queued = job(service
        .call(add(
            &fixture.url,
            &dir.path().join("queued.bin"),
            StartMode::Immediate,
        ))
        .await);
    sleep(Duration::from_millis(100)).await;
    assert_eq!(fixture.requests.lock().unwrap().len(), requests);
    assert_eq!(
        job(service.call(Command::Inspect { id: queued.id }).await).generation,
        0
    );
    assert!(!dir.path().join("queued.bin").exists());
    stop(&service, task).await;
    store.close().await.unwrap();
    let store = Store::open(&database).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let restarted = control(service.call(Command::GetProfileControl).await);
    assert_eq!(restarted, settled);
    assert_eq!(
        job(service.call(Command::Inspect { id: first.id }).await).durable_bytes,
        partial.durable_bytes
    );
    let resumed = control(
        service
            .call(Command::ContinueProfile {
                request_id: Uuid::new_v4(),
                expected_revision: restarted.revision,
            })
            .await,
    );
    assert_eq!(resumed.continued, 1);
    assert!(!resumed.admission_paused);
    let completed = wait_job(&service, first.id, |job| job.state == JobState::Completed).await;
    assert_eq!(completed.generation, partial.generation + 1);
    wait_job(&service, queued.id, |job| job.state == JobState::Completed).await;
    assert_eq!(
        std::fs::read(dir.path().join("first.bin")).unwrap(),
        support::payload(0, 1024 * 1024)
    );
    assert_eq!(
        std::fs::read(dir.path().join("queued.bin")).unwrap(),
        support::payload(0, 1024 * 1024)
    );
    let range = format!("range: bytes={}-", partial.durable_bytes);
    assert!(
        fixture
            .requests
            .lock()
            .unwrap()
            .iter()
            .any(|raw| raw.to_ascii_lowercase().contains(&range))
    );
    assert_job_unchanged(
        job(service.call(Command::Inspect { id: manual.id }).await),
        &manual,
    );
    assert_job_unchanged(
        job(service.call(Command::Inspect { id: held.id }).await),
        &held,
    );
    assert!(!dir.path().join("manual.bin").exists());
    assert!(!dir.path().join("held.bin").exists());
    stop(&service, task).await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn profile_pause_and_idempotent_individual_pause_work_under_quota_debt() {
    let fixture = support::Fixture::start(1024 * 1024).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let first = job(service
        .call(add(
            &fixture.url,
            &dir.path().join("first.bin"),
            StartMode::Immediate,
        ))
        .await);
    for i in 0..6 {
        let saved = job(service
            .call(add(
                &fixture.url,
                &dir.path().join(format!("held-{i}.bin")),
                StartMode::Held,
            ))
            .await);
        assert_eq!(saved.state, JobState::Held);
    }
    wait_job(&service, first.id, |job| {
        job.state == JobState::Transferring && job.received >= 65536 && job.received < 1024 * 1024
    })
    .await;
    assert!(matches!(
        service
            .call(Command::SetStorageQuotas {
                quotas: StorageQuotas {
                    job_json_bytes: 65536,
                    metadata_bytes: 65536,
                    ..Default::default()
                },
                expected_revision: 0,
            })
            .await,
        Reply::StorageQuotas { .. }
    ));
    let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
        panic!("Snapshot")
    };
    assert!(
        snapshot
            .storage_budget
            .over_quota(&snapshot.storage)
            .unwrap()[1]
    );
    let request_id = Uuid::new_v4();
    control(
        service
            .call(Command::PauseProfile {
                request_id,
                expected_revision: 0,
            })
            .await,
    );
    let settled = paused(&service).await;
    assert_eq!(settled.paused, 1);
    let individual = job(service.call(Command::Inspect { id: first.id }).await);
    assert_job_unchanged(
        job(service
            .call(Command::Pause {
                id: first.id,
                expected_revision: Some(individual.revision),
            })
            .await),
        &individual,
    );
    let excluded = control(service.call(Command::GetProfileControl).await);
    assert_eq!(excluded.revision, settled.revision);
    assert_eq!(excluded.paused, 0);
    assert_eq!(excluded.skipped, 1);
    assert_eq!(
        control(
            service
                .call(Command::PauseProfile {
                    request_id,
                    expected_revision: 0
                })
                .await
        ),
        excluded
    );
    let requests = fixture.requests.lock().unwrap().len();
    let continued = control(
        service
            .call(Command::ContinueProfile {
                request_id: Uuid::new_v4(),
                expected_revision: excluded.revision,
            })
            .await,
    );
    assert_eq!(continued.continued, 0);
    assert_eq!(continued.skipped, 1);
    sleep(Duration::from_millis(100)).await;
    assert_eq!(fixture.requests.lock().unwrap().len(), requests);
    assert_job_unchanged(
        job(service.call(Command::Inspect { id: first.id }).await),
        &individual,
    );
    assert!(!dir.path().join("first.bin").exists());
    stop(&service, task).await;
    store.close().await.unwrap();
}
