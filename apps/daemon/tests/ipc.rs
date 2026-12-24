use interprocess::local_socket::tokio::{Stream, prelude::*};
use liquid_protocol::{
    Command, Hello, PROTOCOL_VERSION, Reply, Uuid, client::Client, transport::*,
};
use std::{
    process::{Child, Command as Process, Stdio},
    time::Duration,
};

struct Daemon {
    child: Child,
    profile: String,
}
impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        // This random test profile is the only removal target; never a user profile.
        if let Ok(path) = profile_dir(&self.profile) {
            let _ = std::fs::remove_dir_all(path);
        }
    }
}

#[tokio::test]
async fn real_pipe_handshake_single_owner_and_two_clients() {
    let profile = format!("test-{}", Uuid::new_v4().simple());
    let child = Process::new(env!("CARGO_BIN_EXE_liquidd"))
        .args(["--profile", &profile])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut daemon = Daemon {
        child,
        profile: profile.clone(),
    };
    let a = Client::new(profile.clone()).unwrap();
    let b = Client::new(profile.clone()).unwrap();
    let mut ready = false;
    for _ in 0..100 {
        if a.call(Command::List).await.is_ok() {
            ready = true;
            break;
        }
        if let Some(status) = daemon.child.try_wait().unwrap() {
            panic!("daemon exited {status}");
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(ready, "daemon must become ready through authenticated IPC");
    assert!(matches!(
        b.call(Command::List).await.unwrap(),
        Reply::Snapshot(_)
    ));
    let status = Process::new(env!("CARGO_BIN_EXE_liquidd"))
        .args(["--profile", &profile])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(
        !status.success(),
        "second process must not own the same SQLite/profile"
    );

    let stream = Stream::connect(endpoint(&profile).unwrap()).await.unwrap();
    write_frame(
        &mut &stream,
        &Hello {
            version: PROTOCOL_VERSION + 1,
            profile: profile.clone(),
            challenge: [0; 32],
        },
    )
    .await
    .unwrap();
    assert!(read_frame::<serde_json::Value>(&mut &stream).await.is_err());
    drop(stream);

    assert!(matches!(
        a.call(Command::Shutdown).await.unwrap(),
        Reply::Accepted
    ));
    for _ in 0..100 {
        if daemon.child.try_wait().unwrap().is_some() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("daemon must drain and exit after explicit shutdown");
}
