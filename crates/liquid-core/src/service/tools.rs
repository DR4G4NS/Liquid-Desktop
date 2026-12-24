//! Profile-bound RPCs which may wait on an origin or helper. The HTTP actor
//! remains available for checkpoints and cancellation during these waits.
use super::Service;
use crate::{
    automation::{AutomationService, publications},
    file_transfers::FileTransferService,
    sharing::SharingService,
    torrents::TorrentService,
    uploads::UploadService,
    workflows::{DeliveryState, WorkflowEffects, WorkflowService},
};
use crate::{engine::Engine, media_stream::MediaService, providers::ProviderService};
use futures_util::future::BoxFuture;
use liquid_protocol::{Command, Problem, Reply};
use liquid_protocol::{
    Uuid,
    uploads::{UploadReply, UploadRequest, UploadState},
    workflows::{Delivery, PublishedArtifact},
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::sync::{OnceCell, RwLock, Semaphore};
use tokio_util::sync::CancellationToken;

enum BackgroundTask {
    Publications,
    Workflows,
    Subscriptions,
}

pub(super) struct ProfileTools {
    dir: Arc<PathBuf>,
    primary_db: Arc<PathBuf>,
    engine: Engine,
    providers: Arc<OnceCell<ProviderService>>,
    media: OnceCell<MediaService>,
    workflows: OnceCell<WorkflowService>,
    automation: OnceCell<AutomationService>,
    files: OnceCell<FileTransferService>,
    sharing: OnceCell<SharingService>,
    torrents: OnceCell<TorrentService>,
    uploads: OnceCell<UploadService>,
    volume_available: AtomicBool,
    condition_update: tokio::sync::Mutex<()>,
    cancel: CancellationToken,
    discovery_slots: Semaphore,
    transfers_paused: RwLock<bool>,
    closing: AtomicBool,
    lifecycle: RwLock<()>,
}

impl ProfileTools {
    pub(super) fn new(dir: Arc<PathBuf>, primary_db: Arc<PathBuf>, engine: Engine) -> Self {
        Self {
            dir,
            primary_db,
            engine,
            providers: Arc::default(),
            media: OnceCell::new(),
            workflows: OnceCell::new(),
            automation: OnceCell::new(),
            files: OnceCell::new(),
            sharing: OnceCell::new(),
            torrents: OnceCell::new(),
            uploads: OnceCell::new(),
            condition_update: Default::default(),
            volume_available: AtomicBool::new(true),
            cancel: CancellationToken::new(),
            discovery_slots: Semaphore::new(1),
            transfers_paused: RwLock::new(false),
            closing: AtomicBool::new(false),
            lifecycle: RwLock::new(()),
        }
    }

    pub(super) async fn set_transfers_paused(&self, paused: bool) -> Result<(), Problem> {
        let mut gate = self.transfers_paused.write().await;
        *gate = paused;
        self.apply_pause(paused || !self.volume_available()).await
    }
    async fn apply_pause(&self, paused: bool) -> Result<(), Problem> {
        if let Some(s) = self.sharing.get() {
            s.set_paused(paused).await?;
        }
        if paused {
            if let Some(s) = self.files.get() {
                s.pause_all().await?;
            }
            if let Some(s) = self.torrents.get() {
                s.pause_all().await?;
            }
            if let Some(s) = self.uploads.get() {
                s.pause_all().await?;
            }
            if let Some(media) = self.media.get() {
                media.pause_all().await?;
            }
        }
        Ok(())
    }

    pub(super) fn close_admission(&self) {
        self.closing.store(true, Ordering::Release);
        self.cancel.cancel();
    }

    pub(super) async fn shutdown(&self) {
        self.close_admission();
        if let Some(w) = self.workflows.get() {
            w.shutdown().await;
        }
        let _exclusive = self.lifecycle.write().await;
        if let Some(a) = self.automation.get() {
            let _ = a.sample().await;
        }
        if let Some(x) = self.sharing.get() {
            x.shutdown().await;
        }
        if let Some(x) = self.uploads.get() {
            x.shutdown().await;
        }
        if let Some(x) = self.files.get() {
            x.shutdown().await;
        }
        if let Some(x) = self.torrents.get() {
            x.shutdown().await;
        }
        if let Some(media) = self.media.get() {
            media.shutdown().await;
        }
    }

    pub(super) async fn call(&self, service: &Service, command: Command) -> Reply {
        let _live = self.lifecycle.read().await;
        if self.closing.load(Ordering::Acquire) {
            return Reply::Error(Problem::new(
                "profile_closing",
                "El perfil se está cerrando",
                "Vuelve a conectar después del cierre",
            ));
        }
        match self.dispatch(service, command).await {
            Ok(reply) => reply,
            Err(problem) => Reply::Error(problem),
        }
    }

    // Existing profile databases are restored before the HTTP actor starts.
    // A new profile needs no database or disk reads for the default view.
    pub(super) fn appearance(&self) -> liquid_protocol::Appearance {
        self.automation
            .get()
            .map(AutomationService::appearance)
            .unwrap_or_default()
    }

    async fn dispatch(&self, service: &Service, command: Command) -> Result<Reply, Problem> {
        match command {
            Command::Workflow(r) => Ok(Reply::Workflow(self.workflows().await?.call(r).await?)),
            Command::SetAppearance {
                request_id,
                expected_revision,
                compact,
                confirm_exit,
            } => {
                let appearance = self
                    .automation()
                    .await?
                    .set_appearance(expected_revision, compact, confirm_exit)
                    .await?;
                Ok(Reply::Appearance {
                    request_id,
                    appearance,
                })
            }
            Command::Automation(r) => {
                use liquid_protocol::automation::AutomationRequest;
                let _condition = match &r {
                    AutomationRequest::Conditions | AutomationRequest::SetConditions { .. } => {
                        Some(self.condition_update.lock().await)
                    }
                    _ => None,
                };
                let a = self.automation().await?;
                let reply = a.call(service, r).await?;
                if let liquid_protocol::automation::AutomationReply::Conditions(c) = &reply {
                    self.set_volume(c.volume_available).await?;
                }
                Ok(Reply::Automation(reply))
            }
            Command::Upload(r) => {
                let starts = matches!(
                    r,
                    UploadRequest::Start { .. }
                        | UploadRequest::Resume { .. }
                        | UploadRequest::ConfirmRemote { .. }
                        | UploadRequest::PublishLink { .. }
                );
                let _gate = self.admission(starts).await?;
                Ok(Reply::Upload(self.uploads().await?.call(r).await?))
            }
            Command::FileTransfer(r) => {
                use liquid_protocol::file_transfers::FileTransferRequest::*;
                let _gate = self
                    .admission(matches!(r, Start { .. } | Resume { .. } | Restart { .. }))
                    .await?;
                // Reading the dashboard in a new profile must not create the
                // optional stores, start providers or probe their executables.
                if matches!(r, List)
                    && self.files.get().is_none()
                    && self
                        .store_missing("file-protocol/file-transfers.sqlite")
                        .await?
                {
                    return Ok(Reply::FileTransfer(
                        liquid_protocol::file_transfers::FileTransferReply::Jobs(vec![]),
                    ));
                }
                Ok(Reply::FileTransfer(self.files().await?.call(r).await?))
            }
            Command::Torrent(r) => {
                use liquid_protocol::torrents::TorrentRequest::*;
                let _gate = self
                    .admission(matches!(
                        r,
                        Prepare { .. } | Start { .. } | Resume { .. } | Recheck { .. }
                    ))
                    .await?;
                if matches!(r, List)
                    && self.torrents.get().is_none()
                    && self.store_missing("torrents/catalog.sqlite").await?
                {
                    return Ok(Reply::Torrent(
                        liquid_protocol::torrents::TorrentReply::Jobs(vec![]),
                    ));
                }
                Ok(Reply::Torrent(self.torrents().await?.call(r).await?))
            }
            Command::Sharing(r) => {
                if let liquid_protocol::sharing::SharingRequest::OriginalLink { artifact } = &r {
                    return Ok(Reply::Sharing(
                        crate::sharing::original_link(&service.store, *artifact).await?,
                    ));
                }
                let gate = self.transfers_paused.read().await;
                let paused = *gate || !self.volume_available();
                if paused && r.is_transfer_start() {
                    return Err(paused_error());
                }
                let sharing = self
                    .sharing
                    .get_or_try_init(|| async {
                        let s = SharingService::open(&self.dir, self.engine.clone()).await?;
                        s.set_paused(paused).await?;
                        Ok::<_, Problem>(s)
                    })
                    .await?;
                Ok(Reply::Sharing(sharing.call(r).await?))
            }
            Command::Provider(request) => {
                let providers = self
                    .providers
                    .get_or_try_init(|| ProviderService::open(&self.dir))
                    .await?;
                Ok(Reply::Provider(
                    providers.call_with_jobs(request, service).await?,
                ))
            }
            Command::Media(request) => {
                let media = self
                    .media
                    .get_or_try_init(|| async {
                        let dir = self.dir.clone();
                        let engine = self.engine.clone();
                        let providers = self.providers.clone();
                        tokio::task::spawn_blocking(move || {
                            MediaService::open_shared(&dir, &engine, providers)
                        })
                        .await
                        .map_err(|_| {
                            Problem::new(
                                "media_unavailable",
                                "No se pudo abrir el registro multimedia",
                                "Revisa el almacenamiento del perfil",
                            )
                        })?
                    })
                    .await?;
                use liquid_protocol::media_stream::MediaRequest;
                if matches!(
                    request,
                    MediaRequest::Start { .. }
                        | MediaRequest::Resume { .. }
                        | MediaRequest::Finish { .. }
                ) {
                    let gate = self.transfers_paused.read().await;
                    if *gate || !self.volume_available() {
                        return Err(Problem::new(
                            "profile_paused",
                            "La admisión de trabajos está en pausa",
                            "Revisa el horario o continúa el perfil antes de iniciar",
                        ));
                    }
                    return Ok(Reply::Media(media.call(request).await?));
                }
                Ok(Reply::Media(media.call(request).await?))
            }
            Command::Discover(request) => {
                let _permit = self.discovery_slots.try_acquire().map_err(|_| {
                    Problem::new(
                        "scan_busy",
                        "Hay una exploración en curso",
                        "Espera a que termine y vuelve a intentar",
                    )
                })?;
                Ok(Reply::Discovery(crate::discovery::call(request).await?))
            }
            _ => unreachable!("profile tool route"),
        }
    }
}

fn paused_error() -> Problem {
    Problem::new(
        "profile_paused",
        "La admisión está en pausa",
        "Comprueba el horario, el volumen y el estado del perfil",
    )
}
fn open_error() -> Problem {
    Problem::new(
        "profile_storage",
        "No se pudo abrir el registro en este perfil",
        "Comprueba el espacio y los permisos",
    )
}
impl ProfileTools {
    pub(super) fn volume_available(&self) -> bool {
        self.volume_available.load(Ordering::Acquire)
    }
    async fn set_volume(&self, available: bool) -> Result<(), Problem> {
        let gate = self.transfers_paused.write().await;
        if self.volume_available.swap(available, Ordering::AcqRel) != available {
            self.apply_pause(*gate || !available).await?;
        }
        Ok(())
    }
    async fn admission(
        &self,
        starts: bool,
    ) -> Result<Option<tokio::sync::RwLockReadGuard<'_, bool>>, Problem> {
        if !starts {
            return Ok(None);
        }
        let gate = self.transfers_paused.read().await;
        if *gate || !self.volume_available() {
            return Err(paused_error());
        }
        Ok(Some(gate))
    }
    async fn providers(&self) -> Result<&ProviderService, Problem> {
        self.providers
            .get_or_try_init(|| ProviderService::open(&self.dir))
            .await
    }
    async fn automation(&self) -> Result<&AutomationService, Problem> {
        self.automation
            .get_or_try_init(|| async {
                AutomationService::open(
                    &self.dir,
                    self.primary_db.clone(),
                    self.providers().await?.clone(),
                    self.engine.clone(),
                )
                .await
            })
            .await
    }
    async fn workflows(&self) -> Result<&WorkflowService, Problem> {
        self.workflows
            .get_or_try_init(|| {
                let dir = self.dir.clone();
                async move {
                    tokio::task::spawn_blocking(move || WorkflowService::open(&dir))
                        .await
                        .map_err(|_| open_error())?
                }
            })
            .await
    }
    async fn store_missing(&self, relative: &str) -> Result<bool, Problem> {
        match tokio::fs::symlink_metadata(self.dir.join(relative)).await {
            Ok(_) => Ok(false),
            Err(io) if io.kind() == std::io::ErrorKind::NotFound => Ok(true),
            Err(_) => Err(open_error()),
        }
    }

    async fn files(&self) -> Result<&FileTransferService, Problem> {
        self.files
            .get_or_try_init(|| async {
                let dir = self.dir.clone();
                let engine = self.engine.clone();
                let providers = self.providers().await?.clone();
                tokio::task::spawn_blocking(move || {
                    FileTransferService::open(&dir, &engine, providers)
                })
                .await
                .map_err(|_| open_error())?
            })
            .await
    }
    async fn torrents(&self) -> Result<&TorrentService, Problem> {
        self.torrents
            .get_or_try_init(|| {
                let dir = self.dir.clone();
                let engine = self.engine.clone();
                async move {
                    tokio::task::spawn_blocking(move || TorrentService::open(&dir, &engine))
                        .await
                        .map_err(|_| open_error())?
                }
            })
            .await
    }
    async fn uploads(&self) -> Result<&UploadService, Problem> {
        self.uploads
            .get_or_try_init(|| async {
                UploadService::open(
                    &self.dir,
                    self.engine.clone(),
                    self.providers().await?.clone(),
                )
                .await
            })
            .await
    }
    pub(super) async fn restore(&self) -> Result<(), Problem> {
        if tokio::fs::try_exists(self.dir.join("automation.sqlite"))
            .await
            .map_err(|_| open_error())?
        {
            let c = self.automation().await?.conditions().await?;
            self.set_volume(c.volume_available).await?;
        }
        Ok(())
    }
    async fn consume(&self, store: &crate::store::Store) -> Result<(), Problem> {
        let mut last_error = None;
        for (domain, path) in [
            ("http", store.database_path.as_ref().clone()),
            ("media", self.dir.join("media/media.sqlite")),
            ("file", self.dir.join("file-protocol/file-transfers.sqlite")),
            ("lan", self.dir.join("sharing.sqlite")),
            ("torrent", self.dir.join("torrents/catalog.sqlite")),
        ] {
            let events = match publications::pending(path.clone(), domain).await {
                Ok(events) => events,
                Err(error) => {
                    last_error = Some(error);
                    continue;
                }
            };
            if !events.is_empty() {
                self.automation().await?.sample().await?;
            }
            for e in events {
                let result = async {
                    self.workflows()
                        .await?
                        .published(e.artifact.clone())
                        .await?;
                    self.automation().await?.published(&e).await?;
                    publications::record_delivery(
                        store,
                        &path,
                        e.source_id,
                        publications::Delivery::Acknowledged,
                    )
                    .await
                }
                .await;
                if let Err(error) = result {
                    publications::record_delivery(
                        store,
                        &path,
                        e.source_id,
                        publications::Delivery::Deferred,
                    )
                    .await?;
                    last_error = Some(error);
                }
            }
        }
        last_error.map_or(Ok(()), Err)
    }
    pub(super) fn start_background(service: &Service) {
        for (role, interval_ms) in [
            (BackgroundTask::Publications, 500),
            (BackgroundTask::Workflows, 1000),
            (BackgroundTask::Subscriptions, 1000),
        ] {
            let tools = Arc::downgrade(&service.tools);
            let sender = service.sender.downgrade();
            let store = service.store.clone();
            let stop = service.tools.cancel.clone();
            tokio::spawn(async move {
                let mut iteration = 0u64;
                loop {
                    tokio::select! {_=stop.cancelled()=>return,()=tokio::time::sleep(std::time::Duration::from_millis(interval_ms))=>()}
                    let Some(t) = tools.upgrade() else { return };
                    let _live = t.lifecycle.read().await;
                    if stop.is_cancelled() {
                        return;
                    }
                    let result = async {
                        match role {
                            BackgroundTask::Publications => t.consume(&store).await?,
                            BackgroundTask::Workflows => {
                                if t.workflows.get().is_some()
                                    || tokio::fs::try_exists(t.dir.join("workflows.sqlite"))
                                        .await
                                        .map_err(|_| open_error())?
                                {
                                    t.workflows().await?.tick(&*t).await?;
                                }
                            }
                            BackgroundTask::Subscriptions => {
                                if let Some(a) = t.automation.get() {
                                    if iteration.is_multiple_of(5) {
                                        a.sample().await?;
                                        let _condition = t.condition_update.lock().await;
                                        let c = a.conditions().await?;
                                        t.set_volume(c.volume_available).await?;
                                    }
                                    let Some(sender) = sender.upgrade() else {
                                        return Ok(());
                                    };
                                    a.tick(&Service {
                                        sender,
                                        store: store.clone(),
                                        tools: t.clone(),
                                    })
                                    .await?;
                                }
                            }
                        }
                        Ok::<_, Problem>(())
                    }
                    .await;
                    if let Err(p) = result
                        && let Some(a) = t.automation.get()
                    {
                        a.note_error(&p).await;
                    }
                    iteration = iteration.wrapping_add(1);
                }
            });
        }
    }
}
impl WorkflowEffects for ProfileTools {
    fn deliver<'a>(
        &'a self,
        id: Uuid,
        artifact: &'a PublishedArtifact,
        stage: &'a Delivery,
        retry: bool,
    ) -> BoxFuture<'a, Result<DeliveryState, Problem>> {
        Box::pin(async move {
            let gate = self.transfers_paused.read().await;
            if *gate || !self.volume_available() {
                return Ok(DeliveryState::Deferred);
            }
            match stage {
                Delivery::Webhook { endpoint } => {
                    self.automation()
                        .await?
                        .stage_hook(
                            *endpoint,
                            id,
                            retry,
                            tokio::fs::metadata(&artifact.path)
                                .await
                                .ok()
                                .map(|m| m.len()),
                        )
                        .await
                }
                Delivery::Upload { destination, key } => {
                    let uploads = self.uploads().await?;
                    let reply = uploads
                        .call(UploadRequest::Start {
                            request_id: id,
                            destination: *destination,
                            source: artifact.path.clone(),
                            key: key.clone(),
                            expected_sha256: Some(artifact.sha256.clone()),
                        })
                        .await?;
                    let UploadReply::Job(job) = reply else {
                        return Err(open_error());
                    };
                    Ok(match job.state {
                        UploadState::Complete => DeliveryState::Finished {
                            receipt: job.remote_sha256.ok_or_else(open_error)?,
                        },
                        UploadState::Queued | UploadState::Running => DeliveryState::Waiting,
                        UploadState::Failed | UploadState::Interrupted | UploadState::Paused
                            if retry =>
                        {
                            uploads.call(UploadRequest::Resume { id }).await?;
                            DeliveryState::Waiting
                        }
                        UploadState::AbortPending => DeliveryState::Unknown,
                        _ => {
                            return Err(job.error.unwrap_or_else(|| {
                                Problem::new(
                                    "workflow_upload_paused",
                                    "La subida requiere atención",
                                    "Revisa la etapa de subida y decide si reanudarla",
                                )
                            }));
                        }
                    })
                }
            }
        })
    }
}
