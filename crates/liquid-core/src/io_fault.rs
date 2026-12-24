//! Deterministic I/O faults for engine unit tests only. This module is compiled
//! through a cfg(test) declaration and has no environment or global switches.
//! Successful operations always reach the real File; errors are instrumental,
//! not evidence that the operating system lost data or ran out of space.
use std::{
    fs::File,
    io::{self, Write},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, SyncSender, sync_channel},
    },
    time::Duration,
};
use tokio::sync::Notify;

enum Operation {
    PartialWrite,
    Sync,
    BlockWrite(Mutex<Receiver<()>>),
    ReplayCommit(Mutex<Receiver<()>>),
}

pub(super) struct IoFault {
    offset: u64,
    operation: Operation,
    triggered: AtomicBool,
    reached: Notify,
}

impl IoFault {
    pub(super) fn partial_write(offset: u64) -> Arc<Self> {
        Self::new(offset, Operation::PartialWrite)
    }

    pub(super) fn sync(offset: u64) -> Arc<Self> {
        Self::new(offset, Operation::Sync)
    }

    pub(super) fn blocked_write(offset: u64) -> (Arc<Self>, SyncSender<()>) {
        let (release, receiver) = sync_channel(1);
        (
            Self::new(offset, Operation::BlockWrite(Mutex::new(receiver))),
            release,
        )
    }

    pub(super) fn replay_after(coverage: u64) -> (Arc<Self>, SyncSender<()>) {
        let (release, receiver) = sync_channel(1);
        (
            Self::new(coverage, Operation::ReplayCommit(Mutex::new(receiver))),
            release,
        )
    }

    /// Called only after the real actor/SQLite checkpoint ACK. This barrier
    /// controls a test's interleaving; it never fabricates a successful commit.
    pub(super) fn after_replay_commit(&self, coverage: u64) -> io::Result<()> {
        if let Operation::ReplayCommit(receiver) = &self.operation
            && coverage >= self.offset
            && !self.triggered.swap(true, Ordering::SeqCst)
        {
            self.reached.notify_one();
            receiver
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10))
                .map_err(|_| io::Error::other("fixture replay barrier not released"))?;
        }
        Ok(())
    }

    fn new(offset: u64, operation: Operation) -> Arc<Self> {
        Arc::new(Self {
            offset,
            operation,
            triggered: AtomicBool::new(false),
            reached: Notify::new(),
        })
    }

    pub(super) async fn reached(&self) {
        // notify_one retains a permit if the disk thread reaches us first.
        self.reached.notified().await;
    }

    pub(super) fn write_all(&self, file: &mut File, offset: u64, bytes: &[u8]) -> io::Result<()> {
        self.write_with(offset, bytes, |_, bytes| file.write_all(bytes))
    }

    /// Execute the same real I/O primitive used by the caller. The positioned
    /// writer supplies write_at/seek_write; the sequential writer uses File's
    /// cursor. A prefix is actually written before a fault or blocking barrier.
    pub(super) fn write_with(
        &self,
        offset: u64,
        bytes: &[u8],
        mut write: impl FnMut(u64, &[u8]) -> io::Result<()>,
    ) -> io::Result<()> {
        let end = offset
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| io::Error::other("fixture offset overflow"))?;
        if matches!(self.operation, Operation::Sync | Operation::ReplayCommit(_))
            || end <= self.offset
            || self.triggered.swap(true, Ordering::SeqCst)
        {
            return write(offset, bytes);
        }
        let count = self.offset.saturating_sub(offset) as usize;
        // This is an actual partial write, not a fabricated successful count.
        // The remaining slice stays pending until release or an injected error.
        write(offset, &bytes[..count])?;
        self.reached.notify_one();
        match &self.operation {
            Operation::PartialWrite => Err(io::Error::new(
                io::ErrorKind::StorageFull,
                "instrumented write failure after a real short write",
            )),
            Operation::BlockWrite(receiver) => {
                // A failed test drops its sender, unblocking this thread. The
                // explicit timeout also bounds a test that forgets to release.
                receiver
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(10))
                    .map_err(|_| io::Error::other("fixture write barrier not released"))?;
                write(offset + count as u64, &bytes[count..])
            }
            Operation::Sync | Operation::ReplayCommit(_) => unreachable!(),
        }
    }

    pub(super) fn sync_all(&self, file: &File, received: u64) -> io::Result<()> {
        if matches!(self.operation, Operation::Sync) && received >= self.offset {
            if !self.triggered.swap(true, Ordering::SeqCst) {
                self.reached.notify_one();
            }
            // Persistent failure before the real synchronization call. Even a
            // cleanup attempt cannot turn this into an acknowledged checkpoint.
            return Err(io::Error::other("instrumented sync failure before success"));
        }
        file.sync_all()
    }
}
