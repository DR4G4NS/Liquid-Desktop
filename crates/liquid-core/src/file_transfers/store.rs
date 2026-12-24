use super::*;
use liquid_protocol::file_identity::LocalFileIdentity;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Spec {
    pub source: FileSource,
    pub output: PathBuf,
    pub expected_sha256: Option<String>,
    pub max_bytes: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Record {
    pub spec: Spec,
    pub job: FileJob,
    pub stage: PathBuf,
    pub identity: Option<LocalFileIdentity>,
    pub prefix_sha: String,
    pub restart: bool,
}

#[derive(Clone)]
pub(super) struct Store(PathBuf);
impl Store {
    pub fn open(dir: &Path) -> Result<Self, Problem> {
        let store = Self(dir.join("file-transfers.sqlite"));
        let mut db = store.conn()?;
        let version: u32 = db
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(|_| storage())?;
        if version > 1 {
            return Err(err(
                "file_profile_version",
                "El registro de descargas requiere una versión más reciente",
                "Actualiza Liquid",
            ));
        }
        db.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY, record TEXT NOT NULL); CREATE TABLE IF NOT EXISTS retired(id TEXT PRIMARY KEY,partial TEXT); PRAGMA user_version=1;").map_err(|_|storage())?;
        crate::automation::publications::install(
            &db,
            "jobs",
            "record",
            "$.job.output",
            "$.job.sha256",
            "$.job.durable_bytes",
            "$.job.state",
            "completed",
        )
        .map_err(|_| storage())?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| storage())?;
        for mut r in Self::all(&tx)? {
            if matches!(r.job.state, FileState::Running | FileState::Queued) {
                r.job.state = FileState::Interrupted;
                Self::write(&tx, &r)?;
            }
        }
        tx.commit().map_err(|_| storage())?;
        Ok(store)
    }
    fn conn(&self) -> Result<Connection, Problem> {
        let db = Connection::open_with_flags(
            &self.0,
            rusqlite::OpenFlags::default() | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(|_| storage())?;
        db.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(|_| storage())?;
        db.execute_batch("PRAGMA synchronous=FULL")
            .map_err(|_| storage())?;
        Ok(db)
    }
    async fn op<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Problem> {
        let me = self.clone();
        tokio::task::spawn_blocking(move || f(&mut me.conn()?))
            .await
            .map_err(|_| storage())?
    }
    fn all(db: &Connection) -> Result<Vec<Record>, Problem> {
        let mut q = db
            .prepare("SELECT record FROM jobs ORDER BY rowid DESC LIMIT 65")
            .map_err(|_| storage())?;
        let mut result = vec![];
        for row in q
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|_| storage())?
        {
            result.push(serde_json::from_str(&row.map_err(|_| storage())?).map_err(|_| storage())?);
        }
        if result.len() > 64 {
            return Err(storage());
        }
        Ok(result)
    }
    fn get(db: &Connection, id: Uuid) -> Result<Option<Record>, Problem> {
        let value: Option<String> = db
            .query_row(
                "SELECT record FROM jobs WHERE id=?1",
                [id.to_string()],
                |r| r.get(0),
            )
            .optional()
            .map_err(|_| storage())?;
        value
            .map(|s| serde_json::from_str(&s).map_err(|_| storage()))
            .transpose()
    }
    fn write(db: &Connection, r: &Record) -> Result<(), Problem> {
        let n = db
            .execute(
                "UPDATE jobs SET record=?2 WHERE id=?1",
                params![
                    r.job.id.to_string(),
                    serde_json::to_string(r).map_err(|_| storage())?
                ],
            )
            .map_err(|_| storage())?;
        if n != 1 {
            return Err(storage());
        }
        Ok(())
    }
    pub async fn list(&self) -> Result<Vec<FileJob>, Problem> {
        self.op(|db| Ok(Self::all(db)?.into_iter().map(|r| r.job).collect()))
            .await
    }
    pub async fn lookup(&self, id: Uuid) -> Result<Option<Record>, Problem> {
        self.op(move |db| Self::get(db, id)).await
    }
    pub async fn load(&self, id: Uuid) -> Result<Record, Problem> {
        self.op(move |db| Self::get(db, id)?.ok_or_else(missing))
            .await
    }
    pub async fn save(&self, r: &Record) -> Result<(), Problem> {
        let r = r.clone();
        self.op(move |db| Self::write(db, &r)).await
    }
    pub async fn insert(&self, r: Record) -> Result<(Record, bool), Problem> {
        self.op(move |db| {
            let tx = db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(|_| storage())?;
            if let Some(previous) = Self::get(&tx, r.job.id)? {
                if previous.spec != r.spec {
                    return Err(err(
                        "file_id_conflict",
                        "El ID identifica una solicitud distinta",
                        "Utiliza un ID nuevo",
                    ));
                }
                return Ok((previous, false));
            }
            if tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM retired WHERE id=?1)",
                    [r.job.id.to_string()],
                    |row| row.get::<_, bool>(0),
                )
                .map_err(|_| storage())?
            {
                return Err(missing());
            }
            let (jobs, retired): (u32, u32) = tx
                .query_row(
                    "SELECT (SELECT count(*) FROM jobs),(SELECT count(*) FROM retired)",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .map_err(|_| storage())?;
            if jobs >= 64 || jobs + retired >= 32768 {
                return Err(capacity());
            }
            tx.execute(
                "INSERT INTO jobs VALUES(?1,?2)",
                params![
                    r.job.id.to_string(),
                    serde_json::to_string(&r).map_err(|_| storage())?
                ],
            )
            .map_err(|_| storage())?;
            tx.commit().map_err(|_| storage())?;
            Ok((r, true))
        })
        .await
    }
    pub async fn retire(&self, id: Uuid) -> Result<Option<PathBuf>, Problem> {
        self.op(move |db| {
            let tx = db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(|_| storage())?;
            let previous: Option<Option<String>> = tx
                .query_row(
                    "SELECT partial FROM retired WHERE id=?1",
                    [id.to_string()],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|_| storage())?;
            if let Some(receipt) = previous {
                return Ok(receipt.map(PathBuf::from));
            }
            let r = Self::get(&tx, id)?.ok_or_else(missing)?;
            let partial =
                (r.job.state != FileState::Completed && r.identity.is_some()).then_some(r.stage);
            tx.execute(
                "INSERT INTO retired VALUES(?1,?2)",
                params![id.to_string(), partial.as_deref().and_then(Path::to_str)],
            )
            .map_err(|_| storage())?;
            tx.execute("DELETE FROM jobs WHERE id=?1", [id.to_string()])
                .map_err(|_| storage())?;
            tx.commit().map_err(|_| storage())?;
            Ok(partial)
        })
        .await
    }
}
