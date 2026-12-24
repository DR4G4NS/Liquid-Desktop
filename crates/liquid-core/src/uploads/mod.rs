//! Recoverable uploads are stages over an existing local artifact. HTTP jobs,
//! downloaded files and Library entries are never modified by this service.
mod disk;
mod links;
mod remote;
mod sign;
mod store;
mod transfer;
use crate::{
    engine::Engine,
    providers::ProviderService,
    scheduler::{PayloadBody, ResourcePermit, ScopeKey},
};
use liquid_protocol::{
    Problem, Uuid, providers::SecretToken, queues::GENERAL_QUEUE_ID, uploads::*,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::{Semaphore, watch};
use tokio_util::sync::CancellationToken;
use url::Url;
fn problem(c: &str, m: &str, a: &str) -> Problem {
    Problem::new(c, m, a)
}
fn invalid() -> Problem {
    problem(
        "upload_invalid",
        "La configuración de subida no es válida",
        "Revisa destino, cuenta, ruta de objeto, región y referencia SHA-256",
    )
}
fn conflict() -> Problem {
    problem(
        "upload_conflict",
        "El recurso o la operación ya existe con otra identidad",
        "Revisa el destino y usa una clave de objeto nueva",
    )
}
fn changed() -> Problem {
    problem(
        "upload_changed",
        "La identidad o el contenido del archivo ha cambiado",
        "Conserva el archivo e inicia una nueva etapa con su referencia actual",
    )
}
fn limit() -> Problem {
    problem(
        "upload_limit",
        "Se alcanzó un límite de memoria, tamaño o registros",
        "Retira registros terminados o elige un archivo de hasta 2 GiB",
    )
}
fn local() -> Problem {
    problem(
        "upload_local",
        "No se pudo leer un archivo regular de origen",
        "Comprueba la ruta absoluta, permisos y tamaño",
    )
}
fn network() -> Problem {
    problem(
        "upload_network",
        "No se pudo confirmar la respuesta del destino",
        "Comprueba el servidor y reanuda el trabajo por su identificador",
    )
}
fn missing() -> Problem {
    problem(
        "upload_missing",
        "No existe el destino o la etapa solicitada",
        "Actualiza la lista del perfil",
    )
}
fn busy() -> Problem {
    problem(
        "upload_busy",
        "La etapa o sus recursos están ocupados",
        "Consulta su estado y vuelve a intentarlo",
    )
}
fn paused() -> Problem {
    problem(
        "upload_paused",
        "La etapa de subida se ha detenido",
        "Reanuda el mismo trabajo para continuar",
    )
}
fn check(stop: &CancellationToken) -> Result<(), Problem> {
    if stop.is_cancelled() {
        Err(paused())
    } else {
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Record {
    job: UploadJob,
    expected: Option<String>,
    identity: Option<disk::Identity>,
    stage: Uuid,
    multipart: Option<String>,
    parts: Vec<String>,
    initiating: bool,
    attempted: bool,
    publishing: bool,
    published: bool,
    dav_tag: Option<String>,
    remote_etag: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct LinkRecord {
    info: ShareLink,
    alias: String,
    #[serde(default)]
    verified_etag: Option<String>,
    start: i64,
    ttl: u32,
}
struct Running {
    stop: CancellationToken,
    done: watch::Receiver<bool>,
}
struct Inner {
    store: store::Store,
    engine: Engine,
    providers: ProviderService,
    http: reqwest::Client,
    active: Mutex<HashMap<Uuid, Running>>,
    admit: tokio::sync::Mutex<()>,
    links: Semaphore,
    stop: CancellationToken,
}
#[derive(Clone)]
pub struct UploadService(Arc<Inner>);
fn bounded(s: &str, n: usize) -> bool {
    !s.is_empty() && s.len() <= n && !s.chars().any(char::is_control)
}
fn valid_key(key: &str) -> bool {
    bounded(key, 768)
        && !key.contains('\\')
        && key
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != ".." && !p.starts_with(".liquid-"))
}
fn validate_dest(d: &mut Destination) -> Result<(), Problem> {
    let url = Url::parse(&d.base).map_err(|_| invalid())?;
    let secure = url.scheme() == "https"
        || (url.scheme() == "http"
            && url
                .host_str()
                .and_then(|h| h.trim_matches(['[', ']']).parse::<std::net::IpAddr>().ok())
                .is_some_and(|h| h.is_loopback()));
    if !secure
        || !bounded(&d.base, 2048)
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !bounded(&d.label, 96)
        || !bounded(&d.username, 128)
        || d.username.contains(':')
        || d.account.is_nil()
        || d.id.is_nil()
    {
        return Err(invalid());
    }
    if !url
        .path()
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"/._~-".contains(&b))
    {
        return Err(invalid());
    }
    match d.backend {
        Backend::S3 => {
            if !d.region.as_deref().is_some_and(|r| {
                bounded(r, 64) && r.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            }) || url.path().trim_matches('/').is_empty()
                || !d
                    .username
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
            {
                return Err(invalid());
            }
        }
        Backend::Webdav => {
            if d.region.is_some() || d.allow_links {
                return Err(invalid());
            }
        }
    }
    d.base = url.to_string().trim_end_matches('/').to_owned();
    Ok(())
}
impl UploadService {
    pub async fn open(
        profile: &Path,
        engine: Engine,
        providers: ProviderService,
    ) -> Result<Self, Problem> {
        let http = reqwest::Client::builder()
            .no_proxy()
            .pool_idle_timeout(Duration::from_secs(30))
            .pool_max_idle_per_host(2)
            .http2_adaptive_window(false)
            .http2_initial_stream_window_size(128 * 1024)
            .http2_initial_connection_window_size(512 * 1024)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(7))
            .read_timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| network())?;
        Ok(Self(Arc::new(Inner {
            store: store::Store::open(profile).await?,
            engine,
            providers,
            http,
            active: Mutex::default(),
            admit: Default::default(),
            links: Semaphore::new(1),
            stop: CancellationToken::new(),
        })))
    }
    pub async fn shutdown(&self) {
        self.0.stop.cancel();
        let _ = self.pause_all().await;
    }
    pub async fn pause_all(&self) -> Result<(), Problem> {
        let _gate = self.0.admit.lock().await;
        let all: Vec<_> = self
            .0
            .active
            .lock()
            .expect("upload map")
            .values()
            .map(|a| {
                a.stop.cancel();
                a.done.clone()
            })
            .collect();
        for mut done in all {
            let _ = done.wait_for(|d| *d).await;
        }
        Ok(())
    }
    async fn acquire(
        &self,
        id: Uuid,
        d: &Destination,
        path: &Path,
        stop: &CancellationToken,
    ) -> Result<(ResourcePermit, Arc<PayloadBody>), Problem> {
        let (budget, limiter) = self.0.engine.backend_budget();
        let mut req = self.0.engine.backend_admission(
            id,
            &Url::parse(&d.base).map_err(|_| invalid())?,
            path,
            3,
            0,
        )?;
        req.provider = Some(req.host);
        req.account = Some(ScopeKey(d.account));
        let host = req.host;
        let permit = budget.acquire(req, stop).await.map_err(|_| busy())?;
        let body = limiter
            .register_body(host, ScopeKey(id), ScopeKey(GENERAL_QUEUE_ID), None)
            .map_err(|_| busy())?;
        Ok((permit, body))
    }
    fn launch(&self, mut r: Record, abort: bool, confirm: bool) -> Result<(), Problem> {
        let id = r.job.id;
        let token = self.0.stop.child_token();
        check(&token)?;
        let (done, wait) = watch::channel(false);
        {
            let mut active = self.0.active.lock().expect("upload map");
            if active.contains_key(&id) || active.len() >= 4 {
                return Err(busy());
            }
            active.insert(
                id,
                Running {
                    stop: token.clone(),
                    done: wait,
                },
            );
        }
        let service = self.clone();
        let observer = self.clone();
        let task = self.0.engine.background.uploads.spawn(async move {
            let outcome = async {
                let _job = service.0.engine.backend_job_permit(&token).await?;
                let dest = service.0.store.dest(r.job.destination).await?;
                let (_budget, debit) = service.acquire(id, &dest, &r.job.source, &token).await?;
                let rem = remote::Remote {
                    d: &dest,
                    service: &service,
                    stop: &token,
                    debit,
                };
                if abort {
                    transfer::abort(&rem, &mut r).await?;
                    if r.job.state != UploadState::Complete {
                        r.job.state = UploadState::Cancelled;
                    }
                    r.job.error = None;
                    service.0.store.save(&r).await
                } else {
                    r.job.state = UploadState::Running;
                    r.job.error = None;
                    service.0.store.save(&r).await?;
                    transfer::execute(&service, &rem, &mut r, confirm).await
                }
            }
            .await;
            if let Err(e) = outcome {
                r.job.state = if abort {
                    UploadState::AbortPending
                } else if token.is_cancelled() {
                    UploadState::Paused
                } else {
                    UploadState::Failed
                };
                r.job.error = (!token.is_cancelled() || abort).then_some(e);
                service.0.store.save(&r).await?;
            }
            Ok::<(), Problem>(())
        });
        tokio::spawn(async move {
            if !matches!(task.await, Ok(Ok(())))
                && let Ok(mut row) = observer.0.store.record(id).await
            {
                row.job.state = UploadState::Interrupted;
                row.job.error = Some(problem(
                    "upload_worker",
                    "El trabajador se interrumpió",
                    "Reanuda desde el último recibo",
                ));
                let _ = observer.0.store.save(&row).await;
            }
            let mut map = observer.0.active.lock().expect("upload map");
            map.remove(&id);
            done.send_replace(true);
        });
        Ok(())
    }
    async fn pause_id(&self, id: Uuid) {
        let wait = self.0.active.lock().expect("upload map").get(&id).map(|a| {
            a.stop.cancel();
            a.done.clone()
        });
        if let Some(mut w) = wait {
            let _ = w.wait_for(|d| *d).await;
        }
    }
    pub async fn call(&self, request: UploadRequest) -> Result<UploadReply, Problem> {
        check(&self.0.stop)?;
        match request {
            UploadRequest::Destinations => {
                Ok(UploadReply::Destinations(self.0.store.dests().await?))
            }
            UploadRequest::Jobs => Ok(UploadReply::Jobs(self.0.store.jobs().await?)),
            UploadRequest::Status { id } => {
                Ok(UploadReply::Job(self.0.store.record(id).await?.job))
            }
            UploadRequest::Links => {
                let now = jiff::Timestamp::now().as_second();
                let mut links = self.0.store.links().await?;
                for link in &mut links {
                    if link.state == "active" && link.expires_unix <= now {
                        link.state = "expired".into();
                    }
                }
                Ok(UploadReply::Links(links))
            }
            UploadRequest::PublishLink { .. }
            | UploadRequest::RevealLink { .. }
            | UploadRequest::RevokeLink { .. } => links::run(self, request).await,
            command => {
                let _gate = self.0.admit.lock().await;
                check(&self.0.stop)?;
                self.mutate(command).await
            }
        }
    }
    async fn mutate(&self, command: UploadRequest) -> Result<UploadReply, Problem> {
        match command {
            UploadRequest::AddDestination { mut destination } => {
                validate_dest(&mut destination)?;
                self.0.store.add_dest(destination.clone()).await?;
                Ok(UploadReply::Destination(destination))
            }
            UploadRequest::RemoveDestination { id } => {
                self.0.store.remove_dest(id).await?;
                Ok(UploadReply::Removed { id })
            }
            UploadRequest::Retire { id } => {
                if self.0.active.lock().expect("upload map").contains_key(&id) {
                    return Err(busy());
                }
                self.0.store.retire(id).await?;
                Ok(UploadReply::Removed { id })
            }
            UploadRequest::Start {
                request_id,
                destination,
                source,
                key,
                expected_sha256,
            } => {
                if request_id.is_nil()
                    || !source.is_absolute()
                    || source.to_str().is_none_or(|s| !bounded(s, 4096))
                    || !valid_key(&key)
                {
                    return Err(invalid());
                }
                let expected = expected_sha256
                    .map(|s| liquid_protocol::normalize_sha256(&s))
                    .transpose()?;
                let configured = self.0.store.dest(destination).await?;
                let (mut r, new) = self
                    .0
                    .store
                    .insert(Record {
                        job: UploadJob {
                            id: request_id,
                            destination,
                            source,
                            key,
                            state: UploadState::Queued,
                            can_publish_link: configured.allow_links,
                            bytes: 0,
                            checkpoint_bytes: 0,
                            local_sha256: None,
                            remote_sha256: None,
                            error: None,
                        },
                        expected,
                        identity: None,
                        stage: Uuid::new_v4(),
                        parts: vec![],
                        multipart: None,
                        initiating: false,
                        attempted: false,
                        publishing: false,
                        published: false,
                        dav_tag: None,
                        remote_etag: None,
                    })
                    .await?;
                if new && let Err(e) = self.launch(r.clone(), false, false) {
                    r.job.state = UploadState::Paused;
                    r.job.error = Some(e);
                    self.0.store.save(&r).await?
                }
                Ok(UploadReply::Job(r.job))
            }
            UploadRequest::Pause { id } => {
                self.pause_id(id).await;
                Ok(UploadReply::Job(self.0.store.record(id).await?.job))
            }
            UploadRequest::Abort { id }
            | UploadRequest::Resume { id }
            | UploadRequest::ConfirmRemote { id } => {
                let abort = matches!(command, UploadRequest::Abort { .. });
                let confirm = matches!(command, UploadRequest::ConfirmRemote { .. });
                if abort {
                    self.pause_id(id).await;
                }
                let mut r = self.0.store.record(id).await?;
                if matches!(r.job.state, UploadState::Complete | UploadState::Cancelled)
                    || self.0.active.lock().expect("upload map").contains_key(&id)
                {
                    return Ok(UploadReply::Job(r.job));
                }
                if r.job.state == UploadState::AbortPending && !abort && !confirm {
                    return Err(conflict());
                }
                if confirm
                    && (!r.publishing
                        || !matches!(r.job.state, UploadState::Failed | UploadState::AbortPending))
                {
                    return Err(conflict());
                }
                if self.0.active.lock().expect("upload map").len() >= 4 {
                    return Err(busy());
                }
                r.job.state = if abort {
                    UploadState::AbortPending
                } else {
                    UploadState::Queued
                };
                r.job.error = None;
                self.0.store.save(&r).await?;
                self.launch(r.clone(), abort, confirm)?;
                Ok(UploadReply::Job(r.job))
            }
            _ => Err(invalid()),
        }
    }
}

#[cfg(test)]
mod tests;
