use super::{Result, bad, changed, denied, io_error, limit, now, wire};
use liquid_protocol::{Uuid, file_identity::LocalFileIdentity, sharing::*};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use zeroize::Zeroizing;

#[derive(Clone)]
pub(super) struct Store(Arc<Mutex<Connection>>);
#[derive(Serialize, Deserialize, Clone)]
pub(super) struct Source {
    pub grant: Grant,
    pub path: PathBuf,
    pub identity: LocalFileIdentity,
    pub ttl: u32,
}
#[derive(Serialize, Deserialize, Clone)]
pub(super) struct Download {
    pub view: ShareTransfer,
    pub stage: PathBuf,
    pub identity: Option<LocalFileIdentity>,
    pub prefix: String,
}
impl Store {
    pub fn open(profile: &Path) -> Result<(Self, wire::Identity)> {
        let path = profile.join("sharing.sqlite");
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // SQLite derives the WAL/SHM mode from the main database.
            let f = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .mode(0o600)
                .open(&path)
                .map_err(|_| io_error())?;
            if !f.metadata().map_err(|_| io_error())?.is_file() {
                return Err(io_error());
            }
        }
        let mut db = Connection::open_with_flags(
            path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE
                | rusqlite::OpenFlags::SQLITE_OPEN_CREATE
                | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(|_| io_error())?;
        let version: u32 = db
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(|_| io_error())?;
        if version > 2 {
            return Err(super::problem(
                "sharing_schema",
                "La base de autorizaciones requiere una versión posterior",
                "Actualiza Liquid y conserva el perfil",
            ));
        }
        db.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON;",
        )
        .map_err(|_| io_error())?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| io_error())?;
        if version == 0 {
            tx.execute_batch("CREATE TABLE identity(id INTEGER PRIMARY KEY CHECK(id=1),private BLOB NOT NULL,fingerprint TEXT NOT NULL);
            CREATE TABLE peers(id TEXT PRIMARY KEY, record TEXT NOT NULL);
            CREATE TABLE grants(id TEXT PRIMARY KEY,peer TEXT NOT NULL,expires INTEGER NOT NULL,record TEXT, hashes BLOB);
            CREATE INDEX grants_peer ON grants(peer,expires);
            CREATE TABLE downloads(id TEXT PRIMARY KEY, record TEXT, partial TEXT);
            PRAGMA user_version=1;").map_err(|_|io_error())?;
            let key = wire::new_identity()?;
            tx.execute(
                "INSERT INTO identity VALUES(1,?1,?2)",
                params![key.private.as_slice(), key.fingerprint],
            )
            .map_err(|_| io_error())?;
        }
        if version < 2 {
            tx.execute_batch("ALTER TABLE grants ADD COLUMN folder TEXT;
                CREATE INDEX grants_folder ON grants(folder);
                CREATE TABLE folders(id TEXT PRIMARY KEY,peer TEXT NOT NULL,expires INTEGER NOT NULL,receipt TEXT);
                PRAGMA user_version=2;").map_err(|_|io_error())?;
        }
        crate::automation::publications::install(
            &tx,
            "downloads",
            "record",
            "$.view.output",
            "$.view.sha256",
            "$.view.durable",
            "$.view.state",
            "completed",
        )
        .map_err(|_| io_error())?;
        let (secret, fingerprint): (Vec<u8>, String) = tx
            .query_row(
                "SELECT private,fingerprint FROM identity WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|_| io_error())?;
        if !wire::validate_secret(&secret, &fingerprint) {
            return Err(io_error());
        }
        for mut d in downloads(&tx)? {
            if matches!(
                d.view.state,
                TransferState::Receiving | TransferState::Pending
            ) {
                d.view.state = TransferState::Interrupted;
                save(&tx, &d)?;
            }
        }
        tx.commit().map_err(|_| io_error())?;
        Ok((
            Self(Arc::new(Mutex::new(db))),
            wire::Identity {
                private: Zeroizing::new(secret),
                fingerprint,
            },
        ))
    }
    pub async fn run<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let db = self.0.clone();
        tokio::task::spawn_blocking(move || {
            let mut db = db.lock().map_err(|_| io_error())?;
            f(&mut db)
        })
        .await
        .map_err(|_| io_error())?
    }
}
fn encode<T: Serialize>(t: &T) -> Result<String> {
    serde_json::to_string(t).map_err(|_| bad())
}
fn decode<T: DeserializeOwned>(s: String) -> Result<T> {
    serde_json::from_str(&s).map_err(|_| io_error())
}
fn active_count(db: &Connection, query: &str, cap: u32) -> Result<()> {
    let count: u32 = db
        .query_row(query, [], |r| r.get(0))
        .map_err(|_| io_error())?;
    if count >= cap { Err(limit()) } else { Ok(()) }
}
fn all<T: DeserializeOwned>(db: &Connection, query: &str, cap: usize) -> Result<Vec<T>> {
    let mut stmt = db.prepare(query).map_err(|_| io_error())?;
    let mut rows = stmt.query([]).map_err(|_| io_error())?;
    let mut result = vec![];
    while let Some(row) = rows.next().map_err(|_| io_error())? {
        if result.len() == cap {
            return Err(limit());
        }
        result.push(decode(row.get(0).map_err(|_| io_error())?)?);
    }
    Ok(result)
}
pub fn peer(db: &Connection, fp: &str) -> Result<Peer> {
    let value = db
        .query_row("SELECT record FROM peers WHERE id=?1", [fp], |r| {
            r.get::<_, String>(0)
        })
        .optional()
        .map_err(|_| io_error())?;
    decode(value.ok_or_else(denied)?)
}
pub fn peers(db: &Connection) -> Result<Vec<Peer>> {
    all(db, "SELECT record FROM peers ORDER BY id LIMIT 65", 64)
}
pub fn pair(db: &Connection, p: &Peer) -> Result<()> {
    let exists: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM peers WHERE id=?1)",
            [&p.fingerprint],
            |r| r.get(0),
        )
        .map_err(|_| io_error())?;
    if !exists {
        active_count(db, "SELECT count(*) FROM peers", 64)?
    }
    db.execute(
        "INSERT INTO peers VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET record=excluded.record",
        params![p.fingerprint, encode(p)?],
    )
    .map_err(|_| io_error())?;
    Ok(())
}
pub fn unpair(db: &mut Connection, fp: &str) -> Result<()> {
    let tx = db.transaction().map_err(|_| io_error())?;
    tx.execute(
        "UPDATE grants SET record=NULL,hashes=NULL WHERE peer=?1",
        [fp],
    )
    .map_err(|_| io_error())?;
    tx.execute("UPDATE folders SET receipt=NULL WHERE peer=?1", [fp])
        .map_err(|_| io_error())?;
    tx.execute("DELETE FROM peers WHERE id=?1", [fp])
        .map_err(|_| io_error())?;
    tx.commit().map_err(|_| io_error())
}
pub fn revoke(db: &Connection, id: Uuid) -> Result<()> {
    let n = db
        .execute(
            "UPDATE grants SET record=NULL,hashes=NULL WHERE id=?1",
            [id.to_string()],
        )
        .map_err(|_| io_error())?;
    if n == 0 { Err(denied()) } else { Ok(()) }
}
fn seconds(epoch: u64) -> Result<i64> {
    i64::try_from(epoch).map_err(|_| io_error())
}
pub fn grants(db: &Connection) -> Result<Vec<Grant>> {
    let mut stmt=db.prepare("SELECT record FROM grants WHERE record IS NOT NULL AND expires>?1 ORDER BY id LIMIT 65").map_err(|_|io_error())?;
    let rows = stmt
        .query_map([seconds(now()?)?], |r| r.get(0))
        .map_err(|_| io_error())?;
    rows.map(|r| decode::<Source>(r.map_err(|_| io_error())?).map(|s| s.grant))
        .collect()
}
pub fn add_grant(db: &mut Connection, s: &Source, hashes: &[u8]) -> Result<Grant> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| io_error())?;
    let value = insert_grant(&tx, s, hashes)?;
    tx.commit().map_err(|_| io_error())?;
    Ok(value)
}
fn insert_grant(tx: &Connection, s: &Source, hashes: &[u8]) -> Result<Grant> {
    peer(tx, &s.grant.fingerprint)?;
    tx.execute(
        "UPDATE grants SET record=NULL,hashes=NULL WHERE record IS NOT NULL AND expires<=?1",
        [seconds(now()?)?],
    )
    .map_err(|_| io_error())?;
    let prev: Option<Option<String>> = tx
        .query_row(
            "SELECT record FROM grants WHERE id=?1",
            [s.grant.offer.id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| io_error())?;
    if let Some(prev) = prev {
        let old = decode::<Source>(prev.ok_or_else(denied)?)?;
        if old.grant.folder != s.grant.folder
            || old.grant.fingerprint != s.grant.fingerprint
            || old.path != s.path
            || old.identity != s.identity
            || old.ttl != s.ttl
            || old.grant.offer.sha256 != s.grant.offer.sha256
        {
            return Err(changed());
        }
        return Ok(old.grant);
    }
    active_count(tx, "SELECT count(*) FROM grants", 16384)?;
    active_count(
        tx,
        "SELECT count(*) FROM grants WHERE record IS NOT NULL",
        64,
    )?;
    tx.execute(
        "INSERT INTO grants VALUES(?1,?2,?3,?4,?5,?6)",
        params![
            s.grant.offer.id.to_string(),
            s.grant.fingerprint,
            seconds(s.grant.offer.expires_at)?,
            encode(s)?,
            hashes,
            s.grant.folder.map(|u| u.to_string())
        ],
    )
    .map_err(|_| io_error())?;
    Ok(s.grant.clone())
}
pub fn folder(db: &Connection, id: Uuid) -> Result<Option<FolderReview>> {
    let row: Option<(Option<String>, i64)> = db
        .query_row(
            "SELECT receipt,expires FROM folders WHERE id=?1",
            [id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| io_error())?;
    match row {
        Some((Some(record), expires)) if expires > seconds(now()?)? => Ok(Some(decode(record)?)),
        Some(_) => Err(denied()),
        None => Ok(None),
    }
}
pub fn confirm_folder(
    db: &mut Connection,
    mut review: FolderReview,
    mut items: Vec<(Source, Vec<u8>)>,
) -> Result<FolderReview> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| io_error())?;
    if let Some(old) = folder(&tx, review.id)? {
        return Ok(old);
    }
    if now()? >= review.expires_at {
        return Err(super::folder::stale());
    }
    tx.execute(
        "UPDATE folders SET receipt=NULL WHERE receipt IS NOT NULL AND expires<=?1",
        [seconds(now()?)?],
    )
    .map_err(|_| io_error())?;
    active_count(&tx, "SELECT count(*) FROM folders", 16384)?;
    review.expires_at = now()? + u64::from(review.ttl_seconds);
    review.approved = true;
    for ((s, hashes), view) in items.iter_mut().zip(&mut review.files) {
        s.grant.offer.expires_at = review.expires_at;
        view.expires_at = review.expires_at;
        insert_grant(&tx, s, hashes)?;
    }
    tx.execute(
        "INSERT INTO folders VALUES(?1,?2,?3,?4)",
        params![
            review.id.to_string(),
            review.fingerprint,
            seconds(review.expires_at)?,
            encode(&review)?
        ],
    )
    .map_err(|_| io_error())?;
    tx.commit().map_err(|_| io_error())?;
    Ok(review)
}
pub fn revoke_folder(db: &mut Connection, id: Uuid) -> Result<()> {
    let tx = db.transaction().map_err(|_| io_error())?;
    if tx
        .execute(
            "UPDATE folders SET receipt=NULL WHERE id=?1",
            [id.to_string()],
        )
        .map_err(|_| io_error())?
        == 0
    {
        return Err(denied());
    }
    tx.execute(
        "UPDATE grants SET record=NULL,hashes=NULL WHERE folder=?1",
        [id.to_string()],
    )
    .map_err(|_| io_error())?;
    tx.commit().map_err(|_| io_error())
}
pub fn source(db: &Connection, id: Uuid, fp: &str) -> Result<(Source, Vec<u8>)> {
    let (s,h):(String,Vec<u8>)=db.query_row("SELECT record,hashes FROM grants WHERE id=?1 AND peer=?2 AND expires>?3 AND record IS NOT NULL",params![id.to_string(),fp,seconds(now()?)?],|r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(|_|io_error())?.ok_or_else(denied)?;
    Ok((decode(s)?, h))
}
pub fn allowed(db: &Connection, id: Uuid, fp: &str) -> Result<()> {
    let allowed:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM grants WHERE id=?1 AND peer=?2 AND expires>?3 AND record IS NOT NULL)",params![id.to_string(),fp,seconds(now()?)?],|r|r.get(0)).map_err(|_|io_error())?;
    if allowed { Ok(()) } else { Err(denied()) }
}
pub fn downloads(db: &Connection) -> Result<Vec<Download>> {
    all(
        db,
        "SELECT record FROM downloads WHERE record IS NOT NULL ORDER BY id LIMIT 65",
        64,
    )
}
pub fn get(db: &Connection, id: Uuid) -> Result<Download> {
    let row = db
        .query_row(
            "SELECT record FROM downloads WHERE id=?1 AND record IS NOT NULL",
            [id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| io_error())?;
    decode(row.ok_or_else(|| {
        super::problem(
            "sharing_job_missing",
            "No se encontró la recepción",
            "Actualiza la lista de transferencias",
        )
    })?)
}
pub fn reserve(db: &Connection, d: &Download, capacity: bool) -> Result<Download> {
    let old: Option<Option<String>> = db
        .query_row(
            "SELECT record FROM downloads WHERE id=?1",
            [d.view.id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| io_error())?;
    if let Some(old) = old {
        let old = decode::<Download>(old.ok_or_else(changed)?)?;
        if (old.view.grant, &old.view.fingerprint, &old.view.output)
            != (d.view.grant, &d.view.fingerprint, &d.view.output)
        {
            return Err(changed());
        }
        return Ok(old);
    }
    if !capacity {
        return Err(limit());
    }
    active_count(db, "SELECT count(*) FROM downloads", 16384)?;
    active_count(
        db,
        "SELECT count(*) FROM downloads WHERE record IS NOT NULL",
        64,
    )?;
    db.execute(
        "INSERT INTO downloads(id,record) VALUES(?1,?2)",
        params![d.view.id.to_string(), encode(d)?],
    )
    .map_err(|_| io_error())?;
    Ok(d.clone())
}
pub fn save(db: &Connection, d: &Download) -> Result<()> {
    let n = db
        .execute(
            "UPDATE downloads SET record=?2 WHERE id=?1 AND record IS NOT NULL",
            params![d.view.id.to_string(), encode(d)?],
        )
        .map_err(|_| io_error())?;
    if n == 1 { Ok(()) } else { Err(changed()) }
}
pub fn retire(db: &Connection, id: Uuid) -> Result<Option<PathBuf>> {
    let (record, partial): (Option<String>, Option<String>) = db
        .query_row(
            "SELECT record, partial FROM downloads WHERE id=?1",
            [id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| io_error())?
        .ok_or_else(bad)?;
    let Some(record) = record else {
        return Ok(partial.map(PathBuf::from));
    };
    let d: Download = decode(record)?;
    let partial = if d.view.state != TransferState::Completed
        && d.identity.is_some()
        && super::disk::regular(&d.stage).is_ok_and(|(_, id)| Some(id) == d.identity)
    {
        Some(d.stage)
    } else {
        None
    };
    db.execute(
        "UPDATE downloads SET record=NULL,partial=?2 WHERE id=?1",
        params![id.to_string(), partial.as_ref().and_then(|p| p.to_str())],
    )
    .map_err(|_| io_error())?;
    Ok(partial)
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn folder_confirmation_waits_for_concurrent_outbox_ack() {
        let dir = tempfile::tempdir().unwrap();
        let (_store, _identity) = Store::open(dir.path()).unwrap();
        let path = dir.path().join("sharing.sqlite");
        let mut publisher = Connection::open(&path).unwrap();
        let mut ack_db = Connection::open(path).unwrap();
        let event = Uuid::new_v4();
        crate::automation::publications::insert(
            &ack_db,
            event,
            &dir.path().join("artifact"),
            &"a".repeat(64),
            0,
            None,
            None,
        )
        .unwrap();
        let ack = ack_db.transaction().unwrap();
        assert_eq!(
            ack.execute(
                "DELETE FROM published_outbox WHERE id=?1",
                [event.to_string()]
            )
            .unwrap(),
            1
        );
        let (waiting, observed) = mpsc::channel();
        let (resume, released) = mpsc::channel();
        publisher
            .busy_handler(Some(move |attempt| {
                attempt == 0
                    && waiting.send(()).is_ok()
                    && released.recv_timeout(Duration::from_secs(5)).is_ok()
            }))
            .unwrap();
        let review = FolderReview {
            id: Uuid::new_v4(),
            fingerprint: "reviewed-peer".into(),
            directory: dir.path().to_owned(),
            ttl_seconds: 300,
            expires_at: now().unwrap() + 300,
            approved: false,
            skipped: 0,
            files: vec![],
        };
        let id = review.id;
        let worker = std::thread::spawn(move || confirm_folder(&mut publisher, review, vec![]));
        // No sleeps. Allow the ACK to commit precisely when the catalog is
        // waiting for its writer. A deferred read transaction cannot acquire
        // that slot with its old WAL snapshot and the confirmation fails.
        observed.recv_timeout(Duration::from_secs(5)).unwrap();
        ack.commit().unwrap();
        resume.send(()).unwrap();
        assert!(worker.join().unwrap().unwrap().approved);
        assert!(folder(&ack_db, id).unwrap().unwrap().approved);
        assert_eq!(
            ack_db
                .query_row("SELECT count(*) FROM published_outbox", [], |r| r
                    .get::<_, u32>(0))
                .unwrap(),
            0
        );
    }
}
