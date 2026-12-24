//! Renew/replace exercise the real actor, SQLite and loopback HTTP engine.
//! A local signed-query fixture is not evidence of support for a real provider.
#[path = "support/mod.rs"]
mod support;

use liquid_core::{service::Service, store::Store};
use liquid_protocol::{Command, Job, JobState, Reply, Uuid, Verification};
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};
use support::{Fixture, payload};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
    time::{sleep, timeout},
};

struct RedirectFixture {
    url: String,
    requests: Arc<Mutex<Vec<String>>>,
    task: JoinHandle<()>,
}

impl RedirectFixture {
    async fn start(target: String) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/renewed?signature=private&part=%2F&part=2",
            listener.local_addr().unwrap()
        );
        let requests = Arc::new(Mutex::new(Vec::new()));
        let observed = requests.clone();
        let task = tokio::spawn(async move {
            for _ in 0..8 {
                let Ok((mut socket, _)) = listener.accept().await else {
                    return;
                };
                let request = timeout(Duration::from_secs(2), async {
                    let mut headers = Vec::new();
                    while headers.len() < 16 * 1024 {
                        headers.push(socket.read_u8().await?);
                        if headers.ends_with(b"\r\n\r\n") {
                            return String::from_utf8(headers).map_err(std::io::Error::other);
                        }
                    }
                    Err(std::io::Error::other("fixture header limit"))
                })
                .await;
                let Ok(Ok(request)) = request else { continue };
                observed.lock().unwrap().push(request);
                let _ = socket
                    .write_all(format!(
                        "HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    ).as_bytes())
                    .await;
            }
        });
        Self {
            url,
            requests,
            task,
        }
    }
}

impl Drop for RedirectFixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}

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

fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected job, got {other:?}"),
    }
}

async fn wait(service: &Service, id: Uuid, predicate: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(20), async {
        loop {
            let current = job(service.call(Command::Inspect { id }).await);
            if predicate(&current) {
                return current;
            }
            assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
            assert_ne!(current.state, JobState::Completed, "unexpected publication");
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap()
}

fn reference(size: usize) -> String {
    Sha256::digest(payload(0, size))
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

async fn add(running: &Running, fixture: &Fixture, destination: &Path, reference: &str) -> Job {
    job(running
        .service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            policy: liquid_protocol::TransferPolicy {
                mode: liquid_protocol::TransferMode::Sequential,
                ..Default::default()
            },
            url: fixture.url.clone(),
            destination: destination.to_owned(),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: Some(reference.to_owned()),
        })
        .await)
}

async fn pause(running: &Running, id: Uuid) -> Job {
    wait(&running.service, id, |job| job.received >= 65_536).await;
    job(running
        .service
        .call(Command::Pause {
            id,
            expected_revision: None,
        })
        .await);
    let paused = wait(&running.service, id, |job| job.state == JobState::Paused).await;
    assert!(paused.resumable);
    assert_eq!(paused.received, paused.durable_bytes);
    assert!(paused.durable_bytes >= 65_536);
    paused
}

fn assert_unconditional(request: &str) {
    let lower = request.to_ascii_lowercase();
    assert!(!lower.contains("range:"));
    assert!(!lower.contains("if-match:"));
    assert!(!lower.contains("referer:"));
    assert!(!lower.contains("\"v1\""));
}

#[tokio::test]
async fn renewed_entry_preserves_checkpoint_and_conditions_only_the_original_effective_resource() {
    let size = 8 * 1024 * 1024;
    let resource = Fixture::start(size).await;
    let entry = RedirectFixture::start(resource.url.clone()).await;
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("result.bin");
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let expected = reference(size);
    let added = add(&running, &resource, &destination, &expected).await;
    let paused = pause(&running, added.id).await;
    let before = store.load().await.unwrap().0.remove(0);
    assert_eq!(
        before.checkpoint.as_ref().unwrap().durable_bytes,
        paused.durable_bytes
    );
    job(running
        .service
        .call(Command::RenewSource {
            id: added.id,
            new_url: entry.url.clone(),
            expected_revision: Some(paused.revision),
        })
        .await);
    let completed = wait(&running.service, added.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert_eq!(completed.generation, paused.generation + 1);
    assert_eq!(
        completed.expected_sha256.as_deref(),
        Some(expected.as_str())
    );
    assert_eq!(completed.verification, Verification::Matched);
    assert_eq!(std::fs::read(&destination).unwrap(), payload(0, size));
    let after = store.load().await.unwrap().0.remove(0);
    assert_eq!(after.temporary, before.temporary);
    assert_eq!(after.url, entry.url);
    assert_eq!(
        after.checkpoint.unwrap().representation,
        before.checkpoint.unwrap().representation
    );
    {
        let entries = entry.requests.lock().unwrap();
        assert_eq!(entries.len(), 1);
        assert!(
            entries[0].starts_with("GET /renewed?signature=private&part=%2F&part=2 HTTP/1.1\r\n")
        );
        assert_unconditional(&entries[0]);
        let requests = resource.requests.lock().unwrap();
        assert_eq!(requests.len(), 2);
        assert_unconditional(&requests[0]);
        let resumed = requests[1].to_ascii_lowercase();
        assert!(resumed.contains(&format!("range: bytes={}-\r\n", paused.durable_bytes)));
        assert!(resumed.contains("if-range: \"v1\"\r\n"));
        assert!(!resumed.contains("referer:"));
    }
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn changed_effective_resource_is_refused_and_explicit_replacement_preserves_old_material() {
    let size = 8 * 1024 * 1024;
    let original = Fixture::start(size).await;
    // Same bytes, strong ETag and length still do not prove identity across URLs.
    let replacement = Fixture::start(size).await;
    let entry = RedirectFixture::start(replacement.url.clone()).await;
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("result.bin");
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let expected = reference(size);
    let added = add(&running, &original, &destination, &expected).await;
    let paused = pause(&running, added.id).await;
    let before = store.load().await.unwrap().0.remove(0);
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&before.temporary)
        .unwrap();
    file.write_all(b"unconfirmed-tail-must-remain-on-remote-refusal")
        .unwrap();
    file.sync_all().unwrap();
    drop(file);
    let original_bytes = std::fs::read(&before.temporary).unwrap();
    job(running
        .service
        .call(Command::RenewSource {
            id: added.id,
            new_url: entry.url.clone(),
            expected_revision: Some(paused.revision),
        })
        .await);
    let failed = wait(&running.service, added.id, |job| {
        job.state == JobState::Failed
    })
    .await;
    assert_eq!(
        failed.problem.as_ref().unwrap().code,
        "representation_changed"
    );
    assert_eq!(failed.durable_bytes, paused.durable_bytes);
    assert_eq!(std::fs::read(&before.temporary).unwrap(), original_bytes);
    assert!(!destination.exists());
    let refused = store.load().await.unwrap().0.remove(0);
    assert_eq!(refused.temporary, before.temporary);
    assert_eq!(refused.checkpoint, before.checkpoint);
    {
        let requests = replacement.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        assert_unconditional(&requests[0]);
        assert_eq!(original.requests.lock().unwrap().len(), 1);
        assert_unconditional(&entry.requests.lock().unwrap()[0]);
    }
    let queued = job(running
        .service
        .call(Command::ReplaceSource {
            id: added.id,
            new_url: replacement.url.clone(),
            expected_revision: Some(failed.revision),
        })
        .await);
    assert_eq!(queued.durable_bytes, 0);
    assert_eq!(queued.expected_sha256.as_deref(), Some(expected.as_str()));
    assert_eq!(queued.verification, Verification::Pending);
    let completed = wait(&running.service, added.id, |job| {
        job.state == JobState::Completed
    })
    .await;
    assert_eq!(completed.generation, failed.generation + 1);
    assert_eq!(
        completed.expected_sha256.as_deref(),
        Some(expected.as_str())
    );
    assert_eq!(completed.verification, Verification::Matched);
    assert_eq!(std::fs::read(&destination).unwrap(), payload(0, size));
    assert_eq!(std::fs::read(&before.temporary).unwrap(), original_bytes);
    let restarted = store.load().await.unwrap().0.remove(0);
    assert_ne!(restarted.temporary, before.temporary);
    assert_eq!(restarted.url, replacement.url);
    {
        let requests = replacement.requests.lock().unwrap();
        assert_eq!(requests.len(), 2);
        assert_unconditional(&requests[1]);
    }
    running.stop().await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn renewal_and_replacement_reject_active_jobs_and_stale_revisions_without_side_effects() {
    let size = 8 * 1024 * 1024;
    let resource = Fixture::start(size).await;
    let entry = RedirectFixture::start(resource.url.clone()).await;
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join("result.bin");
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let expected = reference(size);
    let added = add(&running, &resource, &destination, &expected).await;
    let active = wait(&running.service, added.id, |job| {
        job.state == JobState::Transferring && job.received >= 65_536
    })
    .await;
    let before = store.load().await.unwrap().0.remove(0);
    for command in [
        Command::RenewSource {
            id: added.id,
            new_url: entry.url.clone(),
            expected_revision: None,
        },
        Command::ReplaceSource {
            id: added.id,
            new_url: entry.url.clone(),
            expected_revision: None,
        },
    ] {
        assert!(
            matches!(running.service.call(command).await, Reply::Error(problem) if problem.code == "invalid_state")
        );
    }
    let still_active = store.load().await.unwrap().0.remove(0);
    assert_eq!(still_active.url, before.url);
    assert_eq!(still_active.temporary, before.temporary);
    assert_eq!(still_active.job.generation, active.generation);
    assert!(entry.requests.lock().unwrap().is_empty());
    let paused = pause(&running, added.id).await;
    let (before, cursor) = store.load().await.unwrap();
    let bytes = std::fs::read(&before[0].temporary).unwrap();
    for command in [
        Command::RenewSource {
            id: added.id,
            new_url: entry.url.clone(),
            expected_revision: Some(paused.revision - 1),
        },
        Command::ReplaceSource {
            id: added.id,
            new_url: entry.url.clone(),
            expected_revision: Some(paused.revision - 1),
        },
    ] {
        assert!(
            matches!(running.service.call(command).await, Reply::Error(problem) if problem.code == "revision_conflict")
        );
    }
    let (after, after_cursor) = store.load().await.unwrap();
    assert_eq!(after_cursor, cursor);
    assert_eq!(
        serde_json::to_value(&after[0]).unwrap(),
        serde_json::to_value(&before[0]).unwrap()
    );
    assert_eq!(std::fs::read(&after[0].temporary).unwrap(), bytes);
    assert!(entry.requests.lock().unwrap().is_empty());
    assert!(!destination.exists());
    running.stop().await;
    store.close().await.unwrap();
}

/// A single stable resolver issues new entry URLs after authentication. The
/// native engine alone revalidates the final representation and publishes.
#[tokio::test]
async fn provider_renews_expired_job_only_after_reference_and_server_agree() {
    use liquid_protocol::providers::{
        InteractionKind, ProviderFamily, ProviderReply, ProviderRequest, ProviderSource,
        SecretToken,
    };
    use std::sync::atomic::{AtomicBool, Ordering};

    let size = 8 * 1024 * 1024;
    let resource = Fixture::start(size).await;
    let expected = reference(size);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let running = Running::start(store.clone()).await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let expired = Arc::new(AtomicBool::default());
    let changed = Arc::new(AtomicBool::new(true));
    let pending = Arc::new(tokio::sync::Notify::new());
    let release = Arc::new(tokio::sync::Notify::new());
    let task = tokio::spawn({
        let origin = origin.clone();
        let target = resource.url.clone();
        let expected = expected.clone();
        let expired = expired.clone();
        let changed = changed.clone();
        let pending = pending.clone();
        let release = release.clone();
        async move {
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut headers = Vec::new();
                while headers.len() < 16384 && !headers.ends_with(b"\r\n\r\n") {
                    match socket.read_u8().await {
                        Ok(b) => headers.push(b),
                        Err(_) => break,
                    }
                }
                let req = String::from_utf8(headers).unwrap();
                let path = req.split_ascii_whitespace().nth(1).unwrap_or("");
                let authorized = req
                    .to_ascii_lowercase()
                    .contains("authorization: bearer simulated");
                if path == "/uncommitted" {
                    pending.notify_one();
                    release.notified().await;
                }
                let response = match path {
                    "/resolve" if !authorized => "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned(),
                    "/resolve" | "/uncommitted" => {
                        let sha = if changed.load(Ordering::SeqCst) { "e".repeat(64) } else { expected.clone() };
                        let item = serde_json::json!({
                            "id": "asset", "name": "file.bin", "bytes": size,
                            "sha256": sha, "expires_unix": 4102444800u64,
                            "url": format!("{origin}/entry?issued=fresh")
                        });
                        let body = serde_json::json!({"sdk": 1, "items": [item]}).to_string();
                        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
                    }
                    "/entry?issued=old" if expired.load(Ordering::SeqCst) =>
                        "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned(),
                    "/entry?issued=old" | "/entry?issued=fresh" => {
                        assert!(!req.to_ascii_lowercase().contains("authorization:"));
                        format!("HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                    }
                    _ => panic!("Unexpected fixture path"),
                };
                let _ = socket.write_all(response.as_bytes()).await;
            }
        }
    });
    let destination = dir.path().join("result.bin");
    let added = job(running
        .service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            policy: liquid_protocol::TransferPolicy {
                mode: liquid_protocol::TransferMode::Sequential,
                ..Default::default()
            },
            url: format!("{origin}/entry?issued=old"),
            destination: destination.clone(),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: Some(expected.clone()),
        })
        .await);
    let paused = pause(&running, added.id).await;
    expired.store(true, Ordering::SeqCst);
    job(running
        .service
        .call(Command::Resume {
            id: added.id,
            expected_revision: Some(paused.revision),
        })
        .await);
    let failed = wait(&running.service, added.id, |j| j.state == JobState::Failed).await;
    assert_eq!(failed.durable_bytes, paused.durable_bytes);
    let renewal = |account, revision, route: &str| {
        Command::Provider(ProviderRequest::RenewJob {
            id: added.id,
            expected_revision: revision,
            source: ProviderSource {
                family: ProviderFamily::Session,
                url: format!("{origin}/{route}"),
                account,
            },
            resource_id: "asset".into(),
            expected_sha256: expected.clone(),
        })
    };
    assert!(matches!(
        running
            .service
            .call(renewal(None, failed.revision, "resolve"))
            .await,
        Reply::Provider(ProviderReply::Interaction {
            kind: InteractionKind::Login,
            ..
        })
    ));
    let Reply::Provider(ProviderReply::Accounts { accounts }) = running
        .service
        .call(Command::Provider(ProviderRequest::Authorize {
            origin: origin.clone(),
            label: "lab".into(),
            token: SecretToken::new("simulated".into()),
        }))
        .await
    else {
        panic!()
    };
    let account = Some(accounts[0].id);
    assert!(
        matches!(running.service.call(renewal(account,failed.revision,"resolve")).await,Reply::Error(e) if e.code=="provider_representation_changed")
    );
    assert!(!destination.exists());
    changed.store(false, Ordering::SeqCst);
    let stale = renewal(account, failed.revision, "uncommitted");
    let loser = tokio::spawn({
        let service = running.service.clone();
        async move { service.call(stale).await }
    });
    timeout(Duration::from_secs(2), pending.notified())
        .await
        .unwrap();
    let edited = job(running
        .service
        .call(Command::SetPolicy {
            id: added.id,
            policy: failed.policy.clone(),
            expected_revision: Some(failed.revision),
        })
        .await);
    release.notify_one();
    assert!(
        matches!(loser.await.unwrap(),Reply::Error(problem) if problem.code=="revision_conflict")
    );
    assert!(
        matches!(running.service.call(Command::Provider(ProviderRequest::RetryJob{id:added.id,expected_revision:edited.revision})).await,Reply::Error(problem) if problem.code=="provider_binding_missing")
    );
    let resumed = running
        .service
        .call(renewal(account, edited.revision, "resolve"))
        .await;
    assert!(
        matches!(resumed, Reply::Provider(ProviderReply::Job { .. })),
        "{resumed:?}"
    );
    wait(&running.service, added.id, |j| {
        j.received >= paused.durable_bytes + 131072
    })
    .await;
    let paused_again = pause(&running, added.id).await;
    running.stop().await;
    let running = Running::start(store.clone()).await;
    let recovered = job(running
        .service
        .call(Command::Inspect { id: added.id })
        .await);
    let retry = || {
        Command::Provider(ProviderRequest::RetryJob {
            id: added.id,
            expected_revision: recovered.revision,
        })
    };
    assert!(matches!(
        running.service.call(retry()).await,
        Reply::Provider(ProviderReply::Interaction {
            kind: InteractionKind::Login,
            ..
        })
    ));
    let auth = ProviderRequest::Authorize {
        origin,
        label: "lab".into(),
        token: SecretToken::new("simulated".into()),
    };
    assert!(matches!(
        running.service.call(Command::Provider(auth)).await,
        Reply::Provider(ProviderReply::Accounts { .. })
    ));
    assert!(matches!(
        running.service.call(retry()).await,
        Reply::Provider(ProviderReply::Job { .. })
    ));
    let completed = wait(&running.service, added.id, |j| {
        j.state == JobState::Completed
    })
    .await;
    assert_eq!(completed.verification, Verification::Matched);
    assert_eq!(std::fs::read(destination).unwrap(), payload(0, size));
    let requests = resource.requests.lock().unwrap().clone();
    for offset in [paused.durable_bytes, paused_again.durable_bytes] {
        assert!(requests.iter().any(|req| {
            req.to_lowercase()
                .contains(&format!("range: bytes={offset}-"))
        }));
    }
    // Expiry can also precede the first byte of a newly admitted job.
    let second_path = dir.path().join("empty-checkpoint.bin");
    let empty = job(running
        .service
        .call(Command::Add {
            start_mode: liquid_protocol::StartMode::Immediate,
            policy: Default::default(),
            url: format!("{}/entry?issued=old", accounts[0].origin),
            destination: second_path.clone(),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: Some(expected.clone()),
        })
        .await);
    let empty = wait(&running.service, empty.id, |j| j.state == JobState::Failed).await;
    assert_eq!((empty.received, empty.durable_bytes), (0, 0));
    let refresh = ProviderRequest::RenewJob {
        id: empty.id,
        expected_revision: empty.revision,
        resource_id: "asset".into(),
        expected_sha256: expected,
        source: ProviderSource {
            family: ProviderFamily::Session,
            url: format!("{}/resolve", accounts[0].origin),
            account,
        },
    };
    let renewed = running.service.call(Command::Provider(refresh)).await;
    assert!(
        matches!(renewed, Reply::Provider(ProviderReply::Job { .. })),
        "{renewed:?}"
    );
    let complete = wait(&running.service, empty.id, |j| {
        j.state == JobState::Completed
    })
    .await;
    assert_eq!(complete.verification, Verification::Matched);
    assert_eq!(std::fs::read(second_path).unwrap(), payload(0, size));
    running.stop().await;
    store.close().await.unwrap();
    task.abort();
}
