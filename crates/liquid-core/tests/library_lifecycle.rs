//! Real HTTP/service/SQLite/filesystem lifecycle; no native file activation.
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{
    Command, EventChange, Job, JobState, Reply, StartMode, TransferPolicy, Uuid,
    batch::BatchEntryPatch,
    library::{ArtifactTarget, LibraryFilter, LibraryPage, LibraryQuery},
};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::{JoinHandle, JoinSet},
    time::timeout,
};

const SIZE: usize = 1024 * 1024;
struct Fixture {
    url: String,
    requests: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl Fixture {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/fixture.bin", listener.local_addr().unwrap());
        let requests = Arc::new(AtomicUsize::new(0));
        let observed = requests.clone();
        let task = tokio::spawn(async move {
            let mut tasks = JoinSet::new();
            loop {
                tokio::select! {
                    incoming=listener.accept(),if tasks.len()<8=>{
                        let (mut socket,_)=incoming.unwrap();let count=observed.clone();
                        tasks.spawn(async move {
                            let _=timeout(Duration::from_secs(5),async {
                                let mut headers=Vec::with_capacity(8192);let mut chunk=[0u8;1024];
                                while !headers.windows(4).any(|bytes|bytes==b"\r\n\r\n") {
                                    let read=socket.read(&mut chunk).await.unwrap();if read==0||headers.len()+read>8192{return;};headers.extend_from_slice(&chunk[..read]);
                                }
                                if count.fetch_add(1,Ordering::SeqCst)>=8 {return;}
                                let header=format!("HTTP/1.1 200 OK\r\nContent-Length: {SIZE}\r\nETag: \"library-fixture\"\r\nConnection: close\r\n\r\n");
                                socket.write_all(header.as_bytes()).await.unwrap();
                                let mut bytes=[0u8;65536];for start in (0..SIZE).step_by(bytes.len()) {for (index,byte) in bytes.iter_mut().enumerate(){*byte=((start+index)%251)as u8;}socket.write_all(&bytes).await.unwrap();}
                            }).await;
                        });
                    }
                    _=tasks.join_next(),if !tasks.is_empty()=>{}
                }
            }
        });
        Self {
            url,
            requests,
            task,
        }
    }
}
fn digest() -> String {
    let mut hash = Sha256::new();
    for start in (0..SIZE).step_by(65536) {
        let bytes = (start..start + 65536)
            .map(|value| (value % 251) as u8)
            .collect::<Vec<_>>();
        hash.update(bytes);
    }
    hash.finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected Job, {other:?}"),
    }
}
fn problem(reply: Reply, code: &str) {
    assert!(
        matches!(reply,Reply::Error(problem)if problem.code==code),
        "expected {code}"
    );
}
async fn page(service: &Service, filter: LibraryFilter) -> LibraryPage {
    match service
        .call(Command::ListLibrary {
            request_id: Uuid::new_v4(),
            query: LibraryQuery {
                filter,
                ..Default::default()
            },
        })
        .await
    {
        Reply::Library(page) => page,
        other => panic!("expected page {other:?}"),
    }
}
async fn inspect(service: &Service, id: Uuid) -> Job {
    job(service.call(Command::Inspect { id }).await)
}
// Retained catalogue checks use its own bounded protocol rather than the hot
// owner snapshot, including when retirement is expected to leave no rows.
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
async fn completed(service: &Service, id: Uuid) -> Job {
    timeout(Duration::from_secs(15), async {
        loop {
            let job = inspect(service, id).await;
            if job.state == JobState::Completed {
                return job;
            }
            assert!(
                !matches!(job.state, JobState::Failed | JobState::Cancelled),
                "fixture failed {:?}",
                job.problem
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap()
}
fn add(url: &str, destination: PathBuf, key: Uuid) -> Command {
    Command::Add {
        start_mode: StartMode::Held,
        url: url.into(),
        destination,
        idempotency_key: key,
        expected_sha256: Some(digest()),
        policy: TransferPolicy::default(),
    }
}
async fn stop(
    service: Service,
    task: JoinHandle<Result<(), liquid_protocol::Problem>>,
    store: Store,
) {
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    store.close().await.unwrap();
}
fn verify(path: &Path) {
    let actual = std::fs::read(path).unwrap();
    assert_eq!(actual.len(), SIZE);
    for (index, byte) in actual.iter().enumerate() {
        assert_eq!(*byte, (index % 251) as u8);
    }
    let hash = Sha256::digest(actual);
    assert_eq!(
        hash.iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
        digest()
    );
}
async fn artifact(service: &Service, job: &Job) -> ArtifactTarget {
    match service
        .call(Command::ArtifactTarget {
            id: job.id,
            expected_revision: job.revision,
        })
        .await
    {
        Reply::ArtifactTarget(target) => target,
        other => panic!("target {other:?}"),
    }
}

#[tokio::test]
async fn completed_artifact_retires_without_file_effects_and_replays_after_restart_without_folder()
{
    let fixture = Fixture::start().await;
    let directory = tempfile::tempdir().unwrap();
    let output = directory.path().join("output");
    std::fs::create_dir(&output).unwrap();
    let database = directory.path().join("profile.sqlite");
    let store = Store::open(&database).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let key = Uuid::new_v4();
    let command = add(&fixture.url, output.join("historial, 日本語.bin"), key);
    let held = job(service.call(command.clone()).await);
    assert_eq!(held.state, JobState::Held);
    assert!(
        page(&service, LibraryFilter::History)
            .await
            .entries
            .is_empty()
    );
    problem(
        service
            .call(Command::RetireRecord {
                id: held.id,
                expected_revision: held.revision,
            })
            .await,
        "record_not_retirable",
    );
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 0);
    job(service
        .call(Command::Start {
            id: held.id,
            expected_revision: Some(held.revision),
        })
        .await);
    let finished = completed(&service, held.id).await;
    verify(&finished.destination);
    let indexed = page(&service, LibraryFilter::Completed).await;
    assert_eq!(indexed.entries.len(), 1);
    assert_eq!(indexed.entries[0].job.id, held.id);
    assert!(indexed.entries[0].can_retire && indexed.entries[0].can_open);
    assert!(indexed.entries[0].recorded_at.is_some());
    let target = artifact(&service, &finished).await;
    assert!(target.published && target.identity.is_some());
    assert_eq!(target.length, Some(SIZE as u64));
    assert_eq!(target.destination, finished.destination);
    let stale = Command::RetireRecord {
        id: held.id,
        expected_revision: held.revision,
    };
    problem(service.call(stale).await, "revision_conflict");
    let receipt = match service
        .call(Command::RetireRecord {
            id: finished.id,
            expected_revision: finished.revision,
        })
        .await
    {
        Reply::RetiredRecord(receipt) => receipt,
        other => panic!("retire {other:?}"),
    };
    assert!(receipt.matches(finished.id, finished.revision));
    verify(&finished.destination);
    assert!(
        page(&service, LibraryFilter::History)
            .await
            .entries
            .is_empty()
    );
    let after = match service.call(Command::List).await {
        Reply::Snapshot(snapshot) => snapshot,
        other => panic!("snapshot {other:?}"),
    };
    assert!(after.jobs.is_empty());
    assert_eq!(after.catalog.total, 0);
    assert!(catalog_jobs(&service).await.is_empty());
    match service.call(Command::Observe { after: 0 }).await {
        Reply::Events {
            cursor,
            reset_required,
            events,
        } => {
            assert!(cursor >= receipt.sequence);
            assert!(reset_required, "purged history requires a snapshot reset");
            assert!(events.is_empty());
        }
        other => panic!("reset {other:?}"),
    }
    match service
        .call(Command::Observe {
            after: receipt.sequence - 1,
        })
        .await
    {
        Reply::Events {
            cursor,
            reset_required,
            events,
        } => {
            assert!(cursor >= receipt.sequence);
            assert!(!reset_required);
            assert!(
                events
                    .iter()
                    .all(|event| event.job().is_none_or(|job| job.id != finished.id))
            );
            assert!(events.iter().any(
                |event| matches!(&event.change,EventChange::Retired{receipt:seen}if seen==&receipt)
            ));
            assert!(
                !serde_json::to_string(&events)
                    .unwrap()
                    .contains("historial")
            );
        }
        other => panic!("events {other:?}"),
    }
    problem(
        service
            .call(Command::Start {
                id: finished.id,
                expected_revision: Some(finished.revision),
            })
            .await,
        "record_retired",
    );
    problem(
        service
            .call(Command::ArtifactTarget {
                id: finished.id,
                expected_revision: finished.revision,
            })
            .await,
        "record_retired",
    );
    stop(service, task, store).await;
    let renamed = directory.path().join("folder-moved");
    std::fs::rename(&output, &renamed).unwrap();
    let store = Store::open(&database).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    for reply in [
        service.call(command).await,
        service.call(Command::Inspect { id: finished.id }).await,
        service
            .call(Command::RetireRecord {
                id: finished.id,
                expected_revision: finished.revision,
            })
            .await,
    ] {
        assert!(matches!(reply,Reply::RetiredRecord(seen)if seen==receipt));
    }
    let query = LibraryQuery {
        search: finished.id.to_string(),
        ..LibraryQuery::default()
    };
    let request_id = Uuid::new_v4();
    let lookup = match service
        .call(Command::ListLibrary {
            request_id,
            query: query.clone(),
        })
        .await
    {
        Reply::Library(page) => page,
        other => panic!("receipt lookup {other:?}"),
    };
    assert!(lookup.matches(request_id, &query));
    assert_eq!(lookup.retired_record, Some(receipt.clone()));
    assert_eq!(lookup.total, 0);
    assert!(lookup.entries.is_empty());
    let after = match service.call(Command::List).await {
        Reply::Snapshot(snapshot) => snapshot,
        other => panic!("snapshot {other:?}"),
    };
    assert!(after.jobs.is_empty());
    assert_eq!(after.catalog.total, 0);
    assert!(catalog_jobs(&service).await.is_empty());
    assert!(after.cursor >= receipt.sequence);
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 1);
    verify(&renamed.join("historial, 日本語.bin"));
    stop(service, task, store).await;
}

#[tokio::test]
async fn accepted_batch_retirement_preserves_journal_and_only_new_pending_entry_can_start() {
    let fixture = Fixture::start().await;
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("profile.sqlite")).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let text = format!("{}?one=1\n{}?two=2", fixture.url, fixture.url);
    let mut batch = match service
        .call(Command::CreateBatch {
            text,
            directory: directory.path().into(),
            name: "captura original".into(),
            idempotency_key: Uuid::new_v4(),
        })
        .await
    {
        Reply::Batch(batch) => batch,
        other => panic!("batch {other:?}"),
    };
    let first_entry = batch.entries[0].id;
    let second_entry = batch.entries[1].id;
    batch = match service
        .call(Command::PatchBatch {
            id: batch.id,
            expected_revision: batch.revision,
            entries: vec![
                BatchEntryPatch {
                    entry_id: first_entry,
                    selected: Some(true),
                    url: None,
                    destination: Some(directory.path().join("one.bin")),
                },
                BatchEntryPatch {
                    entry_id: second_entry,
                    selected: Some(false),
                    url: None,
                    destination: Some(directory.path().join("two.bin")),
                },
            ],
        })
        .await
    {
        Reply::Batch(batch) => batch,
        other => panic!("patch {other:?}"),
    };
    let accepted_revision = batch.revision;
    batch = match service
        .call(Command::SubmitBatch {
            id: batch.id,
            expected_revision: accepted_revision,
            start_mode: StartMode::Held,
        })
        .await
    {
        Reply::Batch(batch) => batch,
        other => panic!("accept {other:?}"),
    };
    let journal = serde_json::to_vec(&batch.last_submission).unwrap();
    let first_id = batch.entries[0].job_id.unwrap();
    let first = inspect(&service, first_id).await;
    job(service
        .call(Command::Start {
            id: first.id,
            expected_revision: Some(first.revision),
        })
        .await);
    let first = completed(&service, first.id).await;
    verify(&first.destination);
    let receipt = match service
        .call(Command::RetireRecord {
            id: first.id,
            expected_revision: first.revision,
        })
        .await
    {
        Reply::RetiredRecord(receipt) => receipt,
        other => panic!("retire {other:?}"),
    };
    let replay = match service
        .call(Command::SubmitBatch {
            id: batch.id,
            expected_revision: accepted_revision,
            start_mode: StartMode::Held,
        })
        .await
    {
        Reply::Batch(batch) => batch,
        other => panic!("replay {other:?}"),
    };
    assert_eq!(
        serde_json::to_vec(&replay.last_submission).unwrap(),
        journal
    );
    assert_eq!(replay.entries[0].retired_record.as_ref(), Some(&receipt));
    assert_eq!(replay.entries[0].job_id, Some(first_id));
    assert!(replay.entries[1].job_id.is_none());
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 1);
    batch = match service
        .call(Command::PatchBatch {
            id: batch.id,
            expected_revision: batch.revision,
            entries: vec![BatchEntryPatch {
                entry_id: second_entry,
                selected: Some(true),
                url: None,
                destination: None,
            }],
        })
        .await
    {
        Reply::Batch(batch) => batch,
        other => panic!("select {other:?}"),
    };
    batch = match service
        .call(Command::SubmitBatch {
            id: batch.id,
            expected_revision: batch.revision,
            start_mode: StartMode::Immediate,
        })
        .await
    {
        Reply::Batch(batch) => batch,
        other => panic!("submit new {other:?}"),
    };
    assert_eq!(batch.entries[0].retired_record.as_ref(), Some(&receipt));
    let second = completed(&service, batch.entries[1].job_id.unwrap()).await;
    verify(&second.destination);
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 2);
    match service.call(Command::List).await {
        Reply::Snapshot(snapshot) => {
            assert!(snapshot.jobs.is_empty());
            assert_eq!(snapshot.catalog.total, 1);
            assert!(snapshot.cursor > receipt.sequence);
        }
        other => panic!("snapshot {other:?}"),
    };
    let retained = catalog_jobs(&service).await;
    assert_eq!(retained.len(), 1);
    assert_eq!(retained[0].id, second.id);
    verify(&first.destination);
    stop(service, task, store).await;
}
