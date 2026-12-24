//! Crash-safe bridge from terminal job transactions to optional postprocessing.
//! The trigger stores only public artifact identity; acknowledgement follows both consumers.
use super::*;
use liquid_protocol::workflows::PublishedArtifact;

// Schema 29 validates these trigger definitions on reopen; changes need a migration.
const CAPACITY_TRIGGER: &str = "CREATE TRIGGER IF NOT EXISTS published_capacity BEFORE INSERT ON published_outbox
        WHEN NOT EXISTS(SELECT 1 FROM published_outbox WHERE id=NEW.id) AND (SELECT COUNT(*) FROM published_outbox)>=16384
        BEGIN SELECT RAISE(ABORT,'publication queue full'); END";
const HTTP_FIELDS: [&str; 7] = [
    "jobs",
    "record",
    "$.job.destination",
    "$.job.local_sha256",
    "$.job.durable_bytes",
    "$.job.state",
    "completed",
];
pub(crate) fn create_outbox(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS published_outbox(
        id TEXT PRIMARY KEY,path TEXT NOT NULL,sha TEXT NOT NULL,bytes INTEGER NOT NULL,
        origin TEXT,queue TEXT,published_ms INTEGER NOT NULL,retry_at INTEGER NOT NULL DEFAULT 0);",
    )?;
    db.execute_batch(CAPACITY_TRIGGER)
}
pub(crate) fn install_http(db: &Connection) -> rusqlite::Result<()> {
    create_outbox(db)?;
    db.execute_batch(&transition_trigger(HTTP_FIELDS))
}
pub(crate) fn validate_http(db: &Connection) -> rusqlite::Result<bool> {
    let job_trigger = transition_trigger(HTTP_FIELDS);
    for (name, table, definition) in [
        ("on_job_published", "jobs", job_trigger.as_str()),
        ("published_capacity", "published_outbox", CAPACITY_TRIGGER),
    ] {
        // sqlite_schema canonicalizes CREATE TRIGGER IF NOT EXISTS to CREATE TRIGGER.
        let expected = definition.replacen(" IF NOT EXISTS", "", 1);
        let matches: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema
             WHERE type='trigger' AND name=?1 AND tbl_name=?2 AND sql=?3)",
            params![name, table, expected],
            |row| row.get(0),
        )?;
        if !matches {
            return Ok(false);
        }
    }
    Ok(true)
}
/// Called inside the transaction that publishes a selected torrent file set.
pub(crate) fn insert(
    db: &Connection,
    id: Uuid,
    path: &Path,
    sha: &str,
    bytes: u64,
    origin: Option<&str>,
    queue: Option<Uuid>,
) -> rusqlite::Result<()> {
    let path = path
        .to_str()
        .ok_or_else(|| rusqlite::Error::InvalidPath(path.to_owned()))?;
    let bytes =
        i64::try_from(bytes).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    db.execute("INSERT OR IGNORE INTO published_outbox(id,path,sha,bytes,origin,queue,published_ms) VALUES(?,?,?,?,?,?,CAST(unixepoch('subsec')*1000 AS INTEGER))",
        params![id.to_string(),path,sha,bytes,origin,queue.map(|v|v.to_string())])?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn install(
    db: &Connection,
    table: &str,
    col: &str,
    path: &str,
    sha: &str,
    bytes: &str,
    state: &str,
    complete: &str,
) -> rusqlite::Result<()> {
    // All identifiers and JSON paths are static literals supplied by the three schema owners.
    create_outbox(db)?;
    db.execute_batch(&transition_trigger([
        table, col, path, sha, bytes, state, complete,
    ]))
}
fn transition_trigger([table, col, path, sha, bytes, state, complete]: [&str; 7]) -> String {
    // Inspect length before evaluating JSON functions on externally modified cells.
    // CASE is lazy in SQLite. Malformed or oversized data never emits a publication.
    let max_json = liquid_protocol::storage::MAX_LEGACY_RECORD_BYTES;
    format!("CREATE TRIGGER IF NOT EXISTS on_job_published AFTER UPDATE OF {col} ON {table}
        WHEN CASE WHEN length(CAST(NEW.{col} AS BLOB))<={max_json}
          AND length(CAST(OLD.{col} AS BLOB))<={max_json}
          THEN CASE WHEN json_valid(NEW.{col}) AND json_valid(OLD.{col})
            THEN json_extract(NEW.{col},'{state}')='{complete}' AND json_extract(OLD.{col},'{state}') IS NOT '{complete}'
              AND json_extract(NEW.{col},'{sha}') IS NOT NULL END END BEGIN
          INSERT OR IGNORE INTO published_outbox(id,path,sha,bytes,origin,queue,published_ms) VALUES(NEW.id,json_extract(NEW.{col},'{path}'),
          json_extract(NEW.{col},'{sha}'),COALESCE(json_extract(NEW.{col},'{bytes}'),0),
          json_extract(NEW.{col},'$.job.source'),json_extract(NEW.{col},'$.job.placement.queue_id'),
          CAST(unixepoch('subsec')*1000 AS INTEGER)); END")
}
pub(crate) struct Event {
    pub source_id: Uuid,
    pub artifact: PublishedArtifact,
    pub bytes: u64,
    pub ms: i64,
}
async fn with_db<T: Send + 'static>(
    path: PathBuf,
    f: impl FnOnce(Connection) -> rusqlite::Result<T> + Send + 'static,
) -> Result<T, Problem> {
    tokio::task::spawn_blocking(move || {
        let db = Connection::open_with_flags(
            path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(db_err)?;
        db.busy_timeout(Duration::from_secs(2)).map_err(db_err)?;
        f(db).map_err(db_err)
    })
    .await
    .map_err(|_| busy())?
}
pub(crate) async fn pending(path: PathBuf, domain: &str) -> Result<Vec<Event>, Problem> {
    if !tokio::fs::try_exists(&path).await.map_err(|_| invalid())? {
        return Ok(vec![]);
    }
    let rows=with_db(path,|db|{
        if !db.table_exists(None,"published_outbox")?{return Ok(vec![]);}
        let mut stmt=db.prepare("SELECT id,path,sha,bytes,origin,queue,published_ms FROM published_outbox WHERE retry_at<=unixepoch() ORDER BY rowid LIMIT 32")?;
        stmt.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,Option<String>>(4)?,r.get::<_,Option<String>>(5)?,r.get::<_,i64>(6)?)))?.collect()
    }).await?;
    rows.into_iter()
        .map(|(id, path, sha256, bytes, origin, queue, ms)| {
            let source_id = Uuid::parse_str(&id).map_err(|_| invalid())?;
            Ok(Event {
                source_id,
                artifact: PublishedArtifact {
                    id: artifact_id(domain, source_id),
                    path: path.into(),
                    sha256,
                    origin,
                    queue: queue
                        .map(|v| Uuid::parse_str(&v))
                        .transpose()
                        .map_err(|_| invalid())?,
                    published_ms: ms,
                },
                bytes: bytes.try_into().map_err(|_| invalid())?,
                ms,
            })
        })
        .collect()
}
#[derive(Clone, Copy)]
pub(crate) enum Delivery {
    Acknowledged,
    Deferred,
}

impl Delivery {
    pub(crate) fn apply(self, db: &Connection, id: Uuid) -> rusqlite::Result<()> {
        let statement = match self {
            Self::Acknowledged => "DELETE FROM published_outbox WHERE id=?",
            Self::Deferred => "UPDATE published_outbox SET retry_at=unixepoch()+30 WHERE id=?",
        };
        db.execute(statement, [id.to_string()]).map(|_| ())
    }
}

pub(crate) async fn record_delivery(
    store: &crate::store::Store,
    path: &Path,
    id: Uuid,
    update: Delivery,
) -> Result<(), Problem> {
    // The HTTP store is a single-writer actor. A second WAL writer between
    // its reads and writes invalidates the actor's transaction snapshot.
    if path == store.database_path.as_path() {
        return store.record_publication_delivery(id, update).await;
    }
    with_db(path.to_owned(), move |db| update.apply(&db, id)).await
}

fn artifact_id(domain: &str, source: Uuid) -> Uuid {
    // Library references retain the HTTP ID. Other RPCs accept caller-chosen
    // request IDs, scoped to their backend, so give each its own namespace.
    if domain == "http" {
        return source;
    }
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"Liquid published artifact v1");
    hash.update(domain.as_bytes());
    hash.update(source.as_bytes());
    let digest = hash.finalize();
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&digest[..16]);
    uuid::Builder::from_custom_bytes(bytes).into_uuid()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_publication_queue_allows_replay_and_preserves_new_terminal_event_for_retry() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE jobs(id TEXT PRIMARY KEY,record TEXT NOT NULL);")
            .unwrap();
        install_http(&db).unwrap();
        db.execute_batch(r#"WITH RECURSIVE slots(n) AS (VALUES(1) UNION ALL SELECT n+1 FROM slots WHERE n<16384)
            INSERT INTO published_outbox(id,path,sha,bytes,published_ms) SELECT CAST(n AS TEXT),'fixture','digest',0,0 FROM slots;
            INSERT INTO jobs VALUES('pending','{"job":{"state":"finalizing"}}');"#).unwrap();
        // A repeated receipt consumes no slot, even with all slots occupied.
        assert_eq!(db.execute("INSERT OR IGNORE INTO published_outbox SELECT * FROM published_outbox WHERE id='1'",[]).unwrap(),0);
        let completed=serde_json::json!({"job":{"state":"completed","destination":"/fixture","local_sha256":"digest","durable_bytes":5}}).to_string();
        let finish = || db.execute("UPDATE jobs SET record=? WHERE id='pending'", [&completed]);
        assert!(finish().is_err());
        assert_eq!(
            db.query_row(
                "SELECT json_extract(record,'$.job.state') FROM jobs",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "finalizing"
        );
        db.execute("DELETE FROM published_outbox WHERE id='1'", [])
            .unwrap();
        assert_eq!(finish().unwrap(), 1);
        assert_eq!(
            db.query_row(
                "SELECT bytes FROM published_outbox WHERE id='pending'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            5
        );
    }

    #[tokio::test]
    async fn http_outbox_delivery_uses_the_primary_writer_and_stops_after_its_barrier() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("state.sqlite");
        let store = crate::store::Store::open(&path).unwrap();
        let id = Uuid::new_v4();
        let observer = Connection::open(&path).unwrap();
        observer
            .execute(
                "INSERT INTO published_outbox(id,path,sha,bytes,published_ms)
             VALUES (?1,'artifact','checksum',5,0)",
                [id.to_string()],
            )
            .unwrap();

        record_delivery(&store, &path, id, Delivery::Deferred)
            .await
            .unwrap();
        let retry_at: i64 = observer
            .query_row(
                "SELECT retry_at FROM published_outbox WHERE id=?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert!(retry_at > 0);

        store.close().await.unwrap();
        // A fresh connection could still delete the row from this writable database.
        // After the store's writer has stopped, its delivery operation must be rejected.
        assert!(
            record_delivery(&store, &path, id, Delivery::Acknowledged)
                .await
                .is_err()
        );
        let store = crate::store::Store::open(&path).unwrap();
        record_delivery(&store, &path, id, Delivery::Acknowledged)
            .await
            .unwrap();
        assert_eq!(
            observer
                .query_row("SELECT count(*) FROM published_outbox", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        store.close().await.unwrap();
    }

    #[test]
    fn equal_backend_request_ids_generate_distinct_stable_publications() {
        let id = Uuid::new_v4();
        assert_eq!(id, artifact_id("http", id));
        assert_ne!(artifact_id("lan", id), artifact_id("file", id));
        assert_eq!(artifact_id("torrent", id), artifact_id("torrent", id));
    }
}
