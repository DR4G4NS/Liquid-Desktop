//! POSIX data pipe used by the Wayland drag receiver and its local source.
use crate::linux::drop_input::MAX_BYTES;
use smol::{Async, Timer, future, io::AsyncReadExt};
use std::{fs::File, io::PipeReader, os::fd::OwnedFd, time::Instant};
pub(super) type ReadResult = Result<Vec<u8>, ()>;
pub(super) async fn write(fd: OwnedFd, bytes: &[u8], deadline: Instant) -> Result<(), ()> {
    use smol::io::AsyncWriteExt;
    if bytes.len() > MAX_BYTES {
        return Err(());
    }
    let mut writer = Async::new(File::from(fd)).map_err(|_| ())?;
    future::or(
        async {
            Timer::at(deadline).await;
            Err(())
        },
        async {
            let mut remaining = bytes;
            while !remaining.is_empty() {
                if Instant::now() >= deadline {
                    return Err(());
                }
                let n = writer
                    .write(&remaining[..remaining.len().min(8192)])
                    .await
                    .map_err(|_| ())?;
                if n == 0 {
                    return Err(());
                }
                remaining = &remaining[n..];
                future::yield_now().await;
            }
            (Instant::now() < deadline).then_some(()).ok_or(())
        },
    )
    .await
}

pub(super) async fn read(fd: Option<PipeReader>, deadline: Instant) -> ReadResult {
    let fd = OwnedFd::from(fd.ok_or(())?);
    // Async::new sets the read end O_NONBLOCK; the producer retains normal
    // blocking-write semantics even when this is an offer from another process.
    let mut reader = Async::new(File::from(fd)).map_err(|_| ())?;
    let consume = async {
        let mut bytes = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            if Instant::now() >= deadline {
                return Err(());
            }
            // At capacity one more byte distinguishes overflow from EOF.
            let limit = chunk.len().min(MAX_BYTES + 1 - bytes.len());
            let n = reader.read(&mut chunk[..limit]).await.map_err(|_| ())?;
            if Instant::now() >= deadline || bytes.len() + n > MAX_BYTES {
                return Err(());
            }
            if n == 0 {
                return Ok(bytes);
            }
            bytes.extend_from_slice(&chunk[..n]);
            // An always-ready one-byte-at-a-time peer must not monopolize the
            // GUI callback for the entire time budget.
            future::yield_now().await;
        }
    };
    future::or(
        async {
            Timer::at(deadline).await;
            Err(())
        },
        consume,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Write, pipe},
        time::Duration,
    };
    #[test]
    fn own_source_and_destination_make_progress_on_the_same_thread() {
        let payload = vec![b'q'; MAX_BYTES];
        let (input, output) = pipe().unwrap();
        let deadline = Instant::now() + Duration::from_secs(4);
        let (sent, received) = smol::block_on(future::zip(
            write(output.into(), &payload, deadline),
            read(Some(input), deadline),
        ));
        assert!(sent.is_ok());
        assert_eq!(received.unwrap(), payload);
    }
    #[test]
    fn full_pipe_times_out_without_a_consumer() {
        let (_input, output) = pipe().unwrap();
        let nonblocking = Async::new(File::from(OwnedFd::from(output))).unwrap();
        let mut fill = nonblocking.get_ref();
        loop {
            match fill.write(&[0; 4096]) {
                Ok(n) => assert!(n > 0),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) => panic!("failed to fill test pipe: {e}"),
            }
        }
        let fd = nonblocking.into_inner().unwrap().into();
        let deadline = Instant::now() + Duration::from_millis(40);
        assert!(smol::block_on(write(fd, &[1; 4096], deadline)).is_err());
        assert!(Instant::now() >= deadline);
    }
    #[test]
    fn fragmented_complete_and_one_over_limit() {
        for size in [MAX_BYTES, MAX_BYTES + 1] {
            let (input, mut output) = pipe().unwrap();
            let writer = std::thread::spawn(move || {
                for bytes in vec![b'x'; size].chunks(997) {
                    output.write_all(bytes).unwrap();
                }
            });
            let data = smol::block_on(read(Some(input), Instant::now() + Duration::from_secs(4)));
            writer.join().unwrap();
            assert_eq!(
                data.map(|b| b.len()),
                if size == MAX_BYTES { Ok(size) } else { Err(()) }
            );
        }
    }
    #[test]
    fn continuously_readable_or_open_prefix_does_not_reset_deadline() {
        let (input, mut output) = pipe().unwrap();
        let writer = std::thread::spawn(move || {
            loop {
                if output.write_all(b"x").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(4));
            }
        });
        let result = smol::block_on(read(
            Some(input),
            Instant::now() + Duration::from_millis(40),
        ));
        writer.join().unwrap();
        assert!(result.is_err());
    }
    #[test]
    fn abandoning_the_future_closes_its_pipe() {
        let (input, mut output) = pipe().unwrap();
        let mut pending = Box::pin(read(Some(input), Instant::now() + Duration::from_secs(4)));
        assert!(smol::block_on(future::poll_once(&mut pending)).is_none());
        drop(pending);
        assert!(output.write_all(b"later").is_err());
    }
}
