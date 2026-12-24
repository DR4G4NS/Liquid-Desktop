//! Refresh only the open transfer detail. A receipt can never repeat a write.
//! The client owns at most one read in flight, even across navigation.
use crate::{
    Command, Reply, Uuid,
    file_transfers::{FileState, FileTransferReply, FileTransferRequest},
    tool_worker::ToolWorker,
    torrents::{TorrentReply, TorrentRequest, TorrentState},
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    File(Uuid),
    Torrent(Uuid),
}

impl Target {
    fn identify(reply: &Reply) -> Option<(Self, bool)> {
        match reply {
            Reply::FileTransfer(FileTransferReply::Job(job)) => Some((
                Self::File(job.id),
                matches!(job.state, FileState::Queued | FileState::Running)
                    || (job.state == FileState::Ready && job.error.is_none()),
            )),
            Reply::Torrent(TorrentReply::Job(job)) => Some((
                Self::Torrent(job.summary.id),
                matches!(
                    job.summary.state,
                    TorrentState::Resolving
                        | TorrentState::Downloading
                        | TorrentState::Checking
                        | TorrentState::Seeding
                ),
            )),
            _ => None,
        }
    }

    fn read(self) -> Command {
        match self {
            Self::File(id) => Command::FileTransfer(FileTransferRequest::Status { id }),
            Self::Torrent(id) => Command::Torrent(TorrentRequest::Inspect { id }),
        }
    }
}

/// Each instance is bound to a single client profile. Invalidate a pending
/// read even if the user leaves and opens the exact same job again.
#[derive(Default)]
pub struct ReceiptWatch {
    target: Option<Target>,
    next: Option<Instant>,
    worker: Option<ToolWorker>,
    accept_read: bool,
    publication_reads: u8,
}

impl ReceiptWatch {
    pub fn stop(&mut self) {
        self.target = None;
        self.next = None;
        self.accept_read = false;
        self.publication_reads = 0;
    }

    pub fn observe(&mut self, reply: &Reply) {
        self.schedule(reply, 0);
    }

    fn schedule(&mut self, reply: &Reply, previous_reads: u8) {
        self.stop();
        // Ready is durable *before* file publication. A cancelled worker
        // can also leave it here, so bound polling of this ambiguous state.
        if matches!(reply,Reply::FileTransfer(FileTransferReply::Job(job)) if job.state==FileState::Ready)
        {
            if previous_reads >= 30 {
                return;
            }
            self.publication_reads = previous_reads + 1;
        }
        if let Some((target, true)) = Target::identify(reply) {
            self.target = Some(target);
            self.next = Some(Instant::now() + Duration::from_secs(1));
        }
    }

    /// Run from the client's normal tick while the receipt is visible.
    /// On failure keep the last confirmed receipt and offer manual refresh.
    pub fn poll(&mut self, profile: &str) -> Option<Reply> {
        if let Some(worker) = &mut self.worker {
            let reply = worker.take_result()?;
            self.worker = None;
            return self.accept(reply.ok());
        }
        let target = self.target?;
        if Instant::now() >= self.next? {
            let mut worker = ToolWorker::new(profile.to_owned());
            if worker.submit(target.read()).is_ok() {
                self.worker = Some(worker);
                self.accept_read = true;
            } else {
                self.stop();
            }
        }
        None
    }

    fn accept(&mut self, reply: Option<Reply>) -> Option<Reply> {
        if !self.accept_read {
            return None;
        }
        let expected = self.target?;
        let reads = self.publication_reads;
        self.stop();
        let reply = reply?;
        if Target::identify(&reply)?.0 != expected {
            return None;
        }
        self.schedule(&reply, reads);
        Some(reply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_transfers::FileJob;

    fn response(id: Uuid, state: FileState) -> Reply {
        Reply::FileTransfer(FileTransferReply::Job(Box::new(FileJob {
            id,
            state,
            protocol: "ftp".into(),
            source: None,
            placement: Default::default(),
            durable_bytes: 0,
            max_bytes: 4096,
            output: "fixture".into(),
            sha256: None,
            reference_verified: false,
            resume_with_reference: false,
            error: None,
        })))
    }

    #[test]
    fn refreshes_only_active_transfers_and_stops_on_the_last_acknowledgement() {
        let id = Uuid::new_v4();
        let mut watch = ReceiptWatch::default();
        watch.observe(&response(id, FileState::Running));
        assert!(
            matches!(watch.target.unwrap().read(), Command::FileTransfer(FileTransferRequest::Status { id: seen }) if seen == id)
        );
        assert!(watch.poll("invalid/no-io").is_none() && watch.worker.is_none());
        watch.accept_read = true;
        assert!(
            watch
                .accept(Some(response(id, FileState::Completed)))
                .is_some()
        );
        assert!(watch.target.is_none());
        for state in [FileState::Paused, FileState::Interrupted, FileState::Failed] {
            watch.observe(&response(id, state));
            assert!(watch.target.is_none());
        }
        assert!(
            matches!(Target::Torrent(id).read(), Command::Torrent(TorrentRequest::Inspect { id: seen }) if seen == id)
        );
    }

    #[test]
    fn transient_publication_is_followed_but_never_mistaken_for_completion() {
        let id = Uuid::new_v4();
        let mut watch = ReceiptWatch::default();
        let mut ready = response(id, FileState::Ready);
        watch.observe(&ready);
        assert_eq!(watch.target, Some(Target::File(id)));
        watch.accept_read = true;
        assert!(
            watch
                .accept(Some(response(id, FileState::Completed)))
                .is_some()
        );
        assert!(watch.target.is_none());
        watch.observe(&ready);
        for _ in 0..30 {
            assert!(watch.target.is_some());
            watch.accept_read = true;
            assert!(watch.accept(Some(ready.clone())).is_some());
        }
        assert!(watch.target.is_none());
        if let Reply::FileTransfer(FileTransferReply::Job(job)) = &mut ready {
            job.error = Some(crate::Problem::new(
                "file_publication_ready",
                "blocked",
                "retry",
            ));
        }
        watch.observe(&ready);
        assert!(watch.target.is_none());
    }

    #[test]
    fn stale_mismatched_and_failed_responses_never_replace_a_receipt() {
        let id = Uuid::new_v4();
        let mut watch = ReceiptWatch::default();
        let current = response(id, FileState::Queued);
        watch.observe(&current);
        watch.accept_read = true;
        watch.stop();
        watch.observe(&current);
        assert!(
            watch
                .accept(Some(response(id, FileState::Completed)))
                .is_none()
        );
        assert_eq!(watch.target, Some(Target::File(id)));
        for other in [
            Some(response(Uuid::new_v4(), FileState::Running)),
            Some(Reply::Accepted),
            None,
        ] {
            watch.observe(&current);
            watch.accept_read = true;
            assert!(watch.accept(other).is_none());
            assert_eq!(watch.target, None);
        }
    }
}
