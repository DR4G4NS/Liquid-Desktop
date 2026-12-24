//! Single-use observation point for the Linux storage lab. The default build
//! does not include this module. The harness kills the held process or sends
//! a matching release. A timeout or protocol failure invalidates the run.
use crate::checkpoint::CheckpointSink;
use liquid_protocol::Problem;
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Read, Write},
    os::{
        fd::{FromRawFd, RawFd},
        unix::net::UnixStream,
    },
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
use uuid::Uuid;

const MAX_FRAME: usize = 1024;
const WINDOW: Duration = Duration::from_secs(30);
static BARRIER: OnceLock<Barrier> = OnceLock::new();

struct Barrier {
    point: String,
    bytes: u64,
    stream: Mutex<Option<UnixStream>>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct Message<'a> {
    scope: &'a str,
    point: &'a str,
    job_id: Uuid,
    generation: u64,
    received_bytes: u64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_drain"
    )]
    drained: Option<Drained>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(deny_unknown_fields)]
struct Drained {
    durable_bytes: u64,
    cancelled: bool,
}

fn present_drain<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Drained>, D::Error> {
    Drained::deserialize(deserializer).map(Some)
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid STORE-02 fixture barrier",
    )
}

fn socket_option(fd: RawFd, option: libc::c_int) -> io::Result<libc::c_int> {
    let mut value: libc::c_int = 0;
    let mut length = size_of_val(&value) as libc::socklen_t;
    // SAFETY: the kernel checks fd; value and length are writable for the
    // declared sizes and live through the synchronous call.
    let result = unsafe {
        libc::getsockopt(
            fd,
            libc::SOL_SOCKET,
            option,
            (&raw mut value).cast(),
            &raw mut length,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    if length as usize != size_of_val(&value) {
        return Err(invalid());
    }
    Ok(value)
}

/// Install the lab channel once, before the daemon opens its own files.
///
/// # Safety
/// A valid inherited descriptor selected by the caller must have no other
/// owner in this process. On success this function transfers ownership to Rust.
pub unsafe fn install(fd: RawFd, point: &str, bytes: u64) -> io::Result<()> {
    if fd < 3
        || !matches!(
            point,
            "before-sync"
                | "after-sync-before-commit"
                | "link-created-before-directory-sync"
                | "directory-synced-before-completion"
                | "transfer-drained-before-finished"
        )
        || bytes == 0
        || !bytes.is_multiple_of(crate::engine::CHECKPOINT_BYTES)
        || socket_option(fd, libc::SO_DOMAIN)? != libc::AF_UNIX
        || socket_option(fd, libc::SO_TYPE)? != libc::SOCK_STREAM
    {
        return Err(invalid());
    }
    // SAFETY: these fcntl commands take only scalar arguments; invalid fds
    // return EBADF. Reject fds created with CLOEXEC and nonblocking channels.
    let (flags, file_flags) = unsafe {
        (
            libc::fcntl(fd, libc::F_GETFD),
            libc::fcntl(fd, libc::F_GETFL),
        )
    };
    if flags != 0 || file_flags < 0 || file_flags & libc::O_NONBLOCK != 0 {
        return Err(invalid());
    }
    if unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: valid socket above, transferred exclusively by the caller.
    let stream = unsafe { UnixStream::from_raw_fd(fd) };
    stream.peer_addr()?;
    BARRIER
        .set(Barrier {
            point: point.to_owned(),
            bytes,
            stream: Mutex::new(Some(stream)),
        })
        .map_err(|_| invalid())
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "STORE-02 deadline"))
}

fn exchange(mut stream: UnixStream, observed: Message<'_>, deadline: Instant) -> io::Result<()> {
    let release_scope = match observed.scope {
        "liquid-store02-writer-barrier-v1" => "liquid-store02-writer-release-v1",
        "liquid-store02-publication-barrier-v1" => "liquid-store02-publication-release-v1",
        "liquid-store02-drained-barrier-v1" => "liquid-store02-drained-release-v1",
        _ => return Err(invalid()),
    };
    let mut frame = serde_json::to_vec(&observed)?;
    frame.push(b'\n');
    if frame.len() > MAX_FRAME {
        return Err(invalid());
    }
    let mut rest = frame.as_slice();
    while !rest.is_empty() {
        stream.set_write_timeout(Some(remaining(deadline)?))?;
        match stream.write(rest) {
            Ok(0) => return Err(invalid()),
            Ok(count) => rest = &rest[count..],
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        }
    }
    let mut reply = [0; MAX_FRAME];
    let mut count = 0;
    while count < MAX_FRAME {
        stream.set_read_timeout(Some(remaining(deadline)?))?;
        let read = match stream.read(&mut reply[count..]) {
            Ok(0) => return Err(invalid()),
            Ok(read) => read,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        };
        count += read;
        if let Some(end) = reply[..count].iter().position(|&b| b == b'\n') {
            if end + 1 != count {
                return Err(invalid());
            }
            let actual: Message<'_> = serde_json::from_slice(&reply[..end])?;
            let expected = Message {
                scope: release_scope,
                ..observed
            };
            if actual != expected {
                return Err(invalid());
            }
            remaining(deadline)?;
            return Ok(());
        }
    }
    Err(invalid())
}

pub(crate) fn reach(point: &str, sink: &CheckpointSink, bytes: u64) -> Result<(), Problem> {
    arrive(
        "liquid-store02-writer-barrier-v1",
        point,
        sink.id,
        sink.generation,
        bytes,
        None,
    )
}

pub(crate) fn publication(point: &str, job: &liquid_protocol::Job) -> Result<(), Problem> {
    arrive(
        "liquid-store02-publication-barrier-v1",
        point,
        job.id,
        job.generation,
        job.received,
        None,
    )
}

/// The caller invokes this after Engine::transfer returns, so the writer
/// has closed its file and its checkpoint has been committed by the actor.
pub(crate) async fn drained(
    result: Result<crate::engine::TransferOutcome, Problem>,
    fresh: bool,
    job_id: Uuid,
    generation: u64,
) -> Result<crate::engine::TransferOutcome, Problem> {
    const POINT: &str = "transfer-drained-before-finished";
    let outcome = result?;
    if let Some(barrier) = BARRIER.get()
        && barrier.point == POINT
        && barrier.bytes == outcome.received
        && fresh
        && outcome.cancelled
        && let Some(cp) = &outcome.checkpoint
        && !cp.segmented
        && cp.recovery_generation.is_none()
        && cp.ledger_generation.is_none()
        && cp.durable_bytes == outcome.received
    {
        let bytes = outcome.received;
        let facts = Drained {
            durable_bytes: cp.durable_bytes,
            cancelled: outcome.cancelled,
        };
        tokio::task::spawn_blocking(move || {
            arrive(
                "liquid-store02-drained-barrier-v1",
                POINT,
                job_id,
                generation,
                bytes,
                Some(facts),
            )
        })
        .await
        .map_err(|_| fixture_failure())??;
    }
    Ok(outcome)
}

fn fixture_failure() -> Problem {
    Problem::new(
        "store02_fixture_barrier",
        "Falló la barrera del laboratorio",
        "Descarta esta captura y comprueba el canal de laboratorio antes de repetir",
    )
}

fn arrive(
    scope: &str,
    point: &str,
    job_id: Uuid,
    generation: u64,
    bytes: u64,
    drained: Option<Drained>,
) -> Result<(), Problem> {
    let Some(barrier) = BARRIER.get() else {
        return Ok(());
    };
    if point != barrier.point || bytes != barrier.bytes {
        return Ok(());
    }
    let stream = barrier.stream.lock().map_err(|_| fixture_failure())?.take();
    if let Some(stream) = stream {
        exchange(
            stream,
            Message {
                scope,
                point,
                job_id,
                generation,
                received_bytes: bytes,
                drained,
            },
            Instant::now() + WINDOW,
        )
        .map_err(|_| fixture_failure())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};

    fn exchange_with_peer(
        reply: impl FnOnce(Vec<u8>) -> Vec<u8> + Send + 'static,
    ) -> io::Result<()> {
        let (client, mut lab) = UnixStream::pair()?;
        let peer = std::thread::spawn(move || {
            let mut received = Vec::new();
            BufReader::new(&lab)
                .read_until(b'\n', &mut received)
                .unwrap();
            let output = reply(received);
            if !output.is_empty() {
                lab.write_all(&output).unwrap();
            }
        });
        let result = exchange(
            client,
            Message {
                scope: "liquid-store02-writer-barrier-v1",
                point: "before-sync",
                job_id: Uuid::new_v4(),
                generation: 1,
                received_bytes: 8388608,
                drained: None,
            },
            Instant::now() + Duration::from_secs(2),
        );
        peer.join().unwrap();
        result
    }

    #[test]
    fn only_matching_release_continues_the_writer() {
        let release = |bytes: Vec<u8>| {
            String::from_utf8(bytes)
                .unwrap()
                .replace("writer-barrier", "writer-release")
                .into_bytes()
        };
        exchange_with_peer(release).unwrap();
        assert!(exchange_with_peer(|b| b).is_err());
        assert!(
            exchange_with_peer(move |b| String::from_utf8(release(b))
                .unwrap()
                .replace("8388608", "4194304")
                .into_bytes())
            .is_err()
        );
        assert!(exchange_with_peer(|_| Vec::new()).is_err());
        assert!(exchange_with_peer(|_| vec![b'a'; MAX_FRAME]).is_err());
    }

    #[test]
    fn silent_peer_is_bounded_by_one_deadline() {
        let (client, _peer) = UnixStream::pair().unwrap();
        let start = Instant::now();
        let result = exchange(
            client,
            Message {
                scope: "liquid-store02-writer-barrier-v1",
                point: "before-sync",
                job_id: Uuid::new_v4(),
                generation: 1,
                received_bytes: 8388608,
                drained: None,
            },
            start + Duration::from_millis(80),
        );
        assert!(result.is_err());
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
