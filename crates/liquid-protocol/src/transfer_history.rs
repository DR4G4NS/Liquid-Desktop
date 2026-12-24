//! Small, read-only client view of the two non-HTTP download registries.
//! No HTTP row, retained selection or acknowledgement is synthesized here.
use crate::{
    Command, JobState, Reply, Snapshot, Uuid,
    catalog::{JobFilter, JobQuery},
    client::Client,
    file_transfers::{FileJob, FileState, FileTransferReply, FileTransferRequest},
    tool_forms::Group,
    torrents::{TorrentReply, TorrentRequest, TorrentState, TorrentSummary},
};
use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    File(FileState),
    Torrent(TorrentState),
}

#[derive(Clone, PartialEq, Eq)]
pub struct RecentTransfer {
    id: Uuid,
    name: Option<String>,
    queue: Option<Uuid>,
    pub phase: Phase,
    pub protocol: &'static str,
    bytes: u64,
    total: Option<u64>,
}

impl From<&FileJob> for RecentTransfer {
    fn from(job: &FileJob) -> Self {
        Self {
            id: job.id,
            name: job
                .output
                .file_name()
                .map(|s| s.to_string_lossy().chars().take(255).collect()),
            queue: Some(job.placement.queue_id),
            phase: Phase::File(job.state),
            protocol: match job.protocol.as_str() {
                "ftps" => "FTPS",
                "sftp" => "SFTP",
                "ftp" => "FTP",
                _ => "FTP / SFTP",
            },
            bytes: job.durable_bytes,
            // max_bytes is a safety limit, never a total.
            total: None,
        }
    }
}

impl From<&TorrentSummary> for RecentTransfer {
    fn from(job: &TorrentSummary) -> Self {
        Self {
            id: job.id,
            name: job
                .name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.chars().take(192).collect()),
            queue: None,
            phase: Phase::Torrent(job.state),
            protocol: "BitTorrent",
            bytes: job.received,
            total: (job.wanted > 0).then_some(job.wanted),
        }
    }
}

impl From<&crate::torrents::TorrentJob> for RecentTransfer {
    fn from(job: &crate::torrents::TorrentJob) -> Self {
        let mut row = Self::from(&job.summary);
        row.name = job.display_name();
        row
    }
}

impl RecentTransfer {
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
    pub fn total(&self) -> Option<u64> {
        self.total
    }
    pub fn group(&self) -> Group {
        match self.phase {
            Phase::File(_) => Group::Files,
            Phase::Torrent(_) => Group::Torrents,
        }
    }
    fn matches_filter(&self, filter: &JobFilter) -> bool {
        // Do not equate metadata resolution, file selection, checking or
        // seeding to an HTTP state. They remain visible under All.
        match filter {
            JobFilter::All => true,
            JobFilter::State(JobState::Transferring) => matches!(
                self.phase,
                Phase::File(FileState::Running) | Phase::Torrent(TorrentState::Downloading)
            ),
            JobFilter::State(JobState::Queued) => self.phase == Phase::File(FileState::Queued),
            JobFilter::State(JobState::Paused) => matches!(
                self.phase,
                Phase::File(FileState::Paused) | Phase::Torrent(TorrentState::Paused)
            ),
            JobFilter::State(JobState::Completed) => self.complete(),
            JobFilter::State(JobState::Failed) => matches!(
                self.phase,
                Phase::File(FileState::Failed) | Phase::Torrent(TorrentState::Failed)
            ),
            JobFilter::State(JobState::Interrupted) => {
                self.phase == Phase::File(FileState::Interrupted)
            }
            _ => false,
        }
    }

    pub fn active(&self) -> bool {
        matches!(
            self.phase,
            Phase::File(FileState::Queued | FileState::Running)
                | Phase::Torrent(
                    TorrentState::Resolving
                        | TorrentState::Downloading
                        | TorrentState::Checking
                        | TorrentState::Seeding
                )
        )
    }
    pub fn complete(&self) -> bool {
        matches!(
            self.phase,
            Phase::File(FileState::Completed) | Phase::Torrent(TorrentState::Completed)
        )
    }
    pub fn failed(&self) -> bool {
        matches!(
            self.phase,
            Phase::File(FileState::Failed | FileState::Interrupted)
                | Phase::Torrent(TorrentState::Failed)
        )
    }
}

#[derive(Default, PartialEq, Eq)]
struct HistoryPage {
    all: Vec<RecentTransfer>,
    rows: Vec<RecentTransfer>,
    files: usize,
    torrents: usize,
    unavailable: bool,
}

impl HistoryPage {
    fn from_replies(files: Option<Reply>, torrents: Option<Reply>) -> Self {
        let mut page = Self::default();
        match files {
            Some(Reply::FileTransfer(FileTransferReply::Jobs(jobs))) if jobs.len() <= 64 => {
                page.all.extend(jobs.iter().map(RecentTransfer::from));
            }
            _ => page.unavailable = true,
        }
        match torrents {
            Some(Reply::Torrent(TorrentReply::Jobs(jobs))) if jobs.len() <= 128 => {
                page.all.extend(jobs.iter().map(RecentTransfer::from));
            }
            _ => page.unavailable = true,
        }
        // Preserve each registry's newest-first order within an activity class.
        page.all.sort_by_key(|row| !row.active());
        page
    }

    fn apply(&mut self, query: &JobQuery) {
        self.rows.clear();
        self.files = 0;
        self.torrents = 0;
        let search = query.search.to_lowercase();
        for row in &self.all {
            if !row.matches_filter(&query.filter)
                || (query.queue_id.is_some() && row.queue != query.queue_id)
                || (!search.is_empty()
                    && !row.id.to_string().contains(&search)
                    && !row
                        .name()
                        .is_some_and(|name| name.to_lowercase().contains(&search)))
            {
                continue;
            }
            let count = match row.phase {
                Phase::File(_) => &mut self.files,
                Phase::Torrent(_) => &mut self.torrents,
            };
            *count += 1;
            if *count <= 2 {
                self.rows.push(row.clone());
            }
        }
    }

    async fn read(client: &Client) -> Self {
        let files = client
            .call(Command::FileTransfer(FileTransferRequest::List))
            .await
            .ok();
        let torrents = client
            .call(Command::Torrent(TorrentRequest::List))
            .await
            .ok();
        Self::from_replies(files, torrents)
    }
}

/// A single in-flight observation, independent of the command worker and its
/// acknowledgement sequence. Never run SQLite or filesystem calls in render.
#[derive(Default)]
pub struct TransferHistory {
    profile: String,
    page: HistoryPage,
    query: JobQuery,
    worker: Option<Receiver<HistoryPage>>,
    next: Option<Instant>,
    running: Option<(u16, u16)>,
    loaded: bool,
}

impl TransferHistory {
    pub fn rows(&self) -> &[RecentTransfer] {
        &self.page.rows
    }
    pub fn count(&self, group: Group) -> usize {
        match group {
            Group::Files => self.page.files,
            Group::Torrents => self.page.torrents,
            _ => 0,
        }
    }
    pub fn pending(&self) -> bool {
        !self.loaded && self.worker.is_some()
    }
    pub fn unavailable(&self) -> bool {
        self.page.unavailable
    }
    /// Search the entire bounded observation before limiting the preview.
    /// HTTP cursors and page ordinals never affect the independent registries.
    pub fn set_query(&mut self, query: &JobQuery) -> bool {
        if self.query.search == query.search
            && self.query.filter == query.filter
            && self.query.queue_id == query.queue_id
        {
            return false;
        }
        self.query.search.clone_from(&query.search);
        self.query.filter.clone_from(&query.filter);
        self.query.queue_id = query.queue_id;
        self.page.apply(&self.query);
        true
    }
    pub fn invalidate(&mut self) {
        self.next = None;
    }
    pub fn clear(&mut self) {
        self.page = HistoryPage::default();
        self.loaded = false;
        self.running = None;
        self.invalidate();
    }

    pub fn poll(&mut self, profile: &str, snapshot: &Snapshot, visible: bool) -> bool {
        if self.profile != profile {
            self.profile = profile.to_owned();
            self.clear();
        }
        if !visible {
            self.invalidate();
            return false;
        }
        let counts = (snapshot.background.files, snapshot.background.torrents);
        if self.running != Some(counts) {
            self.running = Some(counts);
            self.invalidate();
        }
        let now = Instant::now();
        if let Some(rx) = self.worker.as_ref() {
            let mut page = match rx.try_recv() {
                Ok(page) => page,
                Err(TryRecvError::Empty) => return false,
                Err(TryRecvError::Disconnected) => HistoryPage {
                    unavailable: true,
                    ..Default::default()
                },
            };
            self.worker = None;
            // Navigation, a profile change or a new activity snapshot can
            // invalidate a read while the daemon is preparing the response.
            if self.next.is_some() {
                page.apply(&self.query);
                let changed = !self.loaded || self.page != page;
                self.loaded = true;
                self.page = page;
                return changed;
            }
        }
        if self.next.is_some_and(|at| now < at) {
            return false;
        }
        let interval = if counts != (0, 0) || self.page.rows.iter().any(RecentTransfer::active) {
            2
        } else if self.page.unavailable {
            10
        } else {
            60
        };
        self.next = Some(now + Duration::from_secs(interval));
        let (tx, rx) = mpsc::sync_channel(1);
        let profile = self.profile.clone();
        let started = std::thread::Builder::new()
            .name("liquid-history".into())
            .spawn(move || {
                let Ok(client) = Client::new(profile) else {
                    return;
                };
                let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    return;
                };
                let _ = tx.send(rt.block_on(HistoryPage::read(&client)));
            });
        if started.is_err() {
            self.page = HistoryPage {
                unavailable: true,
                ..Default::default()
            };
            self.loaded = true;
            return true;
        }
        self.worker = Some(rx);
        !self.loaded
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::torrents::{Metadata, Progress, TorrentFile, TorrentJob};

    fn torrent(state: TorrentState) -> TorrentSummary {
        TorrentSummary {
            id: Uuid::new_v4(),
            name: Some("Inbox".into()),
            state,
            available: false,
            received: 20,
            wanted: 20,
        }
    }

    #[test]
    fn progress_is_not_a_receipt_and_active_entries_survive_the_history_limit() {
        let running = torrent(TorrentState::Checking);
        let id = running.id;
        let items = vec![
            torrent(TorrentState::Completed),
            torrent(TorrentState::Failed),
            running,
        ];
        let mut partial =
            HistoryPage::from_replies(None, Some(Reply::Torrent(TorrentReply::Jobs(items))));
        partial.apply(&JobQuery::default());
        assert!(partial.unavailable);
        assert_eq!((partial.torrents, partial.rows.len()), (3, 2));
        assert_eq!(partial.rows[0].id(), id);
        assert!(
            partial.rows[0].active() && !partial.rows[0].complete() && partial.rows[1].complete()
        );
        assert_eq!(partial.rows[0].total(), Some(partial.rows[0].bytes()));
    }

    #[test]
    fn filters_apply_before_the_preview_limit_without_inventing_torrent_states() {
        let mut matched = torrent(TorrentState::Ready);
        matched.name = Some("Colección 日本語".to_owned());
        let id = matched.id;
        let items = vec![
            torrent(TorrentState::Completed),
            torrent(TorrentState::Paused),
            matched,
        ];
        let mut history = TransferHistory {
            page: HistoryPage::from_replies(None, Some(Reply::Torrent(TorrentReply::Jobs(items)))),
            ..Default::default()
        };
        let mut query = JobQuery {
            search: "COLECCIÓN".into(),
            ..Default::default()
        };
        assert!(history.set_query(&query));
        assert_eq!(history.rows()[0].id(), id);
        assert_eq!(history.count(Group::Torrents), 1);
        query.search = id.to_string()[..12].to_uppercase();
        history.set_query(&query);
        assert_eq!(history.rows()[0].id(), id);
        query.filter = JobFilter::State(JobState::Held);
        history.set_query(&query);
        assert!(history.rows().is_empty());
        query.filter = JobFilter::All;
        query.queue_id = Some(crate::queues::GENERAL_QUEUE_ID);
        history.set_query(&query);
        assert!(history.rows().is_empty());
    }

    #[test]
    fn files_only_disclose_the_leaf_and_never_turn_a_safety_limit_into_a_size() {
        let job = FileJob {
            id: Uuid::new_v4(),
            state: FileState::Paused,
            protocol: "sftp".into(),
            output: "private/secret/公開.bin".into(),
            max_bytes: 1000,
            durable_bytes: 1000,
            sha256: None,
            reference_verified: false,
            resume_with_reference: false,
            error: None,
            source: Some("sftp://unrelated".into()),
            placement: Default::default(),
        };
        let row = RecentTransfer::from(&job);
        assert_eq!(row.name(), Some("公開.bin"));
        assert_eq!(row.protocol, "SFTP");
        assert_eq!(row.total(), None);
        assert!(!row.complete());
    }

    #[test]
    fn torrent_list_name_rejects_unrelated_roots_and_strips_direction_overrides() {
        let mut job = TorrentJob {
            summary: torrent(TorrentState::Ready),
            selection: None,
            error: None,
            status: Progress::default(),
            metadata: Some(Metadata {
                private: true,
                v1: None,
                v2: None,
                trackers: 0,
                snapshot: "s".into(),
                files: vec![
                    TorrentFile {
                        index: 0,
                        path: "Télé\u{202e}chargements/file.bin".into(),
                        bytes: 40,
                    },
                    TorrentFile {
                        index: 2,
                        path: "Télé\u{202e}chargements/other.bin".into(),
                        bytes: 30,
                    },
                ],
            }),
        };
        assert_eq!(job.display_name().as_deref(), Some("Téléchargements"));
        job.metadata.as_mut().unwrap().files[0].path = "another/file.bin".into();
        assert!(job.display_name().is_none());
    }

    #[test]
    fn navigation_quarantines_an_inflight_page_and_keeps_the_worker_bounded() {
        let (sender, receiver) = mpsc::sync_channel(1);
        let mut recent = TransferHistory {
            worker: Some(receiver),
            profile: "one".into(),
            loaded: true,
            next: Some(Instant::now()),
            ..Default::default()
        };
        recent
            .page
            .rows
            .push(RecentTransfer::from(&torrent(TorrentState::Ready)));
        let snapshot = Snapshot::default();
        assert!(!recent.poll("one", &snapshot, false));
        assert!(recent.next.is_none());
        assert!(!recent.poll("two", &snapshot, true));
        assert!(recent.rows().is_empty() && recent.pending());
        sender.send(HistoryPage::default()).unwrap();
        assert!(!recent.poll("two", &snapshot, false));
        assert!(recent.rows().is_empty() && recent.worker.is_some() && recent.next.is_none());
    }
}
