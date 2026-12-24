mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{Command, Job, JobState, Reply, Uuid};
use std::{io::Write, sync::atomic::Ordering, time::Duration};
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
        timeout(Duration::from_secs(20), async {
            loop {
                let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
                    panic!("recovery control snapshot")
                };
                if !snapshot.catalog.recovering {
                    assert_eq!(snapshot.catalog.recovery_pending, 0);
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("recovery must settle before explicit Resume");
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
fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected job {other:?}"),
    }
}
async fn wait(service: &Service, id: Uuid, state: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(20), async {
        loop {
            let current = job(service.call(Command::Inspect { id }).await);
            if state(&current) {
                return current;
            }
            assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap()
}
async fn add_pause(running: &Running, fixture: &Fixture, dir: &std::path::Path) -> Job {
    let added = job(running
        .service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            policy: liquid_protocol::TransferPolicy {
                mode: liquid_protocol::TransferMode::Sequential,
                ..Default::default()
            },
            expected_sha256: None,
            url: fixture.url.clone(),
            destination: dir.join("result.bin"),
            idempotency_key: Uuid::new_v4(),
        })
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
    assert!(paused.durable_bytes >= 65536);
    assert_eq!(paused.received, paused.durable_bytes);
    paused
}

#[tokio::test]
async fn pause_reopen_validate_tail_and_resume_exact_bytes() {
    let size = 8 * 1024 * 1024;
    let fixture = Fixture::start(size).await;
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("state.sqlite");
    let store = Store::open(&db).unwrap();
    let running = Running::start(store.clone()).await;
    let paused = add_pause(&running, &fixture, dir.path()).await;
    assert!(paused.resumable);
    let temporary = store.load().await.unwrap().0[0].temporary.clone();
    sleep(Duration::from_millis(40)).await;
    assert_eq!(
        std::fs::metadata(&temporary).unwrap().len(),
        paused.durable_bytes
    );
    running.stop().await;
    store.close().await.unwrap();
    // Bytes written after the last commit are not coverage, even if present.
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&temporary)
        .unwrap();
    file.write_all(b"uncommitted-tail-must-disappear").unwrap();
    file.sync_all().unwrap();
    drop(file);
    let store = Store::open(&db).unwrap();
    let running = Running::start(store.clone()).await;
    let stale = running
        .service
        .call(Command::Resume {
            id: paused.id,
            expected_revision: Some(0),
        })
        .await;
    assert!(matches!(stale,Reply::Error(p) if p.code=="revision_conflict"));
    job(running
        .service
        .call(Command::Resume {
            id: paused.id,
            expected_revision: Some(paused.revision),
        })
        .await);
    let done = wait(&running.service, paused.id, |j| {
        j.state == JobState::Completed
    })
    .await;
    assert_eq!(done.generation, paused.generation + 1);
    assert_eq!(done.durable_bytes, size as u64);
    assert_eq!(
        std::fs::read(dir.path().join("result.bin")).unwrap(),
        payload(0, size)
    );
    let record = store.load().await.unwrap().0.remove(0);
    assert_eq!(
        record.attempts.last().unwrap().start_offset,
        paused.durable_bytes
    );
    {
        let requests = fixture.requests.lock().unwrap();
        assert_eq!(requests.len(), 2);
        assert!(
            requests[1]
                .to_ascii_lowercase()
                .contains(&format!("range: bytes={}-", paused.durable_bytes))
        );
        assert!(
            requests[1]
                .to_ascii_lowercase()
                .contains("if-range: \"v1\"")
        );
    }
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn ignored_range_or_changed_validator_never_append_and_retry_preserves_partial() {
    for mode in [1, 2] {
        let size = 2 * 1024 * 1024;
        let fixture = Fixture::start(size).await;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
        let running = Running::start(store.clone()).await;
        let paused = add_pause(&running, &fixture, dir.path()).await;
        let old = store.load().await.unwrap().0[0].temporary.clone();
        let before = std::fs::read(&old).unwrap();
        fixture.mode.store(mode, Ordering::SeqCst);
        job(running
            .service
            .call(Command::Resume {
                id: paused.id,
                expected_revision: None,
            })
            .await);
        let failed = wait(&running.service, paused.id, |j| j.state == JobState::Failed).await;
        assert!(matches!(
            failed.problem.unwrap().code.as_str(),
            "range_not_honored" | "representation_changed"
        ));
        assert_eq!(std::fs::read(&old).unwrap(), before);
        assert!(!dir.path().join("result.bin").exists());
        fixture.mode.store(0, Ordering::SeqCst);
        job(running
            .service
            .call(Command::Retry {
                id: paused.id,
                expected_revision: None,
            })
            .await);
        let done = wait(&running.service, paused.id, |j| {
            j.state == JobState::Completed
        })
        .await;
        assert_eq!(done.generation, paused.generation + 2);
        assert_eq!(std::fs::read(&old).unwrap(), before);
        assert_eq!(
            std::fs::read(dir.path().join("result.bin")).unwrap(),
            payload(0, size)
        );
        running.stop().await;
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn replacement_corruption_and_truncation_are_rejected_without_modifying_partial() {
    for fault in 0..3 {
        let fixture = Fixture::start(2 * 1024 * 1024).await;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
        let running = Running::start(store.clone()).await;
        let paused = add_pause(&running, &fixture, dir.path()).await;
        let temporary = store.load().await.unwrap().0[0].temporary.clone();
        let mut bytes = std::fs::read(&temporary).unwrap();
        match fault {
            0 => {
                let replacement = dir.path().join("copy");
                std::fs::copy(&temporary, &replacement).unwrap();
                std::fs::remove_file(&temporary).unwrap();
                std::fs::rename(replacement, &temporary).unwrap();
            }
            1 => {
                let middle = bytes.len() / 2;
                bytes[middle] ^= 1;
                std::fs::write(&temporary, &bytes).unwrap();
            }
            _ => {
                std::fs::OpenOptions::new()
                    .write(true)
                    .open(&temporary)
                    .unwrap()
                    .set_len(17)
                    .unwrap();
            }
        }
        let before = std::fs::read(&temporary).unwrap();
        job(running
            .service
            .call(Command::Resume {
                id: paused.id,
                expected_revision: None,
            })
            .await);
        let failed = wait(&running.service, paused.id, |j| j.state == JobState::Failed).await;
        assert!(failed.problem.is_some());
        assert_eq!(std::fs::read(&temporary).unwrap(), before);
        assert!(!dir.path().join("result.bin").exists());
        running.stop().await;
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn no_validator_can_pause_but_requires_explicit_restart() {
    let fixture = Fixture::start(2 * 1024 * 1024).await;
    fixture.mode.store(3, Ordering::SeqCst);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let paused = add_pause(&running, &fixture, dir.path()).await;
    assert!(!paused.resumable);
    assert!(
        matches!(running.service.call(Command::Resume{id:paused.id,expected_revision:None}).await,Reply::Error(p) if p.code=="resume_unavailable")
    );
    job(running
        .service
        .call(Command::Retry {
            id: paused.id,
            expected_revision: None,
        })
        .await);
    wait(&running.service, paused.id, |j| {
        j.state == JobState::Completed
    })
    .await;
    running.stop().await;
    store.close().await.unwrap();
}
