//! Drain at most one bounded text offer from a short-lived system helper.
use super::MAX_LINK_BYTES;
use std::{
    io::{self, Read},
    os::fd::AsRawFd,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
struct Reap(Child);
impl Drop for Reap {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
pub(super) fn text(cmd: &mut Command, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
    let mut child = Reap(
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let mut stdout = child.0.stdout.take().expect("piped clipboard helper");
    let deadline = Instant::now() + timeout;
    let mut bytes = Vec::with_capacity(MAX_LINK_BYTES + 1);
    let mut buffer = [0; 1024];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let mut fd = libc::pollfd {
            fd: stdout.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // One initialized pollfd, valid for the whole call. Only this reader
        // consumes the pipe; a ready pipe returns data or EOF without waiting
        // for the requested buffer to fill.
        let ready = unsafe {
            libc::poll(
                &mut fd,
                1,
                remaining.as_millis().min(i32::MAX as u128) as i32,
            )
        };
        if ready < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(e);
        }
        if ready == 0 {
            continue;
        }
        let max = buffer.len().min(MAX_LINK_BYTES + 1 - bytes.len());
        match stdout.read(&mut buffer[..max]) {
            Ok(0) => break,
            Ok(count) => bytes.extend_from_slice(&buffer[..count]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
        if bytes.len() > MAX_LINK_BYTES {
            return Ok(None);
        }
    }
    loop {
        if let Some(status) = child.0.try_wait()? {
            return if status.success() {
                Ok(Some(bytes))
            } else {
                Err(io::Error::other("clipboard reader failed"))
            };
        }
        if Instant::now() >= deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_child_eof_status_timeout_and_oversize() {
        let read = |script: &str| {
            text(
                Command::new("sh").args(["-c", script]),
                Duration::from_secs(1),
            )
        };
        assert_eq!(
            read("printf https://fixture.invalid").unwrap().as_deref(),
            Some(&b"https://fixture.invalid"[..])
        );
        assert_eq!(read("head -c 8192 /dev/zero").unwrap().unwrap().len(), 8192);
        assert!(read("head -c 8193 /dev/zero").unwrap().is_none());
        assert!(read("printf ignored; exit 2").is_err());
        let start = Instant::now();
        let e = text(Command::new("sleep").arg("8"), Duration::from_millis(100)).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(4));
    }
}
