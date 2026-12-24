//! Chromium and Firefox supply synchronous Windows pipe handles. Use a single
//! I/O worker per direction so an unresponsive peer cannot stall the host.
use std::{
    fs::File,
    io::{self, Read, Write},
    os::windows::io::{AsHandle, AsRawHandle},
    sync::mpsc::{self, Receiver, SyncSender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Storage::FileSystem::{FILE_TYPE_PIPE, GetFileType},
    System::IO::CancelSynchronousIo,
};

pub const MAX_FRAME: usize = 65536;
struct Worker<C, T> {
    send: SyncSender<C>,
    recv: Receiver<io::Result<T>>,
    thread: JoinHandle<()>,
}
impl<C: Send + 'static, T: Send + 'static> Worker<C, T> {
    fn new(
        name: &str,
        mut operation: impl FnMut(C) -> io::Result<T> + Send + 'static,
    ) -> io::Result<Self> {
        let (send, commands) = mpsc::sync_channel(1);
        let (replies, recv) = mpsc::sync_channel(1);
        let thread = thread::Builder::new().name(name.into()).spawn(move || {
            while let Ok(command) = commands.recv() {
                let result = operation(command);
                let done = result.is_err();
                if replies.send(result).is_err() || done {
                    break;
                }
            }
        })?;
        Ok(Self { send, recv, thread })
    }
    fn call(&self, command: C, deadline: Instant) -> io::Result<T> {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .filter(|v| !v.is_zero())
            .ok_or(io::ErrorKind::TimedOut)?;
        // One outstanding call per host direction. Failure is terminal in run().
        self.send
            .try_send(command)
            .map_err(|_| io::ErrorKind::BrokenPipe)?;
        match self.recv.recv_timeout(remaining) {
            Ok(result) => result,
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(io::ErrorKind::BrokenPipe.into()),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Cancel any synchronous ReadFile/WriteFile currently on this
                // thread. A race with completion is harmless: run() exits on
                // the timeout without dispatching a further command or frame.
                unsafe {
                    CancelSynchronousIo(self.thread.as_raw_handle());
                }
                Err(io::ErrorKind::TimedOut.into())
            }
        }
    }
}
pub struct Pipes {
    reader: Worker<(usize, bool), Vec<u8>>,
    writer: Worker<Vec<u8>, ()>,
}
fn pipe(handle: impl AsHandle) -> io::Result<File> {
    let owned = handle.as_handle().try_clone_to_owned()?;
    if unsafe { GetFileType(owned.as_raw_handle()) } != FILE_TYPE_PIPE {
        return Err(io::Error::other("expected_pipe"));
    }
    Ok(File::from(owned))
}
impl Pipes {
    pub fn stdio() -> io::Result<Self> {
        Self::open(io::stdin(), io::stdout())
    }
    pub(super) fn open(input: impl AsHandle, output: impl AsHandle) -> io::Result<Self> {
        let mut input = pipe(input)?;
        let mut output = pipe(output)?;
        let reader = Worker::new("native-read", move |(length, allow_eof)| {
            let mut data = vec![0; length];
            match input.read_exact(&mut data) {
                Ok(()) => Ok(data),
                Err(e)
                    if allow_eof
                        && matches!(
                            e.kind(),
                            io::ErrorKind::UnexpectedEof | io::ErrorKind::BrokenPipe
                        ) =>
                {
                    Ok(Vec::new())
                }
                Err(e) => Err(e),
            }
        })?;
        let writer = Worker::new("native-write", move |data: Vec<u8>| output.write_all(&data))?;
        Ok(Self { reader, writer })
    }
    pub fn next(&mut self) -> io::Result<Option<Vec<u8>>> {
        let first = self
            .reader
            .call((1, true), Instant::now() + Duration::from_secs(60))?;
        let Some(byte) = first.first() else {
            return Ok(None);
        };
        let deadline = Instant::now() + Duration::from_secs(15);
        let rest = self.reader.call((3, false), deadline)?;
        let size = u32::from_ne_bytes([*byte, rest[0], rest[1], rest[2]]) as usize;
        if !(1..=MAX_FRAME).contains(&size) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(Some(self.reader.call((size, false), deadline)?))
    }
    pub fn send(&mut self, reply: &[u8]) -> io::Result<()> {
        if !(1..=MAX_FRAME).contains(&reply.len()) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut frame = Vec::with_capacity(4 + reply.len());
        frame.extend_from_slice(&(reply.len() as u32).to_ne_bytes());
        frame.extend_from_slice(reply);
        self.writer
            .call(frame, Instant::now() + Duration::from_secs(5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_pipes_frame_unicode_data_and_report_clean_eof() {
        let (input, mut browser) = io::pipe().unwrap();
        let (mut response, output) = io::pipe().unwrap();
        let mut pipes = Pipes::open(input, output).unwrap();
        let payload = r#"{"text":"Recepción 東京"}"#.as_bytes();
        let header = (payload.len() as u32).to_ne_bytes();
        browser.write_all(&header[..1]).unwrap();
        browser.write_all(&header[1..]).unwrap();
        browser.write_all(payload).unwrap();
        drop(browser);
        assert_eq!(pipes.next().unwrap().as_deref(), Some(payload));
        assert!(pipes.next().unwrap().is_none());
        pipes.send(payload).unwrap();
        drop(pipes);
        let mut frame = vec![0; header.len() + payload.len()];
        response.read_exact(&mut frame).unwrap();
        assert_eq!(&frame[..4], &header);
        assert_eq!(&frame[4..], payload);
    }

    #[test]
    fn native_pipes_reject_truncated_and_oversized_frames_and_non_pipe_handles() {
        for bytes in [
            vec![1],
            1u32.to_ne_bytes().to_vec(),
            0u32.to_ne_bytes().to_vec(),
            (MAX_FRAME as u32 + 1).to_ne_bytes().to_vec(),
        ] {
            let (input, mut browser) = io::pipe().unwrap();
            let (_response, output) = io::pipe().unwrap();
            let mut pipes = Pipes::open(input, output).unwrap();
            browser.write_all(&bytes).unwrap();
            drop(browser);
            assert!(pipes.next().is_err());
        }
        let (input, _browser) = io::pipe().unwrap();
        let file = File::open(std::env::current_exe().unwrap()).unwrap();
        assert!(Pipes::open(input, file).is_err());
    }
}
