//! User-owned post-publication rules. The durable receipt belongs to the pipeline,
//! independently of the download's verified completion.
mod execute;
mod publish;
mod store;
use futures_util::future::BoxFuture;
use liquid_protocol::{Problem, Uuid, providers::SecretToken, workflows::*};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

pub enum DeliveryState {
    /// Local admission is paused. A user-authorized retry has not reached the backend.
    Deferred,
    Waiting,
    Finished {
        receipt: String,
    },
    Unknown,
}
pub trait WorkflowEffects: Sync + Send {
    fn deliver<'a>(
        &'a self,
        stage_id: Uuid,
        artifact: &'a PublishedArtifact,
        stage: &'a Delivery,
        retry: bool,
    ) -> BoxFuture<'a, Result<DeliveryState, Problem>>;
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Record {
    run: WorkflowRun,
    stage_id: Uuid,
    retry: bool,
    publication: Option<publish::Publication>,
}
fn problem(c: &str, m: &str, a: &str) -> Problem {
    Problem::new(c, m, a)
}
fn db_error() -> Problem {
    problem(
        "workflow_storage",
        "No se pudo confirmar el registro de etapas",
        "Comprueba el espacio y conserva la base de datos del perfil",
    )
}
fn disk() -> Problem {
    problem(
        "workflow_disk",
        "Falló la preparación o sincronización de los archivos",
        "Comprueba el espacio y los permisos antes de reintentar",
    )
}
fn stale() -> Problem {
    problem(
        "workflow_conflict",
        "La revisión ya cambió",
        "Abre el detalle y vuelve a revisar la operación",
    )
}
fn missing() -> Problem {
    problem(
        "workflow_missing",
        "No se encuentra el registro solicitado",
        "Elige un artefacto publicado, regla o ejecución existente",
    )
}
fn changed() -> Problem {
    problem(
        "workflow_identity",
        "El archivo o directorio ya no coincide con la referencia",
        "Conserva los datos y comprueba la identidad antes de repetir",
    )
}
fn bad() -> Problem {
    problem(
        "workflow_invalid",
        "La configuración de la etapa no es válida",
        "Revisa alcance, rutas absolutas, argumentos y límites",
    )
}
fn limit() -> Problem {
    problem(
        "workflow_limit",
        "Se alcanzó un límite de archivos, espacio o registros",
        "Consulta las cuotas antes de continuar",
    )
}
fn stopped() -> Problem {
    problem(
        "workflow_stopped",
        "La etapa se detuvo antes de completarse",
        "Revisa el estado y decide si continuar",
    )
}
fn unknown() -> Problem {
    problem(
        "post_command_unknown",
        "No se conoce el resultado de la acción posterior",
        "Comprueba sus efectos antes de aceptar el resultado o repetir",
    )
}
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(2 * bytes.len());
    for b in bytes {
        write!(s, "{b:02x}").expect("String write");
    }
    s
}
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis().min(i64::MAX as u128) as i64)
}
fn phase(p: Option<Phase>) -> &'static str {
    match p {
        None => "done",
        Some(Phase::Extract) => "extract",
        Some(Phase::Command) => "command",
        Some(Phase::Upload) => "upload",
        Some(Phase::Notify) => "notify",
    }
}
fn state(s: RunState) -> &'static str {
    match s {
        RunState::Queued => "queued",
        RunState::Running => "running",
        RunState::WaitingParts => "waiting_parts",
        RunState::NeedsPassword => "needs_password",
        RunState::WaitingDelivery => "waiting_delivery",
        RunState::Failed => "failed",
        RunState::OutcomeUnknown => "outcome_unknown",
        RunState::Completed => "completed",
        RunState::Aborted => "aborted",
    }
}
fn phases(s: &RuleSpec) -> Vec<Phase> {
    [
        (s.extract.is_some(), Phase::Extract),
        (s.command.is_some(), Phase::Command),
        (s.upload.is_some(), Phase::Upload),
        (s.notify.is_some(), Phase::Notify),
    ]
    .into_iter()
    .filter_map(|(on, phase)| on.then_some(phase))
    .collect()
}
fn same_directory(reviewed: &Path, published: &Path) -> bool {
    #[cfg(windows)]
    {
        // HTTP canonicalization yields a verbatim prefix. Other adapters and
        // the reviewed rule usually use a DOS path. Compare the same prefix
        // kind and all components exactly, including case-sensitive folders.
        use std::path::{Component, Prefix};
        fn root<'a>(parts: &mut std::path::Components<'a>) -> Option<Prefix<'a>> {
            let Component::Prefix(prefix) = parts.next()? else {
                return None;
            };
            match prefix.kind() {
                Prefix::Disk(c) | Prefix::VerbatimDisk(c) => Some(Prefix::Disk(c)),
                Prefix::UNC(host, share) | Prefix::VerbatimUNC(host, share) => {
                    Some(Prefix::UNC(host, share))
                }
                _ => None,
            }
        }
        let mut left = reviewed.components();
        let mut right = published.components();
        root(&mut left).is_some_and(|p| Some(p) == root(&mut right)) && left.eq(right)
    }
    #[cfg(not(windows))]
    {
        reviewed == published
    }
}

fn matches(s: &Scope, a: &PublishedArtifact) -> bool {
    (s.suffix == "*"
        || a.path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| {
                n.to_ascii_lowercase()
                    .ends_with(&s.suffix.to_ascii_lowercase())
            }))
        && s.origin
            .as_ref()
            .is_none_or(|o| Some(o) == a.origin.as_ref())
        && s.directory.as_deref().is_none_or(|d| {
            a.path
                .parent()
                .is_some_and(|parent| same_directory(d, parent))
        })
        && s.queue.is_none_or(|q| Some(q) == a.queue)
}
fn valid_origin(origin: &str) -> bool {
    url::Url::parse(origin).is_ok_and(|u| {
        matches!(u.scheme(), "https" | "http" | "ftp" | "ftps" | "sftp")
            && u.host().is_some()
            && u.username().is_empty()
            && u.password().is_none()
            && u.query().is_none()
            && u.fragment().is_none()
            && matches!(u.path(), "" | "/")
    })
}
fn validate(s: &RuleSpec) -> Result<(), Problem> {
    let scope = &s.scope;
    if s.id.is_empty()
        || s.id.len() > 48
        || !s
            .id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        || store::encode(s)?.len() > 3072
        || phases(s).is_empty()
        || (scope.origin.is_none() && scope.directory.is_none() && scope.queue.is_none())
        || scope.origin.as_ref().is_some_and(|o| !valid_origin(o))
        || scope
            .directory
            .as_ref()
            .is_some_and(|p| !execute::safe_absolute(p))
        || !(scope.suffix == "*"
            || scope.suffix.starts_with('.')
                && scope.suffix.len() <= 64
                && scope
                    .suffix
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')))
    {
        return Err(bad());
    }
    if let Some(e) = &s.extract
        && (!execute::safe_absolute(&e.directory)
            || !(1..=64).contains(&e.parts)
            || !(1..=4096).contains(&e.max_files)
            || !(1..=512 << 20).contains(&e.max_bytes)
            || e.parts > 1 && scope.suffix != ".001")
    {
        return Err(bad());
    }
    if let Some(c) = &s.command
        && (!execute::safe_absolute(&c.program)
            || c.args.len() > 32
            || !(1..=300).contains(&c.timeout_seconds)
            || c.args.iter().any(|a| {
                a.len() > 1024 || a.contains('\0') || a == "{extracted}" && s.extract.is_none()
            }))
    {
        return Err(bad());
    }
    if let Some(d) = &s.upload
        && !matches!(d,Delivery::Upload{destination,key} if !destination.is_nil()&&!key.is_empty()&&key.len()<=512&&!key.chars().any(char::is_control))
    {
        return Err(bad());
    }
    if let Some(d) = &s.notify
        && !matches!(d,Delivery::Webhook{endpoint} if !endpoint.is_nil())
    {
        return Err(bad());
    }
    Ok(())
}
async fn reviewed(mut s: RuleSpec, revision: u64) -> Result<(Rule, String), Problem> {
    validate(&s)?;
    if let Some(origin) = &s.scope.origin {
        let canonical = url::Url::parse(origin).map_err(|_| bad())?;
        s.scope.origin = Some(canonical.as_str().trim_end_matches('/').to_owned());
    }
    let binary = s.command.as_ref().map(|p| p.program.clone());
    let executable_sha256 = match binary {
        Some(path) => Some(
            tokio::task::spawn_blocking(move || execute::pin(&path))
                .await
                .map_err(|_| disk())??,
        ),
        None => None,
    };
    let rule = Rule {
        spec: s,
        revision: revision.checked_add(1).ok_or_else(limit)?,
        executable_sha256,
    };
    let mut hash = Sha256::new();
    hash.update(b"Liquid workflow rule review 1\0");
    hash.update(store::encode(&rule)?);
    let digest = hex(&hash.finalize());
    Ok((rule, digest))
}
#[derive(Clone)]
pub struct WorkflowService {
    db: store::Db,
    private: PathBuf,
    slots: Arc<Semaphore>,
    secrets: Arc<Mutex<HashMap<Uuid, SecretToken>>>,
    stop: CancellationToken,
}
impl WorkflowService {
    pub fn open(profile: &Path) -> Result<Self, Problem> {
        Ok(Self {
            db: store::Db::open(profile)?,
            private: profile.into(),
            slots: Arc::new(Semaphore::new(1)),
            secrets: Default::default(),
            stop: CancellationToken::new(),
        })
    }
    pub async fn published(&self, a: PublishedArtifact) -> Result<(), Problem> {
        if a.id.is_nil()
            || a.published_ms < 0
            || !execute::safe_absolute(&a.path)
            || a.sha256.len() != 64
            || !a
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
            || a.origin.as_ref().is_some_and(|o| {
                o.len() > 512
                    || o.chars().any(char::is_control)
                    || o.contains('?')
                    || o.contains('@')
            })
        {
            return Err(bad());
        }
        self.db.tx(move |db| store::published(db, &a)).await
    }
    pub async fn call(&self, request: WorkflowRequest) -> Result<WorkflowReply, Problem> {
        use WorkflowRequest::*;
        match request {
            Artifacts { before, rule } => {
                self.db.tx(move |db| store::roots(db, before, rule)).await
            }
            Prune { keep_days } => {
                self.db
                    .tx(move |db| {
                        store::prune(db, now().saturating_sub(i64::from(keep_days) * 86_400_000))
                    })
                    .await
            }
            Rules => {
                self.db
                    .tx(|db| Ok(WorkflowReply::Rules(store::rules(db)?)))
                    .await
            }
            GetRule { id } => {
                self.db
                    .tx(move |db| {
                        Ok(WorkflowReply::Rule(
                            store::rule(db, &id)?.ok_or_else(missing)?,
                        ))
                    })
                    .await
            }
            Preview {
                rule,
                expected_revision,
                sample,
            } => {
                let (rule, review) = reviewed(*rule, expected_revision).await?;
                self.db
                    .tx(move |db| {
                        if store::rule(db, &rule.spec.id)?.map_or(0, |r| r.revision)
                            != expected_revision
                        {
                            return Err(stale());
                        }
                        let matches = sample
                            .map(|id| {
                                store::artifact(db, id).map(|a| matches(&rule.spec.scope, &a))
                            })
                            .transpose()?;
                        store::preview(db, &review, &rule)?;
                        Ok(WorkflowReply::Preview {
                            review,
                            matches,
                            phases: phases(&rule.spec),
                            rule,
                        })
                    })
                    .await
            }
            Save { review } => {
                let digest = review.clone();
                let observed = self
                    .db
                    .tx(move |db| store::read_preview(db, &digest))
                    .await?;
                let expected_revision = observed.revision.checked_sub(1).ok_or_else(stale)?;
                let (rule, digest) = reviewed(observed.spec, expected_revision).await?;
                if digest != review {
                    return Err(stale());
                }
                self.db
                    .tx(move |db| {
                        store::read_preview(db, &review)?;
                        store::put_rule(db, &rule, expected_revision)?;
                        Ok(WorkflowReply::Rule(rule))
                    })
                    .await
            }
            Apply {
                rule,
                expected_revision,
                artifact,
            } => {
                self.db
                    .tx(move |db| {
                        let r = store::rule(db, &rule)?.ok_or_else(missing)?;
                        if r.revision != expected_revision {
                            return Err(stale());
                        }
                        let a = store::artifact(db, artifact)?;
                        if !r.spec.enabled || !matches(&r.spec.scope, &a) {
                            return Err(bad());
                        }
                        Ok(WorkflowReply::Run(store::create(db, r, a)?))
                    })
                    .await
            }
            Runs { before } => self.db.tx(move |db| store::page(db, before)).await,
            Inspect { id } => {
                self.db
                    .tx(move |db| Ok(WorkflowReply::Run(store::load(db, id)?.run)))
                    .await
            }
            Password {
                id,
                revision,
                password,
            } => {
                if password.expose().is_empty()
                    || password.expose().len() > 1024
                    || password.expose().contains('\0')
                {
                    return Err(bad());
                }
                // Hold admission across the state change and install the one-use secret.
                let _worker = self.slots.acquire().await.map_err(|_| stopped())?;
                if !self.secrets.lock().map_err(|_| disk())?.is_empty() {
                    return Err(problem(
                        "workflow_password_busy",
                        "Hay otra contraseña pendiente de utilizar",
                        "Espera a que el trabajador procese su etapa",
                    ));
                }
                let run = self
                    .db
                    .tx(move |db| {
                        let mut r = store::load(db, id)?;
                        if r.run.revision != revision || r.run.state != RunState::NeedsPassword {
                            return Err(stale());
                        }
                        r.run.state = RunState::Queued;
                        r.run.result_code = None;
                        store::save(db, &mut r, 0)?;
                        Ok(r.run)
                    })
                    .await?;
                self.secrets
                    .lock()
                    .map_err(|_| disk())?
                    .insert(id, password);
                Ok(WorkflowReply::Run(run))
            }
            Decide {
                id,
                revision,
                decision,
            } => {
                let run = self
                    .db
                    .tx(move |db| {
                        let mut r = store::load(db, id)?;
                        if r.run.revision != revision {
                            return Err(stale());
                        }
                        match decision {
                            Decision::Retry
                                if matches!(
                                    r.run.state,
                                    RunState::Failed
                                        | RunState::OutcomeUnknown
                                        | RunState::WaitingParts
                                ) =>
                            {
                                r.run.state = RunState::Queued;
                                r.retry = true;
                                r.run.result_code = None;
                            }
                            Decision::AcceptUnknown if r.run.state == RunState::OutcomeUnknown => {
                                advance(&mut r, "accepted_by_user".into())?
                            }
                            Decision::Abort
                                if !matches!(
                                    r.run.state,
                                    RunState::Running | RunState::Completed | RunState::Aborted
                                ) =>
                            {
                                if r.run.stage == Some(Phase::Extract)
                                    && let (Some(publication), Some(options)) =
                                        (&r.publication, &r.run.rule.spec.extract)
                                {
                                    publication.discard_staging(&options.directory, r.run.id)?;
                                }
                                r.run.state = RunState::Aborted;
                                r.run.result_code = None;
                            }
                            _ => return Err(bad()),
                        }
                        store::save(db, &mut r, 0)?;
                        Ok(r.run)
                    })
                    .await?;
                if run.state == RunState::Aborted {
                    self.secrets.lock().map_err(|_| disk())?.remove(&id);
                }
                Ok(WorkflowReply::Run(run))
            }
        }
    }
    pub async fn tick(&self, effects: &dyn WorkflowEffects) -> Result<(), Problem> {
        if self.stop.is_cancelled() {
            return Ok(());
        }
        let Ok(_worker) = self.slots.try_acquire() else {
            return Ok(());
        };
        let Some(mut r) = self.db.tx(store::next).await? else {
            return Ok(());
        };
        let result = self.step(&mut r, effects).await;
        let mut due = 0;
        match result {
            Ok(Progress::Done(receipt)) => advance(&mut r, receipt)?,
            Ok(Progress::Parts) => {
                r.run.state = RunState::WaitingParts;
                due = now() + 30_000;
            }
            Ok(Progress::Waiting { consumed_retry }) => {
                r.run.state = RunState::WaitingDelivery;
                if consumed_retry {
                    r.retry = false;
                }
                due = now() + 5_000;
            }
            Err(e) => {
                r.run.state = match e.code.as_str() {
                    "archive_password" => RunState::NeedsPassword,
                    "post_command_unknown" => RunState::OutcomeUnknown,
                    _ => RunState::Failed,
                };
                r.run.result_code = Some(e.code);
            }
        }
        self.db.tx(move |db| store::save(db, &mut r, due)).await
    }
    async fn step(
        &self,
        r: &mut Record,
        effects: &dyn WorkflowEffects,
    ) -> Result<Progress, Problem> {
        let plan = r.run.rule.spec.clone();
        let a = r.run.artifact.clone();
        match r.run.stage.ok_or_else(db_error)? {
            Phase::Upload | Phase::Notify => {
                let d = if r.run.stage == Some(Phase::Upload) {
                    plan.upload
                } else {
                    plan.notify
                }
                .ok_or_else(bad)?;
                match effects.deliver(r.stage_id, &a, &d, r.retry).await? {
                    DeliveryState::Waiting => Ok(Progress::Waiting {
                        consumed_retry: true,
                    }),
                    DeliveryState::Deferred => Ok(Progress::Waiting {
                        consumed_retry: false,
                    }),
                    DeliveryState::Unknown => Err(unknown()),
                    DeliveryState::Finished { receipt } if receipt.len() <= 512 => {
                        Ok(Progress::Done(receipt))
                    }
                    _ => Err(bad()),
                }
            }
            Phase::Command => {
                let snap = self.snapshot(vec![a]).await?;
                execute::command(snap, plan.command.ok_or_else(bad)?, r, &self.stop).await?;
                Ok(Progress::Done("exit_0".into()))
            }
            Phase::Extract => {
                let opts = plan.extract.ok_or_else(bad)?;
                let count = opts.parts;
                let Some(parts) = self.db.tx(move |db| store::pieces(db, &a, count)).await? else {
                    return Ok(Progress::Parts);
                };
                let snap = self.snapshot(parts).await?;
                let run_id = r.run.id;
                if r.publication.is_none() {
                    let dest = opts.directory.clone();
                    let p = tokio::task::spawn_blocking(move || publish::prepare(&dest))
                        .await
                        .map_err(|_| disk())??;
                    r.publication = Some(p);
                    self.checkpoint(r).await?;
                }
                let publication = r.publication.clone().ok_or_else(db_error)?;
                let dest = opts.directory.clone();
                let p = publication.clone();
                let area = Arc::new(
                    tokio::task::spawn_blocking(move || p.open(&dest, run_id))
                        .await
                        .map_err(|_| disk())??,
                );
                if publication.signature.is_none() {
                    let area2 = area.clone();
                    tokio::task::spawn_blocking(move || area2.clear())
                        .await
                        .map_err(|_| disk())??;
                    let secret = self.secrets.lock().map_err(|_| disk())?.remove(&run_id);
                    if let Err(err) =
                        execute::unpack(&snap, &area.path, &opts, secret, &self.stop).await
                    {
                        let incomplete = area.clone();
                        tokio::task::spawn_blocking(move || incomplete.clear())
                            .await
                            .map_err(|_| disk())??;
                        return Err(err);
                    }
                }
                let area2 = area.clone();
                let opt2 = opts.clone();
                let stop = self.stop.clone();
                let digest = tokio::task::spawn_blocking(move || area2.inventory(&opt2, &stop))
                    .await
                    .map_err(|_| disk())??;
                if publication.signature.as_ref().is_some_and(|s| s != &digest) {
                    return Err(changed());
                }
                if publication.signature.is_none() {
                    r.publication.as_mut().ok_or_else(db_error)?.signature = Some(digest.clone());
                    self.checkpoint(r).await?;
                }
                let p = r.publication.clone().ok_or_else(db_error)?;
                let out = opts.directory.join(publish::target(run_id));
                tokio::task::spawn_blocking(move || p.commit(&opts.directory, run_id, &area))
                    .await
                    .map_err(|_| disk())??;
                r.run.extracted = Some(out);
                Ok(Progress::Done(digest))
            }
        }
    }
    async fn snapshot(&self, parts: Vec<PublishedArtifact>) -> Result<execute::Snapshot, Problem> {
        let db = self.db.clone();
        let dir = self.private.clone();
        let stop = self.stop.clone();
        tokio::task::spawn_blocking(move || execute::snapshot(&db, &dir, &parts, &stop))
            .await
            .map_err(|_| disk())?
    }
    async fn checkpoint(&self, r: &mut Record) -> Result<(), Problem> {
        let mut copy = r.clone();
        *r = self
            .db
            .tx(move |db| {
                store::save(db, &mut copy, 0)?;
                Ok(copy)
            })
            .await?;
        Ok(())
    }
    pub async fn shutdown(&self) {
        self.stop.cancel();
        let _guard = self.slots.acquire().await;
        if let Ok(mut s) = self.secrets.lock() {
            s.clear();
        }
    }
}
enum Progress {
    Done(String),
    Waiting { consumed_retry: bool },
    Parts,
}
fn advance(r: &mut Record, receipt: String) -> Result<(), Problem> {
    let phase = r.run.stage.ok_or_else(db_error)?;
    r.run.history.push(StepReceipt {
        phase,
        result: receipt,
    });
    r.run.stage = phases(&r.run.rule.spec).get(r.run.history.len()).copied();
    r.stage_id = Uuid::new_v4();
    r.retry = false;
    r.run.result_code = None;
    r.run.state = if r.run.stage.is_none() {
        RunState::Completed
    } else {
        RunState::Queued
    };
    Ok(())
}

#[cfg(all(test, any(target_os = "linux", windows)))]
mod tests;
