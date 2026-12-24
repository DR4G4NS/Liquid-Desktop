use super::*;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};

#[derive(Clone)]
pub(super) struct Store(PathBuf);
fn sql(_: rusqlite::Error) -> Problem {
    problem(
        "upload_storage",
        "No se pudo acceder al registro de subidas",
        "Revisa el espacio y los permisos del perfil",
    )
}
fn encoding() -> Problem {
    problem(
        "upload_record",
        "El registro de subidas es incompatible",
        "Conserva el perfil y revisa la versión",
    )
}
fn json<T: Serialize>(value: &T) -> Result<String, Problem> {
    serde_json::to_string(value).map_err(|_| encoding())
}
fn decode<T: DeserializeOwned>(s: String) -> Result<T, Problem> {
    serde_json::from_str(&s).map_err(|_| encoding())
}

impl Store {
    pub async fn open(profile: &Path) -> Result<Self, Problem> {
        let store = Self(profile.join("uploads.sqlite"));
        store.with(|c| {
            let version: u32 = c.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(sql)?;
            if version > 1 { return Err(encoding()); }
            c.execute_batch("
                PRAGMA journal_mode=WAL;
                BEGIN IMMEDIATE;
                CREATE TABLE IF NOT EXISTS destinations(id TEXT PRIMARY KEY, data TEXT NOT NULL);
                CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY, dest TEXT NOT NULL, data TEXT NOT NULL);
                CREATE INDEX IF NOT EXISTS jobs_dest ON jobs(dest);
                CREATE TABLE IF NOT EXISTS links(id TEXT PRIMARY KEY, job TEXT NOT NULL, data TEXT NOT NULL);
                CREATE INDEX IF NOT EXISTS links_job ON links(job);
                CREATE TABLE IF NOT EXISTS retired(id TEXT PRIMARY KEY);
                PRAGMA user_version=1;
                COMMIT;
            ").map_err(sql)?;
            c.execute("UPDATE jobs SET data=json_set(data,'$.job.state','interrupted')
                       WHERE json_extract(data,'$.job.state') IN ('running','queued')", []).map_err(sql)?;
            Ok(())
        }).await?;
        Ok(store)
    }
    async fn with<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Problem> {
        let p = self.0.clone();
        tokio::task::spawn_blocking(move || {
            let mut c = Connection::open(p).map_err(sql)?;
            c.busy_timeout(std::time::Duration::from_secs(6))
                .map_err(sql)?;
            c.pragma_update(None, "synchronous", "FULL").map_err(sql)?;
            f(&mut c)
        })
        .await
        .map_err(|_| encoding())?
    }
    fn rows<T: DeserializeOwned>(c: &Connection, q: &str) -> Result<Vec<T>, Problem> {
        let mut s = c.prepare(q).map_err(sql)?;
        let rows = s.query_map([], |r| r.get::<_, String>(0)).map_err(sql)?;
        rows.map(|v| decode(v.map_err(sql)?)).collect()
    }
    fn get<T: DeserializeOwned>(c: &Connection, q: &str, id: Uuid) -> Result<Option<T>, Problem> {
        c.query_row(q, [id.to_string()], |r| r.get::<_, String>(0))
            .optional()
            .map_err(sql)?
            .map(decode)
            .transpose()
    }
    fn count(c: &Connection, q: &str) -> Result<u32, Problem> {
        c.query_row(q, [], |r| r.get(0)).map_err(sql)
    }
    fn write(c: &Connection, r: &Record) -> Result<(), Problem> {
        if c.execute(
            "UPDATE jobs SET data=?2 WHERE id=?1",
            params![r.job.id.to_string(), json(r)?],
        )
        .map_err(sql)?
            != 1
        {
            return Err(missing());
        }
        Ok(())
    }
    pub async fn dests(&self) -> Result<Vec<Destination>, Problem> {
        self.with(|c| Self::rows(c, "SELECT data FROM destinations ORDER BY rowid"))
            .await
    }
    pub async fn dest(&self, id: Uuid) -> Result<Destination, Problem> {
        self.with(move |c| {
            Self::get(c, "SELECT data FROM destinations WHERE id=?1", id)?.ok_or_else(missing)
        })
        .await
    }
    pub async fn add_dest(&self, d: Destination) -> Result<(), Problem> {
        self.with(move |c| {
            if let Some(old) =
                Self::get::<Destination>(c, "SELECT data FROM destinations WHERE id=?1", d.id)?
            {
                return if old == d { Ok(()) } else { Err(conflict()) };
            }
            if Self::count(c, "SELECT count(*) FROM destinations")? >= 32 {
                return Err(limit());
            }
            c.execute(
                "INSERT INTO destinations VALUES(?1,?2)",
                params![d.id.to_string(), json(&d)?],
            )
            .map_err(sql)?;
            Ok(())
        })
        .await
    }
    pub async fn remove_dest(&self, id: Uuid) -> Result<(), Problem> {
        self.with(move |c| {
            let used: bool = c
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM jobs WHERE dest=?1)",
                    [id.to_string()],
                    |r| r.get(0),
                )
                .map_err(sql)?;
            if used {
                return Err(problem(
                    "upload_in_use",
                    "El destino tiene trabajos vinculados",
                    "Retira los registros y revoca los enlaces antes de quitarlo",
                ));
            }
            c.execute("DELETE FROM destinations WHERE id=?1", [id.to_string()])
                .map_err(sql)?;
            Ok(())
        })
        .await
    }
    pub async fn jobs(&self) -> Result<Vec<UploadJob>, Problem> {
        self.with(|c| {
            Self::rows::<UploadJob>(
                c,
                "SELECT json_extract(data,'$.job') FROM jobs ORDER BY rowid DESC",
            )
        })
        .await
    }
    pub async fn record(&self, id: Uuid) -> Result<Record, Problem> {
        self.with(move |c| {
            Self::get(c, "SELECT data FROM jobs WHERE id=?1", id)?.ok_or_else(missing)
        })
        .await
    }
    pub async fn insert(&self, r: Record) -> Result<(Record, bool), Problem> {
        self.with(move |c| {
            if let Some(old) =
                Self::get::<Record>(c, "SELECT data FROM jobs WHERE id=?1", r.job.id)?
            {
                if old.job.source != r.job.source
                    || old.job.key != r.job.key
                    || old.job.destination != r.job.destination
                    || old.expected != r.expected
                {
                    return Err(conflict());
                }
                return Ok((old, false));
            }
            if c.query_row(
                "SELECT EXISTS(SELECT 1 FROM retired WHERE id=?1)",
                [r.job.id.to_string()],
                |row| row.get::<_, bool>(0),
            )
            .map_err(sql)?
            {
                return Err(conflict());
            }
            if Self::count(c, "SELECT count(*) FROM jobs")? >= 64 {
                return Err(limit());
            }
            c.execute(
                "INSERT INTO jobs VALUES(?1,?2,?3)",
                params![
                    r.job.id.to_string(),
                    r.job.destination.to_string(),
                    json(&r)?
                ],
            )
            .map_err(sql)?;
            Ok((r, true))
        })
        .await
    }
    pub async fn save(&self, r: &Record) -> Result<(), Problem> {
        let r = r.clone();
        self.with(move |c| Self::write(c, &r)).await
    }
    pub async fn retire(&self, id: Uuid) -> Result<(), Problem> {
        self.with(move |c| {
            let tx = c
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(sql)?;
            let key = id.to_string();
            let retired: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM retired WHERE id=?1)",
                    [&key],
                    |row| row.get(0),
                )
                .map_err(sql)?;
            if retired {
                return Ok(());
            }
            let stage: Record =
                Self::get(&tx, "SELECT data FROM jobs WHERE id=?1", id)?.ok_or_else(missing)?;
            if !matches!(
                stage.job.state,
                UploadState::Complete | UploadState::Cancelled
            ) {
                return Err(conflict());
            }
            let active_link: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM links WHERE job=?1
                 AND json_extract(data,'$.info.state') != 'revoked')",
                    [&key],
                    |row| row.get(0),
                )
                .map_err(sql)?;
            if active_link {
                return Err(conflict());
            }
            if Self::count(&tx, "SELECT count(*) FROM retired")? >= 16384 {
                return Err(limit());
            }
            tx.execute("DELETE FROM links WHERE job=?1", [&key])
                .map_err(sql)?;
            tx.execute("DELETE FROM jobs WHERE id=?1", [&key])
                .map_err(sql)?;
            tx.execute("INSERT INTO retired VALUES(?1)", [&key])
                .map_err(sql)?;
            tx.commit().map_err(sql)
        })
        .await
    }
    pub async fn links(&self) -> Result<Vec<ShareLink>, Problem> {
        self.with(|c| {
            Self::rows(
                c,
                "SELECT json_extract(data,'$.info') FROM links ORDER BY rowid DESC",
            )
        })
        .await
    }
    pub async fn link(&self, id: Uuid) -> Result<Option<LinkRecord>, Problem> {
        self.with(move |c| Self::get(c, "SELECT data FROM links WHERE id=?1", id))
            .await
    }
    pub async fn put_link(&self, r: LinkRecord) -> Result<(), Problem> {
        self.with(move |connection| {
            let tx = connection
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(sql)?;
            let exists: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM jobs WHERE id=?1)",
                    [r.info.upload.to_string()],
                    |row| row.get(0),
                )
                .map_err(sql)?;
            if !exists {
                return Err(missing());
            }
            let old =
                Self::get::<LinkRecord>(&tx, "SELECT data FROM links WHERE id=?1", r.info.id)?;
            if old.is_none() && Self::count(&tx, "SELECT count(*) FROM links")? >= 256 {
                return Err(limit());
            }
            tx.execute(
                "INSERT INTO links VALUES(?1,?2,?3)
                 ON CONFLICT(id) DO UPDATE SET data=excluded.data",
                params![r.info.id.to_string(), r.info.upload.to_string(), json(&r)?],
            )
            .map_err(sql)?;
            tx.commit().map_err(sql)
        })
        .await
    }
}
