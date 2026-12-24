//! SQLite-only history and retirement. This module never touches artifacts.
use super::*;
use liquid_protocol::catalog::PageDirection;
use liquid_protocol::library::{
    LibraryCursor, LibraryEntry, LibraryFilter, MAX_JOB_IDENTITIES, is_history, is_retirable,
};
use sha2::{Digest, Sha256};

// SQLite INTEGER is signed. Domain counters remain u64, but neither bound
// parameters nor decoded rows may silently narrow or reinterpret their bits.
fn sql_integer(value: u64) -> Result<i64, Problem> {
    i64::try_from(value).map_err(|_| store_error())
}
fn unsigned_integer(value: i64) -> Result<u64, Problem> {
    u64::try_from(value).map_err(|_| store_error())
}

pub(super) fn problem(code: &str) -> Problem {
    if code == "job_identity_capacity" {
        return Problem::new(
            code,
            &format!("El perfil conserva {MAX_JOB_IDENTITIES} identidades aceptadas"),
            "Usa otro perfil; no se descartan claves para repetir efectos anteriores",
        );
    }
    let (message, action) = match code {
        "record_retired" => (
            "El registro se retiró; su clave sigue aceptada",
            "Conserva la clave. Retirar el registro no elimina archivos ni la intención independiente de un lote",
        ),
        "record_not_found" => (
            "No existe ese registro local",
            "Actualiza Biblioteca y selecciona un registro existente",
        ),
        "record_not_retirable" => (
            "El trabajo aún es ejecutable o recuperable",
            "Sólo se retiran registros completados o cancelados, sin trabajador activo",
        ),
        "revision_conflict" => (
            "El registro cambió",
            "Actualiza Biblioteca y revisa el registro antes de retirarlo",
        ),
        "library_cursor_stale" => (
            "La Biblioteca cambió durante la consulta",
            "Vuelve a la primera página; se conserva la búsqueda",
        ),
        _ => return store_error(),
    };
    Problem::new(code, message, action)
}

pub(super) fn create_tables(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    tx.execute_batch("CREATE TABLE IF NOT EXISTS retired_jobs(
        id TEXT PRIMARY KEY NOT NULL REFERENCES jobs(id), previous_revision INTEGER NOT NULL,
        revision INTEGER NOT NULL, sequence INTEGER NOT NULL UNIQUE CHECK(sequence>0));
        CREATE TABLE IF NOT EXISTS retired_legacy(
        request_key TEXT PRIMARY KEY NOT NULL REFERENCES requests(key),
        raw_digest TEXT NOT NULL CHECK(length(raw_digest)=64 AND raw_digest NOT GLOB '*[^0-9a-f]*'),
        evidence INTEGER NOT NULL CHECK(evidence IN(1,2)));
        CREATE TABLE IF NOT EXISTS library_state(id INTEGER PRIMARY KEY CHECK(id=1),max_enqueue_order INTEGER NOT NULL CHECK(max_enqueue_order>=0));
        INSERT OR IGNORE INTO library_state(id,max_enqueue_order)VALUES(1,0);
        CREATE TABLE IF NOT EXISTS library_revision(id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL CHECK(revision>=0));
        INSERT OR IGNORE INTO library_revision(id,revision) VALUES(1,0);
        CREATE TABLE IF NOT EXISTS library_items(
        ordinal INTEGER PRIMARY KEY AUTOINCREMENT, job_id TEXT NOT NULL UNIQUE REFERENCES jobs(id),
        recorded_at INTEGER, search_text TEXT NOT NULL, metadata_fingerprint TEXT NOT NULL);")
        .map_err(|_|store_error())?;
    let mut statement=tx.prepare("SELECT id,length(CAST(record AS BLOB)),record FROM jobs WHERE id NOT IN(SELECT id FROM retired_jobs) ORDER BY rowid").map_err(|_|store_error())?;
    let mut rows = statement.query([]).map_err(|_| store_error())?;
    let mut max_order = max_enqueue_order(tx)?;
    while let Some(row) = rows.next().map_err(|_| store_error())? {
        let id: String = row.get(0).map_err(|_| store_error())?;
        let bytes: i64 = row.get(1).map_err(|_| store_error())?;
        metadata::checked_legacy_len(unsigned_integer(bytes)?)?;
        let json: String = row.get(2).map_err(|_| store_error())?;
        let record: StoredJob = serde_json::from_str(&json).map_err(|_| store_error())?;
        if id != record.job.id.to_string() {
            return Err(store_error());
        }
        // json_extract can represent a JSON u64 beyond INTEGER as REAL. Seed
        // from the typed record instead, rejecting an unrepresentable counter.
        sql_integer(record.job.placement.order)?;
        max_order = max_order.max(record.job.placement.order);
        if is_history(&record.job.state) {
            tx.execute("INSERT OR IGNORE INTO library_items(job_id,recorded_at,search_text,metadata_fingerprint)VALUES(?1,NULL,?2,?3)",params![id,record.job.name.to_lowercase(),fingerprint(&record.job)?]).map_err(|_|store_error())?;
        }
    }
    tx.execute(
        "UPDATE library_state SET max_enqueue_order=?1 WHERE id=1",
        [sql_integer(max_order)?],
    )
    .map_err(|_| store_error())?;
    Ok(())
}

fn fingerprint(job: &Job) -> Result<String, Problem> {
    let mut metadata = job.clone();
    metadata.metrics = Default::default();
    let encoded = metadata::encode_json_bounded(
        &metadata,
        liquid_protocol::storage::MAX_LEGACY_RECORD_BYTES,
    )?;
    Ok(Sha256::digest(encoded)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}
fn bump(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    let previous: i64 = tx
        .query_row(
            "SELECT revision FROM library_revision WHERE id=1",
            [],
            |row| row.get(0),
        )
        .map_err(|_| store_error())?;
    let next = sql_integer(
        unsigned_integer(previous)?
            .checked_add(1)
            .ok_or_else(store_error)?,
    )?;
    tx.execute("UPDATE library_revision SET revision=?1 WHERE id=1", [next])
        .map_err(|_| store_error())?;
    Ok(())
}
pub(super) fn sync_index(tx: &rusqlite::Transaction<'_>, job: &Job) -> Result<(), Problem> {
    let changed = tx.execute(
        "UPDATE library_state SET max_enqueue_order=MAX(max_enqueue_order,?1)WHERE id=1 AND typeof(max_enqueue_order)='integer' AND max_enqueue_order>=0",
        [sql_integer(job.placement.order)?],
    )
    .map_err(|_| store_error())?;
    if changed != 1 {
        return Err(store_error());
    }
    if read_retired(tx, job.id)?.is_some() {
        return Err(problem("record_retired"));
    }
    let old: Option<String> = tx
        .query_row(
            "SELECT metadata_fingerprint FROM library_items WHERE job_id=?1",
            [job.id.to_string()],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| store_error())?;
    if !is_history(&job.state) {
        if old.is_some() {
            tx.execute(
                "DELETE FROM library_items WHERE job_id=?1",
                [job.id.to_string()],
            )
            .map_err(|_| store_error())?;
            bump(tx)?;
        }
        return Ok(());
    }
    let next = fingerprint(job)?;
    if old.as_ref() == Some(&next) {
        return Ok(());
    }
    if old.is_some() {
        tx.execute(
            "UPDATE library_items SET search_text=?2,metadata_fingerprint=?3 WHERE job_id=?1",
            params![job.id.to_string(), job.name.to_lowercase(), next],
        )
        .map_err(|_| store_error())?;
    } else {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|duration| i64::try_from(duration.as_millis()).ok());
        tx.execute("INSERT INTO library_items(job_id,recorded_at,search_text,metadata_fingerprint)VALUES(?1,?2,?3,?4)",params![job.id.to_string(),now,job.name.to_lowercase(),next]).map_err(|_|store_error())?;
    }
    bump(tx)
}
pub(super) fn max_enqueue_order(connection: &Connection) -> Result<u64, Problem> {
    let value: i64 = connection
        .query_row(
            "SELECT max_enqueue_order FROM library_state WHERE id=1",
            [],
            |row| row.get(0),
        )
        .map_err(|_| store_error())?;
    unsigned_integer(value)
}

pub(super) fn read_retired(
    connection: &Connection,
    id: Uuid,
) -> Result<Option<RetiredRecord>, Problem> {
    let row:Option<(i64,i64,i64,bool)>=connection.query_row("SELECT r.previous_revision,r.revision,r.sequence,(j.record='{}' AND length(CAST(j.record AS BLOB))=2) FROM retired_jobs r JOIN jobs j ON j.id=r.id WHERE r.id=?1",[id.to_string()],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?))).optional().map_err(|_|store_error())?;
    row.map(|(previous_revision, revision, sequence, anchor)| {
        let previous_revision = unsigned_integer(previous_revision)?;
        let revision = unsigned_integer(revision)?;
        let sequence = unsigned_integer(sequence)?;
        let receipt = RetiredRecord {
            id,
            previous_revision,
            revision,
            sequence,
        };
        if !anchor || !receipt.matches(id, previous_revision) {
            return Err(store_error());
        }
        Ok(receipt)
    })
    .transpose()
}
pub(super) fn retained(connection: &Connection, id: Uuid) -> Result<Option<RetainedJob>, Problem> {
    if let Some(receipt) = read_retired(connection, id)? {
        return Ok(Some(RetainedJob::Retired(receipt)));
    }
    let json = raw_job_json(connection, id)?;
    json.map(|json| {
        let record: StoredJob = serde_json::from_str(&json).map_err(|_| store_error())?;
        if record.job.id != id {
            return Err(store_error());
        }
        Ok(RetainedJob::Job(Box::new(record)))
    })
    .transpose()
}

pub(super) fn raw_job_bytes(connection: &Connection, id: Uuid) -> Result<Option<u64>, Problem> {
    let size: Option<i64> = connection
        .query_row(
            "SELECT length(CAST(record AS BLOB))FROM jobs WHERE id=?1",
            [id.to_string()],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| store_error())?;
    size.map(|size| u64::try_from(size).map_err(|_| store_error()))
        .transpose()
}

pub(super) fn raw_job_json(connection: &Connection, id: Uuid) -> Result<Option<String>, Problem> {
    let mut statement = connection
        .prepare("SELECT length(CAST(record AS BLOB)),record FROM jobs WHERE id=?1")
        .map_err(|_| store_error())?;
    let mut rows = statement
        .query([id.to_string()])
        .map_err(|_| store_error())?;
    let Some(row) = rows.next().map_err(|_| store_error())? else {
        return Ok(None);
    };
    let size: i64 = row.get(0).map_err(|_| store_error())?;
    metadata::checked_legacy_len(u64::try_from(size).map_err(|_| store_error())?)?;
    Ok(Some(row.get(1).map_err(|_| store_error())?))
}
pub(super) fn retired_jobs(connection: &Connection) -> Result<Vec<RetiredRecord>, Problem> {
    let mut statement = connection
        .prepare("SELECT id FROM retired_jobs ORDER BY sequence LIMIT ?1")
        .map_err(|_| store_error())?;
    let ids = statement
        .query_map(
            [i64::try_from(MAX_JOB_IDENTITIES)
                .map_err(|_| store_error())?
                .checked_add(1)
                .ok_or_else(store_error)?],
            |row| row.get::<_, String>(0),
        )
        .map_err(|_| store_error())?;
    let mut receipts = Vec::new();
    for id in ids {
        let id = Uuid::parse_str(&id.map_err(|_| store_error())?).map_err(|_| store_error())?;
        receipts.push(read_retired(connection, id)?.ok_or_else(store_error)?);
    }
    if receipts.len() > MAX_JOB_IDENTITIES {
        return Err(store_error());
    }
    Ok(receipts)
}
pub(super) fn ensure_live(connection: &Connection, id: Uuid) -> Result<(), Problem> {
    match retained(connection, id)?.ok_or_else(store_error)? {
        RetainedJob::Job(_) => Ok(()),
        RetainedJob::Retired(_) => Err(problem("record_retired")),
    }
}
pub(super) fn capacity(connection: &Connection) -> Result<(), Problem> {
    capacity_for(connection, 0)
}
pub(super) fn capacity_for(connection: &Connection, additional: u64) -> Result<(), Problem> {
    let (count, requests): (i64, i64) = connection
        .query_row(
            "SELECT(SELECT COUNT(*)FROM jobs),(SELECT COUNT(*)FROM requests)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|_| store_error())?;
    let count = unsigned_integer(count)?
        .checked_add(additional)
        .ok_or_else(store_error)?;
    let requests = unsigned_integer(requests)?
        .checked_add(additional)
        .ok_or_else(store_error)?;
    let max_identities = u64::try_from(MAX_JOB_IDENTITIES).map_err(|_| store_error())?;
    if count >= max_identities || requests >= max_identities {
        return Err(problem("job_identity_capacity"));
    }
    let live: i64 = connection
        .query_row(
            "SELECT COUNT(*)FROM jobs WHERE id NOT IN(SELECT id FROM retired_jobs)",
            [],
            |row| row.get(0),
        )
        .map_err(|_| store_error())?;
    if unsigned_integer(live)?
        .checked_add(additional)
        .ok_or_else(store_error)?
        >= u64::try_from(crate::service::MAX_JOBS).map_err(|_| store_error())?
    {
        return Err(Problem::new(
            "profile_capacity",
            &format!(
                "El perfil alcanzó {} registros completos",
                liquid_protocol::storage::MAX_RETAINED_JOBS
            ),
            "Retira un registro completado/cancelado o usa otro perfil; las claves aceptadas se conservan",
        ));
    }
    Ok(())
}
pub(super) fn page(
    connection: &mut Connection,
    request_id: Uuid,
    query: LibraryQuery,
) -> Result<LibraryPage, Problem> {
    query.validate()?;
    let tx = connection.transaction().map_err(|_| store_error())?;
    let revision: i64 = tx
        .query_row(
            "SELECT revision FROM library_revision WHERE id=1",
            [],
            |row| row.get(0),
        )
        .map_err(|_| store_error())?;
    let revision = unsigned_integer(revision)?;
    // A full UUID is also a bounded receipt lookup. Receipts are not history
    // rows: they do not acquire names, paths, dates or executable capabilities.
    let exact_id = Uuid::parse_str(query.search.trim()).ok();
    if let Some(id) = exact_id
        && let Some(receipt) = read_retired(&tx, id)?
    {
        if query.cursor.is_some() {
            return Err(Problem::new(
                "invalid_library_query",
                "Un recibo retirado no tiene páginas de historial",
                "Vuelve a la primera página conservando el UUID completo",
            ));
        }
        tx.commit().map_err(|_| store_error())?;
        return Ok(LibraryPage {
            request_id,
            query,
            revision,
            total: 0,
            entries: Vec::new(),
            offset: 0,
            older: None,
            newer: None,
            retired_record: Some(receipt),
        });
    }
    if query
        .cursor
        .as_ref()
        .is_some_and(|after| after.revision != revision)
    {
        return Err(problem("library_cursor_stale"));
    }
    let filter = if query.filter == LibraryFilter::Completed {
        1
    } else {
        0
    };
    let search = query.search.to_lowercase();
    let exact_id = exact_id.map(|id| id.to_string());
    let total:i64=tx.query_row("SELECT COUNT(*)FROM library_items i JOIN jobs j ON j.id=i.job_id WHERE(?1=0 OR json_extract(j.record,'$.job.state')='completed')AND(instr(i.search_text,?2)>0 OR j.id=?3)",params![filter,search,exact_id],|row|row.get(0)).map_err(|_|store_error())?;
    let total = unsigned_integer(total)?;
    let toward_newer = query
        .cursor
        .as_ref()
        .is_some_and(|cursor| cursor.direction == PageDirection::Newer);
    let comparison = if toward_newer { ">" } else { "<" };
    let order = if toward_newer { "ASC" } else { "DESC" };
    let edge = query
        .cursor
        .as_ref()
        .map(|cursor| sql_integer(cursor.edge_ordinal))
        .transpose()?;
    const FILTER: &str = "(?1=0 OR json_extract(j.record,'$.job.state')='completed')AND(instr(i.search_text,?2)>0 OR j.id=?3)";
    let mut statement = tx.prepare(&format!("SELECT j.id,i.ordinal,i.recorded_at,length(CAST(j.record AS BLOB)) FROM library_items i JOIN jobs j ON j.id=i.job_id WHERE {FILTER} AND(?4 IS NULL OR i.ordinal{comparison}?4) ORDER BY i.ordinal {order} LIMIT ?5")).map_err(|_| store_error())?;
    let rows = statement
        .query_map(
            params![filter, search, exact_id, edge, i64::from(query.limit)],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            },
        )
        .map_err(|_| store_error())?;
    let mut entries = Vec::with_capacity(usize::from(query.limit));
    let mut private_bytes = 0;
    for row in rows {
        let (id, ordinal, recorded_at, bytes) = row.map_err(|_| store_error())?;
        if !metadata::take_private_bytes(&mut private_bytes, unsigned_integer(bytes)?)? {
            break;
        }
        let ordinal = unsigned_integer(ordinal)?;
        if ordinal == 0 {
            return Err(store_error());
        }
        let recorded_at = recorded_at.map(unsigned_integer).transpose()?;
        let id = Uuid::parse_str(&id).map_err(|_| store_error())?;
        let Some(RetainedJob::Job(record)) = retained(&tx, id)? else {
            return Err(store_error());
        };
        entries.push(LibraryEntry {
            can_open: record.job.state == JobState::Completed
                && (record.publication.is_some() || record.checkpoint.is_some()),
            can_retire: is_retirable(&record.job.state),
            job: metadata::project_job(&record.job)?,
            ordinal,
            recorded_at,
        });
    }
    drop(statement);
    if toward_newer {
        entries.reverse();
    }
    if entries.is_empty() && query.cursor.is_some() {
        return Err(Problem::new(
            "invalid_library_query",
            "El borde solicitado no contiene registros",
            "Actualiza Biblioteca conservando la búsqueda y el filtro",
        ));
    }
    let offset = if let Some(first) = entries.first() {
        let count: i64 = tx.query_row(&format!("SELECT COUNT(*) FROM library_items i JOIN jobs j ON j.id=i.job_id WHERE {FILTER} AND i.ordinal>?4"),params![filter,search,exact_id,sql_integer(first.ordinal)?],|row| row.get(0)).map_err(|_| store_error())?;
        unsigned_integer(count)?
    } else {
        0
    };
    let end = offset
        .checked_add(entries.len() as u64)
        .ok_or_else(store_error)?;
    if end > total {
        return Err(store_error());
    }
    let cursor_for = |entry: &LibraryEntry, direction| LibraryCursor {
        revision,
        query_fingerprint: query.fingerprint(),
        edge_ordinal: entry.ordinal,
        direction,
    };
    let older = if end < total {
        entries
            .last()
            .map(|entry| cursor_for(entry, PageDirection::Older))
    } else {
        None
    };
    let newer = if offset > 0 {
        entries
            .first()
            .map(|entry| cursor_for(entry, PageDirection::Newer))
    } else {
        None
    };
    tx.commit().map_err(|_| store_error())?;
    Ok(LibraryPage {
        request_id,
        query,
        revision,
        total,
        offset,
        entries,
        older,
        newer,
        retired_record: None,
    })
}

pub(super) fn retire(
    connection: &mut Connection,
    id: Uuid,
    expected_revision: u64,
) -> Result<RetireCommit, Problem> {
    let tx = super::budget::BudgetTx::new(connection, super::budget::Scope::Ordinary)?;
    if let Some(receipt) = read_retired(&tx, id)? {
        if !receipt.matches(id, expected_revision) {
            return Err(problem("revision_conflict"));
        }
        let cursor = cursor(&tx)?;
        tx.commit()?;
        return Ok(RetireCommit { receipt, cursor });
    }
    let Some(RetainedJob::Job(record)) = retained(&tx, id)? else {
        return Err(problem("record_not_found"));
    };
    if record.job.revision != expected_revision {
        return Err(problem("revision_conflict"));
    }
    if !is_retirable(&record.job.state) {
        return Err(problem("record_not_retirable"));
    }
    let revision = expected_revision.checked_add(1).ok_or_else(store_error)?;
    let previous_revision_sql = sql_integer(expected_revision)?;
    let revision_sql = sql_integer(revision)?;
    tx.execute("INSERT INTO retired_legacy(request_key,raw_digest,evidence)SELECT i.request_key,i.raw_digest,i.evidence FROM request_intents i JOIN requests r ON r.key=i.request_key WHERE r.job_id=?1",[id.to_string()]).map_err(|_|store_error())?;
    tx.execute("DELETE FROM request_intents WHERE request_key IN(SELECT key FROM requests WHERE job_id=?1)",[id.to_string()]).map_err(|_|store_error())?;
    for table in ["blocks", "block_generations"] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE job_id=?1"),
            [id.to_string()],
        )
        .map_err(|_| store_error())?;
    }
    tx.execute(
        "DELETE FROM events WHERE json_extract(job,'$.id')=?1 OR (json_extract(job,'$.kind')='job' AND json_extract(job,'$.job.id')=?1)",
        [id.to_string()],
    )
    .map_err(|_| store_error())?;
    super::catalog::remove(&tx, id)?;
    tx.execute(
        "DELETE FROM storage_reservations WHERE job_id=?1",
        [id.to_string()],
    )
    .map_err(|_| store_error())?;
    tx.execute("UPDATE jobs SET record='{}' WHERE id=?1", [id.to_string()])
        .map_err(|_| store_error())?;
    tx.execute(
        "DELETE FROM library_items WHERE job_id=?1",
        [id.to_string()],
    )
    .map_err(|_| store_error())?;
    bump(&tx)?;
    let last: i64 = tx
        .query_row(
            "SELECT COALESCE((SELECT seq FROM sqlite_sequence WHERE name='events'),0)",
            [],
            |row| row.get(0),
        )
        .map_err(|_| store_error())?;
    let sequence_sql = sql_integer(
        unsigned_integer(last)?
            .checked_add(1)
            .ok_or_else(store_error)?,
    )?;
    let sequence = unsigned_integer(sequence_sql)?;
    let receipt = RetiredRecord {
        id,
        previous_revision: expected_revision,
        revision,
        sequence,
    };
    let event = serde_json::to_string(&EventChange::Retired {
        receipt: receipt.clone(),
    })
    .map_err(|_| store_error())?;
    super::budget::prune_events(
        &tx,
        u64::try_from(event.len())
            .map_err(|_| store_error())?
            .checked_add(8)
            .ok_or_else(store_error)?,
        true,
    )?;
    tx.execute("INSERT INTO events(job)VALUES(?1)", [event])
        .map_err(|_| store_error())?;
    if u64::try_from(tx.last_insert_rowid()).map_err(|_| store_error())? != sequence {
        return Err(store_error());
    }
    tx.execute(
        "INSERT INTO retired_jobs(id,previous_revision,revision,sequence)VALUES(?1,?2,?3,?4)",
        params![
            id.to_string(),
            previous_revision_sql,
            revision_sql,
            sequence_sql
        ],
    )
    .map_err(|_| store_error())?;
    tx.commit()?;
    Ok(RetireCommit {
        receipt,
        cursor: sequence,
    })
}
