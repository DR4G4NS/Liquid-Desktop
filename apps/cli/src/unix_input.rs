//! A single reader owns raw tty input after Ratatui initializes the terminal.
//! Only a fixed-size chunk can wait in front of the shared VT stream parser.
use super::vt_input::BoundedParser;
use crossterm::event::Event;
use std::{
    io::{self, Stdin},
    os::fd::AsRawFd,
    time::{Duration, Instant},
};

pub(super) struct UnixInput {
    stdin: Stdin,
    parser: BoundedParser,
    chunk: [u8; 1024],
    cursor: usize,
    count: usize,
    size: (u16, u16),
    restored: bool,
}

impl UnixInput {
    pub(super) fn new() -> io::Result<Self> {
        Ok(Self {
            stdin: io::stdin(),
            parser: BoundedParser::default(),
            chunk: [0; 1024],
            cursor: 0,
            count: 0,
            size: crossterm::terminal::size()?,
            restored: false,
        })
    }

    pub(super) fn read(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        let deadline = Instant::now() + timeout;
        let size = crossterm::terminal::size()?;
        if self.size != size {
            self.size = size;
            return Ok(Some(Event::Resize(size.0, size.1)));
        }
        loop {
            let now = Instant::now();
            self.parser.check_timeout(now)?;
            while self.cursor < self.count {
                let byte = self.chunk[self.cursor];
                self.cursor += 1;
                if let Some(event) = self.parser.feed(byte)? {
                    return Ok(Some(event));
                }
            }
            if now >= deadline {
                return self.parser.flush();
            }

            let wake = self
                .parser
                .escape_deadline
                .map_or(deadline, |at| at.min(deadline));
            let wait_ms = wake
                .saturating_duration_since(Instant::now())
                .as_nanos()
                .div_ceil(1_000_000)
                .min(i32::MAX as u128) as i32;
            let mut pollfd = libc::pollfd {
                fd: self.stdin.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: exactly one initialized entry, borrowing the process stdin fd.
            let ready = unsafe { libc::poll(&mut pollfd, 1, wait_ms) };
            if ready == 0 {
                return self.parser.flush();
            }
            if ready < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }
            if pollfd.revents & libc::POLLIN == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "Terminal disconnected",
                ));
            }
            // SAFETY: raw stdin is ready and has no other reader in this process.
            // The kernel can initialize at most the length of the provided array.
            let count =
                unsafe { libc::read(pollfd.fd, self.chunk.as_mut_ptr().cast(), self.chunk.len()) };
            if count < 0 {
                let error = io::Error::last_os_error();
                if matches!(
                    error.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
                ) {
                    continue;
                }
                return Err(error);
            }
            if count == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "Terminal disconnected",
                ));
            }
            self.cursor = 0;
            self.count = count as usize;
        }
    }

    pub(super) fn restore(&mut self) -> io::Result<()> {
        if !self.restored {
            self.restored = true;
            // SAFETY: discard only unread input for this tty before the outer
            // guard restores cooked mode, including on timeout or render error.
            if unsafe { libc::tcflush(self.stdin.as_raw_fd(), libc::TCIFLUSH) } != 0 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

impl Drop for UnixInput {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}
