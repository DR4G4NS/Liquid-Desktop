mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{Command, JobState, Reply, Uuid, Verification, browser_capture::*};
use sha2::{Digest, Sha256};
use std::{path::Path, time::Duration};
use support::{Fixture, payload};
use tokio::time::{sleep, timeout};

fn identity(download_id: u64) -> CaptureIdentity {
    CaptureIdentity {
        binding_id: Uuid::new_v4(),
        browser_instance: Uuid::new_v4(),
        capture_id: Uuid::new_v4(),
        download_id,
    }
}
fn offered(f: &Fixture, path: &Path, size: usize) -> CaptureOffer {
    CaptureOffer {
        url: f.url.split('?').next().unwrap().into(),
        directory: path.to_owned(),
        filename: "descarga.bin".into(),
        sha256: Sha256::digest(payload(0, size))
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        size: size as u64,
    }
}
async fn run(service: &Service, id: &CaptureIdentity, action: CaptureAction) -> Reply {
    service
        .call(Command::BrowserCapture {
            identity: id.clone(),
            action,
        })
        .await
}
async fn state(service: &Service, id: &CaptureIdentity, action: CaptureAction) -> CaptureStatus {
    match run(service, id, action).await {
        Reply::BrowserCapture(s) => {
            assert_eq!(&s.identity, id);
            s
        }
        r => panic!("unexpected {r:?}"),
    }
}
fn problem(r: Reply) -> String {
    match r {
        Reply::Error(p) => p.code,
        _ => panic!("expected rejection"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn offer_survives_restart_without_job_and_only_verified_completion_finishes() {
    let size = 2 * 1024 * 1024 + 37;
    let f = Fixture::start(size).await;
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("state.sqlite");
    let offer = offered(&f, temp.path(), size);
    let offer_action = CaptureAction::Offer {
        offer: offer.clone(),
    };
    let id = identity(17);
    let store = Store::open(&path).unwrap();
    let (service, join) = Service::start(store.clone()).await.unwrap();
    assert_eq!(
        state(&service, &id, offer_action.clone()).await.phase,
        CapturePhase::Prepared
    );
    assert_eq!(
        state(&service, &id, offer_action.clone()).await.phase,
        CapturePhase::Prepared
    );
    assert_eq!(
        problem(
            run(
                &service,
                &id,
                CaptureAction::Start {
                    browser_paused: false
                }
            )
            .await
        ),
        "capture_invalid"
    );
    let mut changed = offer.clone();
    changed.filename = "other.bin".into();
    assert_eq!(
        problem(run(&service, &id, CaptureAction::Offer { offer: changed }).await),
        "capture_conflict"
    );
    assert!(store.load().await.unwrap().0.is_empty());
    assert!(f.requests.lock().unwrap().is_empty());
    assert!(!temp.path().join(&offer.filename).exists());
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    join.await.unwrap().unwrap();
    store.close().await.unwrap();

    let store = Store::open(&path).unwrap();
    let (service, join) = Service::start(store.clone()).await.unwrap();
    assert_eq!(
        state(&service, &id, CaptureAction::Status).await.phase,
        CapturePhase::Prepared
    );
    let first = state(
        &service,
        &id,
        CaptureAction::Start {
            browser_paused: true,
        },
    )
    .await
    .job
    .unwrap();
    let replay = state(
        &service,
        &id,
        CaptureAction::Start {
            browser_paused: true,
        },
    )
    .await
    .job
    .unwrap();
    assert_eq!(first.id, replay.id);
    let done = timeout(Duration::from_secs(20), async {
        loop {
            let s = state(&service, &id, CaptureAction::Status).await;
            if s.job
                .as_ref()
                .is_some_and(|j| j.state == JobState::Completed)
            {
                break s.job.unwrap();
            }
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(done.verification, Verification::Matched);
    assert_eq!(done.local_sha256, Some(offer.sha256.clone()));
    assert_eq!(done.total, Some(size as u64));
    assert_eq!(
        std::fs::read(temp.path().join(&offer.filename)).unwrap(),
        payload(0, size)
    );
    // A late fallback may race completion. The daemon must first report the verified job.
    assert_eq!(
        state(&service, &id, CaptureAction::Release)
            .await
            .job
            .unwrap()
            .id,
        first.id
    );
    assert_eq!(
        state(&service, &id, CaptureAction::Finish).await.phase,
        CapturePhase::Released
    );
    assert_eq!(
        state(
            &service,
            &id,
            CaptureAction::Start {
                browser_paused: true
            }
        )
        .await
        .phase,
        CapturePhase::Released
    );
    assert_eq!(store.load().await.unwrap().0.len(), 1);
    service.call(Command::Shutdown).await;
    join.await.unwrap().unwrap();
    store.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn early_release_fences_late_offer_and_older_ids_survive_compaction() {
    let f = Fixture::start(1024).await;
    let temp = tempfile::tempdir().unwrap();
    let store = Store::open(&temp.path().join("state.sqlite")).unwrap();
    let (service, join) = Service::start(store.clone()).await.unwrap();
    let id = identity(10);
    let offer = CaptureAction::Offer {
        offer: offered(&f, temp.path(), 1024),
    };
    let mut later = id.clone();
    later.capture_id = Uuid::new_v4();
    later.download_id = 11;
    assert_eq!(
        state(&service, &id, CaptureAction::Release).await.phase,
        CapturePhase::Released
    );
    assert_eq!(
        state(&service, &later, CaptureAction::Release).await.phase,
        CapturePhase::Released
    );
    assert_eq!(
        state(&service, &id, offer.clone()).await.phase,
        CapturePhase::Released
    );
    let mut independent = id.clone();
    independent.browser_instance = Uuid::new_v4();
    independent.capture_id = Uuid::new_v4();
    assert_eq!(
        state(&service, &independent, offer.clone()).await.phase,
        CapturePhase::Prepared
    );
    let mut collision = independent.clone();
    collision.capture_id = Uuid::new_v4();
    assert_eq!(
        problem(run(&service, &collision, offer).await),
        "capture_conflict"
    );
    assert!(store.load().await.unwrap().0.is_empty());
    assert!(f.requests.lock().unwrap().is_empty());
    service.call(Command::Shutdown).await;
    join.await.unwrap().unwrap();
    store.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelling_an_active_capture_waits_for_the_writer_and_fences_start() {
    let size = 16 * 1024 * 1024 + 9;
    let f = Fixture::start(size).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let (service, join) = Service::start(store.clone()).await.unwrap();
    let id = identity(3);
    let offer = offered(&f, dir.path(), size);
    state(
        &service,
        &id,
        CaptureAction::Offer {
            offer: offer.clone(),
        },
    )
    .await;
    let started = state(
        &service,
        &id,
        CaptureAction::Start {
            browser_paused: true,
        },
    )
    .await
    .job
    .unwrap();
    timeout(Duration::from_secs(10), async {
        loop {
            if let Some(current) = state(&service, &id, CaptureAction::Status).await.job
                && current.received > 0
            {
                break;
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let release = state(&service, &id, CaptureAction::Release).await;
    assert!(matches!(
        release.phase,
        CapturePhase::Releasing | CapturePhase::Released
    ));
    timeout(Duration::from_secs(10), async {
        loop {
            if state(&service, &id, CaptureAction::Status).await.phase == CapturePhase::Released {
                break;
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(
        state(
            &service,
            &id,
            CaptureAction::Start {
                browser_paused: true
            }
        )
        .await
        .phase,
        CapturePhase::Released
    );
    let job = match service.call(Command::Inspect { id: started.id }).await {
        Reply::Job(j) => j,
        _ => panic!("expected job"),
    };
    assert_eq!(job.state, JobState::Cancelled);
    assert!(!dir.path().join(&offer.filename).exists());
    let requests = f.requests.lock().unwrap().len();
    sleep(Duration::from_millis(120)).await;
    assert_eq!(requests, f.requests.lock().unwrap().len());
    service.call(Command::Shutdown).await;
    join.await.unwrap().unwrap();
    store.close().await.unwrap();
}
