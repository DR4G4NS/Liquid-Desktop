//! Real actor/SQLite/HTTP integration. Loopback fixtures do not certify remote services.
use liquid_core::{
    service::Service,
    store::{Store, StoredJob},
};
use liquid_protocol::{Command, Job, JobState, Reply, Snapshot, Uuid};
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tempfile::TempDir;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
    time::{sleep, timeout},
};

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
    async fn start(size: usize, delay: Duration) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/fixture?signature=do-not-export",
            listener.local_addr().unwrap()
        );
        let requests = Arc::new(AtomicUsize::new(0));
        let counter = requests.clone();
        let task = tokio::spawn(async move {
            for _ in 0..8 {
                let (mut connection, _) = listener.accept().await.unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") {
                    request.push(connection.read_u8().await.unwrap());
                    assert!(request.len() <= 16 * 1024);
                }
                counter.fetch_add(1, Ordering::SeqCst);
                if connection
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n"
                        )
                        .as_bytes(),
                    )
                    .await
                    .is_err()
                {
                    continue;
                }
                for offset in (0..size).step_by(8192) {
                    let bytes = payload(offset, (size - offset).min(8192));
                    if connection.write_all(&bytes).await.is_err() {
                        break;
                    }
                    if !delay.is_zero() {
                        sleep(delay).await;
                    }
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

fn payload(offset: usize, size: usize) -> Vec<u8> {
    (offset..offset + size)
        .map(|index| ((index * 13) ^ (index >> 7)) as u8)
        .collect()
}

struct Running {
    service: Service,
    task: JoinHandle<Result<(), liquid_protocol::Problem>>,
}

impl Running {
    async fn start(store: Store) -> Self {
        let (service, task) = Service::start(store).await.unwrap();
        timeout(Duration::from_secs(10), async {
            loop {
                if !snapshot(&service).await.catalog.recovering {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("recovery must settle before this client's mutations");
        Self { service, task }
    }

    async fn stop(self) {
        assert!(matches!(
            self.service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        timeout(Duration::from_secs(10), self.task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
    }
}

fn create_store(directory: &TempDir) -> Store {
    Store::open(&directory.path().join("state.sqlite")).unwrap()
}

fn added(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("Expected job, got {other:?}"),
    }
}

async fn inspect(service: &Service, id: Uuid) -> Job {
    added(service.call(Command::Inspect { id }).await)
}

async fn snapshot(service: &Service) -> Snapshot {
    match service.call(Command::List).await {
        Reply::Snapshot(snapshot) => snapshot,
        other => panic!("Expected snapshot, got {other:?}"),
    }
}

// Explicit test-only enumeration of the retained catalogue. Control snapshots
// contain pinned owners and cannot establish that a completed job is retained.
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

async fn wait_for(service: &Service, id: Uuid, condition: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(10), async {
        loop {
            let job = inspect(service, id).await;
            if condition(&job) {
                return job;
            }
            assert!(
                !matches!(job.state, JobState::Failed),
                "Unexpected failure: {:?}",
                job.problem
            );
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("job did not reach expected state")
}

fn add(url: &str, destination: &Path, key: Uuid) -> Command {
    Command::Add {
        start_mode: liquid_protocol::StartMode::Immediate,
        policy: liquid_protocol::TransferPolicy {
            mode: liquid_protocol::TransferMode::Sequential,
            ..Default::default()
        },
        expected_sha256: None,
        url: url.into(),
        destination: destination.to_path_buf(),
        idempotency_key: key,
    }
}

#[tokio::test]
async fn two_clients_share_one_download_and_idempotency_survives_restart() {
    let fixture = Fixture::start(262_147, Duration::from_millis(1)).await;
    let directory = tempfile::tempdir().unwrap();
    let store = create_store(&directory);
    let running = Running::start(store.clone()).await;
    let client_a = running.service.clone();
    let client_b = running.service.clone();
    let destination = directory.path().join("complete.bin");
    let key = Uuid::new_v4();
    let (a, b) = tokio::join!(
        client_a.call(add(&fixture.url, &destination, key)),
        client_b.call(add(&fixture.url, &destination, key))
    );
    let a = added(a);
    let b = added(b);
    assert_eq!(a.id, b.id);
    drop(client_a);
    let complete = wait_for(&client_b, a.id, |job| job.state == JobState::Completed).await;
    let bytes = std::fs::read(&destination).unwrap();
    assert_eq!(bytes, payload(0, 262_147));
    assert_eq!(complete.received, bytes.len() as u64);
    assert_eq!(complete.total, Some(bytes.len() as u64));
    assert_eq!(
        complete.local_sha256,
        Some(
            Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect()
        )
    );
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 1);
    assert_eq!(catalog_jobs(&client_b).await.len(), 1);
    assert!(snapshot(&client_b).await.jobs.is_empty());
    let events = client_b.call(Command::Observe { after: 0 }).await;
    let encoded = serde_json::to_string(&events).unwrap();
    assert!(!encoded.contains("signature"));
    assert!(!encoded.contains("do-not-export"));
    match events {
        Reply::Events {
            events,
            reset_required,
            ..
        } => {
            assert!(!reset_required);
            assert_eq!(
                events.last().unwrap().job().expect("job event").state,
                JobState::Completed
            );
            assert!(
                events
                    .windows(2)
                    .all(|pair| pair[0].sequence < pair[1].sequence)
            );
        }
        other => panic!("Expected events, got {other:?}"),
    }
    let conflict = client_b
        .call(add(
            &(fixture.url.clone() + "&changed=1"),
            &destination,
            key,
        ))
        .await;
    assert!(matches!(conflict, Reply::Error(problem) if problem.code == "idempotency_conflict"));
    running.stop().await;
    drop(client_b);
    drop(store);

    let reopened = create_store(&directory);
    let running = Running::start(reopened.clone()).await;
    let retried = added(
        running
            .service
            .call(add(&fixture.url, &destination, key))
            .await,
    );
    assert_eq!(retried.id, a.id);
    assert_eq!(retried.state, JobState::Completed);
    assert_eq!(catalog_jobs(&running.service).await.len(), 1);
    assert!(snapshot(&running.service).await.jobs.is_empty());
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 1);
    running.stop().await;
}

#[tokio::test]
async fn another_client_cancels_and_final_state_waits_for_the_writer() {
    let fixture = Fixture::start(16 * 1024 * 1024, Duration::from_millis(4)).await;
    let directory = tempfile::tempdir().unwrap();
    let store = create_store(&directory);
    let running = Running::start(store.clone()).await;
    let observer = running.service.clone();
    let destination = directory.path().join("cancelled.bin");
    let job = added(
        running
            .service
            .call(add(&fixture.url, &destination, Uuid::new_v4()))
            .await,
    );
    let active = wait_for(&observer, job.id, |job| job.received >= 32 * 1024).await;
    let acknowledgement = added(
        observer
            .call(Command::Cancel {
                id: job.id,
                expected_revision: Some(active.revision),
            })
            .await,
    );
    assert!(matches!(
        acknowledgement.state,
        JobState::Cancelling | JobState::Cancelled
    ));
    let cancelled = wait_for(&running.service, job.id, |job| {
        job.state == JobState::Cancelled
    })
    .await;
    assert!(!destination.exists());
    let (stored, _) = store.load().await.unwrap();
    let temporary = &stored[0].temporary;
    let bytes = std::fs::read(temporary).unwrap();
    assert_eq!(cancelled.received, bytes.len() as u64);
    assert_eq!(bytes, payload(0, bytes.len()));
    assert!(bytes.len() < 16 * 1024 * 1024);
    sleep(Duration::from_millis(30)).await;
    assert_eq!(
        std::fs::metadata(temporary).unwrap().len(),
        bytes.len() as u64
    );
    std::fs::remove_file(temporary).unwrap();
    running.stop().await;
}

#[tokio::test]
async fn existing_destination_is_preserved_without_network_transfer() {
    let fixture = Fixture::start(1024, Duration::ZERO).await;
    let directory = tempfile::tempdir().unwrap();
    let store = create_store(&directory);
    let running = Running::start(store).await;
    let destination = directory.path().join("existing.bin");
    std::fs::write(&destination, b"user file").unwrap();
    let job = added(
        running
            .service
            .call(add(&fixture.url, &destination, Uuid::new_v4()))
            .await,
    );
    let failed = wait_for(&running.service, job.id, |job| {
        job.state == JobState::Failed
    })
    .await;
    assert_eq!(failed.problem.unwrap().code, "destination_exists");
    assert_eq!(std::fs::read(destination).unwrap(), b"user file");
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 0);
    running.stop().await;
}

#[tokio::test]
async fn shutdown_drains_writes_and_restart_does_not_automatically_resume() {
    let fixture = Fixture::start(16 * 1024 * 1024, Duration::from_millis(4)).await;
    let directory = tempfile::tempdir().unwrap();
    let store = create_store(&directory);
    let running = Running::start(store.clone()).await;
    let destination = directory.path().join("interrupted.bin");
    let job = added(
        running
            .service
            .call(add(&fixture.url, &destination, Uuid::new_v4()))
            .await,
    );
    wait_for(&running.service, job.id, |job| job.received >= 16 * 1024).await;
    running.stop().await;
    let (stored, _) = store.load().await.unwrap();
    assert_eq!(stored[0].job.state, JobState::Interrupted);
    assert!(!destination.exists());
    let length = std::fs::metadata(&stored[0].temporary).unwrap().len();
    assert_eq!(length, stored[0].job.received);
    assert!(length > 0);
    let restarted = Running::start(store.clone()).await;
    assert_eq!(
        inspect(&restarted.service, job.id).await.state,
        JobState::Interrupted
    );
    sleep(Duration::from_millis(100)).await;
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 1);
    assert_eq!(
        std::fs::metadata(&stored[0].temporary).unwrap().len(),
        length
    );
    restarted.stop().await;
}

fn finalizing_record(directory: &Path, bytes: &[u8]) -> StoredJob {
    let id = Uuid::new_v4();
    let destination = directory.join("recovered.bin");
    let temporary = directory.join(format!(".liquid-{id}-1.part"));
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
            policy: Default::default(),
            metrics: Default::default(),
            expected_sha256: None,
            verification: liquid_protocol::Verification::NotRequested,
            durable_bytes: 0,
            resumable: false,
            id,
            revision: 3,
            generation: 1,
            name: "recovered.bin".into(),
            source: "http://fixture.invalid".into(),
            destination,
            state: JobState::Finalizing,
            received: bytes.len() as u64,
            total: Some(bytes.len() as u64),
            local_sha256: Some(
                Sha256::digest(bytes)
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect(),
            ),
            problem: None,
        },
        url: "http://fixture.invalid/never-requested".into(),
        temporary,
    }
}

async fn staged_publication_case(destination_directory: &Path, phase: &str) {
    let source_directory = tempfile::tempdir().unwrap();
    let store = create_store(&source_directory);
    let bytes = payload(0, 1_048_613);
    let mut record = finalizing_record(source_directory.path(), &bytes);
    record.job.destination = destination_directory.join(format!("published-{}.bin", record.job.id));
    record.job.expected_sha256 = record.job.local_sha256.clone();
    record.job.verification = liquid_protocol::Verification::Pending;
    std::fs::write(&record.temporary, &bytes).unwrap();
    let legacy = matches!(
        phase,
        "legacy-no-source-identity" | "legacy-replaced-source"
    );
    if !legacy {
        record.checkpoint = Some(liquid_core::checkpoint::Checkpoint {
            segmented: false,
            ledger_generation: None,
            recovery_generation: None,
            file_identity: liquid_core::file_identity::identify(
                &std::fs::File::open(&record.temporary).unwrap(),
            )
            .unwrap(),
            durable_bytes: bytes.len() as u64,
            prefix_sha256: record.job.local_sha256.clone().unwrap(),
            representation: None,
        });
    }
    let staged = destination_directory.join(format!("staged-{}.part", record.job.id));
    if phase != "before-copy" {
        std::fs::write(&staged, &bytes).unwrap();
        let file = std::fs::OpenOptions::new()
            .write(true)
            .read(true)
            .open(&staged)
            .unwrap();
        file.sync_all().unwrap();
        let identity = liquid_core::file_identity::identify(&file).unwrap();
        drop(file);
        if phase != "before-stage-commit" {
            record.publication = Some(liquid_core::store::PublicationArtifact {
                path: staged.clone(),
                identity,
            });
        }
        if phase == "after-link" {
            std::fs::hard_link(&staged, &record.job.destination).unwrap();
        } else if phase == "collision" {
            // Equal content is still somebody else's destination.
            std::fs::write(&record.job.destination, &bytes).unwrap();
        } else if phase == "corrupted-stage" {
            let mut changed = bytes.clone();
            changed[123] ^= 1;
            std::fs::write(&staged, changed).unwrap();
        } else if phase == "missing-stage" {
            std::fs::remove_file(&staged).unwrap();
        }
    }
    let moved_source = source_directory.path().join("kept-original.bin");
    let replaced_source = matches!(phase, "legacy-replaced-source" | "replaced-source");
    if replaced_source {
        // A different owner can reuse the old path while the daemon is down.
        // Keep the inode / file ID live and give both objects identical bytes.
        std::fs::rename(&record.temporary, &moved_source).unwrap();
        std::fs::write(&record.temporary, &bytes).unwrap();
    }
    store
        .insert(
            record.clone(),
            Uuid::new_v4(),
            format!("publication-{phase}"),
        )
        .await
        .unwrap();
    let running = Running::start(store.clone()).await;
    let done = wait_for(&running.service, record.job.id, |job| {
        job.state.is_terminal()
    })
    .await;
    if matches!(phase, "collision" | "corrupted-stage" | "missing-stage") {
        assert_eq!(done.state, JobState::Failed, "{phase}");
        assert_ne!(done.verification, liquid_protocol::Verification::Matched);
        assert_eq!(std::fs::read(&record.temporary).unwrap(), bytes);
        if phase == "collision" {
            assert_eq!(std::fs::read(&record.job.destination).unwrap(), bytes);
        } else {
            assert!(!record.job.destination.exists());
        }
    } else {
        assert_eq!(
            done.state,
            JobState::Completed,
            "{phase}: {:?}",
            done.problem
        );
        assert_eq!(done.verification, liquid_protocol::Verification::Matched);
        assert_eq!(std::fs::read(&record.job.destination).unwrap(), bytes);
        // Matching bytes alone never establish ownership of either source.
        if legacy || replaced_source {
            assert_eq!(std::fs::read(&record.temporary).unwrap(), bytes);
        } else {
            assert!(!record.temporary.exists(), "{phase}");
        }
        if replaced_source {
            assert_eq!(std::fs::read(&moved_source).unwrap(), bytes);
        }
        if phase == "before-stage-commit" {
            assert_eq!(std::fs::read(staged).unwrap(), bytes);
        } else {
            assert!(!staged.exists());
        }
    }
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn staged_copy_recovers_across_publication_boundaries_without_adopting_collisions() {
    for phase in [
        "before-copy",
        "before-stage-commit",
        "after-stage-commit",
        "after-link",
        "collision",
        "legacy-no-source-identity",
        "legacy-replaced-source",
        "replaced-source",
        "corrupted-stage",
        "missing-stage",
    ] {
        let destination = tempfile::tempdir().unwrap();
        staged_publication_case(destination.path(), phase).await;
    }
}

#[tokio::test]
async fn publication_sql_aborts_preserve_sources_and_reconcile_after_reopen() {
    for fail_completed in [false, true] {
        let source = tempfile::tempdir().unwrap();
        let destination = tempfile::tempdir().unwrap();
        let path = source.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let bytes = payload(0, 131_073);
        let mut record = finalizing_record(source.path(), &bytes);
        record.job.destination = destination.path().join("published.bin");
        std::fs::write(&record.temporary, &bytes).unwrap();
        store
            .insert(record.clone(), Uuid::new_v4(), "publication-abort".into())
            .await
            .unwrap();
        let connection = rusqlite::Connection::open(&path).unwrap();
        let condition = if fail_completed {
            "json_extract(NEW.record,'$.job.state')='completed'"
        } else {
            "json_extract(NEW.record,'$.publication') IS NOT NULL"
        };
        connection.execute_batch(&format!("CREATE TRIGGER fail_publication BEFORE UPDATE ON jobs WHEN {condition} BEGIN SELECT RAISE(ABORT,'test-only publication abort'); END;")).unwrap();
        drop(connection);
        let (_, task) = Service::start(store.clone()).await.unwrap();
        assert!(
            timeout(Duration::from_secs(10), task)
                .await
                .unwrap()
                .unwrap()
                .is_err()
        );
        store.close().await.unwrap();
        assert_eq!(std::fs::read(&record.temporary).unwrap(), bytes);
        assert_eq!(record.job.destination.exists(), fail_completed);
        let connection = rusqlite::Connection::open(&path).unwrap();
        let state: String = connection
            .query_row(
                "SELECT json_extract(record,'$.job.state') FROM jobs",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(state, "finalizing");
        connection
            .execute_batch("DROP TRIGGER fail_publication;")
            .unwrap();
        drop(connection);
        let store = Store::open(&path).unwrap();
        let running = Running::start(store.clone()).await;
        let done = wait_for(&running.service, record.job.id, |job| {
            job.state.is_terminal()
        })
        .await;
        assert_eq!(done.state, JobState::Completed);
        assert_eq!(std::fs::read(&done.destination).unwrap(), bytes);
        running.stop().await;
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn publication_recovers_after_link_with_optional_second_volume() {
    let destination = if let Some(root) = std::env::var_os("LIQUID_TEST_SECOND_VOLUME") {
        let destination = tempfile::tempdir_in(root).unwrap();
        let source = tempfile::tempdir().unwrap();
        let left = source.path().join("probe");
        let right = destination.path().join("probe");
        std::fs::write(&left, b"volume identity probe").unwrap();
        let error = std::fs::hard_link(&left, &right).unwrap_err();
        assert_eq!(
            error.kind(),
            std::io::ErrorKind::CrossesDevices,
            "an explicitly configured second volume must be distinct"
        );
        destination
    } else {
        // Exercise real publication/recovery on the available disk. This mode
        // does not establish cross-device compatibility.
        tempfile::tempdir().unwrap()
    };
    for phase in [
        "before-copy",
        "after-stage-commit",
        "after-link",
        "collision",
    ] {
        staged_publication_case(destination.path(), phase).await;
    }
}

#[tokio::test]
async fn finalizing_recovery_checks_reference_before_publication_or_verified_state() {
    for (matches, already_linked) in [(true, false), (true, true), (false, false)] {
        let dir = tempfile::tempdir().unwrap();
        let store = create_store(&dir);
        let bytes = payload(0, 65_537);
        let mut record = finalizing_record(dir.path(), &bytes);
        record.job.expected_sha256 = Some(if matches {
            record.job.local_sha256.clone().unwrap()
        } else {
            "0".repeat(64)
        });
        record.job.verification = liquid_protocol::Verification::Pending;
        std::fs::write(&record.temporary, &bytes).unwrap();
        if already_linked {
            std::fs::hard_link(&record.temporary, &record.job.destination).unwrap();
        }
        store
            .insert(
                record.clone(),
                Uuid::new_v4(),
                "finalizing-reference".into(),
            )
            .await
            .unwrap();
        let running = Running::start(store.clone()).await;
        let done = wait_for(&running.service, record.job.id, |job| {
            job.state.is_terminal()
        })
        .await;
        if matches {
            assert_eq!(done.state, JobState::Completed);
            assert_eq!(done.verification, liquid_protocol::Verification::Matched);
            assert_eq!(std::fs::read(done.destination).unwrap(), bytes);
        } else {
            assert_eq!(done.state, JobState::Failed);
            assert_eq!(done.verification, liquid_protocol::Verification::Mismatch);
            assert_eq!(done.problem.unwrap().code, "checksum_mismatch");
            assert!(!done.destination.exists());
            assert_eq!(std::fs::read(&record.temporary).unwrap(), bytes);
        }
        running.stop().await;
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn recovery_reconciles_finalizing_before_and_after_publication() {
    for already_linked in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let store = create_store(&directory);
        let bytes = payload(0, 32_769);
        let record = finalizing_record(directory.path(), &bytes);
        std::fs::write(&record.temporary, &bytes).unwrap();
        std::fs::OpenOptions::new()
            .write(true)
            .open(&record.temporary)
            .unwrap()
            .sync_all()
            .unwrap();
        if already_linked {
            std::fs::hard_link(&record.temporary, &record.job.destination).unwrap();
        }
        store
            .insert(record.clone(), Uuid::new_v4(), "recovery-fixture".into())
            .await
            .unwrap();
        let running = Running::start(store.clone()).await;
        let completed = wait_for(&running.service, record.job.id, |job| {
            job.state == JobState::Completed
        })
        .await;
        assert_eq!(std::fs::read(&completed.destination).unwrap(), bytes);
        assert!(!record.temporary.exists());
        assert!(completed.revision > record.job.revision);
        running.stop().await;
    }
}

#[tokio::test]
async fn recovery_never_adopts_a_separate_existing_file_even_with_equal_hash() {
    let directory = tempfile::tempdir().unwrap();
    let store = create_store(&directory);
    let bytes = payload(0, 8192);
    let record = finalizing_record(directory.path(), &bytes);
    std::fs::write(&record.temporary, &bytes).unwrap();
    std::fs::write(&record.job.destination, &bytes).unwrap();
    store
        .insert(record.clone(), Uuid::new_v4(), "collision-fixture".into())
        .await
        .unwrap();
    let running = Running::start(store).await;
    let failed = wait_for(&running.service, record.job.id, |job| {
        job.state == JobState::Failed
    })
    .await;
    assert_eq!(failed.problem.unwrap().code, "destination_exists");
    assert_eq!(std::fs::read(&record.job.destination).unwrap(), bytes);
    assert!(record.temporary.exists());
    running.stop().await;
}

#[tokio::test]
async fn recovery_rejects_corrupted_temporary_before_publication() {
    let directory = tempfile::tempdir().unwrap();
    let store = create_store(&directory);
    let bytes = payload(0, 8192);
    let record = finalizing_record(directory.path(), &bytes);
    let mut altered = bytes;
    altered[4096] ^= 0xff;
    std::fs::write(&record.temporary, altered).unwrap();
    store
        .insert(record.clone(), Uuid::new_v4(), "corruption-fixture".into())
        .await
        .unwrap();
    let running = Running::start(store).await;
    let failed = wait_for(&running.service, record.job.id, |job| {
        job.state == JobState::Failed
    })
    .await;
    assert_eq!(failed.problem.unwrap().code, "local_content_changed");
    assert!(!record.job.destination.exists());
    assert!(record.temporary.exists());
    running.stop().await;
}

#[tokio::test]
async fn empty_download_history_does_not_initialize_optional_backends() {
    use liquid_protocol::{
        file_transfers::{FileTransferReply, FileTransferRequest},
        torrents::{TorrentReply, TorrentRequest},
    };
    let directory = TempDir::new().unwrap();
    let running = Running::start(create_store(&directory)).await;
    assert!(
        matches!(running.service.call(Command::FileTransfer(FileTransferRequest::List)).await,
        Reply::FileTransfer(FileTransferReply::Jobs(jobs)) if jobs.is_empty())
    );
    assert!(
        matches!(running.service.call(Command::Torrent(TorrentRequest::List)).await,
        Reply::Torrent(TorrentReply::Jobs(jobs)) if jobs.is_empty())
    );
    running.stop().await;
    for dir in ["torrents", "file-protocol"] {
        assert!(
            !directory.path().join(dir).exists(),
            "initialized {dir} during a read"
        );
    }
}
