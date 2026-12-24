//! Profile-owned HLS/DASH tasks. The durable ledger owns only closed, synced segments.
//! Network payload and disk admission are shared with ordinary HTTP transfers.
mod disk;
mod manifest;
mod net;
mod store;
mod worker;

use crate::{engine::Engine, providers::ProviderService};
use liquid_protocol::{Problem, Uuid, media_stream::*};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use store::{Record, Store};
use tokio::sync::OnceCell;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

fn bad() -> Problem {
    Problem::new(
        "media_invalid",
        "El manifiesto, rango o selección no es válido",
        "Revisa el formato y las pistas solicitadas",
    )
}
fn protected() -> Problem {
    Problem::new(
        "media_drm",
        "Este contenido declara protección o un cifrado no admitido",
        "Usa una representación autorizada sin DRM o HLS AES-128 identity",
    )
}
fn unsupported() -> Problem {
    Problem::new(
        "media_unsupported",
        "El formato, protección u origen no está admitido",
        "Elige HLS sin DRM o DASH estático compatible del mismo origen",
    )
}
fn limit() -> Problem {
    Problem::new(
        "media_limit",
        "Se alcanzó un presupuesto multimedia",
        "Comprueba los límites de espacio, tiempo y tamaño antes de reintentar",
    )
}
fn io_error() -> Problem {
    Problem::new(
        "media_storage",
        "No se pudo comprobar o guardar el material multimedia",
        "Conserva los segmentos y revisa espacio y permisos",
    )
}
fn changed() -> Problem {
    Problem::new(
        "media_source_changed",
        "Ha cambiado la representación multimedia",
        "Conserva el material anterior e inicia un trabajo nuevo",
    )
}
fn external_rate_limit() -> Problem {
    Problem::new(
        "media_extractor_rate_limit",
        "El extractor externo no puede respetar el límite de red configurado",
        "Usa directamente el manifiesto HLS o DASH con el transporte nativo",
    )
}
fn paused() -> Problem {
    Problem::new(
        "media_paused",
        "La operación multimedia está en pausa",
        "Reanuda después de consultar el estado",
    )
}
fn create_private_dir(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new().mode(0o700).create(path)
    }
    #[cfg(not(unix))]
    std::fs::create_dir(path)
}
fn stage_identity(
    path: &Path,
) -> Result<liquid_protocol::file_identity::LocalFileIdentity, Problem> {
    let md = std::fs::symlink_metadata(path).map_err(|_| io_error())?;
    if !md.is_dir() {
        return Err(io_error());
    }
    let mut op = std::fs::OpenOptions::new();
    op.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
        // SAFETY: geteuid returns the calling process's effective UID with no arguments.
        if md.uid() != unsafe { libc::geteuid() } || md.mode() & 0o077 != 0 {
            return Err(io_error());
        }
        op.custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        };
        if md.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io_error());
        }
        op.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS);
    }
    let file = op.open(path).map_err(|_| io_error())?;
    liquid_protocol::file_identity::identify(&file).map_err(|_| io_error())
}
fn private_dir(path: &Path) -> Result<(), Problem> {
    match create_private_dir(path) {
        Ok(()) => disk::sync_dir(path.parent().ok_or_else(io_error)?)?,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err(io_error()),
    }
    stage_identity(path).map(|_| ())
}
async fn barrier(done: &mut watch::Receiver<Option<Result<(), Problem>>>) -> Result<(), Problem> {
    done.wait_for(Option::is_some)
        .await
        .map_err(|_| io_error())?
        .as_ref()
        .expect("waited for completion")
        .clone()
}
struct Running {
    cancel: CancellationToken,
    done: watch::Receiver<Option<Result<(), Problem>>>,
}
struct Inner {
    providers: Arc<OnceCell<ProviderService>>,
    root: PathBuf,
    db: Store,
    engine: Engine,
    client: reqwest::Client,
    active: Mutex<HashMap<Uuid, Running>>,
    admission: tokio::sync::Mutex<()>,
    reads: tokio::sync::Semaphore,
    shutdown: CancellationToken,
}
#[derive(Clone)]
pub struct MediaService(Arc<Inner>);
impl MediaService {
    pub fn open_with_engine(profile_dir: &Path, engine: &Engine) -> Result<Self, Problem> {
        Self::open_shared(profile_dir, engine, Arc::default())
    }
    pub(crate) fn open_shared(
        profile_dir: &Path,
        engine: &Engine,
        providers: Arc<OnceCell<ProviderService>>,
    ) -> Result<Self, Problem> {
        let root = profile_dir.join("media");
        private_dir(&root)?;
        Ok(Self(Arc::new(Inner {
            providers,
            db: Store::open(&root)?,
            root,
            engine: engine.clone(),
            client: net::client()?,
            active: Mutex::default(),
            admission: Default::default(),
            reads: tokio::sync::Semaphore::new(2),
            shutdown: CancellationToken::new(),
        })))
    }
    async fn fetch<'a>(
        &'a self,
        id: Uuid,
        dir: &'a Path,
        cancel: &'a CancellationToken,
        account: Option<Uuid>,
    ) -> Result<net::Fetch<'a>, Problem> {
        let session = match account {
            Some(id) => {
                let profile = self.0.root.parent().ok_or_else(io_error)?;
                let broker = self
                    .0
                    .providers
                    .get_or_try_init(|| ProviderService::open(profile))
                    .await?;
                Some((id, broker))
            }
            None => None,
        };
        Ok(net::Fetch {
            session,
            engine: &self.0.engine,
            client: &self.0.client,
            id,
            dir,
            cancel,
        })
    }
    pub async fn shutdown(&self) {
        self.0.shutdown.cancel();
        if let Err(e) = self.pause_all().await {
            eprintln!("liquid: {}", e.code);
        }
    }
    pub async fn pause_all(&self) -> Result<(), Problem> {
        let all: Vec<_> = {
            let _admission = self.0.admission.lock().await;
            self.0
                .active
                .lock()
                .unwrap()
                .values()
                .map(|v| {
                    v.cancel.cancel();
                    v.done.clone()
                })
                .collect()
        };
        let mut failure = Ok(());
        for mut done in all {
            if let Err(e) = barrier(&mut done).await {
                failure = Err(e);
            }
        }
        failure
    }
    fn launch(&self, mut r: Record) -> Result<(), Problem> {
        let id = r.job.id;
        let cancel = self.0.shutdown.child_token();
        let (tx, rx) = watch::channel(None);
        {
            let mut active = self.0.active.lock().unwrap();
            if active.contains_key(&id) {
                return Ok(());
            }
            if active.len() >= 8 {
                return Err(limit());
            }
            if cancel.is_cancelled() {
                return Err(paused());
            }
            active.insert(
                id,
                Running {
                    cancel: cancel.clone(),
                    done: rx,
                },
            );
        }
        let service = self.clone();
        let actor = service.clone();
        let task = self.0.engine.background.media.spawn(async move {
            let outcome = worker::run(&actor, &mut r, &cancel).await;
            if let Err(err) = outcome {
                let was_paused = cancel.is_cancelled()
                    && matches!(
                        err.code.as_str(),
                        "media_paused" | "media_http" | "media_limit" | "media_cancelled"
                    );
                r.job.state = if was_paused { "paused" } else { "failed" }.into();
                r.job.error = (!was_paused).then_some(err.code);
                actor.0.db.save(&r).await?;
            }
            Ok::<(), Problem>(())
        });
        tokio::spawn(async move {
            let result = match task.await {
                Ok(result) => result,
                Err(_) => {
                    async {
                        let mut r = service.0.db.load(id).await?;
                        r.job.state = "failed".into();
                        r.job.error = Some("media_worker_stopped".into());
                        service.0.db.save(&r).await
                    }
                    .await
                }
            };
            let mut active = service.0.active.lock().unwrap();
            let _ = tx.send(Some(result));
            active.remove(&id);
        });
        Ok(())
    }
    pub async fn call(&self, req: MediaRequest) -> Result<MediaReply, Problem> {
        let stop = self.0.shutdown.child_token();
        if stop.is_cancelled() {
            return Err(paused());
        }
        match req {
            MediaRequest::Components => Ok(MediaReply::Components(
                crate::sidecars::inventory(stop).await,
            )),
            MediaRequest::ExtractFormats { url } => {
                net::parse_url(&url)?;
                let gate = self.0.engine.external_metadata_until_capped()?;
                let formats = tokio::select! { biased; _ = gate.cancelled() => return Err(external_rate_limit()), result = crate::sidecars::formats(&url, stop) => result? };
                Ok(MediaReply::Formats(formats))
            }
            MediaRequest::Inspect { url, account } => {
                let _admission = self.0.engine.backend_job_permit(&stop).await?;
                let u = net::parse_url(&url)?;
                let f = self
                    .fetch(Uuid::new_v4(), &self.0.root, &stop, account)
                    .await?;
                let b = f.get(&net::whole(u.clone()), net::MANIFEST_MAX).await?;
                Ok(MediaReply::Manifest(
                    manifest::parse(&u, &b.bytes)?.public(),
                ))
            }
            MediaRequest::List => Ok(MediaReply::Jobs(
                self.0.db.list().await?.into_iter().map(|r| r.job).collect(),
            )),
            MediaRequest::Retire { id } => {
                let _admission = self.0.admission.lock().await;
                let active = self
                    .0
                    .active
                    .lock()
                    .unwrap()
                    .get(&id)
                    .map(|t| t.done.clone());
                let r = match self.0.db.load(id).await {
                    Ok(r) => r,
                    Err(e) if e.code == "media_job_missing" => {
                        let Some((stage_id, identity)) = self.0.db.retired_stage(id).await? else {
                            return Err(e);
                        };
                        let stage = self.0.root.join(stage_id.to_string());
                        let check = stage.clone();
                        tokio::task::spawn_blocking(move || {
                            match std::fs::symlink_metadata(&check) {
                                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                                Ok(_) if stage_identity(&check)? == identity => Ok(()),
                                _ => Err(changed()),
                            }
                        })
                        .await
                        .map_err(|_| io_error())??;
                        return Ok(MediaReply::Retired { id, stage });
                    }
                    Err(e) => return Err(e),
                };
                let stage = self.0.root.join(r.stage_id.to_string());
                if let Some(mut done) = active {
                    if matches!(
                        r.job.state.as_str(),
                        "completed" | "stopped" | "limited" | "incomplete" | "failed" | "paused"
                    ) {
                        barrier(&mut done).await?;
                    } else {
                        return Err(Problem::new(
                            "media_busy",
                            "El trabajo aún está activo",
                            "Pausa el trabajo y espera la confirmación antes de retirarlo",
                        ));
                    }
                }
                r.check_stage(&stage).await?;
                if let Some(sha) = &r.output_sha {
                    crate::sidecars::ack_remux_in(&stage, &r.job.output, sha).await?;
                }
                self.0
                    .db
                    .retire(id, r.stage_id, r.stage_identity.ok_or_else(io_error)?)
                    .await?;
                Ok(MediaReply::Retired { id, stage })
            }
            MediaRequest::Status { id } => Ok(MediaReply::Job(self.0.db.load(id).await?.job)),
            MediaRequest::Start {
                account,
                ref url,
                ref tracks,
                ref output,
                ref format_id,
                request_id: id,
                max_seconds,
                max_bytes,
            } => {
                net::parse_url(url)?;
                if account.is_some() && format_id.is_some() {
                    return Err(Problem::new(
                        "media_account_extractor",
                        "La cuenta sólo se puede usar con un manifiesto nativo",
                        "Introduce la URL del manifiesto HLS o DASH",
                    ));
                }
                if !(1..=(512u64 << 20)).contains(&max_bytes) {
                    return Err(Problem::new(
                        "media_size_limit",
                        "El presupuesto de captura debe estar entre 1 B y 512 MiB",
                        "Reduce el máximo de bytes o la duración para conservar espacio para el remux",
                    ));
                }
                if id.is_nil()
                    || tracks.len() > 8
                    || tracks.iter().any(|t| t.is_empty() || t.len() > 128)
                    || format_id
                        .as_ref()
                        .is_some_and(|f| f.is_empty() || f.len() > 128)
                    || !output.is_absolute()
                    || output.to_str().is_none_or(|s| s.len() > 4096)
                    || output.extension().and_then(|s| s.to_str()) != Some("mkv")
                    || !(1..=86400).contains(&max_seconds)
                {
                    return Err(bad());
                }
                let _admission = self.0.admission.lock().await;
                let r = Record {
                    request: req.clone(),
                    stage_id: Uuid::new_v4(),
                    stage_identity: None,
                    manifest_hash: None,
                    track_identity: vec![],
                    live_end_ms: None,
                    sealed: false,
                    final_state: "completed".into(),
                    kinds: vec![],
                    output_sha: None,
                    output_bytes: None,
                    job: MediaJob {
                        live: false,
                        id,
                        state: "queued".into(),
                        bytes: 0,
                        segments: 0,
                        gaps: 0,
                        discontinuities: 0,
                        local_sha256: None,
                        tracks: vec![],
                        output: output.clone(),
                        error: None,
                    },
                };
                let full = self.0.active.lock().unwrap().len() >= 8;
                match self.0.db.load(id).await {
                    Ok(old) if old.request == req => return Ok(MediaReply::Job(old.job)),
                    Ok(_) => return Err(changed()),
                    Err(e) if e.code == "media_job_missing" => {}
                    Err(e) => return Err(e),
                }
                if full {
                    return Err(limit());
                }
                tokio::task::spawn_blocking(crate::sidecars::require_remux_components)
                    .await
                    .map_err(|_| io_error())??;
                let r = self.0.db.insert(&r).await?;
                self.launch(r.clone())?;
                Ok(MediaReply::Job(r.job))
            }
            MediaRequest::Pause { id } => {
                let done = {
                    let _admission = self.0.admission.lock().await;
                    let map = self.0.active.lock().unwrap();
                    map.get(&id).map(|x| {
                        x.cancel.cancel();
                        x.done.clone()
                    })
                };
                if let Some(mut done) = done {
                    barrier(&mut done).await?;
                }
                let _admission = self.0.admission.lock().await;
                let mut r = self.0.db.load(id).await?;
                if !self.0.active.lock().unwrap().contains_key(&id)
                    && matches!(r.job.state.as_str(), "queued" | "running" | "remuxing")
                {
                    r.job.state = "interrupted".into();
                    self.0.db.save(&r).await?;
                }
                Ok(MediaReply::Job(r.job))
            }
            MediaRequest::Finish { id } => {
                let _admission = self.0.admission.lock().await;
                let mut r = self.0.db.load(id).await?;
                if r.live_end_ms.is_none() || r.job.segments == 0 {
                    return Err(Problem::new(
                        "media_live_required",
                        "Aún no hay una grabación en directo con segmentos confirmados",
                        "Espera el primer segmento de una emisión en directo",
                    ));
                }
                if r.sealed && r.job.state != "failed" {
                    return Ok(MediaReply::Job(r.job));
                }
                if matches!(r.job.state.as_str(), "failed" | "remuxing") {
                    return Err(Problem::new(
                        "media_finish_unavailable",
                        "La captura necesita atención antes de finalizar",
                        "Consulta el error y reintenta la etapa pendiente",
                    ));
                }
                let done = self.0.active.lock().unwrap().get(&id).map(|task| {
                    task.cancel.cancel();
                    task.done.clone()
                });
                if let Some(mut done) = done {
                    barrier(&mut done).await?;
                    r = self.0.db.load(id).await?;
                }
                if r.sealed {
                    return Ok(MediaReply::Job(r.job));
                }
                if r.job.state == "failed" || self.0.shutdown.is_cancelled() {
                    return Err(paused());
                }
                if self.0.active.lock().unwrap().len() >= 8 {
                    return Err(limit());
                }
                r.sealed = true;
                r.final_state = if r.job.gaps == 0 {
                    "stopped"
                } else {
                    "incomplete"
                }
                .into();
                r.job.state = "queued".into();
                r.job.error = None;
                self.0.db.save(&r).await?;
                self.launch(r.clone())?;
                Ok(MediaReply::Job(r.job))
            }
            MediaRequest::Resume { id } => {
                let _admission = self.0.admission.lock().await;
                let mut r = self.0.db.load(id).await?;
                if matches!(
                    r.job.state.as_str(),
                    "completed" | "stopped" | "limited" | "incomplete"
                ) {
                    return Ok(MediaReply::Job(r.job));
                }
                let running = self
                    .0
                    .active
                    .lock()
                    .unwrap()
                    .get(&id)
                    .map(|v| v.done.clone());
                if let Some(mut done) = running {
                    if matches!(r.job.state.as_str(), "failed" | "paused") {
                        barrier(&mut done).await?;
                    } else {
                        return Ok(MediaReply::Job(r.job));
                    }
                }
                if self.0.shutdown.is_cancelled() {
                    return Err(paused());
                }
                if self.0.active.lock().unwrap().len() >= 8 {
                    return Err(limit());
                }
                r.job.state = "queued".into();
                r.job.error = None;
                self.0.db.save(&r).await?;
                self.launch(r.clone())?;
                Ok(MediaReply::Job(r.job))
            }
            MediaRequest::Read { id, offset, length } => {
                let _slot = self.0.reads.try_acquire().map_err(|_| {
                    Problem::new(
                        "media_read_busy",
                        "Hay dos consultas de región en curso",
                        "Espera a que concluya una consulta y vuelve a intentarlo",
                    )
                })?;
                if length == 0 || length > 65536 {
                    return Err(limit());
                }
                let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
                loop {
                    let r = self.0.db.load(id).await?;
                    let stage = self.0.root.join(r.stage_id.to_string());
                    r.check_stage(&stage).await?;
                    let entries = self.0.db.entries(id).await?;
                    if let Some(region) =
                        worker::region(&stage, &r, &entries, offset, length).await?
                    {
                        return Ok(MediaReply::Region(region));
                    }
                    if stop.is_cancelled()
                        || tokio::time::Instant::now() >= deadline
                        || !matches!(r.job.state.as_str(), "queued" | "running" | "remuxing")
                    {
                        return Err(Problem::new(
                            "media_region_unavailable",
                            "La región solicitada aún no está confirmada",
                            "Consulta el progreso y vuelve a solicitar un tramo MPEG-TS disponible",
                        ));
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    }
}
