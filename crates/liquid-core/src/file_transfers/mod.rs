//! Profile-owned FTP, FTPS and SFTP with durable checkpoints and explicit trust.
mod disk;
mod store;
mod transport;
mod worker;
use crate::{engine::Engine, providers::ProviderService};
use liquid_protocol::{Problem, Uuid, file_transfers::*};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use store::{Record, Spec, Store};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;
use url::Url;

fn err(code: &str, text: &str, recovery: &str) -> Problem {
    Problem::new(code, text, recovery)
}
fn invalid() -> Problem {
    err(
        "file_input",
        "Los parámetros de la descarga no son válidos",
        "Revisa el protocolo, la ruta, los límites y la autenticación",
    )
}
fn storage() -> Problem {
    err(
        "file_storage",
        "No se pudo confirmar el archivo o su registro",
        "Comprueba espacio, permisos e integridad del perfil",
    )
}
fn changed() -> Problem {
    err(
        "file_identity_changed",
        "El parcial o la representación no coincide con el registro",
        "Conserva el parcial y revisa la referencia antes de reiniciar",
    )
}
fn missing() -> Problem {
    err(
        "file_job_missing",
        "El trabajo está retirado o no existe",
        "Consulta la lista de transferencias",
    )
}
fn paused() -> Problem {
    err(
        "file_paused",
        "La operación está en pausa",
        "Consulta el punto durable y reanuda",
    )
}
fn capacity() -> Problem {
    err(
        "file_limit",
        "Se alcanzó el presupuesto de sesiones, trabajos o bytes",
        "Revisa los límites, pausa una sesión o retira registros terminados",
    )
}
fn platform() -> Problem {
    err(
        "file_platform",
        "La publicación por handle requiere un adaptador verificado en esta plataforma",
        "Consulta el diagnóstico de protocolos de archivos",
    )
}
fn digest(h: &Sha256) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(64);
    for b in h.clone().finalize() {
        write!(s, "{b:02x}").expect("writing to String");
    }
    s
}
struct Active {
    cancel: CancellationToken,
    task: tokio::task::JoinHandle<Result<(), Problem>>,
}
struct Inner {
    db: Store,
    engine: Engine,
    providers: ProviderService,
    dir: PathBuf,
    active: Mutex<HashMap<Uuid, Active>>,
    closing: AtomicBool,
}
#[derive(Clone)]
pub struct FileTransferService(Arc<Inner>);
impl FileTransferService {
    pub fn open(
        profile: &Path,
        engine: &Engine,
        providers: ProviderService,
    ) -> Result<Self, Problem> {
        let dir = profile.join("file-protocol");
        let mut options = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            options.mode(0o700);
        }
        #[cfg(not(unix))]
        let _ = &mut options;
        match options.create(&dir) {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(_) => return Err(storage()),
        }
        let m = dir.symlink_metadata().map_err(|_| storage())?;
        if !m.is_dir() {
            return Err(storage());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if m.mode() & 0o077 != 0 {
                return Err(storage());
            }
        }
        let db = Store::open(&dir)?;
        Ok(Self(Arc::new(Inner {
            db,
            engine: engine.clone(),
            providers,
            dir,
            active: Mutex::default(),
            closing: AtomicBool::new(false),
        })))
    }
    fn launch(&self, record: Record, active: &mut HashMap<Uuid, Active>) {
        let cancel = CancellationToken::new();
        let token = cancel.clone();
        let me = self.clone();
        let id = record.job.id;
        let task = self
            .0
            .engine
            .background
            .files
            .spawn(async move { worker::run(&me, record, token).await });
        active.insert(id, Active { cancel, task });
    }
    pub async fn pause_all(&self) -> Result<(), Problem> {
        let mut active = self.0.active.lock().await;
        for worker in active.values() {
            worker.cancel.cancel()
        }
        let mut failure = None;
        for (_, w) in active.drain() {
            if let Err(e) = w.task.await.map_err(|_| storage()).and_then(|r| r) {
                failure = Some(e)
            }
        }
        failure.map_or(Ok(()), Err)
    }
    pub async fn shutdown(&self) {
        self.0.closing.store(true, Ordering::Release);
        let _ = self.pause_all().await;
    }
    pub async fn call(&self, req: FileTransferRequest) -> Result<FileTransferReply, Problem> {
        use FileTransferReply as R;
        use FileTransferRequest as Q;
        // Polls and pure lookups never wait behind a write/drain barrier.
        match req {
            Q::Capabilities => {
                if !cfg!(any(unix, windows)) {
                    return Err(platform());
                }
                return Ok(R::Capabilities(transport::capabilities(&self.0.dir).await?));
            }
            Q::List => return Ok(R::Jobs(self.0.db.list().await?)),
            Q::Status { id } => return Ok(R::Job(Box::new(self.0.db.load(id).await?.job))),
            _ => (),
        }
        let mut active = self.0.active.lock().await;
        active.retain(|_, w| !w.task.is_finished());
        if self.0.closing.load(Ordering::Acquire) {
            return Err(paused());
        }
        match req {
            Q::Start {
                request_id: id,
                source,
                output,
                expected_sha256,
                max_bytes,
            } => {
                if !cfg!(any(windows, target_os = "linux")) {
                    return Err(platform());
                }
                #[cfg(windows)]
                if !crate::publication_windows::valid_path(&output) {
                    return Err(invalid());
                }
                let url = transport::validate(&source)?;
                if id.is_nil()
                    || !output.is_absolute()
                    || output.file_name().is_none()
                    || output
                        .to_str()
                        .is_none_or(|s| s.len() > 4096 || s.chars().any(char::is_control))
                    || !(1..=(1u64 << 40)).contains(&max_bytes)
                {
                    return Err(invalid());
                }
                let expected_sha256 = expected_sha256
                    .as_deref()
                    .map(liquid_protocol::normalize_sha256)
                    .transpose()?;
                let spec = Spec {
                    source: *source,
                    output: output.clone(),
                    expected_sha256,
                    max_bytes,
                };
                if let Some(previous) = self.0.db.lookup(id).await? {
                    return if previous.spec == spec {
                        Ok(R::Job(Box::new(previous.job)))
                    } else {
                        Err(err(
                            "file_id_conflict",
                            "El ID identifica una solicitud distinta",
                            "Utiliza un ID nuevo",
                        ))
                    };
                }
                if active.len() >= 8 {
                    return Err(capacity());
                }
                let stage = disk::fresh_path(&output)?;
                let job = FileJob {
                    id,
                    state: FileState::Queued,
                    protocol: url.scheme().into(),
                    source: Some(format!(
                        "{}://{}:{}",
                        url.scheme(),
                        url.host().ok_or_else(invalid)?,
                        url.port_or_known_default()
                            .unwrap_or(if url.scheme() == "sftp" { 22 } else { 990 })
                    )),
                    placement: Default::default(),
                    durable_bytes: 0,
                    max_bytes,
                    output,
                    sha256: None,
                    reference_verified: false,
                    resume_with_reference: spec.expected_sha256.is_some(),
                    error: None,
                };
                let (r, new) = self
                    .0
                    .db
                    .insert(Record {
                        spec,
                        job: job.clone(),
                        stage,
                        identity: None,
                        prefix_sha: digest(&Sha256::new()),
                        restart: false,
                    })
                    .await?;
                let reply = r.job.clone();
                if new {
                    self.launch(r, &mut active)
                }
                Ok(R::Job(Box::new(reply)))
            }
            Q::Pause { id } => {
                if let Some(worker) = active.remove(&id) {
                    worker.cancel.cancel();
                    worker.task.await.map_err(|_| storage())??;
                }
                Ok(R::Job(Box::new(self.0.db.load(id).await?.job)))
            }
            Q::Resume { id } | Q::Restart { id } => {
                if !cfg!(any(windows, target_os = "linux")) {
                    return Err(platform());
                }
                let restart = matches!(req, Q::Restart { .. });
                let mut r = self.0.db.load(id).await?;
                if active.contains_key(&id) || r.job.state == FileState::Completed {
                    return Ok(R::Job(Box::new(r.job)));
                }
                if active.len() >= 8 {
                    return Err(capacity());
                }
                if r.job.state == FileState::Ready && restart {
                    return Err(err(
                        "file_publication_ready",
                        "El contenido ya está preparado para publicar",
                        "Reanuda la publicación sin volver a transferir",
                    ));
                }
                if r.job.state != FileState::Ready
                    && r.job.durable_bytes > 0
                    && !restart
                    && !r.restart
                    && r.spec.expected_sha256.is_none()
                {
                    return Err(err(
                        "file_restart_required",
                        "El parcial carece de una referencia SHA-256 independiente",
                        "Revisa el trabajo y reinicia desde cero",
                    ));
                }
                if !restart
                    && r.job
                        .error
                        .as_ref()
                        .is_some_and(|e| e.code == "file_sha256_mismatch")
                {
                    return Err(err(
                        "file_restart_required",
                        "La verificación del archivo completo falló",
                        "Revisa la referencia y reinicia desde cero",
                    ));
                }
                // Preserve an explicit restart whose truncation was interrupted by daemon exit.
                r.restart |= restart;
                if r.job.state != FileState::Ready {
                    r.job.state = FileState::Queued;
                }
                r.job.error = None;
                self.0.db.save(&r).await?;
                let reply = r.job.clone();
                self.launch(r, &mut active);
                Ok(R::Job(Box::new(reply)))
            }
            Q::Retire { id } => {
                if active.contains_key(&id) {
                    return Err(err(
                        "file_active",
                        "El trabajo continúa activo",
                        "Páusalo antes de retirarlo",
                    ));
                }
                let partial = self.0.db.retire(id).await?;
                Ok(R::Retired { id, partial })
            }
            _ => unreachable!(),
        }
    }
}
#[cfg(test)]
mod tests;
