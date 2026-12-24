//! Authenticated, session-opt-in LAN sharing. The profile owns all transfer jobs.
mod discovery;
mod disk;
mod folder;
mod publication;
mod store;
mod transfer;
mod wire;
use crate::engine::Engine;
use liquid_protocol::{Problem, Uuid, sharing::*};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex as StdMutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::{
    net::TcpListener,
    sync::{Mutex, RwLock, Semaphore},
    task::{JoinHandle, JoinSet},
};
use tokio_util::sync::CancellationToken;
type Result<T> = std::result::Result<T, Problem>;
type Hash = [u8; 32];
const CHUNK: usize = 32768;
const MAX_FILE: u64 = 512 * 1024 * 1024;
fn now() -> Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|t| t.as_secs())
        .map_err(|_| io_error())
}
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(s, "{b:02x}").expect("write String");
    }
    s
}
fn forbidden_label_char(c: char) -> bool {
    c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
}
fn valid_id(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn problem(code: &str, msg: &str, action: &str) -> Problem {
    Problem::new(code, msg, action)
}
fn denied() -> Problem {
    problem(
        "sharing_denied",
        "La identidad o el permiso de este archivo no está vigente",
        "Compara las huellas y comprueba el emparejamiento, la revocación y la fecha de caducidad",
    )
}
fn limit() -> Problem {
    problem(
        "sharing_limit",
        "Se alcanzó un límite de equipos, archivos, tamaño u operaciones",
        "Revisa las transferencias activas y retira las que hayan terminado",
    )
}
fn bad() -> Problem {
    problem(
        "sharing_invalid",
        "Los datos de la operación LAN no son válidos",
        "Indica una dirección privada numérica y revisa los campos del formulario",
    )
}
fn stopped() -> Problem {
    problem(
        "sharing_paused",
        "La transferencia está en pausa",
        "Continúa el perfil y reanuda la recepción cuando quieras",
    )
}
fn changed() -> Problem {
    problem(
        "sharing_changed",
        "Cambió la identidad del archivo o de la solicitud",
        "Conserva el parcial y revisa el hash, los permisos y el destino",
    )
}
fn io_error() -> Problem {
    problem(
        "sharing_storage",
        "No se pudo comprobar o guardar el archivo de forma durable",
        "Comprueba el espacio, los permisos y el directorio del perfil",
    )
}
fn network() -> Problem {
    problem(
        "sharing_unreachable",
        "El equipo no respondió con el protocolo LAN de Liquid",
        "Comprueba la dirección privada, el puerto y si el otro usuario habilitó la escucha",
    )
}
fn platform() -> Problem {
    problem(
        "sharing_publication_unavailable",
        "La publicación verificada por handle aún no está disponible en esta plataforma",
        "Conserva el origen; utiliza una plataforma con publicación LAN verificada",
    )
}
struct Listening {
    address: SocketAddr,
    discovery: bool,
    cancel: CancellationToken,
    task: JoinHandle<()>,
}
struct Running {
    peer: String,
    cancel: CancellationToken,
    task: JoinHandle<()>,
}
struct Inner {
    profile: PathBuf,
    store: store::Store,
    identity: wire::Identity,
    engine: Engine,
    listen: Mutex<Option<Listening>>,
    jobs: Mutex<HashMap<Uuid, Running>>,
    pause: StdMutex<(bool, CancellationToken)>,
    auth: RwLock<()>,
    send_barrier: RwLock<()>,
    control: RwLock<()>,
    hashing: Semaphore,
    folder: Mutex<Option<folder::Draft>>,
    probes: Semaphore,
    closing: CancellationToken,
}
#[derive(Clone)]
pub struct SharingService(Arc<Inner>);
impl SharingService {
    pub async fn open(profile: &Path, engine: Engine) -> Result<Self> {
        let dir = profile.to_path_buf();
        let (store, identity) = tokio::task::spawn_blocking(move || store::Store::open(&dir))
            .await
            .map_err(|_| io_error())??;
        Ok(Self(Arc::new(Inner {
            profile: profile.to_owned(),
            store,
            identity,
            engine,
            listen: Mutex::default(),
            jobs: Mutex::default(),
            pause: StdMutex::new((false, CancellationToken::new())),
            auth: RwLock::new(()),
            send_barrier: RwLock::new(()),
            control: RwLock::new(()),
            hashing: Semaphore::new(1),
            folder: Mutex::default(),
            probes: Semaphore::new(2),
            closing: CancellationToken::new(),
        })))
    }
    pub async fn set_paused(&self, paused: bool) -> Result<()> {
        let _control = self.0.control.write().await;
        {
            let mut gate = self.0.pause.lock().map_err(|_| io_error())?;
            if gate.0 == paused {
                return Ok(());
            }
            if paused {
                gate.1.cancel()
            } else {
                gate.1 = CancellationToken::new()
            }
            gate.0 = paused;
        }
        if paused {
            let mut jobs = self.0.jobs.lock().await;
            for run in jobs.values() {
                run.cancel.cancel()
            }
            for (_, run) in jobs.drain() {
                run.task.await.map_err(|_| io_error())?
            }
            let _drain = self.0.send_barrier.write().await;
        }
        Ok(())
    }
    pub async fn pause_all(&self) -> Result<()> {
        self.set_paused(true).await
    }
    pub async fn shutdown(&self) {
        self.0.closing.cancel();
        let _ = self.pause_all().await;
        let _ = self.stop_listener().await;
    }
    fn token(&self) -> Result<CancellationToken> {
        let gate = self.0.pause.lock().map_err(|_| io_error())?;
        if gate.0 || self.0.closing.is_cancelled() {
            return Err(stopped());
        }
        Ok(gate.1.child_token())
    }
    async fn status(&self) -> Result<SharingReply> {
        let listener = self.0.listen.lock().await;
        Ok(SharingReply::Status(ShareStatus {
            fingerprint: self.0.identity.fingerprint.clone(),
            listening: listener.as_ref().map(|v| v.address),
            discovery: listener.as_ref().is_some_and(|v| v.discovery),
            paused: self.0.pause.lock().map_err(|_| io_error())?.0,
        }))
    }
    async fn listen(&self, addr: SocketAddr, discovery: bool) -> Result<()> {
        if !wire::private(addr.ip()) {
            return Err(bad());
        }
        let mut slot = self.0.listen.lock().await;
        if let Some(prev) = &*slot {
            if prev.address == addr && prev.discovery == discovery {
                return Ok(());
            }
            return Err(problem(
                "sharing_listening",
                "El perfil ya tiene un listener activo",
                "Detén la escucha antes de cambiar la dirección o el descubrimiento",
            ));
        }
        let listener = TcpListener::bind(addr).await.map_err(|_| network())?;
        let address = listener.local_addr().map_err(|_| network())?;
        let cancel = self.0.closing.child_token();
        let responder = match (discovery, address) {
            (true, SocketAddr::V4(a)) => Some(discovery::Responder::new(
                *a.ip(),
                a.port(),
                &self.0.identity.fingerprint,
            )?),
            _ => None,
        };
        let stop = cancel.clone();
        let this = self.clone();
        let task = tokio::spawn(async move {
            let incoming = this.accept(listener, discovery, stop.clone());
            if let Some(responder) = responder {
                tokio::join!(incoming, responder.run(stop));
            } else {
                incoming.await
            }
        });
        *slot = Some(Listening {
            address,
            discovery,
            cancel,
            task,
        });
        Ok(())
    }
    async fn accept(self, listener: TcpListener, discovery: bool, stop: CancellationToken) {
        let mut clients = JoinSet::new();
        loop {
            tokio::select! {biased;
                _=stop.cancelled()=>break,
                Some(_)=clients.join_next(),if !clients.is_empty()=>{},
                c=listener.accept()=>match c{
                    Ok((sock,addr)) if wire::private(addr.ip()) && clients.len()<8=>{
                        let this=self.clone();
                        let stop=stop.child_token();
                        clients.spawn(async move{
                            tokio::select!{biased;_=stop.cancelled()=>(),_=this.serve(sock,addr,discovery,&stop)=>()}
                        });
                    }
                    Ok(_)=>(),
                    Err(_)=>{tokio::time::sleep(std::time::Duration::from_millis(100)).await;}
                }
            }
        }
        while clients.join_next().await.is_some() {}
    }
    async fn stop_listener(&self) -> Result<()> {
        let mut slot = self.0.listen.lock().await;
        if let Some(old) = slot.take() {
            old.cancel.cancel();
            old.task.await.map_err(|_| io_error())?
        }
        Ok(())
    }
    pub async fn call(&self, req: SharingRequest) -> Result<SharingReply> {
        let _control = self.0.control.read().await;
        if self.0.closing.is_cancelled() {
            return Err(stopped());
        }
        match req {
            SharingRequest::OriginalLink { .. } => Err(original_unavailable()),
            SharingRequest::Status => self.status().await,
            SharingRequest::Listen { address, discovery } => {
                self.listen(address, discovery).await?;
                self.status().await
            }
            SharingRequest::Stop => {
                self.stop_listener().await?;
                self.status().await
            }
            SharingRequest::Nearby { interface } => {
                let _slot = self.0.probes.try_acquire().map_err(|_| limit())?;
                Ok(SharingReply::Nearby(
                    discovery::nearby(interface, &self.0.identity.fingerprint).await?,
                ))
            }
            SharingRequest::Discover { address } => {
                let _slot = self.0.probes.try_acquire().map_err(|_| limit())?;
                let mut chan = wire::Channel::connect(address, &self.0.identity, None).await?;
                chan.send(&wire::Request::Discover).await?;
                if !matches!(chan.recv::<wire::Response>().await?, wire::Response::Hello) {
                    return Err(denied());
                }
                Ok(SharingReply::Candidate(Candidate {
                    address,
                    fingerprint: chan.fingerprint,
                }))
            }
            SharingRequest::Pair {
                fingerprint,
                label,
                address,
            } => {
                if !valid_id(&fingerprint)
                    || fingerprint == self.0.identity.fingerprint
                    || label.trim().is_empty()
                    || label.len() > 96
                    || label.chars().any(forbidden_label_char)
                {
                    return Err(bad());
                }
                if let Some(addr) = address {
                    let _slot = self.0.probes.try_acquire().map_err(|_| limit())?;
                    wire::Channel::connect(addr, &self.0.identity, Some(&fingerprint)).await?;
                }
                let peer = Peer {
                    fingerprint,
                    label,
                    address,
                };
                let p = peer.clone();
                self.0.store.run(move |db| store::pair(db, &p)).await?;
                Ok(SharingReply::Peer(peer))
            }
            SharingRequest::Peers => Ok(SharingReply::Peers(
                self.0.store.run(|db| store::peers(db)).await?,
            )),
            SharingRequest::Unpair { fingerprint } => {
                let fp = fingerprint.clone();
                let mut jobs = self.0.jobs.lock().await;
                {
                    let _guard = self.0.auth.write().await;
                    self.0.store.run(move |db| store::unpair(db, &fp)).await?;
                    self.0
                        .folder
                        .lock()
                        .await
                        .take_if(|d| d.matches(&fingerprint));
                }
                let ids: Vec<_> = jobs
                    .iter()
                    .filter(|(_, r)| r.peer == fingerprint)
                    .map(|(id, _)| *id)
                    .collect();
                for id in ids {
                    if let Some(r) = jobs.remove(&id) {
                        r.cancel.cancel();
                        r.task.await.map_err(|_| io_error())?
                    }
                }
                Ok(SharingReply::Unpaired { fingerprint })
            }
            SharingRequest::PreviewFolder {
                fingerprint,
                directory,
                ttl_seconds,
            } => {
                self.preview_folder(fingerprint, directory, ttl_seconds)
                    .await
            }
            SharingRequest::GrantFolder { review } => self.approve_folder(review).await,
            SharingRequest::RevokeFolder { review } => {
                let _guard = self.0.auth.write().await;
                self.0
                    .store
                    .run(move |db| store::revoke_folder(db, review))
                    .await?;
                Ok(SharingReply::Revoked { id: review })
            }
            SharingRequest::Grant {
                id,
                fingerprint,
                file,
                ttl_seconds,
            } => {
                if id.is_nil() || !(1..=86400).contains(&ttl_seconds) || !valid_id(&fingerprint) {
                    return Err(bad());
                }
                let _slot = self.0.hashing.try_acquire().map_err(|_| limit())?;
                let fp = fingerprint.clone();
                self.0.store.run(move |db| store::peer(db, &fp)).await?;
                let (source, hashes) = disk::inspect(
                    file,
                    id,
                    fingerprint,
                    ttl_seconds,
                    self.0.closing.child_token(),
                    self.0.profile.clone(),
                )
                .await?;
                Ok(SharingReply::Grant(
                    self.0
                        .store
                        .run(move |db| store::add_grant(db, &source, &hashes))
                        .await?,
                ))
            }
            SharingRequest::Grants => Ok(SharingReply::Grants(
                self.0.store.run(|db| store::grants(db)).await?,
            )),
            SharingRequest::Revoke { id } => {
                let _barrier = self.0.auth.write().await;
                self.0.store.run(move |db| store::revoke(db, id)).await?;
                Ok(SharingReply::Revoked { id })
            }
            SharingRequest::Offers { fingerprint } => {
                let _slot = self.0.probes.try_acquire().map_err(|_| limit())?;
                let mut chan = self.peer_channel(&fingerprint).await?;
                chan.send(&wire::Request::Offers).await?;
                match chan.recv().await? {
                    wire::Response::Offers(files)
                        if files.len() <= 64 && files.iter().all(transfer::valid_offer) =>
                    {
                        Ok(SharingReply::Offers { fingerprint, files })
                    }
                    wire::Response::Rejected(reason) => Err(transfer::remote_error(&reason)),
                    _ => Err(bad()),
                }
            }
            SharingRequest::Receive {
                id,
                fingerprint,
                grant,
                output,
            } => self.start(id, fingerprint, grant, output).await,
            SharingRequest::Resume { id } => {
                let mut jobs = self.0.jobs.lock().await;
                let d = self.0.store.run(move |db| store::get(db, id)).await?;
                self.launch(&mut jobs, d).await
            }
            SharingRequest::SaveAs { id, output } => {
                let mut jobs = self.0.jobs.lock().await;
                let mut d = self.0.store.run(move |db| store::get(db, id)).await?;
                if !disk::path_ok(&output)
                    || output.parent() != d.stage.parent()
                    || output == d.stage
                {
                    return Err(bad());
                }
                if d.view.output != output
                    && matches!(
                        d.view.state,
                        TransferState::Pending
                            | TransferState::Receiving
                            | TransferState::Completed
                    )
                {
                    return Err(changed());
                }
                d.view.output = output;
                self.launch(&mut jobs, d).await
            }
            SharingRequest::Pause { id } => {
                let mut jobs = self.0.jobs.lock().await;
                if let Some(r) = jobs.remove(&id) {
                    r.cancel.cancel();
                    r.task.await.map_err(|_| io_error())?
                }
                Ok(SharingReply::Transfer(
                    self.0.store.run(move |db| store::get(db, id)).await?.view,
                ))
            }
            SharingRequest::Transfers => Ok(SharingReply::Transfers(
                self.0
                    .store
                    .run(|db| Ok(store::downloads(db)?.into_iter().map(|d| d.view).collect()))
                    .await?,
            )),
            SharingRequest::Retire { id } => {
                let mut jobs = self.0.jobs.lock().await;
                jobs.retain(|_, r| !r.task.is_finished());
                if jobs.contains_key(&id) {
                    let d = self.0.store.run(move |db| store::get(db, id)).await?;
                    if matches!(
                        d.view.state,
                        TransferState::Pending | TransferState::Receiving
                    ) {
                        return Err(problem(
                            "sharing_job_busy",
                            "La recepción sigue activa",
                            "Pausa y vuelve a revisar antes de retirar",
                        ));
                    }
                    if let Some(r) = jobs.remove(&id) {
                        r.task.await.map_err(|_| io_error())?
                    }
                }
                let partial = self.0.store.run(move |db| store::retire(db, id)).await?;
                Ok(SharingReply::Retired { id, partial })
            }
        }
    }
    async fn peer_channel(&self, fp: &str) -> Result<wire::Channel> {
        let f = fp.to_owned();
        let p = self.0.store.run(move |db| store::peer(db, &f)).await?;
        wire::Channel::connect(p.address.ok_or_else(network)?, &self.0.identity, Some(fp)).await
    }
    async fn start(
        &self,
        id: Uuid,
        fp: String,
        grant: Uuid,
        output: PathBuf,
    ) -> Result<SharingReply> {
        if !cfg!(any(windows, target_os = "macos", target_os = "linux")) {
            return Err(problem(
                "sharing_publication_unavailable",
                "La recepción requiere publicación local por handle",
                "Usa un equipo con soporte de publicación verificado",
            ));
        }
        if id.is_nil() || grant.is_nil() || !valid_id(&fp) || !disk::path_ok(&output) {
            return Err(bad());
        }
        self.token()?;
        let mut jobs = self.0.jobs.lock().await;
        let stage = transfer::stage(&output);
        let d = store::Download {
            view: ShareTransfer {
                id,
                fingerprint: fp,
                grant,
                output,
                state: TransferState::Pending,
                durable: 0,
                total: None,
                sha256: None,
                error: None,
            },
            stage,
            identity: None,
            prefix: hex(&Sha256::digest([])),
        };
        jobs.retain(|_, r| !r.task.is_finished());
        let capacity = jobs.len() < 4;
        let old = self
            .0
            .store
            .run(move |db| {
                store::peer(db, &d.view.fingerprint)?;
                store::reserve(db, &d, capacity)
            })
            .await?;
        if old.view.state != TransferState::Pending {
            return Ok(SharingReply::Transfer(old.view));
        }
        self.launch(&mut jobs, old).await
    }
    async fn launch(
        &self,
        jobs: &mut HashMap<Uuid, Running>,
        mut d: store::Download,
    ) -> Result<SharingReply> {
        let cancel = self.token()?;
        jobs.retain(|_, r| !r.task.is_finished());
        if d.view.state == TransferState::Completed {
            return Ok(SharingReply::Transfer(d.view));
        }
        if jobs.contains_key(&d.view.id) {
            if matches!(
                d.view.state,
                TransferState::Receiving | TransferState::Pending
            ) {
                return Ok(SharingReply::Transfer(d.view));
            }
            if let Some(previous) = jobs.remove(&d.view.id) {
                previous.task.await.map_err(|_| io_error())?
            }
        }
        if jobs.len() >= 4 {
            return Err(limit());
        }
        d.view.state = TransferState::Receiving;
        d.view.error = None;
        self.persist(&d).await?;
        let view = d.view.clone();
        let peer = view.fingerprint.clone();
        let worker = self.clone();
        let token = cancel.clone();
        let task = self.0.engine.background.sharing.spawn(async move {
            if let Err(err) = worker.receive(&mut d, &token).await {
                d.view.state = if token.is_cancelled() {
                    TransferState::Paused
                } else {
                    TransferState::Failed
                };
                d.view.error = Some(err.code);
                let _ = worker.persist(&d).await;
            }
        });
        jobs.insert(view.id, Running { peer, cancel, task });
        Ok(SharingReply::Transfer(view))
    }
    async fn persist(&self, d: &store::Download) -> Result<()> {
        let d = d.clone();
        self.0.store.run(move |db| store::save(db, &d)).await
    }
}

fn original_unavailable() -> Problem {
    problem(
        "original_link_unavailable",
        "La biblioteca no conserva un enlace HTTP original apto para copiar",
        "Selecciona una descarga HTTP completada, con origen directo y sin parámetros de sesión",
    )
}
pub(crate) async fn original_link(
    store: &crate::store::Store,
    artifact: Uuid,
) -> Result<SharingReply> {
    let Some(crate::store::RetainedJob::Job(record)) = store.retained_job(artifact).await? else {
        return Err(original_unavailable());
    };
    if record.job.state != liquid_protocol::JobState::Completed
        || record.renewal_binding.is_some()
        || record.mirror_index != 0
        || (record.job.generation > 1
            && !record.attempts.first().is_some_and(|a| {
                a.generation == 1 && matches!(a.reason, crate::store::AttemptReason::Initial)
            }))
        || record.attempts.iter().any(|a| {
            matches!(
                a.reason,
                crate::store::AttemptReason::SourceReplaced
                    | crate::store::AttemptReason::SourceRenewed
                    | crate::store::AttemptReason::MirrorRestart
            )
        })
    {
        return Err(original_unavailable());
    }
    public_original(&record.url)
}
fn public_original(raw: &str) -> Result<SharingReply> {
    let url = url::Url::parse(raw).map_err(|_| original_unavailable())?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(original_unavailable());
    }
    Ok(SharingReply::OriginalLink { url: url.into() })
}

#[cfg(all(test, any(windows, target_os = "linux", target_os = "macos")))]
mod tests;
