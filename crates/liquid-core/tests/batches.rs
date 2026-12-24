//! HTTP/SQLite/actor acceptance for reviewed, durable link batches.
mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{Command, Job, JobState, Reply, StartMode, Uuid, batch::*};
use std::time::Duration;
use tokio::time::{sleep, timeout};

fn batch(reply: Reply) -> Batch {
    match reply {
        Reply::Batch(batch) => batch,
        other => panic!("expected batch: {other:?}"),
    }
}
fn error(reply: Reply, code: &str) {
    match reply {
        Reply::Error(problem) => assert_eq!(problem.code, code),
        other => panic!("expected {code}: {other:?}"),
    }
}
fn selected(entry_id: u16, value: bool) -> BatchEntryPatch {
    BatchEntryPatch {
        entry_id,
        selected: Some(value),
        destination: None,
        url: None,
    }
}

// Snapshot.jobs is the hot owner view; enumerate the retained jobs explicitly.
async fn catalog_jobs(service: &Service) -> Vec<Job> {
    let mut query = liquid_protocol::catalog::JobQuery::default();
    let mut jobs = Vec::new();
    let mut ids = std::collections::HashSet::new();
    let mut total = None;
    for _ in 0..16 {
        let request_id = Uuid::new_v4();
        let Reply::Jobs(page) = service
            .call(Command::ListJobs {
                request_id,
                query: query.clone(),
            })
            .await
        else {
            panic!("expected retained catalogue page")
        };
        assert!(page.matches(request_id, &query));
        assert!(page.total <= 512);
        assert_eq!(*total.get_or_insert(page.total), page.total);
        for entry in page.entries {
            assert!(ids.insert(entry.job.id));
            jobs.push(entry.job);
        }
        if page.older.is_none() {
            assert_eq!(jobs.len() as u64, page.total);
            return jobs;
        }
        query.cursor = page.older;
    }
    panic!("retained catalogue exceeded the bounded 16-page test budget");
}

#[tokio::test]
async fn deterministic_http_fixture_honors_closed_probe_and_body_ranges() {
    let fixture = support::Fixture::start(1024).await;
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    for (start, end) in [(0, 0), (17, 48), (900, 999)] {
        let response = client
            .get(&fixture.url)
            .header("Range", format!("bytes={start}-{end}"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            response.headers()["Content-Range"],
            format!("bytes {start}-{end}/1024")
        );
        let body = response.bytes().await.unwrap();
        assert_eq!(body.as_ref(), support::payload(start, end - start + 1));
    }
}

#[tokio::test]
async fn reviewed_batches_persist_partial_results_and_start_the_same_held_jobs_without_mixing_sources()
 {
    timeout(Duration::from_secs(30), async {
        let fixture = support::Fixture::start(1024 * 1024).await;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let key = Uuid::new_v4();
        let create = Command::CreateBatch {
            text: format!("{}\r\n{}\r\nq\r\nc\r\n", fixture.url, fixture.url),
            directory: directory.path().to_path_buf(),
            name: "Two copies and invalid text".into(),
            idempotency_key: key,
        };
        let review = batch(service.call(create.clone()).await);
        assert_eq!(review.entries.len(), 4);
        assert_eq!(
            review.entries.iter().filter(|entry| entry.selected).count(),
            2
        );
        assert!(
            review.entries[0]
                .duplicates
                .iter()
                .any(|e| e.kind == DuplicateKind::SameInputUrl)
        );
        assert!(
            review.entries[1]
                .duplicates
                .iter()
                .any(|e| e.kind == DuplicateKind::SameDestination)
        );
        assert!(review.entries[2].problem.is_some());
        assert!(
            !serde_json::to_string(&review)
                .unwrap()
                .contains("fixture=private")
        );
        sleep(Duration::from_millis(250)).await;
        assert!(fixture.requests.lock().unwrap().is_empty());
        assert!(!review.entries[0].destination.exists());
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
        drop(service);
        store.close().await.unwrap();

        let store = Store::open(&path).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let replayed = batch(service.call(create.clone()).await);
        assert_eq!(replayed.id, review.id);
        assert_eq!(replayed.revision, review.revision);
        let review = batch(
            service
                .call(Command::PatchBatch {
                    id: review.id,
                    expected_revision: review.revision,
                    entries: vec![selected(3, true)],
                })
                .await,
        );
        let submit = Command::SubmitBatch {
            id: review.id,
            expected_revision: review.revision,
            start_mode: StartMode::Held,
        };
        let saved = batch(service.call(submit.clone()).await);
        let results = &saved.last_submission.as_ref().unwrap().results;
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].status, BatchEntryStatus::Accepted);
        assert_eq!(results[1].status, BatchEntryStatus::Rejected);
        assert_eq!(
            results[1].problem.as_ref().unwrap().code,
            "batch_destination_conflict"
        );
        assert_eq!(results[2].problem.as_ref().unwrap().code, "invalid_url");
        let first_id = saved.entries[0].job_id.unwrap();
        let replay = batch(service.call(submit).await);
        assert_eq!(replay.revision, saved.revision);
        assert_eq!(replay.entries[0].job_id, Some(first_id));
        error(
            service
                .call(Command::SubmitBatch {
                    id: review.id,
                    expected_revision: review.revision,
                    start_mode: StartMode::Immediate,
                })
                .await,
            "idempotency_conflict",
        );
        assert!(fixture.requests.lock().unwrap().is_empty());
        let changed = batch(
            service
                .call(Command::PatchBatch {
                    id: saved.id,
                    expected_revision: saved.revision,
                    entries: vec![
                        selected(1, false),
                        selected(3, false),
                        BatchEntryPatch {
                            entry_id: 2,
                            selected: Some(true),
                            destination: Some(directory.path().join("copy.bin")),
                            url: None,
                        },
                    ],
                })
                .await,
        );
        assert!(
            changed.entries[1].problem.is_none(),
            "editing the rejected destination clears the old submission's problem"
        );
        let second = batch(
            service
                .call(Command::SubmitBatch {
                    id: changed.id,
                    expected_revision: changed.revision,
                    start_mode: StartMode::Held,
                })
                .await,
        );
        let second_id = second.entries[1].job_id.unwrap();
        assert_ne!(first_id, second_id);
        assert!(fixture.requests.lock().unwrap().is_empty());
        for id in [first_id, second_id] {
            let Reply::Job(job) = service.call(Command::Inspect { id }).await else {
                panic!("missing accepted job")
            };
            assert_eq!(job.state, JobState::Held);
            assert_eq!(job.generation, 0);
            assert!(!job.destination.exists());
        }
        let selected = batch(
            service
                .call(Command::PatchBatch {
                    id: second.id,
                    expected_revision: second.revision,
                    entries: vec![selected(1, true)],
                })
                .await,
        );
        let start = Command::SubmitBatch {
            id: selected.id,
            expected_revision: selected.revision,
            start_mode: StartMode::Immediate,
        };
        let started = batch(service.call(start.clone()).await);
        assert!(
            started
                .last_submission
                .as_ref()
                .unwrap()
                .results
                .iter()
                .all(|r| r.status == BatchEntryStatus::Started)
        );
        timeout(Duration::from_secs(10), async {
            loop {
                let jobs = catalog_jobs(&service).await;
                assert_eq!(jobs.len(), 2);
                assert!(jobs.iter().any(|job| job.id == first_id));
                assert!(jobs.iter().any(|job| job.id == second_id));
                if jobs.iter().all(|job| job.state == JobState::Completed) {
                    for job in &jobs {
                        assert_eq!(job.generation, 1);
                        assert_eq!(
                            std::fs::read(&job.destination).unwrap(),
                            support::payload(0, 1024 * 1024)
                        );
                    }
                    break;
                }
                assert!(
                    jobs.iter()
                        .all(|job| !job.state.is_terminal() || job.state == JobState::Completed)
                );
                sleep(Duration::from_millis(25)).await;
            }
        })
        .await
        .unwrap();
        let request_count = fixture.requests.lock().unwrap().len();
        let replay = batch(service.call(start).await);
        assert_eq!(replay.revision, started.revision);
        assert_eq!(fixture.requests.lock().unwrap().len(), request_count);
        assert!(matches!(
            service
                .call(Command::RemoveBatch {
                    id: replay.id,
                    expected_revision: replay.revision
                })
                .await,
            Reply::BatchRemoved { .. }
        ));
        error(service.call(create).await, "batch_removed");
        let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
            panic!("snapshot")
        };
        assert!(snapshot.batches.is_empty());
        assert!(snapshot.jobs.is_empty());
        let jobs = catalog_jobs(&service).await;
        assert_eq!(jobs.len(), 2);
        assert!(jobs.iter().all(|job| job.destination.exists()));
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
        store.close().await.unwrap();
    })
    .await
    .expect("bounded batch acceptance deadline");
}

#[tokio::test]
async fn metalink_draft_persists_and_publishes_only_bytes_matching_its_reference() {
    use liquid_protocol::Verification;
    use sha2::{Digest, Sha256};
    let primary = support::Fixture::start(131072).await;
    primary.mode.store(4, std::sync::atomic::Ordering::SeqCst);
    let fallback = support::Fixture::start(131072).await;
    let expected = support::payload(0, 131072);
    let good = Sha256::digest(&expected)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let file = |name, hash| {
        format!(
            r#"<file name="{name}"><url priority="2">{}</url>
        <hash type="sha-256">{hash}</hash><url priority="1">{}</url></file>"#,
            fallback.url, primary.url
        )
    };
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("state.sqlite");
    let store = Store::open(&db).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let manifest = format!(
        r#"<metalink xmlns="urn:ietf:params:xml:ns:metalink">{}{}</metalink>"#,
        file("good.bin", good.clone()),
        file("wrong.bin", "0".repeat(64))
    );
    let create = Command::CreateBatch {
        text: manifest,
        directory: dir.path().to_owned(),
        name: "Mirrors".into(),
        idempotency_key: Uuid::new_v4(),
    };
    let draft = batch(service.call(create.clone()).await);
    assert_eq!(draft.entries.len(), 2);
    assert_eq!(draft.entries[0].metalink.as_ref().unwrap().sha256, good);
    assert!(
        !serde_json::to_string(&draft)
            .unwrap()
            .contains("fixture=private")
    );
    service.call(Command::Shutdown).await;
    task.await.unwrap().unwrap();
    store.close().await.unwrap();

    let store = Store::open(&db).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let restored = batch(service.call(create).await);
    assert_eq!(restored.id, draft.id);
    assert_eq!(restored.entries[0].metalink, draft.entries[0].metalink);
    let held = batch(
        service
            .call(Command::SubmitBatch {
                id: draft.id,
                expected_revision: draft.revision,
                start_mode: StartMode::Held,
            })
            .await,
    );
    assert!(
        primary.requests.lock().unwrap().is_empty() && fallback.requests.lock().unwrap().is_empty()
    );
    let start = Command::SubmitBatch {
        id: draft.id,
        expected_revision: held.revision,
        start_mode: StartMode::Immediate,
    };
    let started = batch(service.call(start.clone()).await);
    for (index, entry) in started.entries.iter().enumerate() {
        let id = entry.job_id.expect("accepted");
        let result = timeout(Duration::from_secs(30), async {
            loop {
                let Reply::Job(job) = service.call(Command::Inspect { id }).await else {
                    panic!("missing job");
                };
                if job.state.is_terminal() {
                    break job;
                }
                sleep(Duration::from_millis(30)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(result.generation, 2, "{result:?}");
        if index == 0 {
            assert_eq!(result.verification, Verification::Matched);
            assert_eq!(std::fs::read(result.destination).unwrap(), expected);
        } else {
            assert_eq!(result.state, JobState::Failed);
            assert_eq!(result.verification, Verification::Mismatch);
            assert!(!result.destination.exists());
        }
    }
    let requests = fallback.requests.lock().unwrap().len();
    assert!(requests >= 2);
    assert_eq!(batch(service.call(start).await).revision, started.revision);
    assert_eq!(fallback.requests.lock().unwrap().len(), requests);
    service.call(Command::Shutdown).await;
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}
