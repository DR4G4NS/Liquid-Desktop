//! Per-profile subscriptions, webhook outbox and local observations.
mod appearance;
mod environment;
mod feed;
mod hooks;
pub(super) mod publications;
mod stats;
use super::{engine::Engine, providers::ProviderService, service::Service};
use liquid_protocol::{Problem, Uuid, automation::*};
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Semaphore;
use url::Url;

pub(crate) fn problem(code: &str, detail: &str, action: &str) -> Problem {
    Problem::new(code, detail, action)
}
fn db_err(_: rusqlite::Error) -> Problem {
    problem(
        "automation_storage",
        "No se pudo leer o actualizar el registro de automatización",
        "Comprueba espacio, versión del perfil y permisos",
    )
}
fn invalid() -> Problem {
    problem(
        "automation_invalid",
        "Los parámetros superan los límites o no corresponden a la operación",
        "Revisa los campos y el destino",
    )
}
fn full() -> Problem {
    problem(
        "automation_capacity",
        "Se alcanzó el límite de registros de automatización",
        "Retira entradas antiguas o espera a que se entreguen las pendientes",
    )
}
fn busy() -> Problem {
    problem(
        "automation_busy",
        "Hay una operación de automatización en curso",
        "Vuelve a consultar en unos segundos",
    )
}
fn missing() -> Problem {
    problem(
        "automation_missing",
        "La entrada seleccionada ya no está disponible",
        "Actualiza la lista",
    )
}
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
fn url(s: &str) -> Result<Url, Problem> {
    let u = Url::parse(s).map_err(|_| invalid())?;
    if s.len() > 8192
        || s.chars().any(char::is_control)
        || !u.has_host()
        || !matches!(u.scheme(), "https" | "http")
        || u.password().is_some()
        || !u.username().is_empty()
        || u.fragment().is_some()
    {
        return Err(invalid());
    }
    Ok(u)
}
fn title_ok(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 160 && !s.chars().any(char::is_control)
}
pub(super) fn encode<T: serde::Serialize>(x: &T) -> Result<String, Problem> {
    serde_json::to_string(x).map_err(|_| invalid())
}
pub(super) fn decode<T: serde::de::DeserializeOwned>(x: String) -> Result<T, Problem> {
    serde_json::from_str(&x).map_err(|_| invalid())
}

#[derive(Clone)]
pub(crate) struct AutomationService {
    db: Arc<PathBuf>,
    primary_db: Arc<PathBuf>,
    http: reqwest::Client,
    providers: ProviderService,
    engine: Engine,
    observation: Arc<tokio::sync::Mutex<()>>,
    session: Uuid,
    session_start: std::time::Instant,
    feeds: Arc<Semaphore>,
    hooks: Arc<Semaphore>,
    diagnostics: Arc<Mutex<Option<String>>>,
    appearance: Arc<Mutex<liquid_protocol::Appearance>>,
}
impl AutomationService {
    pub async fn open(
        profile: &Path,
        primary_db: Arc<PathBuf>,
        providers: ProviderService,
        engine: Engine,
    ) -> Result<Self, Problem> {
        let me = Self {
            db: Arc::new(profile.join("automation.sqlite")),
            primary_db,
            providers,
            engine,
            diagnostics: Default::default(),
            appearance: Default::default(),
            observation: Default::default(),
            session: Uuid::new_v4(),
            session_start: std::time::Instant::now(),
            feeds: Arc::new(Semaphore::new(1)),
            hooks: Arc::new(Semaphore::new(1)),
            http: reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(Duration::from_secs(3))
                .timeout(Duration::from_secs(7))
                .build()
                .map_err(|_| invalid())?,
        };
        let saved = me.op(|db|{
            let v:i64=db.pragma_query_value(None,"user_version",|r|r.get(0)).map_err(db_err)?;
            if v>2{return Err(problem("automation_version","El registro de automatización requiere una versión más reciente","Actualiza Liquid"));}
            db.execute_batch("PRAGMA journal_mode=WAL;BEGIN IMMEDIATE;
             CREATE TABLE IF NOT EXISTS settings(k TEXT PRIMARY KEY,v TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS feeds(id TEXT PRIMARY KEY,spec TEXT NOT NULL,enabled INTEGER NOT NULL,due INTEGER NOT NULL,failures INTEGER NOT NULL DEFAULT 0,error TEXT,etag TEXT,modified TEXT);
             CREATE TABLE IF NOT EXISTS items(seq INTEGER PRIMARY KEY,feed TEXT NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,identity TEXT NOT NULL,fingerprint TEXT NOT NULL,title TEXT NOT NULL,url TEXT NOT NULL,directory TEXT NOT NULL,status TEXT NOT NULL,request TEXT NOT NULL,batch TEXT,UNIQUE(feed,identity));
             CREATE INDEX IF NOT EXISTS items_feed ON items(feed,seq);CREATE INDEX IF NOT EXISTS items_status ON items(status,seq);
             CREATE TABLE IF NOT EXISTS hooks(id TEXT PRIMARY KEY,spec TEXT NOT NULL,born INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS deliveries(id TEXT PRIMARY KEY,hook TEXT NOT NULL REFERENCES hooks(id) ON DELETE CASCADE,event TEXT NOT NULL,state TEXT NOT NULL,tries INTEGER NOT NULL,due INTEGER NOT NULL,error TEXT,body TEXT NOT NULL,stage INTEGER NOT NULL,UNIQUE(hook,event));
             CREATE INDEX IF NOT EXISTS delivery_due ON deliveries(state,due);
             CREATE TABLE IF NOT EXISTS artifacts(id TEXT PRIMARY KEY,day INTEGER NOT NULL,bytes INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS sample(day INTEGER PRIMARY KEY,network INTEGER NOT NULL,repeated INTEGER NOT NULL,cpu INTEGER,helper_cpu INTEGER,rss INTEGER,helper_rss INTEGER);
             CREATE TABLE IF NOT EXISTS sample_cursor(singleton INTEGER PRIMARY KEY,session TEXT NOT NULL,network INTEGER NOT NULL,repeated INTEGER NOT NULL,cpu INTEGER,helper_cpu INTEGER);
             CREATE TABLE IF NOT EXISTS daily(day INTEGER PRIMARY KEY,files INTEGER NOT NULL,useful INTEGER NOT NULL,durable INTEGER NOT NULL);
             ").map_err(db_err)?;
            stats::init(db)?;
            db.execute_batch("PRAGMA user_version=2; COMMIT").map_err(db_err)?;
            appearance::read(db)
        }).await?;
        *me.appearance.lock().unwrap_or_else(|e| e.into_inner()) = saved;
        Ok(me)
    }
    async fn op<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Problem> {
        let path = self.db.clone();
        tokio::task::spawn_blocking(move || {
            let mut db = Connection::open_with_flags(
                &*path,
                rusqlite::OpenFlags::default() | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
            )
            .map_err(db_err)?;
            // Feeds, deliveries and statistics open independent connections.
            // Reserve the writer before reading any transaction that can write.
            db.set_transaction_behavior(rusqlite::TransactionBehavior::Immediate);
            db.busy_timeout(Duration::from_secs(3)).map_err(db_err)?;
            db.execute_batch("PRAGMA foreign_keys=ON;PRAGMA synchronous=FULL")
                .map_err(db_err)?;
            f(&mut db)
        })
        .await
        .map_err(|_| busy())?
    }
    pub async fn note_error(&self, p: &Problem) {
        let _observation = self.observation.lock().await;
        *self.diagnostics.lock().unwrap_or_else(|e| e.into_inner()) = Some(p.code.clone());
        self.count_operation_error().await;
    }
    pub async fn call(
        &self,
        service: &Service,
        req: AutomationRequest,
    ) -> Result<AutomationReply, Problem> {
        let result = self.dispatch(service, req).await;
        if result.is_err() {
            self.count_operation_error().await;
        }
        result
    }
    async fn count_operation_error(&self) {
        // A storage failure must not replace the original operation diagnostic.
        let _ = self.op(|db| stats::count_error(db, now() / 86400)).await;
    }
    async fn dispatch(
        &self,
        service: &Service,
        req: AutomationRequest,
    ) -> Result<AutomationReply, Problem> {
        use AutomationRequest::*;
        match req {
            FeedPreview { url, contains } => self.preview(&url, &contains).await,
            FeedSave { spec } => self.save_feed(spec).await,
            Feeds => self.feed_list().await,
            FeedPoll { id } => {
                self.poll(id, true).await?;
                self.drain_items(service).await?;
                self.feed_items(id).await
            }
            FeedItems { id } => self.feed_items(id).await,
            FeedRemove { id } | HookRemove { id } => {
                let semaphore = if matches!(req, FeedRemove { .. }) {
                    &self.feeds
                } else {
                    &self.hooks
                };
                let _permit = semaphore.acquire().await.map_err(|_| busy())?;
                let table = if matches!(req, FeedRemove { .. }) {
                    "feeds"
                } else {
                    "hooks"
                };
                self.op(move |d| {
                    if d.execute(
                        &format!("DELETE FROM {table} WHERE id=?1"),
                        [id.to_string()],
                    )
                    .map_err(db_err)?
                        == 0
                    {
                        return Err(missing());
                    }
                    Ok(AutomationReply::Removed { id })
                })
                .await
            }
            HookSave { spec } => self.save_hook(spec).await,
            Hooks => self.hook_list().await,
            Deliveries => self.deliveries().await,
            Conditions => Ok(AutomationReply::Conditions(self.conditions().await?)),
            SetConditions { policy } => self.set_conditions(policy).await,
            Stats => Ok(AutomationReply::Stats(self.stats().await?)),
            Export { path } => self.export(path).await,
            Retention { days } => self.retention(days).await,
            ClearStats => self.clear_stats().await,
        }
    }
    pub async fn tick(&self, service: &Service) -> Result<(), Problem> {
        let due = self
            .op(|d| {
                d.query_row(
                    "SELECT id FROM feeds WHERE enabled=1 AND due<=? ORDER BY due,id LIMIT 1",
                    [now()],
                    |r| r.get::<_, String>(0),
                )
                .optional()
                .map_err(db_err)
            })
            .await?;
        if let Some(id) = due
            && let Err(p) = self
                .poll(Uuid::parse_str(&id).map_err(|_| invalid())?, false)
                .await
        {
            self.note_error(&p).await;
        }
        self.drain_items(service).await?;
        self.deliver_one().await
    }
}
