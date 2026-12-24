//! A real daemon is terminated while transferring, then resumed over real IPC.
//! This is process-crash evidence, not a simulation of power loss.

#[path = "../../../crates/liquid-core/tests/support/mod.rs"]
mod support;

use liquid_core::store::{AttemptReason, Store, StoredJob};
use liquid_protocol::{
    Command, Job, JobState, Reply, Uuid, client::Client, transport::profile_dir,
};
use std::{
    path::{Path, PathBuf},
    process::{Child, Command as Process, Stdio},
    time::Duration,
};
use tokio::time::{sleep, timeout};

const SIZE: usize = 16 * 1024 * 1024;
const MIN_CHECKPOINT: u64 = 4 * 1024 * 1024;

struct TestDaemon {
    child: Option<Child>,
    profile: String,
    directory: PathBuf,
}

impl TestDaemon {
    fn new() -> Self {
        let profile = format!("crash-{}", Uuid::new_v4().simple());
        let directory = std::path::absolute(profile_dir(&profile).unwrap()).unwrap();
        assert!(
            !directory.exists(),
            "the generated test profile must not already exist"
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
        // A fresh client loads the persisted profile identity and performs a
        // real handshake after restart, without automatically starting a daemon.
        let client = Client::new(self.profile.clone()).unwrap();
        timeout(Duration::from_secs(10), async {
            loop {
                if matches!(client.call(Command::List).await, Ok(Reply::Snapshot(snapshot))
                    if !snapshot.catalog.recovering && snapshot.catalog.recovery_pending == 0)
                {
                    return;
                }
                if let Some(status) = self.child.as_mut().unwrap().try_wait().unwrap() {
                    panic!("daemon exited before IPC was ready: {status}");
                }
                sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("daemon must become ready over real local IPC");
        client
    }

    fn kill_process(&mut self) {
        let child = self.child.as_mut().unwrap();
        assert!(
            child.try_wait().unwrap().is_none(),
            "the process must still be alive at the forced-crash boundary"
        );
        // No Shutdown command, Ctrl+C, Pause, or actor cancellation is sent.
        // Child::kill terminates the real process; wait releases its OS handle.
        child.kill().unwrap();
        child.wait().unwrap();
        self.child = None;
    }

    async fn shutdown(&mut self, client: &Client) {
        assert!(matches!(
            client.call(Command::Shutdown).await.unwrap(),
            Reply::Accepted
        ));
        timeout(Duration::from_secs(10), async {
            loop {
                if let Some(status) = self.child.as_mut().unwrap().try_wait().unwrap() {
                    assert!(status.success(), "restarted daemon exit: {status}");
                    return;
                }
                sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("restarted daemon must drain before final storage inspection");
        self.child = None;
    }
}

impl Drop for TestDaemon {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        // Only this previously absent random profile is owned by the fixture.
        // Resolve both paths before recursive cleanup and reject redirection
        // outside its parent or onto a differently named profile.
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
        other => panic!("expected job reply, received {other:?}"),
    }
}

async fn inspect(client: &Client, id: Uuid) -> Job {
    job(client.call(Command::Inspect { id }).await.unwrap())
}

async fn wait_job(client: &Client, id: Uuid, wanted: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(20), async {
        loop {
            let current = inspect(client, id).await;
            if wanted(&current) {
                return current;
            }
            assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
            assert_ne!(
                current.state,
                JobState::Completed,
                "transfer completed before the expected test boundary"
            );
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("job did not reach the requested crash/recovery boundary")
}

async fn read_closed_daemon_store(path: &Path, id: Uuid) -> StoredJob {
    let store = Store::open(path).unwrap();
    let loaded = store.load().await;
    let closed = store.close().await;
    drop(store);
    // Close the SQLite worker before assertions or another daemon can start.
    closed.unwrap();
    let (records, _) = loaded.unwrap();
    assert_eq!(records.len(), 1);
    records
        .into_iter()
        .find(|record| record.job.id == id)
        .expect("the accepted job must survive the process crash")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn killed_daemon_requires_explicit_resume_from_committed_checkpoint() {
    timeout(Duration::from_secs(60), async {
        let fixture = support::Fixture::start(SIZE).await;
        let mut daemon = TestDaemon::new();
        daemon.start();
        let first_client = daemon.ready().await;
        let destination = daemon.directory.join("crash-result.bin");
        // main.rs opens prepare_profile(profile)/state.sqlite.
        let database = daemon.directory.join("state.sqlite");
        let added = job(first_client
            .call(Command::Add {
                start_mode: liquid_protocol::StartMode::Immediate,
                policy: liquid_protocol::TransferPolicy {
                    mode: liquid_protocol::TransferMode::Sequential,
                    ..Default::default()
                },
                expected_sha256: None,
                url: fixture.url.clone(),
                destination: destination.clone(),
                idempotency_key: Uuid::new_v4(),
            })
            .await
            .unwrap());
        let transferring = wait_job(&first_client, added.id, |job| {
            job.state == JobState::Transferring && job.durable_bytes >= MIN_CHECKPOINT
        })
        .await;
        assert!(transferring.durable_bytes < SIZE as u64);
        assert!(!destination.exists());
        daemon.kill_process();
        drop(first_client);

        let crashed = read_closed_daemon_store(&database, added.id).await;
        let checkpoint = crashed
            .checkpoint
            .clone()
            .expect("a checkpoint committed before the kill must remain readable");
        // The writer can commit again between IPC observation and kill. Use
        // the actual last committed checkpoint, never the sampled telemetry.
        assert_eq!(crashed.job.state, JobState::Transferring);
        assert!(checkpoint.durable_bytes >= transferring.durable_bytes);
        assert!(checkpoint.durable_bytes < SIZE as u64);
        assert_eq!(crashed.job.durable_bytes, checkpoint.durable_bytes);
        assert_eq!(crashed.job.generation, transferring.generation);
        assert!(checkpoint.representation.is_some());
        assert!(crashed.temporary.exists());
        assert!(!destination.exists());
        assert_eq!(fixture.requests.lock().unwrap().len(), 1);

        // The store worker above has acknowledged close before this spawn.
        daemon.start();
        let second_client = daemon.ready().await;
        let interrupted = inspect(&second_client, added.id).await;
        assert_eq!(interrupted.state, JobState::Interrupted);
        assert_eq!(interrupted.generation, crashed.job.generation);
        assert!(interrupted.revision > crashed.job.revision);
        assert_eq!(interrupted.received, checkpoint.durable_bytes);
        assert_eq!(interrupted.durable_bytes, checkpoint.durable_bytes);
        assert!(interrupted.resumable);
        let partial_size = std::fs::metadata(&crashed.temporary).unwrap().len();
        sleep(Duration::from_millis(250)).await;
        let still_interrupted = inspect(&second_client, added.id).await;
        assert_eq!(still_interrupted.state, JobState::Interrupted);
        assert_eq!(still_interrupted.generation, interrupted.generation);
        assert_eq!(still_interrupted.durable_bytes, checkpoint.durable_bytes);
        assert_eq!(
            std::fs::metadata(&crashed.temporary).unwrap().len(),
            partial_size
        );
        assert_eq!(
            fixture.requests.lock().unwrap().len(),
            1,
            "restart must not auto-resume"
        );
        assert!(
            !destination.exists(),
            "nothing is published before explicit Resume"
        );

        let stale = second_client
            .call(Command::Resume {
                id: added.id,
                expected_revision: Some(crashed.job.revision),
            })
            .await
            .unwrap();
        assert!(matches!(stale, Reply::Error(problem) if problem.code == "revision_conflict"));
        job(second_client
            .call(Command::Resume {
                id: added.id,
                expected_revision: Some(interrupted.revision),
            })
            .await
            .unwrap());
        let resumed = wait_job(&second_client, added.id, |job| {
            job.state == JobState::Transferring && job.generation > interrupted.generation
        })
        .await;
        assert_eq!(resumed.generation, interrupted.generation + 1);
        // A client holding the pre-resume revision cannot cancel the new attempt.
        let stale_cancel = second_client
            .call(Command::Cancel {
                id: added.id,
                expected_revision: Some(interrupted.revision),
            })
            .await
            .unwrap();
        assert!(
            matches!(stale_cancel, Reply::Error(problem) if problem.code == "revision_conflict")
        );

        let completed = wait_job(&second_client, added.id, |job| {
            job.state == JobState::Completed
        })
        .await;
        assert_eq!(completed.generation, interrupted.generation + 1);
        assert_eq!(completed.received, SIZE as u64);
        assert_eq!(completed.durable_bytes, SIZE as u64);
        assert_eq!(
            std::fs::read(&destination).unwrap(),
            support::payload(0, SIZE)
        );
        assert!(completed.local_sha256.is_some());
        {
            let requests = fixture.requests.lock().unwrap();
            assert_eq!(
                requests.len(),
                2,
                "one original GET and one explicit range resume"
            );
            let original = requests[0].to_ascii_lowercase();
            let resumed = requests[1].to_ascii_lowercase();
            assert!(!original.lines().any(|line| line.starts_with("range:")));
            assert!(resumed.lines().any(|line| {
                line.strip_prefix("range: bytes=")
                    .and_then(|range| range.split('-').next())
                    .and_then(|start| start.parse::<u64>().ok())
                    == Some(checkpoint.durable_bytes)
            }));
            assert!(resumed.lines().any(|line| line == "if-range: \"v1\""));
        }

        daemon.shutdown(&second_client).await;
        let stored = read_closed_daemon_store(&database, added.id).await;
        assert_eq!(stored.job.state, JobState::Completed);
        assert_eq!(stored.job.generation, interrupted.generation + 1);
        assert_eq!(stored.attempts.len(), 2);
        assert_eq!(stored.attempts[0].generation, interrupted.generation);
        assert_eq!(stored.attempts[0].start_offset, 0);
        assert_eq!(stored.attempts[1].generation, interrupted.generation + 1);
        assert_eq!(stored.attempts[1].start_offset, checkpoint.durable_bytes);
        assert!(matches!(&stored.attempts[1].reason, AttemptReason::Resume));
        assert!(
            !stored.temporary.exists(),
            "completed publication removes the owned partial"
        );
    })
    .await
    .expect("the real-process crash/restart test must remain bounded");
}
