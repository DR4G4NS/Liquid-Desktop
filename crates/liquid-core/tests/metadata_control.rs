//! Actor boundaries, with synthetic old metadata clearly separate from HTTP QA.
use liquid_core::{legacy_add::Intent, service::Service, store::Store};
use liquid_protocol::{Command, JobState, Problem, Reply, StartMode, TransferPolicy, Uuid};
use std::time::Duration;

#[tokio::test]
async fn incompatible_legacy_mirror_fails_its_job_without_stopping_the_shared_daemon() {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/primary", listener.local_addr().unwrap());
    let fixture = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            let mut byte = [0; 1];
            assert_eq!(socket.read(&mut byte).await.unwrap(), 1);
            request.push(byte[0]);
            assert!(request.len() < 16 * 1024);
        }
        socket
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
    });
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("file.bin");
    let store = Store::open(&directory.path().join("state.db")).unwrap();
    let intent = Intent::new(
        StartMode::Held,
        url,
        path.clone(),
        Some("ab".repeat(32)),
        TransferPolicy::default(),
    )
    .unwrap();
    let (mut record, fingerprint) = intent.prepare(path.clone()).unwrap();
    record.mirrors = vec![format!("https://example.test/{}", "é".repeat(2000))];
    record.job.mirror_origins = vec!["https://example.test".into()];
    let id = record.job.id;
    store
        .insert(record, Uuid::new_v4(), fingerprint)
        .await
        .unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    assert!(matches!(
        service
            .call(Command::Start {
                id,
                expected_revision: Some(1)
            })
            .await,
        Reply::Job(_)
    ));
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let reply = service.call(Command::Inspect { id }).await;
            let Reply::Job(job) = reply else {
                panic!("daemon must survive a per-job mirror rejection: {reply:?}")
            };
            if job.state == JobState::Failed {
                assert_eq!(job.problem.unwrap().code, "metadata_limit");
                assert_eq!(job.generation, 1);
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    fixture.await.unwrap();
    assert!(
        matches!(service.call(Command::Add { start_mode: StartMode::Held, url: "http://127.0.0.1:9/not-started".into(), destination: directory.path().join("other.bin"), idempotency_key: Uuid::new_v4(), expected_sha256: None, policy: TransferPolicy::default() }).await, Reply::Job(job) if job.state == JobState::Held)
    );
    assert!(!path.exists());
    assert!(
        matches!(service.call(Command::Cancel { id, expected_revision: None }).await, Reply::Job(job) if job.state == JobState::Cancelled)
    );
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn accepted_old_raw_intent_replays_before_new_canonical_limit_or_filesystem_checks() {
    let directory = tempfile::tempdir().unwrap();
    let parent = directory.path().join("parent");
    std::fs::create_dir(&parent).unwrap();
    let path = parent.join("file.bin");
    let store = Store::open(&directory.path().join("state.db")).unwrap();
    let supplied = format!("https://example.test/{}", "é".repeat(2000));
    let key = Uuid::new_v4();
    // Real StoredJob shape of an old acceptance, constructed without bypassing
    // matches_prepared. This is a synthetic seed, not a schema17 binary run.
    let seed = Intent::new(
        StartMode::Held,
        "https://example.test/file".into(),
        path.clone(),
        None,
        TransferPolicy::default(),
    )
    .unwrap();
    let (mut record, _) = seed.prepare(path.clone()).unwrap();
    record.url = supplied.clone();
    let intent = Intent::new(
        StartMode::Held,
        supplied.clone(),
        path.clone(),
        None,
        TransferPolicy::default(),
    )
    .unwrap();
    let committed = store
        .commit_legacy_add(key, intent, path.clone(), Some(record))
        .await
        .unwrap();
    assert!(committed.created);
    let cursor = committed.cursor;
    std::fs::rename(&parent, directory.path().join("away")).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let add = Command::Add {
        start_mode: StartMode::Held,
        url: supplied,
        destination: path,
        idempotency_key: key,
        expected_sha256: None,
        policy: TransferPolicy::default(),
    };
    let Reply::Job(first) = service.call(add.clone()).await else {
        panic!("replay")
    };
    assert_eq!(first.state, JobState::Held);
    assert_eq!(first.generation, 0);
    let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
        panic!("snapshot")
    };
    assert_eq!(snapshot.cursor, cursor);
    let mut fresh = add;
    if let Command::Add {
        idempotency_key, ..
    } = &mut fresh
    {
        *idempotency_key = Uuid::new_v4();
    }
    assert!(
        matches!(service.call(fresh).await, Reply::Error(problem) if problem.code == "metadata_limit")
    );
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn oversized_execution_base_fails_one_job_before_ownership_generation_or_file_effects() {
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("file.bin");
    let store = Store::open(&directory.path().join("state.db")).unwrap();
    let intent = Intent::new(
        StartMode::Held,
        "http://127.0.0.1:9/not-contacted".into(),
        destination.clone(),
        None,
        TransferPolicy::default(),
    )
    .unwrap();
    let (mut record, fingerprint) = intent.prepare(destination.clone()).unwrap();
    record.job.problem = Some(Problem::new(
        "legacy",
        &"x".repeat(400 * 1024),
        "Keep original",
    ));
    let id = record.job.id;
    let temporary = record.temporary.clone();
    store
        .insert(record, Uuid::new_v4(), fingerprint)
        .await
        .unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let Reply::Job(inspected) = service.call(Command::Inspect { id }).await else {
        panic!("inspect")
    };
    assert!(inspected.problem.unwrap().abbreviated);
    assert!(matches!(
        service
            .call(Command::Start {
                id,
                expected_revision: Some(1)
            })
            .await,
        Reply::Job(_)
    ));
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            let Reply::Job(job) = service.call(Command::Inspect { id }).await else {
                panic!("inspect")
            };
            if job.state == JobState::Failed {
                assert_eq!(job.problem.unwrap().code, "metadata_limit");
                assert_eq!(job.generation, 0);
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
        panic!("snapshot")
    };
    assert_eq!(snapshot.catalog.active, 0);
    assert_eq!(snapshot.catalog.resident, 0);
    assert!(!destination.exists());
    assert!(!temporary.exists());
    assert!(
        matches!(service.call(Command::Cancel { id, expected_revision: None }).await, Reply::Job(job) if job.state == JobState::Cancelled)
    );
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}
