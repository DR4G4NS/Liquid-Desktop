//! Browser stdio framing. Both endpoints must be pipes; deadlines apply to the
//! complete operation and are never extended by a byte or an interrupted poll.
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::FileTypeExt;
use std::time::{Duration, Instant};

pub const MAX_FRAME: usize = 65536;

pub struct Pipes {
    input: File,
    output: File,
}

fn duplicate_pipe(fd: i32) -> io::Result<File> {
    // The process owns stdin/stdout. fcntl returns a new CLOEXEC descriptor.
    let dup = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 3) };
    if dup < 0 {
        return Err(io::Error::last_os_error());
    }
    // Take ownership exactly once after successful duplication.
    let file = unsafe { File::from_raw_fd(dup) };
    if !file.metadata()?.file_type().is_fifo() {
        return Err(io::Error::other("expected_pipe"));
    }
    // The descriptor remains open throughout both fcntl calls.
    let flags = unsafe { libc::fcntl(dup, libc::F_GETFL) };
    if flags == -1 || unsafe { libc::fcntl(dup, libc::F_SETFL, flags | libc::O_NONBLOCK) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(file)
}
fn wait(file: &File, events: i16, until: Instant) -> io::Result<()> {
    loop {
        let remaining = until
            .checked_duration_since(Instant::now())
            .filter(|x| !x.is_zero())
            .ok_or(io::ErrorKind::TimedOut)?;
        let mut event = libc::pollfd {
            fd: file.as_raw_fd(),
            events,
            revents: 0,
        };
        let millis = remaining
            .as_millis()
            .saturating_add(1)
            .min(i32::MAX as u128) as i32;
        // poll writes only this single, live pollfd.
        let ready = unsafe { libc::poll(&mut event, 1, millis) };
        if ready > 0 {
            return Ok(());
        } // read/write also reports HUP/ERR.
        if ready < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Err(io::Error::last_os_error());
        }
    }
}
fn read_some(file: &mut File, buffer: &mut [u8], until: Instant) -> io::Result<usize> {
    loop {
        wait(file, libc::POLLIN, until)?;
        match file.read(buffer) {
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
                ) =>
            {
                continue;
            }
            other => return other,
        }
    }
}
fn fill(file: &mut File, mut bytes: &mut [u8], until: Instant) -> io::Result<()> {
    while !bytes.is_empty() {
        let n = read_some(file, bytes, until)?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        bytes = &mut bytes[n..];
    }
    Ok(())
}
impl Pipes {
    pub fn stdio() -> io::Result<Self> {
        Self::open(io::stdin(), io::stdout())
    }
    pub(super) fn open(input: impl AsRawFd, output: impl AsRawFd) -> io::Result<Self> {
        Ok(Self {
            input: duplicate_pipe(input.as_raw_fd())?,
            output: duplicate_pipe(output.as_raw_fd())?,
        })
    }
    pub fn next(&mut self) -> io::Result<Option<Vec<u8>>> {
        let mut header = [0; 4];
        if read_some(
            &mut self.input,
            &mut header[..1],
            Instant::now() + Duration::from_secs(60),
        )? == 0
        {
            return Ok(None);
        }
        let until = Instant::now() + Duration::from_secs(15);
        fill(&mut self.input, &mut header[1..], until)?;
        let n = u32::from_ne_bytes(header) as usize;
        if !(1..=MAX_FRAME).contains(&n) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut bytes = vec![0; n];
        fill(&mut self.input, &mut bytes, until)?;
        Ok(Some(bytes))
    }
    pub fn send(&mut self, reply: &[u8]) -> io::Result<()> {
        if reply.is_empty() || reply.len() > MAX_FRAME {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let until = Instant::now() + Duration::from_secs(5);
        for mut bytes in [&(reply.len() as u32).to_ne_bytes()[..], reply] {
            while !bytes.is_empty() {
                if Instant::now() >= until {
                    return Err(io::ErrorKind::TimedOut.into());
                }
                // Linux POLLOUT can demand a whole PIPE_BUF even when a
                // shorter nonblocking write fits in the current pipe page.
                match self.output.write(bytes) {
                    Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                    Ok(n) => bytes = &bytes[n..],
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        wait(&self.output, libc::POLLOUT, until)?;
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(())
    }
}
