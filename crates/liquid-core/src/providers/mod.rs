//! Per-profile authority for bounded resolution and account-scoped metadata requests.
use liquid_protocol::{Problem, Uuid, providers::*};
use reqwest::{Client, header};
use std::{
    collections::HashMap,
    hash::Hash,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::{OnceCell, Semaphore};
use url::Url;
mod accounts;
mod adapters;
mod media;
pub(crate) use media::MediaTicket;
mod binding;
pub use binding::RenewalBinding;
mod plugins;
mod transport;
use accounts::{Accounts, Authenticator, Session};
type Resolution = Result<ProviderReply, Problem>;
type Flight = Arc<OnceCell<Resolution>>;
#[derive(Clone, Hash, PartialEq, Eq)]
struct Key {
    family: ProviderFamily,
    endpoint: String,
    account: Option<(Uuid, Uuid)>,
    plugin: Option<(String, u64)>,
}

#[derive(Clone)]
pub struct ProviderService {
    transports: transport::Transports,
    accounts: Arc<Mutex<Accounts>>,
    slots: Arc<Semaphore>,
    flights: Arc<Mutex<HashMap<Key, Flight>>>,
}
pub(super) fn problem(code: &str, message: &str, action: &str) -> Problem {
    Problem::new(code, message, action)
}
pub(super) fn bytes_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(hex, "{b:02x}").expect("writing a String cannot fail");
    }
    hex
}
pub(super) fn invalid() -> Problem {
    problem(
        "provider_invalid",
        "Solicitud de proveedor inválida",
        "Revisa el origen, los campos y los límites indicados",
    )
}
fn overloaded() -> Problem {
    problem(
        "provider_busy",
        "El resolvedor está ocupado",
        "Reintenta cuando finalice otra consulta",
    )
}
fn revoked() -> Problem {
    problem(
        "provider_session_changed",
        "La sesión cambió durante la consulta",
        "Vuelve a resolver con la cuenta actual",
    )
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn endpoint(raw: &str) -> Result<Url, Problem> {
    if raw.len() > 8192
        || raw.is_empty()
        || raw.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(invalid());
    }
    let url = Url::parse(raw).map_err(|_| invalid())?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    Ok(url)
}
fn credential_origin(url: &Url) -> Result<String, Problem> {
    if !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    let loopback = matches!(url.host(),Some(url::Host::Ipv4(ip)) if ip.is_loopback())
        || matches!(url.host(),Some(url::Host::Ipv6(ip)) if ip.is_loopback());
    match url.scheme() {
        "https" | "http" if credential_transport(url) => Ok(url.origin().ascii_serialization()),
        "sftp" | "ftps" | "ftp" if url.scheme() != "ftp" || loopback => {
            let port = url
                .port_or_known_default()
                .unwrap_or(if url.scheme() == "sftp" { 22 } else { 990 });
            Ok(format!(
                "{}://{}:{}",
                url.scheme(),
                url.host().ok_or_else(invalid)?,
                port
            ))
        }
        _ => Err(invalid()),
    }
}
fn credential_transport(url: &Url) -> bool {
    url.scheme() == "https"
        || matches!(url.host(),Some(url::Host::Ipv4(ip)) if ip.is_loopback())
        || matches!(url.host(),Some(url::Host::Ipv6(ip)) if ip.is_loopback())
}
trait InteractionBroker {
    fn interaction(
        &self,
        kind: InteractionKind,
        origin: String,
        retry_after_seconds: Option<u64>,
    ) -> ProviderReply;
}
impl InteractionBroker for ProviderService {
    fn interaction(
        &self,
        kind: InteractionKind,
        origin: String,
        retry_after_seconds: Option<u64>,
    ) -> ProviderReply {
        ProviderReply::Interaction {
            kind,
            origin,
            retry_after_seconds,
        }
    }
}
impl ProviderService {
    pub(crate) async fn scoped_secret(
        &self,
        account: Uuid,
        url: &Url,
    ) -> Result<SecretToken, Problem> {
        let origin = credential_origin(url)?;
        self.db(move |db| {
            db.session(account, &origin)?
                .map(|s| s.token)
                .ok_or_else(|| {
                    problem(
                        "provider_login",
                        "La cuenta requiere autorización",
                        "Desbloquea el almacén o vuelve a autorizar esta cuenta",
                    )
                })
        })
        .await
    }
    pub async fn open(profile_dir: &Path) -> Result<Self, Problem> {
        let dir = profile_dir.to_path_buf();
        let accounts = tokio::task::spawn_blocking(move || Accounts::open(dir))
            .await
            .map_err(|_| overloaded())??;
        Ok(Self {
            transports: Default::default(),
            accounts: Arc::new(Mutex::new(accounts)),
            slots: Arc::new(Semaphore::new(8)),
            flights: Default::default(),
        })
    }
    async fn db<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Accounts) -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Problem> {
        let db = self.accounts.clone();
        tokio::task::spawn_blocking(move || {
            let mut db = db.lock().map_err(|_| overloaded())?;
            f(&mut db)
        })
        .await
        .map_err(|_| overloaded())?
    }
    pub async fn call_with_jobs(
        &self,
        request: ProviderRequest,
        jobs: &crate::service::Service,
    ) -> Resolution {
        let (id, revision, requested) = match request {
            ProviderRequest::RenewJob {
                id,
                expected_revision,
                source,
                resource_id,
                expected_sha256,
            } => (
                id,
                expected_revision,
                Some((source, resource_id, expected_sha256)),
            ),
            ProviderRequest::RetryJob {
                id,
                expected_revision,
            } => (id, expected_revision, None),
            other => return self.call(other).await,
        };
        use liquid_protocol::{Command, Reply};
        let job = match jobs.call_job(Command::Inspect { id }).await {
            Reply::Job(job) => job,
            Reply::RetiredRecord(_) => {
                return Err(problem(
                    "record_retired",
                    "El registro ya fue retirado",
                    "Selecciona un trabajo activo en el perfil",
                ));
            }
            Reply::Error(problem) => return Err(problem),
            _ => return Err(invalid()),
        };
        if job.revision != revision {
            return Err(problem(
                "revision_conflict",
                "La descarga cambió",
                "Actualiza el inspector antes de renovar",
            ));
        }
        let restart_empty = !job.resumable && job.durable_bytes == 0 && job.received == 0;
        if (!job.resumable && !restart_empty)
            || !matches!(
                job.state,
                liquid_protocol::JobState::Paused
                    | liquid_protocol::JobState::Interrupted
                    | liquid_protocol::JobState::Failed
            )
        {
            return Err(problem(
                "provider_job_state",
                "La descarga no admite renovación en este estado",
                "Selecciona un trabajo con checkpoint y actualización pendiente",
            ));
        }
        let (source, resource_id, claimed) = match requested {
            Some(t) => t,
            None => {
                let binding = jobs.renewal_binding(id).await?;
                (binding.source, binding.resource, binding.sha256)
            }
        };
        let endpoint = endpoint(&source.url)?;
        if endpoint.query().is_some() {
            return Err(problem(
                "provider_refresh_endpoint",
                "La URL de renovación contiene una consulta",
                "Usa un endpoint estable y una cuenta del origen",
            ));
        }
        let sha = liquid_protocol::normalize_sha256(&claimed)?;
        if job.expected_sha256.as_ref() != Some(&sha) {
            return Err(problem(
                "provider_reference",
                "La descarga no tiene esa referencia SHA-256",
                "Selecciona el trabajo con la referencia original",
            ));
        }
        let _slot = self.slots.try_acquire().map_err(|_| overloaded())?;
        let binding = RenewalBinding {
            source: source.clone(),
            resource: resource_id.clone(),
            sha256: sha.clone(),
        };
        let fresh = self.renew(source, resource_id, sha).await?;
        let ProviderReply::Resolution { mut items } = fresh else {
            return Ok(fresh);
        };
        let url = items.pop().ok_or_else(invalid)?.url;
        let command = if restart_empty {
            // Expiry before the first byte has no authenticated checkpoint to revalidate.
            // Use the fresh-generation path, preserving even an uncommitted temporary file.
            Command::ReplaceSource {
                id,
                new_url: url,
                expected_revision: Some(revision),
            }
        } else {
            Command::RenewSource {
                id,
                new_url: url,
                expected_revision: Some(revision),
            }
        };
        match jobs.call_job_bound(command, Some(binding)).await {
            Reply::Job(job) => Ok(ProviderReply::Job { job: Box::new(job) }),
            Reply::Error(problem) => Err(problem),
            _ => Err(invalid()),
        }
    }
    pub async fn call(&self, request: ProviderRequest) -> Resolution {
        // Revocation remains available even when all resolver slots are occupied.
        let _slot = match &request {
            ProviderRequest::VaultLock | ProviderRequest::Forget { .. } => None,
            _ => Some(self.slots.try_acquire().map_err(|_| overloaded())?),
        };
        match request {
            ProviderRequest::VaultUnlock { passphrase } => {
                self.db(move |db| {
                    db.unlock_vault(passphrase)?;
                    Ok(ProviderReply::Accounts {
                        accounts: db.list()?,
                    })
                })
                .await
            }
            ProviderRequest::VaultLock => {
                self.db(|db| {
                    db.lock_vault();
                    Ok(ProviderReply::Accounts {
                        accounts: db.list()?,
                    })
                })
                .await
            }
            op @ (ProviderRequest::Plugins
            | ProviderRequest::ReviewPlugin { .. }
            | ProviderRequest::InstallPlugin { .. }
            | ProviderRequest::RollbackPlugin { .. }) => self.plugin_command(op).await,
            ProviderRequest::Accounts => {
                self.db(|db| {
                    Ok(ProviderReply::Accounts {
                        accounts: db.list()?,
                    })
                })
                .await
            }
            ProviderRequest::Authorize {
                label,
                origin,
                token,
            } => {
                let url = Url::parse(&origin).map_err(|_| invalid())?;
                let scope = credential_origin(&url)?;
                if origin.len() > 8192 || url.query().is_some() || !matches!(url.path(), "" | "/") {
                    return Err(invalid());
                }
                self.db(move |db| {
                    db.authorize(scope, label, token)?;
                    Ok(ProviderReply::Accounts {
                        accounts: db.list()?,
                    })
                })
                .await
            }
            ProviderRequest::Forget { account } => {
                self.db(move |db| {
                    db.forget(account)?;
                    Ok(ProviderReply::Accounts {
                        accounts: db.list()?,
                    })
                })
                .await
            }
            ProviderRequest::Resolve { source } => self.resolve(source).await,
            ProviderRequest::Renew {
                source,
                resource_id,
                expected_sha256,
            } => self.renew(source, resource_id, expected_sha256).await,
            ProviderRequest::RetryJob { .. } | ProviderRequest::RenewJob { .. } => Err(invalid()),
        }
    }
    async fn renew(
        &self,
        source: ProviderSource,
        resource_id: String,
        expected_sha256: String,
    ) -> Resolution {
        if !matches!(
            source.family,
            ProviderFamily::Session | ProviderFamily::Collection
        ) || resource_id.is_empty()
            || resource_id.len() > 256
        {
            return Err(invalid());
        }
        let expected = liquid_protocol::normalize_sha256(&expected_sha256)?;
        match self.resolve(source).await? {
            ProviderReply::Resolution { items } => {
                let item = items
                    .into_iter()
                    .find(|i| i.id == resource_id && i.sha256.as_ref() == Some(&expected))
                    .ok_or_else(|| {
                        problem(
                            "provider_representation_changed",
                            "Cambió la identidad o el contenido del recurso",
                            "Conserva el parcial y revisa una descarga nueva",
                        )
                    })?;
                Ok(ProviderReply::Resolution { items: vec![item] })
            }
            other => Ok(other),
        }
    }
    async fn resolve(&self, source: ProviderSource) -> Resolution {
        let url = if source.family == ProviderFamily::Direct && source.url.contains('#') {
            crate::service::validate_new_url(&source.url)?;
            Url::parse(&source.url).map_err(|_| invalid())?
        } else {
            endpoint(&source.url)?
        };
        let origin = url.origin().ascii_serialization();
        if source.account.is_some()
            && (!credential_transport(&url)
                || !matches!(
                    source.family,
                    ProviderFamily::Collection | ProviderFamily::Session
                ))
        {
            return Err(invalid());
        }
        let scope = origin.clone();
        let account = source.account;
        let (session, wait) = self
            .db(move |db| {
                Ok((
                    match account {
                        Some(a) => db.session(a, &scope)?,
                        None => None,
                    },
                    db.wait(&scope, account, now())?,
                ))
            })
            .await?;
        if let Some(delay) = wait {
            return Ok(self.interaction(InteractionKind::Quota, origin, Some(delay)));
        }
        if account.is_some() && session.is_none() {
            return Ok(self.interaction(InteractionKind::Login, origin, None));
        }
        let module = if source.family == ProviderFamily::Collection && session.is_none() {
            let scope = origin.clone();
            self.db(move |db| db.plugin_at(&scope)).await?
        } else {
            None
        };
        let key = Key {
            family: source.family,
            plugin: module.as_ref().map(|p| (p.id.clone(), p.version)),
            endpoint: url.to_string(),
            account: session.as_ref().map(|s| (s.id, s.revision)),
        };
        let flight = {
            let mut flights = self.flights.lock().map_err(|_| overloaded())?;
            // Canceled callers can leave an uninitialized cell in the map.
            flights.retain(|_, value| Arc::strong_count(value) > 1);
            flights.entry(key.clone()).or_default().clone()
        };
        let result = flight
            .get_or_init(|| self.fetch(source.family, url, session.as_ref(), module))
            .await
            .clone();
        if let Ok(mut flights) = self.flights.lock()
            && flights.get(&key).is_some_and(|f| Arc::ptr_eq(f, &flight))
        {
            flights.remove(&key);
        }
        if let Some(s) = session
            && !self.db(move |db| Ok(db.current(s.id, s.revision))).await?
        {
            return Err(revoked());
        }
        result
    }
    async fn fetch(
        &self,
        family: ProviderFamily,
        url: Url,
        session: Option<&Session>,
        module: Option<plugins::Selected>,
    ) -> Resolution {
        use adapters::{Backend, Resolver};
        let adapter = adapters::Adapter(family);
        if !adapter.requires_document() {
            let mut item = adapter.direct(&url)?;
            if family == ProviderFamily::Direct && url.fragment().is_some() {
                let lease = self.transports.acquire("https://g.api.mega.co.nz", None)?;
                let (name, bytes) = crate::engine::preview_mega(&url, &lease.client).await?;
                item.name = name;
                item.bytes = Some(bytes);
            } else if family == ProviderFamily::Direct
                && liquid_protocol::browser_capture::remote_filename_hint(url.as_str())
            {
                item.name = crate::engine::preview_public_name(&url, |origin| {
                    let lease = self.transports.acquire(origin, None)?;
                    Ok((lease.client.clone(), lease))
                })
                .await?;
            }
            return Ok(ProviderReply::Resolution { items: vec![item] });
        }
        let archive = if family == ProviderFamily::Collection && module.is_none() {
            adapters::ArchiveItem::public(&url, session.is_some())?
        } else {
            None
        };
        let origin = url.origin().ascii_serialization();
        let transport = self
            .transports
            .acquire(&origin, session.map(|s| (s.id, s.revision)))?;
        let mut request = transport
            .client
            .get(archive.as_ref().map_or(&url, |item| &item.metadata).clone())
            .header(header::ACCEPT, "application/json");
        if let Some(s) = session {
            request = s.authorize_request(request);
        }
        let mut response = request.send().await.map_err(|_| {
            problem(
                "provider_transport",
                "Falló la conexión con el proveedor",
                "Comprueba el origen y reintenta",
            )
        })?;
        match response.status().as_u16() {
            200 => {}
            401 => return Ok(self.interaction(InteractionKind::Login, origin, None)),
            403 => return Ok(self.interaction(InteractionKind::UserAction, origin, None)),
            429 | 503 => {
                let time = now();
                let delay = adapters::retry_delay(
                    response
                        .headers()
                        .get(header::RETRY_AFTER)
                        .and_then(|h| h.to_str().ok()),
                    time,
                )?;
                let until = time
                    .checked_add(delay)
                    .filter(|v| *v <= i64::MAX as u64)
                    .ok_or_else(invalid)?;
                let scope = origin.clone();
                let account = session.map(|s| s.id);
                let epoch = session.map(|s| (s.id, s.revision));
                self.db(move |db| {
                    if let Some((id, revision)) = epoch
                        && !db.current(id, revision)
                    {
                        return Err(revoked());
                    }
                    db.remember_wait(&scope, account, until, time)
                })
                .await?;
                return Ok(self.interaction(InteractionKind::Quota, origin, Some(delay)));
            }
            300..=399 => {
                return Err(problem(
                    "provider_redirect",
                    "El resolvedor recibió una redirección",
                    "Revisa y autoriza el origen final",
                ));
            }
            404 | 410 => {
                return Err(problem(
                    "provider_removed",
                    "El proveedor no encuentra el recurso",
                    "Comprueba que siga disponible",
                ));
            }
            _ => {
                return Err(problem(
                    "provider_status",
                    "El proveedor rechazó la solicitud",
                    "Revisa el origen y su estado",
                ));
            }
        }
        if response
            .content_length()
            .is_some_and(|n| n > adapters::MAX_DOCUMENT as u64)
        {
            return Err(invalid());
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| invalid())? {
            if chunk.len() > adapters::MAX_DOCUMENT - body.len() {
                return Err(invalid());
            }
            body.extend_from_slice(&chunk);
        }
        if let Some(item) = archive {
            item.decode(&body)
        } else if let Some(plugin) = module {
            let body = plugins::transform(plugin.module, body).await?;
            let result = adapter.decode(&url, &body, now())?;
            self.db(move |db| db.mark_good(&plugin.id, plugin.version))
                .await?;
            Ok(result)
        } else {
            adapter.decode(&url, &body, now())
        }
    }
}

#[cfg(test)]
mod tests;
