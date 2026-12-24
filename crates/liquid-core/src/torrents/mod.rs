//! Profile-owned BitTorrent jobs. The engine owns admission; libtorrent owns pieces, peer
//! selection, verification and fastresume. Only typed control receipts cross local IPC.
mod backend;
mod disk;
use backend::TorrentBackend;
mod store;
#[cfg(all(test, any(target_os = "linux", windows)))]
mod tests;
use crate::engine::Engine;
use liquid_protocol::{Problem, Uuid, torrents::*};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use store::{Record, Store};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

fn err(code: &str) -> Problem {
    let (code, msg, action) = match code {
        "torrent_schema" => (
            "torrent_schema",
            "El catálogo torrent tiene una versión incompatible",
            "Abre el perfil con la versión de Liquid que lo creó",
        ),
        "torrent_backend_missing" | "torrent_backend_version" if cfg!(windows) => (
            "torrent_backend_missing",
            "Se requiere CPython 3.12 x64 y el módulo autorizado de libtorrent 2.1.3",
            "Revisa el directorio de auxiliares y el SHA-256 de Python",
        ),
        "torrent_backend_missing" | "torrent_backend_version" => (
            "torrent_backend_missing",
            "Se requiere libtorrent-rasterbar 2.0.11 para Python de sistema",
            "En Debian instala python3-libtorrent y consulta los componentes",
        ),
        "torrent_backend_failed" => (
            "torrent_backend_failed",
            "El componente torrent se interrumpió",
            "Revisa el estado del componente y reanuda para verificar las piezas",
        ),
        "torrent_platform" => (
            "torrent_platform",
            "La publicación torrent requiere Linux o Windows con el módulo compatible",
            "Consulta la matriz de plataformas",
        ),
        "torrent_metadata_timeout" | "torrent_no_progress" | "torrent_timeout" => (
            "torrent_no_progress",
            "El swarm no ha entregado metadatos o piezas dentro del plazo",
            "Revisa trackers y peers y reanuda el trabajo",
        ),
        "torrent_budget_changed" => (
            "torrent_budget_changed",
            "El perfil ha cambiado el presupuesto del backend",
            "Reanuda con los límites actuales",
        ),
        "torrent_paused" => (
            "torrent_paused",
            "La operación torrent se ha pausado",
            "Reanuda el trabajo",
        ),
        "torrent_limit" => (
            "torrent_limit",
            "Se alcanzó un límite de tamaños, trabajos o peers",
            "Reduce el alcance o retira trabajos terminados",
        ),
        "torrent_busy" => (
            "torrent_busy",
            "El backend ya tiene trabajadores activos",
            "Espera o pausa otro trabajo",
        ),
        "torrent_selection" | "torrent_metadata_changed" => (
            "torrent_selection",
            "La selección no coincide con los archivos revisados",
            "Inspecciona y elige de nuevo los índices y el SHA-256",
        ),
        "torrent_tracker_required"
        | "torrent_tracker"
        | "torrent_private_peer"
        | "torrent_transport" => (
            "torrent_tracker",
            "Este swarm requiere trackers admitidos y política privada compatible",
            "Usa HTTP(S)/UDP; un swarm privado sólo admite peers del tracker. El magnet requiere tracker",
        ),
        "torrent_path" | "torrent_stage_changed" => (
            "torrent_stage_changed",
            "La ruta o el directorio privado de piezas no es seguro",
            "Conserva los datos y revisa las rutas del torrent",
        ),
        "torrent_destination" => (
            "torrent_destination",
            "No se puede publicar en el directorio de destino",
            "Elige un destino nuevo, sin archivos existentes",
        ),
        "torrent_recheck_failed" => (
            "torrent_recheck_failed",
            "El artefacto no supera la comprobación de integridad",
            "Conserva el archivo y vuelve a inspeccionar el trabajo",
        ),
        "torrent_missing" => (
            "torrent_missing",
            "No existe el trabajo torrent",
            "Actualiza la lista de trabajos",
        ),
        "torrent_state" => (
            "torrent_state",
            "El trabajo no admite esta operación ahora",
            "Inspecciona su estado y los controles disponibles",
        ),
        "torrent_conflict" => (
            "torrent_conflict",
            "El identificador ya pertenece a otra operación",
            "Revisa la solicitud o usa otro identificador",
        ),
        "torrent_storage" | "torrent_checkpoint" => (
            "torrent_storage",
            "No se pudo guardar el estado o las piezas",
            "Revisa espacio y permisos antes de reanudar",
        ),
        _ => (
            "torrent_metadata",
            "No se pudo ejecutar el plan BitTorrent",
            "Comprueba metadatos, versión del componente y límites",
        ),
    };
    Problem::new(code, msg, action)
}
fn storage() -> Problem {
    err("torrent_storage")
}
fn active_state(state: TorrentState) -> bool {
    matches!(
        state,
        TorrentState::Resolving
            | TorrentState::Checking
            | TorrentState::Downloading
            | TorrentState::Seeding
    )
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl Record {
    fn seed_allowance(&self, at: u64) -> Option<(u64, u64, u64)> {
        let selection = self.job.selection.as_ref()?;
        let deadline = self.seed_until?;
        let charged = self.seed_debit?;
        if !self.job.summary.available
            || at >= deadline
            || deadline - at > u64::from(selection.seed_seconds)
        {
            return None;
        }
        let max = self
            .job
            .summary
            .wanted
            .saturating_mul(u64::from(selection.seed_ratio_percent))
            / 100;
        let left = max.saturating_sub(charged);
        (left > 0).then_some((deadline, charged, left))
    }

    fn next_phase(&self, at: u64) -> TorrentState {
        if self.resume_phase == Some(TorrentState::Checking)
            || (self.published_events && !self.job.summary.available)
        {
            // Resuming a local audit cannot authorize a network session.
            TorrentState::Checking
        } else if self.job.summary.available {
            if self.seed_allowance(at).is_some() {
                TorrentState::Seeding
            } else {
                TorrentState::Completed
            }
        } else if self.job.metadata.is_none() {
            TorrentState::Resolving
        } else {
            TorrentState::Downloading
        }
    }
}

struct Worker {
    cancel: CancellationToken,
    done: watch::Receiver<Option<Result<(), Problem>>>,
}

async fn wait_for_save(
    mut done: watch::Receiver<Option<Result<(), Problem>>>,
) -> Result<(), Problem> {
    let result = done
        .wait_for(Option::is_some)
        .await
        .map_err(|_| storage())?;
    result.as_ref().ok_or_else(storage)?.clone()
}
struct Inner {
    store: Store,
    engine: Engine,
    control: tokio::sync::Mutex<()>,
    active: Mutex<HashMap<Uuid, Worker>>,
    closing: CancellationToken,
    probe: tokio::sync::Semaphore,
}
#[derive(Clone)]
pub struct TorrentService(Arc<Inner>);
impl TorrentService {
    pub fn open(profile: &Path, engine: &Engine) -> Result<Self, Problem> {
        let root = profile.join("torrents");
        if !root.try_exists().map_err(|_| storage())? {
            #[cfg(unix)]
            let created = {
                use std::os::unix::fs::DirBuilderExt;
                std::fs::DirBuilder::new().mode(0o700).create(&root)
            };
            #[cfg(not(unix))]
            let created = std::fs::create_dir(&root);
            created.map_err(|_| storage())?;
        }
        if !std::fs::symlink_metadata(&root)
            .map_err(|_| storage())?
            .is_dir()
        {
            return Err(storage());
        }
        Ok(Self(Arc::new(Inner {
            store: Store::open(&root)?,
            engine: engine.clone(),
            control: Default::default(),
            active: Default::default(),
            closing: CancellationToken::new(),
            probe: tokio::sync::Semaphore::new(1),
        })))
    }
    pub async fn pause_all(&self) -> Result<(), Problem> {
        let _control = self.0.control.lock().await;
        let workers = {
            let map = self.0.active.lock().map_err(|_| storage())?;
            map.values()
                .map(|w| {
                    w.cancel.cancel();
                    w.done.clone()
                })
                .collect::<Vec<_>>()
        };
        let mut saved = Ok(());
        for w in workers {
            saved = saved.and(wait_for_save(w).await);
        }
        saved
    }
    pub async fn shutdown(&self) {
        self.0.closing.cancel();
        let _ = self.pause_all().await;
    }
    async fn record(&self, id: Uuid) -> Result<Record, Problem> {
        self.0
            .store
            .get(id)
            .await?
            .ok_or_else(|| err("torrent_missing"))
    }
    fn free_slot(&self) -> Result<(), Problem> {
        if self.0.active.lock().map_err(|_| storage())?.len() >= 2 {
            return Err(err("torrent_busy"));
        }
        Ok(())
    }
    async fn view(&self, row: Record) -> Result<TorrentReply, Problem> {
        let root = self.0.store.0.clone();
        let job = tokio::task::spawn_blocking(move || {
            let mut row = row;
            disk::latest_progress(&root, &mut row)?;
            Ok::<_, Problem>(row.job)
        })
        .await
        .map_err(|_| storage())??;
        Ok(TorrentReply::Job(Box::new(job)))
    }
    async fn launch(&self, mut row: Record, state: TorrentState) -> Result<TorrentReply, Problem> {
        self.free_slot()?;
        if self
            .0
            .active
            .lock()
            .map_err(|_| storage())?
            .contains_key(&row.job.summary.id)
        {
            return Err(err("torrent_busy"));
        }
        row.job.summary.state = state;
        row.resume_phase = Some(state);
        row.job.error = None;
        self.0.store.update(&row).await?;
        let id = row.job.summary.id;
        let reply = TorrentReply::Job(Box::new(row.job.clone()));
        let cancel = self.0.closing.child_token();
        let (done, rx) = watch::channel(None);
        self.0.active.lock().map_err(|_| storage())?.insert(
            id,
            Worker {
                cancel: cancel.clone(),
                done: rx,
            },
        );
        let service = self.clone();
        self.0.engine.background.torrents.spawn(async move {
            let result = service.run(&mut row, &cancel).await;
            if let Err(problem) = result {
                row.job.summary.state = if problem.code == "torrent_paused"
                    || problem.code == "torrent_budget_changed"
                {
                    TorrentState::Paused
                } else {
                    TorrentState::Failed
                };
                if problem.code == "torrent_recheck_failed" {
                    row.job.summary.available = false;
                }
                row.job.error = Some(problem.code);
            }
            if matches!(
                row.job.summary.state,
                TorrentState::Ready | TorrentState::Completed
            ) {
                row.resume_phase = None;
            }
            let saved = service.0.store.update(&row).await;
            if let Ok(mut map) = service.0.active.lock() {
                map.remove(&id);
            }
            let _ = done.send(Some(saved));
        });
        Ok(reply)
    }
    async fn run(&self, row: &mut Record, cancel: &CancellationToken) -> Result<(), Problem> {
        let stage = disk::stage(&self.0.store.0, row)?;
        let lease = self
            .0
            .engine
            .external_job_permit(cancel)
            .await
            .map_err(|p| {
                if cancel.is_cancelled() {
                    err("torrent_paused")
                } else {
                    p
                }
            })?;
        let sel = row.job.selection.as_ref();
        let output = sel.map_or(stage.as_path(), |s| s.output.as_path());
        let writers = self
            .0
            .engine
            .media_disk_writers(row.job.summary.id, &stage, output, cancel);
        let _writers = tokio::select! {
            biased;
            _=cancel.cancelled()=>return Err(err("torrent_paused")),
            _=lease.changed.cancelled()=>return Err(err("torrent_budget_changed")),
            result=writers=>result?,
        };
        if lease.changed.is_cancelled() {
            return Err(err("torrent_budget_changed"));
        }
        let (mut down, mut up) = sel.map_or((262144_u64, 65536_u64), |s| {
            (u64::from(s.download_bps), u64::from(s.upload_bps))
        });
        if let Some(rate) = lease.rate {
            // Share the reserved external payload budget between the directions.
            if rate < 2048 {
                return Err(err("torrent_limit"));
            }
            up = up.min((rate / 4).max(1024));
            down = down.min(rate - up);
        }
        if row.job.summary.state == TorrentState::Resolving {
            let v = TorrentBackend::run(
                &stage,
                json!({"mode":"resolve","source":row.source,"down":down,"up":up}),
                cancel,
                &lease.changed,
            )
            .await?;
            row.job.metadata =
                Some(serde_json::from_value(v["metadata"].clone()).map_err(|_| storage())?);
            row.job.summary.state = TorrentState::Ready;
            return Ok(());
        }
        let sel = sel.cloned().ok_or_else(storage)?;
        if row.job.summary.state == TorrentState::Seeding {
            // The payload and outbox were already published atomically.
            // The worker rechecks staging pieces, never republishes a file.
            return self
                .seed(row, &stage, (down, up), cancel, &lease.changed)
                .await;
        }
        let check = row.job.summary.state == TorrentState::Checking;
        let wanted = row
            .job
            .metadata
            .as_ref()
            .ok_or_else(storage)?
            .files
            .iter()
            .filter(|f| sel.files.contains(&f.index))
            .map(|f| f.bytes)
            .sum::<u64>();
        let request =
            json!({"selection":sel,"down":down,"up":up,"mode":if check{"check"}else{"download"}});
        TorrentBackend::run(&stage, request, cancel, &lease.changed).await?;
        if check && !row.job.summary.available && !row.published_events {
            row.resume_phase = None;
            row.job.summary.state = TorrentState::Paused;
            return Ok(());
        }
        let copy = row.clone();
        let token = cancel.clone();
        let path = stage.clone();
        let files = tokio::task::spawn_blocking(move || disk::finish(&copy, &path, check, &token))
            .await
            .map_err(|_| storage())??;
        let mut published = row.clone();
        published.job.summary.available = true;
        published.job.summary.received = wanted;
        published.job.summary.wanted = wanted;
        if check {
            // An explicit audit never turns on networking. Retain the previous
            // authorization only for a subsequent explicit Resume.
            published.resume_phase = None;
            published.job.summary.state = if published.seed_allowance(now()).is_some() {
                published.resume_phase = Some(TorrentState::Seeding);
                TorrentState::Paused
            } else {
                TorrentState::Completed
            };
            *row = published;
            return Ok(());
        }

        if sel.seed_seconds > 0 && published.seed_until.is_none() {
            published.seed_until = Some(now().saturating_add(u64::from(sel.seed_seconds)));
            published.seed_debit = Some(0);
        }
        let seed = published.seed_allowance(now()).is_some();
        published.resume_phase = seed.then_some(TorrentState::Seeding);
        published.job.summary.state = if seed {
            TorrentState::Seeding
        } else {
            TorrentState::Completed
        };
        *row = self.0.store.publish(published, files).await?;
        if seed {
            self.seed(row, &stage, (down, up), cancel, &lease.changed)
                .await?;
        }
        Ok(())
    }

    async fn seed(
        &self,
        row: &mut Record,
        stage: &Path,
        (down, up): (u64, u64),
        cancel: &CancellationToken,
        changed: &CancellationToken,
    ) -> Result<(), Problem> {
        let Some((until, base, left)) = row.seed_allowance(now()) else {
            row.job.summary.state = TorrentState::Completed;
            return Ok(());
        };
        if cancel.is_cancelled() {
            return Err(err("torrent_paused"));
        }
        if changed.is_cancelled() {
            return Err(err("torrent_budget_changed"));
        }
        // Reserve before starting. A hard kill has no trustworthy final
        // counter, so it cannot restore permission to upload the same bytes.
        let mut reserved = row.clone();
        reserved.seed_debit = Some(base + left);
        self.0.store.update(&reserved).await?;
        let request = json!({
            "selection": row.job.selection, "mode": "seed", "down": down, "up": up,
            "seed_until": until, "seed_base": base, "upload_left": left,
        });
        // If the child never receives an executable request (missing
        // binding, cancellation during startup), the final state save can
        // safely return the reservation. After dispatch, require a receipt.
        let (receipt, interrupted) =
            TorrentBackend::run_report(stage, request, cancel, changed, || {
                row.seed_debit = reserved.seed_debit;
            })
            .await?;
        let uploaded = receipt["uploaded"].as_u64().ok_or_else(storage)?;
        row.seed_debit = Some(base.saturating_add(uploaded));
        if let Some(code) = interrupted {
            return Err(err(code));
        }
        if receipt["finished"] != true {
            return Err(err("torrent_checkpoint"));
        }
        row.seed_until = None;
        row.job.summary.state = TorrentState::Completed;
        Ok(())
    }
    pub async fn call(&self, request: TorrentRequest) -> Result<TorrentReply, Problem> {
        use TorrentRequest::*;
        match request {
            Capabilities => {
                let _slot = self
                    .0
                    .probe
                    .try_acquire()
                    .map_err(|_| err("torrent_busy"))?;
                let v = TorrentBackend::run(
                    &self.0.store.0,
                    json!({"mode":"probe"}),
                    &self.0.closing,
                    &self.0.closing,
                )
                .await?;
                return Ok(TorrentReply::Capabilities {
                    backend: "libtorrent-rasterbar".into(),
                    version: v["version"].as_str().ok_or_else(storage)?.into(),
                    license: "BSD-3-Clause".into(),
                    binding: v["binding"].as_str().ok_or_else(storage)?.to_owned(),
                    binding_sha256: v["binding_sha256"].as_str().ok_or_else(storage)?.to_owned(),
                });
            }
            Inspect { id } => return self.view(self.record(id).await?).await,
            List => return Ok(TorrentReply::Jobs(self.0.store.list().await?)),
            _ => (),
        }
        let _control = self.0.control.lock().await;
        if self.0.closing.is_cancelled() {
            return Err(err("torrent_paused"));
        }
        match request {
            Prepare { request_id, source } => {
                if request_id.is_nil()
                    || source.len() > 8192
                    || !source.starts_with("magnet:?") && !Path::new(&source).is_absolute()
                {
                    return Err(err("torrent_metadata"));
                }
                if let Some(r) = self.0.store.get(request_id).await? {
                    if r.source != source {
                        return Err(err("torrent_conflict"));
                    }
                    return self.view(r).await;
                }
                self.free_slot()?;
                let r = self.0.store.add(request_id, source).await?;
                self.launch(r, TorrentState::Resolving).await
            }
            Start { id, selection } => {
                let mut row = self.record(id).await?;
                if let Some(s) = &row.job.selection {
                    if s != &selection {
                        return Err(err("torrent_conflict"));
                    }
                    return self.view(row).await;
                }
                if row.job.summary.state != TorrentState::Ready {
                    return Err(err("torrent_state"));
                }
                validate(&row, &selection, &self.0.store.0)?;
                row.output_parent = Some(disk::identity(
                    selection.output.parent().ok_or_else(storage)?,
                )?);
                row.job.selection = Some(selection);
                self.launch(row, TorrentState::Downloading).await
            }
            Pause { id } => {
                let done = {
                    let map = self.0.active.lock().map_err(|_| storage())?;
                    map.get(&id).map(|w| {
                        w.cancel.cancel();
                        w.done.clone()
                    })
                };
                if let Some(rx) = done {
                    wait_for_save(rx).await?;
                }
                self.view(self.record(id).await?).await
            }
            Resume { id } => {
                let mut r = self.record(id).await?;
                if active_state(r.job.summary.state)
                    || matches!(
                        r.job.summary.state,
                        TorrentState::Ready | TorrentState::Completed
                    )
                {
                    return self.view(r).await;
                }
                let state = r.next_phase(now());
                if state == TorrentState::Completed {
                    r.job.summary.state = state;
                    r.resume_phase = None;
                    r.job.error = None;
                    self.0.store.update(&r).await?;
                    return self.view(r).await;
                }
                self.launch(r, state).await
            }
            Recheck { id } => {
                let r = self.record(id).await?;
                if active_state(r.job.summary.state) || r.job.selection.is_none() {
                    return Err(err("torrent_state"));
                }
                self.launch(r, TorrentState::Checking).await
            }
            Retire { id } => {
                self.0.store.retire(id).await?;
                Ok(TorrentReply::Retired { id })
            }
            _ => unreachable!(),
        }
    }
}

fn validate(row: &Record, s: &Selection, root: &Path) -> Result<(), Problem> {
    let meta = row.job.metadata.as_ref().ok_or_else(storage)?;
    if s.snapshot != meta.snapshot
        || s.files.is_empty()
        || s.files.len() > meta.files.len()
        || s.files
            .iter()
            .enumerate()
            .any(|(n, id)| s.files[..n].contains(id) || !meta.files.iter().any(|f| f.index == *id))
    {
        return Err(err("torrent_selection"));
    }
    if s.peers.len() > 8
        || s.peers
            .iter()
            .any(|p| p.port() == 0 || p.ip().is_multicast() || p.ip().is_unspecified())
        || meta.private && (!s.peers.is_empty() || meta.trackers == 0)
    {
        return Err(err("torrent_tracker"));
    }
    if !(1..=32).contains(&s.max_peers)
        || !(1024..=64 << 20).contains(&s.download_bps)
        || !(1024..=8 << 20).contains(&s.upload_bps)
        || s.seed_seconds > 86400
        || s.seed_ratio_percent > 1000
        || (s.seed_seconds > 0 && s.seed_ratio_percent == 0)
    {
        return Err(err("torrent_limit"));
    }
    let parent = s
        .output
        .parent()
        .ok_or_else(|| err("torrent_destination"))?;
    let profile = root.parent().ok_or_else(storage)?;
    #[cfg(windows)]
    let unsafe_parent = {
        let pins = crate::publication_windows::pin_directory(parent)
            .map_err(|_| err("torrent_destination"))?;
        let profile = disk::identity(profile)?;
        !crate::publication_windows::valid_path(&s.output)
            || pins
                .iter()
                .any(|f| match crate::file_identity::identify(f) {
                    Ok(crate::file_identity::LocalFileIdentity::Windows { volume, id }) => {
                        (volume, id) == profile
                    }
                    _ => true,
                })
    };
    #[cfg(not(windows))]
    let unsafe_parent =
        parent.canonicalize().ok().as_deref() != Some(parent) || parent.starts_with(profile);
    if !s.output.is_absolute()
        || s.output.as_os_str().len() > 4096
        || s.output.file_name().is_none()
        || unsafe_parent
        || std::fs::symlink_metadata(&s.output).is_ok()
    {
        return Err(err("torrent_destination"));
    }
    Ok(())
}
