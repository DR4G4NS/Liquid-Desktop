//! Real process/IPC evidence for persistent, explicitly started queue entries.
//! Saving a job must not open the HTTP resource or create a partial file.

#[path = "../../../crates/liquid-core/tests/support/mod.rs"]
mod support;

use liquid_protocol::{
    Command, Job, JobState, Reply, StartMode, TransferMetrics, TransferMode, TransferPolicy, Uuid,
    client::Client, transport::profile_dir,
};
use std::{
    path::PathBuf,
    process::{Child, Command as Process, Stdio},
    time::Duration,
};
use tokio::time::{sleep, timeout};

const SIZE: usize = 2 * 1024 * 1024;

struct TestDaemon {
    child: Option<Child>,
    profile: String,
    directory: PathBuf,
}

impl TestDaemon {
    fn new() -> Self {
        let profile = format!("held-{}", Uuid::new_v4().simple());
        let directory = std::path::absolute(profile_dir(&profile).unwrap()).unwrap();
        assert!(
            !directory.exists(),
            "the random fixture profile must be new"
        );
        Self {
            child: None,
            profile,
            directory,
        }
    }

    fn start(&mut self) {
        assert!(self.child.is_none());
        let mut command = Process::new(env!("CARGO_BIN_EXE_liquidd"));
        command
            .args(["--profile", &self.profile])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        self.child = Some(command.spawn().unwrap());
    }

    async fn ready(&mut self) -> Client {
        let client = Client::new(self.profile.clone()).unwrap();
        timeout(Duration::from_secs(10), async {
            loop {
                if matches!(client.call(Command::List).await, Ok(Reply::Snapshot(snapshot))
                    if !snapshot.catalog.recovering && snapshot.catalog.recovery_pending == 0)
                {
                    return;
                }
                if let Some(status) = self.child.as_mut().unwrap().try_wait().unwrap() {
                    panic!("owned daemon exited before readiness: {status}");
                }
                sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("owned daemon must become ready over authenticated IPC");
        client
    }

    async fn shutdown(&mut self, client: &Client) {
        assert!(matches!(
            client.call(Command::Shutdown).await.unwrap(),
            Reply::Accepted
        ));
        timeout(Duration::from_secs(10), async {
            loop {
                if let Some(status) = self.child.as_mut().unwrap().try_wait().unwrap() {
                    assert!(status.success(), "owned daemon exit: {status}");
                    return;
                }
                sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("Shutdown must drain and release the exact owned process");
        self.child = None;
    }
}

impl Drop for TestDaemon {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        // The only deletion target is this previously absent random profile.
        // Resolve target and parent before recursive cleanup; reject symlinks
        // or reparse-point redirection outside that parent/profile name.
        let Some(parent) = self.directory.parent() else {
            return;
        };
        if let (Ok(parent), Ok(target)) = (
            std::fs::canonicalize(parent),
            std::fs::canonicalize(&self.directory),
        ) && target.parent() == Some(parent.as_path())
            && target.file_name() == Some(std::ffi::OsStr::new(&self.profile))
        {
            let _ = std::fs::remove_dir_all(target);
        }
    }
}

fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(job) => job,
        other => panic!("expected job, received {other:?}"),
    }
}

fn problem(reply: Reply, wanted: &str) {
    match reply {
        Reply::Error(problem) => assert_eq!(problem.code, wanted),
        other => panic!("expected {wanted}, received {other:?}"),
    }
}

async fn inspect(client: &Client, id: Uuid) -> Job {
    job(client.call(Command::Inspect { id }).await.unwrap())
}

fn assert_no_payload(daemon: &TestDaemon, current: &Job) {
    assert_eq!(current.state, JobState::Held);
    assert_eq!(current.generation, 0);
    assert_eq!(current.received, 0);
    assert_eq!(current.durable_bytes, 0);
    assert!(!current.resumable);
    assert_eq!(current.metrics, TransferMetrics::default());
    assert!(!current.destination.exists());
    let prefix = format!(".liquid-{}-", current.id);
    assert!(
        std::fs::read_dir(&daemon.directory).unwrap().all(|entry| {
            !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(&prefix)
        }),
        "saving a queue entry must not create any generation's partial file"
    );
}

fn add(
    fixture: &support::Fixture,
    destination: PathBuf,
    key: Uuid,
    start_mode: StartMode,
) -> Command {
    Command::Add {
        start_mode,
        policy: TransferPolicy {
            mode: TransferMode::Sequential,
            max_streams: 1,
            bytes_per_second: None,
        },
        expected_sha256: None,
        url: fixture.url.clone(),
        destination,
        idempotency_key: key,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn saved_queue_entries_survive_daemon_restart_without_network_or_partial_files() {
    timeout(Duration::from_secs(60), async {
        let fixture = support::Fixture::start(SIZE).await;
        let mut daemon = TestDaemon::new();
        daemon.start();
        let first = daemon.ready().await;
        let other = Client::new(daemon.profile.clone()).unwrap();
        let destination = daemon.directory.join("held-result.bin");
        let key = Uuid::new_v4();
        let original = add(&fixture, destination.clone(), key, StartMode::Held);
        let saved = job(first.call(original.clone()).await.unwrap());
        assert_no_payload(&daemon, &saved);
        let duplicate = job(other.call(original.clone()).await.unwrap());
        assert_eq!(duplicate.id, saved.id);
        assert_eq!(duplicate.revision, saved.revision);
        problem(
            other
                .call(add(
                    &fixture,
                    destination.clone(),
                    key,
                    StartMode::Immediate,
                ))
                .await
                .unwrap(),
            "idempotency_conflict",
        );
        sleep(Duration::from_millis(650)).await;
        assert_no_payload(&daemon, &inspect(&first, saved.id).await);
        assert!(fixture.requests.lock().unwrap().is_empty());

        daemon.shutdown(&first).await;
        drop(first);
        drop(other);
        daemon.start();
        let restarted = daemon.ready().await;
        let recovered = inspect(&restarted, saved.id).await;
        assert_no_payload(&daemon, &recovered);
        assert_eq!(recovered.revision, saved.revision);
        sleep(Duration::from_millis(650)).await;
        assert_no_payload(&daemon, &inspect(&restarted, saved.id).await);
        assert!(
            fixture.requests.lock().unwrap().is_empty(),
            "recovery must not probe Held URLs"
        );

        let configured = job(restarted
            .call(Command::SetPolicy {
                id: saved.id,
                policy: TransferPolicy {
                    mode: TransferMode::Sequential,
                    max_streams: 1,
                    bytes_per_second: Some(512 * 1024),
                },
                expected_revision: Some(recovered.revision),
            })
            .await
            .unwrap());
        assert_no_payload(&daemon, &configured);
        let configured = job(restarted
            .call(Command::SetMirrors {
                id: saved.id,
                urls: Vec::new(),
                expected_revision: Some(configured.revision),
            })
            .await
            .unwrap());
        assert_no_payload(&daemon, &configured);
        problem(
            restarted
                .call(Command::Start {
                    id: saved.id,
                    expected_revision: Some(saved.revision),
                })
                .await
                .unwrap(),
            "revision_conflict",
        );
        assert!(fixture.requests.lock().unwrap().is_empty());
        let started = job(restarted
            .call(Command::Start {
                id: saved.id,
                expected_revision: Some(configured.revision),
            })
            .await
            .unwrap());
        assert_eq!(started.state, JobState::Queued);
        assert_eq!(
            started.generation, 0,
            "Start enqueues before worker admission"
        );
        assert!(started.revision > configured.revision);
        problem(
            restarted
                .call(Command::Start {
                    id: saved.id,
                    expected_revision: Some(configured.revision),
                })
                .await
                .unwrap(),
            "revision_conflict",
        );

        let completed = timeout(Duration::from_secs(20), async {
            loop {
                let current = inspect(&restarted, saved.id).await;
                if current.state == JobState::Completed {
                    return current;
                }
                assert!(!current.state.is_terminal(), "{:?}", current.problem);
                sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("explicit Start must produce a complete real file");
        assert_eq!(completed.generation, 1);
        assert_eq!(completed.durable_bytes, SIZE as u64);
        let bytes = std::fs::read(&destination).unwrap();
        assert_eq!(bytes.len(), SIZE);
        assert!(
            bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| *byte == ((index * 13) ^ (index >> 7)) as u8)
        );
        assert_eq!(
            fixture.requests.lock().unwrap().len(),
            1,
            "only explicit Start performs a GET"
        );
        let replay = job(restarted.call(original).await.unwrap());
        assert_eq!(replay.id, saved.id);
        assert_eq!(replay.state, JobState::Completed);
        assert_eq!(replay.revision, completed.revision);
        problem(
            restarted
                .call(Command::Start {
                    id: saved.id,
                    expected_revision: None,
                })
                .await
                .unwrap(),
            "invalid_state",
        );

        let cancelled_destination = daemon.directory.join("held-cancelled.bin");
        let pending = job(restarted
            .call(add(
                &fixture,
                cancelled_destination.clone(),
                Uuid::new_v4(),
                StartMode::Held,
            ))
            .await
            .unwrap());
        assert_no_payload(&daemon, &pending);
        let cancelled = job(restarted
            .call(Command::Cancel {
                id: pending.id,
                expected_revision: Some(pending.revision),
            })
            .await
            .unwrap());
        assert_eq!(cancelled.state, JobState::Cancelled);
        assert_eq!(cancelled.generation, 0);
        problem(
            restarted
                .call(Command::Start {
                    id: pending.id,
                    expected_revision: Some(cancelled.revision),
                })
                .await
                .unwrap(),
            "invalid_state",
        );
        sleep(Duration::from_millis(250)).await;
        assert!(!cancelled_destination.exists());
        assert_eq!(
            fixture.requests.lock().unwrap().len(),
            1,
            "Cancel Held must not contact HTTP"
        );
        daemon.shutdown(&restarted).await;
    })
    .await
    .expect("held-queue process test exceeded its bounded deadline");
}
