use super::*;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Record {
    pub job: TorrentJob,
    pub source: String,
    pub stage: String,
    pub identity: disk::DirectoryIdentity,
    pub seed_until: Option<u64>,
    /// Unsettled uploads stay charged after a crash. Never infer a fresh
    /// allowance from an old catalog or from a possibly stale progress file.
    #[serde(default)]
    pub seed_debit: Option<u64>,
    #[serde(default)]
    pub resume_phase: Option<TorrentState>,
    #[serde(default)]
    pub published_events: bool,
    #[serde(default)]
    pub output_parent: Option<disk::DirectoryIdentity>,
}

#[derive(Clone)]
pub(super) struct Store(pub PathBuf);

fn connect(root: &Path) -> Result<Connection, Problem> {
    let db = Connection::open(root.join("catalog.sqlite")).map_err(|_| storage())?;
    db.busy_timeout(Duration::from_secs(4))
        .map_err(|_| storage())?;
    db.execute_batch("PRAGMA synchronous=FULL")
        .map_err(|_| storage())?;
    Ok(db)
}
impl Store {
    pub fn open(root: &Path) -> Result<Self, Problem> {
        let db = connect(root)?;
        let version: u32 = db
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|_| storage())?;
        if version > 2 {
            return Err(err("torrent_schema"));
        }
        if version == 0 {
            db.execute_batch("BEGIN; CREATE TABLE jobs(id TEXT PRIMARY KEY, record TEXT NOT NULL); PRAGMA user_version=1; COMMIT;").map_err(|_| storage())?;
        }
        if version < 2 {
            db.execute_batch("BEGIN; CREATE TABLE retired(id TEXT PRIMARY KEY, removing TEXT); PRAGMA user_version=2; COMMIT;").map_err(|_|storage())?;
        }
        crate::automation::publications::create_outbox(&db).map_err(|_| storage())?;
        let pending = {
            let mut q = db
                .prepare("SELECT removing FROM retired WHERE removing IS NOT NULL LIMIT 129")
                .map_err(|_| storage())?;
            q.query_map([], |r| r.get::<_, String>(0))
                .map_err(|_| storage())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| storage())?
        };
        for raw in pending {
            let record = serde_json::from_str(&raw).map_err(|_| storage())?;
            // A replaced directory can be diagnosed/retried with Retire.
            // Leave the user's directory intact and keep remaining jobs usable.
            let _ = cleanup(&db, root, &record);
        }
        let records = {
            let mut q = db
                .prepare("SELECT record FROM jobs LIMIT 129")
                .map_err(|_| storage())?;
            q.query_map([], |r| r.get::<_, String>(0))
                .map_err(|_| storage())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| storage())?
        };
        if records.len() > 128 {
            return Err(storage());
        }
        for raw in records {
            let mut row: Record = serde_json::from_str(&raw).map_err(|_| storage())?;
            if active_state(row.job.summary.state) {
                row.resume_phase = Some(row.job.summary.state);
                row.job.summary.state = TorrentState::Paused;
                row.job.error = Some("torrent_interrupted".into());
                Self::save(&db, &row)?;
            }
        }
        Ok(Self(root.to_owned()))
    }
    pub async fn op<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Problem> {
        let root = self.0.clone();
        tokio::task::spawn_blocking(move || f(&mut connect(&root)?))
            .await
            .map_err(|_| storage())?
    }
    pub fn save(db: &Connection, row: &Record) -> Result<(), Problem> {
        let raw = serde_json::to_string(row).map_err(|_| storage())?;
        if raw.len() > 98304 {
            return Err(err("torrent_limit"));
        }
        if db
            .execute(
                "UPDATE jobs SET record=?2 WHERE id=?1",
                params![row.job.summary.id.to_string(), raw],
            )
            .map_err(|_| storage())?
            != 1
        {
            return Err(err("torrent_missing"));
        }
        Ok(())
    }
    pub async fn update(&self, row: &Record) -> Result<(), Problem> {
        let r = row.clone();
        self.op(move |db| Self::save(db, &r)).await
    }
    pub async fn get(&self, id: Uuid) -> Result<Option<Record>, Problem> {
        self.op(move |db| {
            let raw: Option<String> = db
                .query_row(
                    "SELECT record FROM jobs WHERE id=?1",
                    [id.to_string()],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|_| storage())?;
            raw.map(|v| serde_json::from_str(&v).map_err(|_| storage()))
                .transpose()
        })
        .await
    }
    // TorrentService serializes Prepare and Retire under its control mutex.
    // Only those commands change catalog capacity. Keep staged file I/O
    // outside a writer transaction so outbox acknowledgements can proceed.
    pub async fn add(&self, id: Uuid, source: String) -> Result<Record, Problem> {
        let root = self.0.clone();
        self.op(move |db| {
            let retired: bool = db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM retired WHERE id=?1)",
                    [id.to_string()],
                    |r| r.get(0),
                )
                .map_err(|_| storage())?;
            if retired {
                return Err(err("torrent_conflict"));
            }
            let count: u32 = db
                .query_row("SELECT count(*) FROM jobs", [], |r| r.get(0))
                .map_err(|_| storage())?;
            if count >= 128 {
                return Err(err("torrent_limit"));
            }
            let stage = tempfile::Builder::new()
                .prefix("swarm-")
                .tempdir_in(root)
                .map_err(|_| storage())?;
            std::fs::create_dir(stage.path().join("payload")).map_err(|_| storage())?;
            if !source.starts_with("magnet:?") {
                let f = disk::open_regular(Path::new(&source))?;
                let mut bytes = Vec::new();
                use std::io::Read;
                f.take(2 * 1024 * 1024 + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|_| storage())?;
                if bytes.len() > 2 * 1024 * 1024 {
                    return Err(err("torrent_limit"));
                }
                disk::write_atomic(stage.path(), "source.torrent", &bytes)?;
            }
            let row = Record {
                job: TorrentJob {
                    summary: TorrentSummary {
                        name: None,
                        id,
                        state: TorrentState::Resolving,
                        available: false,
                        received: 0,
                        wanted: 0,
                    },
                    selection: None,
                    metadata: None,
                    status: Progress::default(),
                    error: None,
                },
                source,
                stage: stage
                    .path()
                    .file_name()
                    .and_then(|v| v.to_str())
                    .ok_or_else(storage)?
                    .into(),
                identity: disk::identity(stage.path())?,
                seed_until: None,
                seed_debit: None,
                resume_phase: None,
                published_events: false,
                output_parent: None,
            };
            let raw = serde_json::to_string(&row).map_err(|_| storage())?;
            disk::sync_dir(stage.path())?;
            disk::sync_dir(stage.path().parent().ok_or_else(storage)?)?;
            db.execute(
                "INSERT INTO jobs VALUES(?1,?2)",
                params![id.to_string(), raw],
            )
            .map_err(|_| storage())?;
            let _ = stage.keep();
            Ok(row)
        })
        .await
    }
    pub async fn publish(
        &self,
        row: Record,
        files: Vec<disk::Publication>,
    ) -> Result<Record, Problem> {
        self.op(move |db| {
            let tx = db.transaction().map_err(|_| storage())?;
            let mut row = row;
            if !row.published_events {
                for file in files {
                    crate::automation::publications::insert(
                        &tx,
                        file.id,
                        &file.path,
                        &file.sha256,
                        file.bytes,
                        None,
                        None,
                    )
                    .map_err(|_| storage())?;
                }
                row.published_events = true;
            }
            Self::save(&tx, &row)?;
            tx.commit().map_err(|_| storage())?;
            Ok(row)
        })
        .await
    }
    pub async fn list(&self) -> Result<Vec<TorrentSummary>, Problem> {
        let root = self.0.clone();
        self.op(move |db| {
            let mut q = db
                .prepare("SELECT record FROM jobs ORDER BY rowid DESC LIMIT 128")
                .map_err(|_| storage())?;
            let mut result = vec![];
            let mut rows = q.query([]).map_err(|_| storage())?;
            while let Some(r) = rows.next().map_err(|_| storage())? {
                let mut record: Record =
                    serde_json::from_str(&r.get::<_, String>(0).map_err(|_| storage())?)
                        .map_err(|_| storage())?;
                if record.job.selection.is_some() {
                    let _ = disk::latest_progress(&root, &mut record);
                }
                record.job.summary.name = record.job.display_name();
                result.push(record.job.summary);
            }
            Ok(result)
        })
        .await
    }
}

fn cleanup(db: &Connection, root: &Path, row: &Record) -> Result<(), Problem> {
    let target = disk::stage_path(root, row)?;
    match std::fs::symlink_metadata(&target) {
        Ok(_) => {
            let path = disk::stage(root, row)?;
            disk::revoke_copy(&path, row)?;
            std::fs::remove_dir_all(path).map_err(|_| storage())?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(_) => return Err(storage()),
    }
    disk::sync_dir(root)?;
    db.execute(
        "UPDATE retired SET removing=NULL WHERE id=?1",
        [row.job.summary.id.to_string()],
    )
    .map_err(|_| storage())?;
    Ok(())
}
impl Store {
    pub async fn retire(&self, id: Uuid) -> Result<(), Problem> {
        let root = self.0.clone();
        self.op(move|db|{
            let key=id.to_string();
            let tx=db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_|storage())?;
            let raw:Option<String>=tx.query_row("SELECT record FROM jobs WHERE id=?1",[&key],|r|r.get(0)).optional().map_err(|_|storage())?;
            let pending=if let Some(raw)=raw{
                let row:Record=serde_json::from_str(&raw).map_err(|_|storage())?;
                if active_state(row.job.summary.state){return Err(err("torrent_state"));}
                disk::stage(&root,&row)?;
                // Preserve idempotency, bounded to the most recent 32768 retirements.
                tx.execute("DELETE FROM retired WHERE rowid IN (SELECT rowid FROM retired WHERE removing IS NULL ORDER BY rowid DESC LIMIT -1 OFFSET 32767)",[]).map_err(|_|storage())?;
                tx.execute("INSERT INTO retired VALUES(?1,?2)",params![key,raw]).map_err(|_|storage())?;
                tx.execute("DELETE FROM jobs WHERE id=?1",[&key]).map_err(|_|storage())?;
                Some(row)
            }else{
                let raw:Option<String>=tx.query_row("SELECT removing FROM retired WHERE id=?1",[&key],|r|r.get::<_,Option<String>>(0)).optional().map_err(|_|storage())?.flatten();
                raw.map(|v|serde_json::from_str(&v).map_err(|_|storage())).transpose()?
            };
            tx.commit().map_err(|_|storage())?;
            if let Some(row)=pending{cleanup(db,&root,&row)?;}
            Ok(())
        }).await
    }
}
