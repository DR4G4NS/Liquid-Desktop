use super::*;
use serde_json::Value;
#[cfg(not(windows))]
use std::process::Stdio;
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
#[cfg(not(windows))]
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

// Python may be busy loading its binding and not yet reading stdin.
// No newline is written until the entire bounded command has been sent.
async fn write_request(
    control: &mut (impl AsyncWrite + Unpin),
    input: &[u8],
    cancel: &CancellationToken,
    changed: &CancellationToken,
    deadline: Duration,
    on_dispatch: impl FnOnce(),
) -> Result<(), Problem> {
    tokio::select! {
        biased;
        _ = cancel.cancelled() => Err(err("torrent_paused")),
        _ = changed.cancelled() => Err(err("torrent_budget_changed")),
        _ = tokio::time::sleep(deadline) => Err(err("torrent_timeout")),
        result = async {
            control.write_all(input).await?;
            // Python rejects an unterminated frame. A failed final write,
            // however, cannot prove the worker did not receive the command.
            on_dispatch();
            control.write_all(b"\n").await?;
            control.flush().await
        } => result.map_err(|_| storage()),
    }
}

/// Supervised libtorrent-rasterbar backend. One child owns each swarm session.
pub(super) struct TorrentBackend;
impl TorrentBackend {
    pub(super) async fn run(
        cwd: &Path,
        request: Value,
        cancel: &CancellationToken,
        changed: &CancellationToken,
    ) -> Result<Value, Problem> {
        let (reply, interrupted) = Self::run_report(cwd, request, cancel, changed, || {}).await?;
        match interrupted {
            Some(code) => Err(err(code)),
            None => Ok(reply),
        }
    }

    // A graceful stop still carries an authoritative upload counter. Only the
    // seeding phase settles a reservation before propagating the stop reason.
    pub(super) async fn run_report(
        cwd: &Path,
        request: Value,
        cancel: &CancellationToken,
        changed: &CancellationToken,
        on_dispatch: impl FnOnce(),
    ) -> Result<(Value, Option<&'static str>), Problem> {
        if !cfg!(any(target_os = "linux", windows)) {
            return Err(err("torrent_platform"));
        }
        let input = serde_json::to_vec(&request).map_err(|_| storage())?;
        if input.len() > 32766 {
            return Err(err("torrent_limit"));
        }
        if cancel.is_cancelled() {
            return Err(err("torrent_paused"));
        }
        if changed.is_cancelled() {
            return Err(err("torrent_budget_changed"));
        }
        let (mut child, mut control, stdout) = launch(cwd).await?;
        let mut stdout = stdout.take(96 * 1024 + 1);
        if let Err(reason) = write_request(
            &mut control,
            &input,
            cancel,
            changed,
            Duration::from_secs(5),
            on_dispatch,
        )
        .await
        {
            // A cancelled Tokio file write can still own the anonymous pipe on
            // a blocking thread. Killing the child releases the reader end.
            drop(control);
            let _ = child.start_kill();
            let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
            return Err(reason);
        }
        let seconds = match request["mode"].as_str() {
            Some("probe") => 5,
            Some("resolve") => 50,
            _ => 86400,
        };
        // Drain concurrently, with no detached task if the caller goes away.
        let read = async move {
            let mut data = Vec::new();
            stdout.read_to_end(&mut data).await.map_err(|_| storage())?;
            if data.len() > 96 * 1024 {
                return Err(err("torrent_limit"));
            }
            Ok::<_, Problem>(data)
        };
        let wait = async {
            let outcome = tokio::select! {
                biased;
                _ = cancel.cancelled() => Err("torrent_paused"),
                _ = changed.cancelled() => Err("torrent_budget_changed"),
                _ = tokio::time::sleep(Duration::from_secs(seconds)) => Err("torrent_timeout"),
                status = child.wait() => Ok(status.map_err(|_| storage())?),
            };
            // EOF is the request to flush the piece cache and write fastresume.
            drop(control);
            match outcome {
                Ok(status) => Ok((status, None)),
                Err(code) => match tokio::time::timeout(Duration::from_secs(6), child.wait()).await
                {
                    Ok(result) => Ok((result.map_err(|_| storage())?, Some(code))),
                    Err(_) => {
                        let _ = child.start_kill();
                        let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
                        Err(err("torrent_checkpoint"))
                    }
                },
            }
        };
        tokio::pin!(wait, read);
        let ((status, interrupted), data) = tokio::select! {
            exit = &mut wait => (
                exit?,
                tokio::time::timeout(Duration::from_secs(2), read)
                    .await.map_err(|_| err("torrent_timeout"))??,
            ),
            data = &mut read => {
                let data = data?;
                (wait.await?, data)
            }
        };
        if !status.success() {
            return Err(err("torrent_backend_failed"));
        }
        let v: Value = serde_json::from_slice(&data).map_err(|_| err("torrent_backend_failed"))?;
        if let Some(code) = v["error"].as_str() {
            return Err(err(code));
        }
        Ok((v, interrupted))
    }
}

const WORKER: [&str; 5] = ["-I", "-S", "-B", "-c", include_str!("backend.py")];

#[cfg(windows)]
async fn launch(cwd: &Path) -> Result<crate::sidecars::windows::PipeChild, Problem> {
    let cwd = cwd.to_owned();
    tokio::task::spawn_blocking(move || {
        crate::sidecars::windows::python(&cwd, WORKER.into_iter().map(Into::into).collect(), true)
    })
    .await
    .map_err(|_| storage())?
    .map_err(|_| err("torrent_backend_missing"))
}

#[cfg(not(windows))]
async fn launch(cwd: &Path) -> Result<(Child, ChildStdin, ChildStdout), Problem> {
    let mut cmd = Command::new("/usr/bin/python3");
    cmd.env_clear()
        .args(WORKER)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(target_os = "linux")]
    {
        // SAFETY: pre-exec only calls async-signal-safe Linux resource limit,
        // umask and parent-death controls. The helper never spawns descendants.
        unsafe {
            cmd.pre_exec(|| {
                libc::umask(0o077);
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                for (what, value) in [
                    (libc::RLIMIT_AS, 1024u64 << 20),
                    (libc::RLIMIT_NOFILE, 128),
                    (libc::RLIMIT_FSIZE, 8u64 << 30),
                ] {
                    let mut old = std::mem::zeroed::<libc::rlimit>();
                    if libc::getrlimit(what, &mut old) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    old.rlim_cur = old.rlim_cur.min(value as libc::rlim_t);
                    if libc::setrlimit(what, &old) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
    }
    let mut child = cmd.spawn().map_err(|_| err("torrent_backend_missing"))?;
    let control = child.stdin.take().ok_or_else(storage)?;
    let stdout = child.stdout.take().ok_or_else(storage)?;
    Ok((child, control, stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn an_executable_frame_commits_its_reservation_before_delivery() {
        let mut dispatched = false;
        let mut sent = Vec::new();
        write_request(
            &mut sent,
            b"{}",
            &CancellationToken::new(),
            &CancellationToken::new(),
            Duration::from_secs(1),
            || dispatched = true,
        )
        .await
        .unwrap();
        assert!(dispatched);
        assert_eq!(sent, b"{}\n");
    }

    #[tokio::test]
    async fn full_control_pipe_observes_cancellation_budget_changes_and_deadline() {
        for signal in [
            "torrent_paused",
            "torrent_budget_changed",
            "torrent_timeout",
        ] {
            let (mut writer, mut reader) = tokio::io::duplex(8);
            let cancel = CancellationToken::new();
            let changed = CancellationToken::new();
            let frame = vec![b'x'; 32766];
            let mut dispatched = false;
            let send = write_request(
                &mut writer,
                &frame,
                &cancel,
                &changed,
                Duration::from_millis(150),
                || dispatched = true,
            );
            let observe = async {
                let mut prefix = [0_u8; 8];
                reader.read_exact(&mut prefix).await.unwrap();
                assert_eq!(&prefix, b"xxxxxxxx");
                match signal {
                    "torrent_paused" => cancel.cancel(),
                    "torrent_budget_changed" => changed.cancel(),
                    _ => (),
                }
            };
            let (result, ()) = tokio::time::timeout(Duration::from_secs(2), async {
                tokio::join!(send, observe)
            })
            .await
            .expect("an unresponsive reader must not hold the worker");
            assert_eq!(result.unwrap_err().code, err(signal).code);
            assert!(!dispatched);
            drop(writer);
            let mut tail = Vec::new();
            reader.read_to_end(&mut tail).await.unwrap();
            assert!(
                !tail.contains(&b'\n'),
                "partial command must remain unexecutable"
            );
        }
    }
}
