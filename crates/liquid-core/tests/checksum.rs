mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{Command, Job, JobState, Reply, Uuid, Verification};
use sha2::{Digest, Sha256};
use std::{path::Path, sync::atomic::Ordering, time::Duration};
use support::{Fixture, payload};
use tokio::{
    task::JoinHandle,
    time::{sleep, timeout},
};

struct Running {
    service: Service,
    task: JoinHandle<Result<(), liquid_protocol::Problem>>,
}
impl Running {
    async fn start(store: Store) -> Self {
        let (service, task) = Service::start(store).await.unwrap();
        Self { service, task }
    }
    async fn stop(self) {
        self.service.call(Command::Shutdown).await;
        timeout(Duration::from_secs(15), self.task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
    }
}
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected job: {other:?}"),
    }
}
fn add(fixture: &Fixture, path: &Path, expected: Option<String>, key: Uuid) -> Command {
    Command::Add {
        start_mode: liquid_protocol::StartMode::Immediate,
        policy: liquid_protocol::TransferPolicy {
            mode: liquid_protocol::TransferMode::Sequential,
            ..Default::default()
        },
        url: fixture.url.clone(),
        destination: path.into(),
        idempotency_key: key,
        expected_sha256: expected,
    }
}
async fn wait(service: &Service, id: Uuid, wanted: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(20), async {
        loop {
            let value = job(service.call(Command::Inspect { id }).await);
            if wanted(&value) {
                return value;
            }
            assert_ne!(value.state, JobState::Failed, "{:?}", value.problem);
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn reference_match_and_absence_are_distinct_even_for_empty_files() {
    for size in [0, 131_073] {
        for has_reference in [false, true] {
            let fixture = Fixture::start(size).await;
            let dir = tempfile::tempdir().unwrap();
            let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
            let running = Running::start(store.clone()).await;
            let bytes = payload(0, size);
            let digest = hash(&bytes);
            let added = job(running
                .service
                .call(add(
                    &fixture,
                    &dir.path().join("result.bin"),
                    has_reference.then(|| digest.to_uppercase()),
                    Uuid::new_v4(),
                ))
                .await);
            assert_eq!(
                added.verification,
                if has_reference {
                    Verification::Pending
                } else {
                    Verification::NotRequested
                }
            );
            let done = wait(&running.service, added.id, |j| {
                j.state == JobState::Completed
            })
            .await;
            assert_eq!(done.local_sha256.as_deref(), Some(digest.as_str()));
            assert_eq!(done.expected_sha256, has_reference.then_some(digest));
            assert_eq!(
                done.verification,
                if has_reference {
                    Verification::Matched
                } else {
                    Verification::NotRequested
                }
            );
            assert_eq!(std::fs::read(&done.destination).unwrap(), bytes);
            running.stop().await;
            store.close().await.unwrap();
            let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
            assert_eq!(
                store.load().await.unwrap().0[0].job.verification,
                done.verification
            );
            store.close().await.unwrap();
        }
    }
}

#[tokio::test]
async fn mismatch_never_publishes_and_restart_preserves_the_original_evidence() {
    let size = 131_073;
    let fixture = Fixture::start(size).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let added = job(running
        .service
        .call(add(
            &fixture,
            &dir.path().join("result.bin"),
            Some("0".repeat(64)),
            Uuid::new_v4(),
        ))
        .await);
    let failed = wait(&running.service, added.id, |j| j.state == JobState::Failed).await;
    assert_eq!(failed.problem.unwrap().code, "checksum_mismatch");
    assert_eq!(failed.verification, Verification::Mismatch);
    assert!(!failed.resumable);
    assert_eq!(failed.local_sha256, Some(hash(&payload(0, size))));
    assert!(!failed.destination.exists());
    let original = store.load().await.unwrap().0[0].temporary.clone();
    let bytes = std::fs::read(&original).unwrap();
    assert_eq!(bytes, payload(0, size));
    job(running
        .service
        .call(Command::Retry {
            id: added.id,
            expected_revision: None,
        })
        .await);
    let again = wait(&running.service, added.id, |j| j.state == JobState::Failed).await;
    assert_eq!(again.generation, 2);
    assert_eq!(again.expected_sha256, Some("0".repeat(64)));
    assert_eq!(again.verification, Verification::Mismatch);
    assert_eq!(std::fs::read(original).unwrap(), bytes);
    assert!(!again.destination.exists());
    let (_, _, events) = store.events(0).await.unwrap();
    assert!(
        events.iter().all(
            |e| e.job().expect("job event").verification != Verification::Matched
                && e.job().expect("job event").state != JobState::Completed
        )
    );
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn malformed_reference_is_rejected_before_network_and_idempotency_binds_normalized_hash() {
    let fixture = Fixture::start(1024).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let destination = dir.path().join("result.bin");
    for invalid in ["g".repeat(64), "a".repeat(63), String::new()] {
        assert!(
            matches!(running.service.call(add(&fixture,&destination,Some(invalid),Uuid::new_v4())).await,Reply::Error(p) if p.code=="invalid_sha256")
        );
    }
    assert!(store.load().await.unwrap().0.is_empty());
    assert!(fixture.requests.lock().unwrap().is_empty());
    let key = Uuid::new_v4();
    let digest = hash(&payload(0, 1024));
    let first = job(running
        .service
        .call(add(
            &fixture,
            &destination,
            Some(digest.to_uppercase()),
            key,
        ))
        .await);
    let same = job(running
        .service
        .call(add(&fixture, &destination, Some(digest), key))
        .await);
    assert_eq!(first.id, same.id);
    for changed in [None, Some("0".repeat(64))] {
        assert!(
            matches!(running.service.call(add(&fixture,&destination,changed,key)).await,Reply::Error(p) if p.code=="idempotency_conflict")
        );
    }
    wait(&running.service, first.id, |j| {
        j.state == JobState::Completed
    })
    .await;
    assert_eq!(fixture.requests.lock().unwrap().len(), 1);
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn resume_checks_the_entire_file_not_only_the_last_range() {
    let size = 8 * 1024 * 1024;
    let fixture = Fixture::start(size).await;
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("state.sqlite");
    let store = Store::open(&db).unwrap();
    let running = Running::start(store.clone()).await;
    let digest = hash(&payload(0, size));
    let added = job(running
        .service
        .call(add(
            &fixture,
            &dir.path().join("result.bin"),
            Some(digest.clone()),
            Uuid::new_v4(),
        ))
        .await);
    wait(&running.service, added.id, |j| j.received >= 65536).await;
    job(running
        .service
        .call(Command::Pause {
            id: added.id,
            expected_revision: None,
        })
        .await);
    let paused = wait(&running.service, added.id, |j| j.state == JobState::Paused).await;
    assert_eq!(paused.verification, Verification::Pending);
    assert_eq!(paused.local_sha256, None);
    assert!(paused.durable_bytes > 0 && paused.durable_bytes < size as u64);
    running.stop().await;
    store.close().await.unwrap();
    let store = Store::open(&db).unwrap();
    let running = Running::start(store.clone()).await;
    job(running
        .service
        .call(Command::Resume {
            id: added.id,
            expected_revision: None,
        })
        .await);
    let done = wait(&running.service, added.id, |j| {
        j.state == JobState::Completed
    })
    .await;
    assert_eq!(done.verification, Verification::Matched);
    assert_eq!(done.local_sha256, Some(digest));
    assert_eq!(std::fs::read(done.destination).unwrap(), payload(0, size));
    assert_eq!(
        store.load().await.unwrap().0[0].attempts[1].start_offset,
        paused.durable_bytes
    );
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn truncated_http_body_cannot_be_verified_or_published() {
    let size = 131_072;
    let fixture = Fixture::start(size).await;
    fixture.mode.store(4, Ordering::SeqCst);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let added = job(running
        .service
        .call(add(
            &fixture,
            &dir.path().join("result.bin"),
            Some(hash(&payload(0, size))),
            Uuid::new_v4(),
        ))
        .await);
    let failed = wait(&running.service, added.id, |j| j.state == JobState::Failed).await;
    assert_eq!(failed.verification, Verification::Pending);
    assert!(failed.local_sha256.is_none());
    assert!(!failed.destination.exists());
    assert!(failed.durable_bytes < size as u64);
    running.stop().await;
    store.close().await.unwrap();
}
