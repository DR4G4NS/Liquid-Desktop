use super::{io_error, limit};
use liquid_protocol::{
    Problem, Uuid,
    media_stream::{MediaJob, MediaRequest},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Record {
    pub request: MediaRequest,
    pub stage_id: Uuid,
    #[serde(default)]
    pub stage_identity: Option<liquid_protocol::file_identity::LocalFileIdentity>,
    pub job: MediaJob,
    pub manifest_hash: Option<String>,
    #[serde(default)]
    pub track_identity: Vec<String>,
    #[serde(default)]
    pub live_end_ms: Option<u64>,
    pub sealed: bool,
    pub final_state: String,
    pub kinds: Vec<String>,
    pub output_sha: Option<String>,
    #[serde(default)]
    pub output_bytes: Option<u64>,
}
impl Record {
    pub async fn check_stage(&self, path: &Path) -> Result<(), Problem> {
        let path = path.to_owned();
        let found = tokio::task::spawn_blocking(move || super::stage_identity(&path))
            .await
            .map_err(|_| io_error())??;
        if self.stage_identity.as_ref() != Some(&found) {
            return Err(super::changed());
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Entry {
    pub track: String,
    pub sequence: u64,
    pub period: u64,
    pub signature: String,
    pub name: String,
    pub length: u64,
    pub etag: Option<String>,
    pub key_sha: Option<String>,
    pub init: Option<String>,
    pub duration: u64,
    pub gap: bool,
}
#[derive(Clone)]
pub(super) struct Store {
    path: PathBuf,
}
fn decode<T: serde::de::DeserializeOwned>(raw: String) -> Result<T, Problem> {
    serde_json::from_str(&raw).map_err(|_| io_error())
}
fn encode<T: Serialize>(v: &T) -> Result<String, Problem> {
    serde_json::to_string(v).map_err(|_| io_error())
}
impl Store {
    pub fn open(dir: &Path) -> Result<Self, Problem> {
        let me = Self {
            path: dir.join("media.sqlite"),
        };
        let db = me.connection()?;
        let version: i64 = db
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|_| io_error())?;
        if !(0..=1).contains(&version) {
            return Err(Problem::new(
                "media_schema_version",
                "Este perfil usa una versión multimedia posterior",
                "Abre el perfil con la versión de Liquid que lo creó",
            ));
        }
        db.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS retired(id TEXT PRIMARY KEY); CREATE TABLE IF NOT EXISTS retired_stages(id TEXT PRIMARY KEY,identity TEXT NOT NULL); CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY, record TEXT NOT NULL); CREATE TABLE IF NOT EXISTS segments(id TEXT NOT NULL,track TEXT NOT NULL,seq TEXT NOT NULL,entry TEXT NOT NULL, UNIQUE(id,track,seq)); PRAGMA user_version=1;").map_err(|_|io_error())?;
        crate::automation::publications::install(
            &db,
            "jobs",
            "record",
            "$.job.output",
            "$.output_sha",
            "$.output_bytes",
            "$.job.state",
            "completed",
        )
        .map_err(|_| io_error())?;
        for mut r in Self::list_with(&db)? {
            if ["queued", "running", "remuxing"].contains(&r.job.state.as_str()) {
                r.job.state = "interrupted".into();
                Self::save_with(&db, &r)?;
            }
        }
        Ok(me)
    }
    fn connection(&self) -> Result<Connection, Problem> {
        let db = Connection::open_with_flags(
            &self.path,
            rusqlite::OpenFlags::default() | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(|_| io_error())?;
        db.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(|_| io_error())?;
        db.execute_batch("PRAGMA synchronous=FULL;")
            .map_err(|_| io_error())?;
        Ok(db)
    }
    async fn op<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Problem> {
        let me = self.clone();
        tokio::task::spawn_blocking(move || f(&mut me.connection()?))
            .await
            .map_err(|_| io_error())?
    }
    fn list_with(db: &Connection) -> Result<Vec<Record>, Problem> {
        let mut stmt = db
            .prepare("SELECT record FROM jobs ORDER BY rowid DESC LIMIT 65")
            .map_err(|_| io_error())?;
        let rows = stmt.query_map([], |r| r.get(0)).map_err(|_| io_error())?;
        let all = rows
            .map(|r| decode(r.map_err(|_| io_error())?))
            .collect::<Result<Vec<_>, _>>()?;
        if all.len() > 64 {
            return Err(limit());
        }
        Ok(all)
    }
    pub async fn list(&self) -> Result<Vec<Record>, Problem> {
        self.op(|db| Self::list_with(db)).await
    }
    pub async fn load(&self, id: Uuid) -> Result<Record, Problem> {
        self.op(move |db| {
            let val = db
                .query_row(
                    "SELECT record FROM jobs WHERE id=?1",
                    [id.to_string()],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|_| io_error())?;
            decode(val.ok_or_else(|| {
                Problem::new(
                    "media_job_missing",
                    "Trabajo multimedia desconocido",
                    "Consulta los trabajos del perfil",
                )
            })?)
        })
        .await
    }
    pub async fn retired_stage(
        &self,
        id: Uuid,
    ) -> Result<Option<(Uuid, liquid_protocol::file_identity::LocalFileIdentity)>, Problem> {
        self.op(move |db| {
            db.query_row(
                "SELECT identity FROM retired_stages WHERE id=?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| io_error())?
            .map(decode)
            .transpose()
        })
        .await
    }
    pub async fn retire(
        &self,
        id: Uuid,
        stage_id: Uuid,
        identity: liquid_protocol::file_identity::LocalFileIdentity,
    ) -> Result<(), Problem> {
        self.op(move |db| {
            let tx = db
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(|_| io_error())?;
            let id = id.to_string();
            if tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM retired WHERE id=?1)",
                    [&id],
                    |r| r.get::<_, bool>(0),
                )
                .map_err(|_| io_error())?
            {
                return Ok(());
            }
            if tx
                .execute("DELETE FROM jobs WHERE id=?1", [&id])
                .map_err(|_| io_error())?
                != 1
            {
                return Err(Problem::new(
                    "media_job_missing",
                    "Trabajo desconocido",
                    "Consulta el catálogo",
                ));
            }
            tx.execute("DELETE FROM segments WHERE id=?1", [&id])
                .map_err(|_| io_error())?;
            tx.execute(
                "INSERT INTO retired_stages(id,identity) VALUES (?1,?2)",
                params![&id, encode(&(stage_id, identity))?],
            )
            .map_err(|_| io_error())?;
            tx.execute("INSERT INTO retired VALUES(?1)", [id])
                .map_err(|_| io_error())?;
            tx.commit().map_err(|_| io_error())
        })
        .await
    }
    pub async fn insert(&self, r: &Record) -> Result<Record, Problem> {
        let mut r = r.clone();
        let stage = self.path.with_file_name(r.stage_id.to_string());
        self.op(move |db| {
            let tx = db
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(|_| io_error())?;
            let tombstoned = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM retired WHERE id=?1)",
                    [r.job.id.to_string()],
                    |r| r.get::<_, bool>(0),
                )
                .map_err(|_| io_error())?;
            if tombstoned {
                return Err(Problem::new(
                    "media_retired",
                    "Esta solicitud ya se retiró",
                    "Usa un nuevo identificador para iniciar otro trabajo",
                ));
            }
            if tx
                .query_row(
                    "SELECT (SELECT count(*) FROM retired)+(SELECT count(*) FROM jobs)",
                    [],
                    |r| r.get::<_, i64>(0),
                )
                .map_err(|_| io_error())?
                >= 32768
            {
                return Err(Problem::new(
                    "media_identity_limit",
                    "El perfil conserva 32.768 identidades multimedia",
                    "Usa otro perfil para trabajos nuevos",
                ));
            }
            if tx
                .query_row("SELECT count(*) FROM jobs", [], |r| r.get::<_, i64>(0))
                .map_err(|_| io_error())?
                >= 64
            {
                return Err(limit());
            }
            super::create_private_dir(&stage).map_err(|_| {
                Problem::new(
                    "media_stage_collision",
                    "No se pudo crear el directorio privado nuevo",
                    "Comprueba el espacio y los permisos del perfil antes de reintentar",
                )
            })?;
            let identity = super::stage_identity(&stage)?;
            r.stage_identity = Some(identity.clone());
            let commit = || {
                super::disk::sync_dir(stage.parent().ok_or_else(io_error)?)?;
                tx.execute(
                    "INSERT INTO jobs VALUES(?1,?2)",
                    params![r.job.id.to_string(), encode(&r)?],
                )
                .map_err(|_| io_error())?;
                tx.commit().map_err(|_| io_error())
            };
            if let Err(error) = commit() {
                let rolled_back = db
                    .query_row(
                        "SELECT NOT EXISTS(SELECT 1 FROM jobs WHERE id=?1)",
                        [r.job.id.to_string()],
                        |row| row.get::<_, bool>(0),
                    )
                    .unwrap_or(false);
                if rolled_back
                    && super::stage_identity(&stage).is_ok_and(|actual| actual == identity)
                {
                    // Removes only an empty directory. A concurrent replacement or any
                    // unrecognized contents belong to the operator.
                    let _ = std::fs::remove_dir(&stage);
                }
                return Err(error);
            }
            Ok(r)
        })
        .await
    }
    fn save_with(db: &Connection, r: &Record) -> Result<(), Problem> {
        if db
            .execute(
                "UPDATE jobs SET record=?1 WHERE id=?2",
                params![encode(r)?, r.job.id.to_string()],
            )
            .map_err(|_| io_error())?
            != 1
        {
            return Err(io_error());
        }
        Ok(())
    }
    pub async fn save(&self, r: &Record) -> Result<(), Problem> {
        let r = r.clone();
        self.op(move |db| Self::save_with(db, &r)).await
    }
    pub async fn entry(&self, r: &Record, e: &Entry) -> Result<(), Problem> {
        let r = r.clone();
        let e = e.clone();
        self.op(move |db| {
            let tx = db.transaction().map_err(|_| io_error())?;
            tx.execute(
                "INSERT INTO segments VALUES(?1,?2,?3,?4)",
                params![
                    r.job.id.to_string(),
                    e.track,
                    e.sequence.to_string(),
                    encode(&e)?
                ],
            )
            .map_err(|_| io_error())?;
            Self::save_with(&tx, &r)?;
            tx.commit().map_err(|_| io_error())
        })
        .await
    }
    pub async fn entries(&self, id: Uuid) -> Result<Vec<Entry>, Problem> {
        self.op(move |db| {
            let mut stmt = db
                .prepare("SELECT entry FROM segments WHERE id=?1 ORDER BY rowid LIMIT 4097")
                .map_err(|_| io_error())?;
            let rows = stmt
                .query_map([id.to_string()], |r| r.get(0))
                .map_err(|_| io_error())?;
            let mut all = Vec::new();
            for row in rows {
                all.push(decode(row.map_err(|_| io_error())?)?);
            }
            if all.len() > 4096 {
                return Err(limit());
            }
            Ok(all)
        })
        .await
    }
}
