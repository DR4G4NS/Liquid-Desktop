//! Transactional control projection. StoredJob remains the authority; this
//! index never establishes byte coverage or creates a transfer owner.
use super::*;
use sha2::{Digest, Sha256};

fn sql(value: u64) -> Result<i64, Problem> {
    i64::try_from(value).map_err(|_| store_error())
}
fn unsigned(value: i64) -> Result<u64, Problem> {
    u64::try_from(value).map_err(|_| store_error())
}
pub(super) fn digest(domain: &[u8], value: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(domain);
    hash.update(value);
    hash.finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
pub(super) fn state_text(state: &JobState) -> Result<String, Problem> {
    let value = serde_json::to_value(state).map_err(|_| store_error())?;
    value.as_str().map(str::to_owned).ok_or_else(store_error)
}
fn priority_text(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "low",
        Priority::Normal => "normal",
        Priority::High => "high",
    }
}
fn priority(value: &str) -> Result<Priority, Problem> {
    match value {
        "low" => Ok(Priority::Low),
        "normal" => Ok(Priority::Normal),
        "high" => Ok(Priority::High),
        _ => Err(store_error()),
    }
}

#[derive(PartialEq, Eq)]
struct Projection {
    state: String,
    revision: i64,
    generation: i64,
    queue_id: String,
    priority: String,
    enqueue_order: i64,
    search_text: String,
    url_digest: String,
    destination_digest: String,
    json_bytes: i64,
    runtime_dirty: i64,
}
impl Projection {
    fn from_record(record: &StoredJob, json_bytes: usize) -> Result<Self, Problem> {
        let revision = sql(record.job.revision)?;
        if revision == 0 {
            return Err(store_error());
        }
        let destination = record.job.destination.to_str().ok_or_else(store_error)?;
        Ok(Self {
            state: state_text(&record.job.state)?,
            revision,
            generation: sql(record.job.generation)?,
            queue_id: record.job.placement.queue_id.to_string(),
            priority: priority_text(record.job.placement.priority).into(),
            enqueue_order: sql(record.job.placement.order)?,
            search_text: record.job.name.to_lowercase(),
            url_digest: digest(b"liquid-catalog-url-v1\0", record.url.as_bytes()),
            destination_digest: digest(b"liquid-catalog-destination-v1\0", destination.as_bytes()),
            json_bytes: i64::try_from(json_bytes).map_err(|_| store_error())?,
            runtime_dirty: i64::from(record.job.metrics != Default::default()),
        })
    }
}

pub(super) fn create_tables(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    tx.execute_batch("CREATE TABLE IF NOT EXISTS catalog_state(
        id INTEGER PRIMARY KEY CHECK(id=1),
        membership_epoch INTEGER NOT NULL CHECK(typeof(membership_epoch)='integer' AND membership_epoch>=0),
        states_epoch INTEGER NOT NULL CHECK(typeof(states_epoch)='integer' AND states_epoch>=0),
        names_epoch INTEGER NOT NULL CHECK(typeof(names_epoch)='integer' AND names_epoch>=0),
        queues_epoch INTEGER NOT NULL CHECK(typeof(queues_epoch)='integer' AND queues_epoch>=0),
        records INTEGER NOT NULL CHECK(typeof(records)='integer' AND records>=0),
        metadata_bytes INTEGER NOT NULL CHECK(typeof(metadata_bytes)='integer' AND metadata_bytes>=0));
        INSERT OR IGNORE INTO catalog_state VALUES(1,0,0,0,0,0,0);
        CREATE TABLE IF NOT EXISTS job_catalog(
        ordinal INTEGER PRIMARY KEY AUTOINCREMENT CHECK(ordinal>0),
        job_id TEXT NOT NULL UNIQUE REFERENCES jobs(id),
        state TEXT NOT NULL CHECK(state IN('held','queued','transferring','pausing','paused','cancelling','finalizing','completed','cancelled','failed','interrupted')),
        revision INTEGER NOT NULL CHECK(typeof(revision)='integer' AND revision>0),
        generation INTEGER NOT NULL CHECK(typeof(generation)='integer' AND generation>=0),
        queue_id TEXT NOT NULL REFERENCES queues(id),
        priority TEXT NOT NULL CHECK(priority IN('low','normal','high')),
        enqueue_order INTEGER NOT NULL CHECK(typeof(enqueue_order)='integer' AND enqueue_order>=0),
        search_text TEXT NOT NULL,
        url_digest TEXT NOT NULL CHECK(length(url_digest)=64 AND url_digest NOT GLOB '*[^0-9a-f]*'),
        destination_digest TEXT NOT NULL CHECK(length(destination_digest)=64 AND destination_digest NOT GLOB '*[^0-9a-f]*'),
        json_bytes INTEGER NOT NULL CHECK(typeof(json_bytes)='integer' AND json_bytes>0),
        runtime_dirty INTEGER NOT NULL CHECK(typeof(runtime_dirty)='integer' AND runtime_dirty IN(0,1)));
        CREATE INDEX IF NOT EXISTS catalog_admission ON job_catalog(state,queue_id,priority,enqueue_order,ordinal,job_id);
        CREATE INDEX IF NOT EXISTS catalog_queue_states ON job_catalog(queue_id,state);
        CREATE INDEX IF NOT EXISTS catalog_url ON job_catalog(url_digest,job_id);
        CREATE INDEX IF NOT EXISTS catalog_destination ON job_catalog(destination_digest,job_id);")
        .map_err(|_| store_error())?;
    // The backup and outer migration transaction already exist. Validate one
    // row at a time, preserving every original byte of jobs.record and journals.
    let mut live_queues = std::collections::HashSet::new();
    let mut queue_statement = tx
        .prepare("SELECT id,record FROM queues WHERE record IS NOT NULL ORDER BY id LIMIT ?1")
        .map_err(|_| store_error())?;
    let queue_rows = queue_statement
        .query_map(
            [i64::try_from(MAX_QUEUES + 1).map_err(|_| store_error())?],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .map_err(|_| store_error())?;
    for row in queue_rows {
        let (id, json) = row.map_err(|_| store_error())?;
        let queue: Queue = serde_json::from_str(&json).map_err(|_| store_error())?;
        if id != queue.id.to_string() {
            return Err(store_error());
        }
        live_queues.insert(queue.id);
    }
    if live_queues.len() > MAX_QUEUES {
        return Err(store_error());
    }
    drop(queue_statement);
    let mut statement = tx
        .prepare("SELECT id,length(CAST(record AS BLOB)),record FROM jobs ORDER BY rowid")
        .map_err(|_| store_error())?;
    let mut rows = statement.query([]).map_err(|_| store_error())?;
    while let Some(row) = rows.next().map_err(|_| store_error())? {
        let text: String = row.get(0).map_err(|_| store_error())?;
        let id = Uuid::parse_str(&text).map_err(|_| store_error())?;
        let bytes: i64 = row.get(1).map_err(|_| store_error())?;
        metadata::checked_legacy_len(unsigned(bytes)?)?;
        let json: String = row.get(2).map_err(|_| store_error())?;
        if library::read_retired(tx, id)?.is_some() {
            continue;
        }
        let record: StoredJob = serde_json::from_str(&json).map_err(|_| store_error())?;
        if record.job.id != id || !live_queues.contains(&record.job.placement.queue_id) {
            return Err(store_error());
        }
        sync_record(tx, &record, json.len())?;
    }
    drop(rows);
    drop(statement);
    // A dangling receipt is not a valid anchor and must not be silently skipped.
    let mut references = tx
        .prepare("PRAGMA foreign_key_check")
        .map_err(|_| store_error())?;
    if references
        .query([])
        .map_err(|_| store_error())?
        .next()
        .map_err(|_| store_error())?
        .is_some()
    {
        return Err(store_error());
    }
    Ok(())
}

fn row(connection: &Connection, id: Uuid) -> Result<Option<Projection>, Problem> {
    connection.query_row("SELECT state,revision,generation,queue_id,priority,enqueue_order,search_text,url_digest,destination_digest,json_bytes,runtime_dirty FROM job_catalog WHERE job_id=?1", [id.to_string()], |r| {
        Ok(Projection { state:r.get(0)?,revision:r.get(1)?,generation:r.get(2)?,queue_id:r.get(3)?,priority:r.get(4)?,enqueue_order:r.get(5)?,search_text:r.get(6)?,url_digest:r.get(7)?,destination_digest:r.get(8)?,json_bytes:r.get(9)?,runtime_dirty:r.get(10)? })
    }).optional().map_err(|_| store_error())
}
fn local_counts(connection: &Connection) -> Result<(CatalogEpochs, u64, u64), Problem> {
    let data: (i64,i64,i64,i64,i64,i64) = connection.query_row("SELECT membership_epoch,states_epoch,names_epoch,queues_epoch,records,metadata_bytes FROM catalog_state WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).map_err(|_|store_error())?;
    Ok((
        CatalogEpochs {
            membership: unsigned(data.0)?,
            states: unsigned(data.1)?,
            names: unsigned(data.2)?,
            queues: unsigned(data.3)?,
        },
        unsigned(data.4)?,
        unsigned(data.5)?,
    ))
}
fn save_counts(
    tx: &rusqlite::Transaction<'_>,
    epochs: CatalogEpochs,
    records: u64,
    bytes: u64,
) -> Result<(), Problem> {
    let changed=tx.execute("UPDATE catalog_state SET membership_epoch=?1,states_epoch=?2,names_epoch=?3,queues_epoch=?4,records=?5,metadata_bytes=?6 WHERE id=1",params![sql(epochs.membership)?,sql(epochs.states)?,sql(epochs.names)?,sql(epochs.queues)?,sql(records)?,sql(bytes)?]).map_err(|_|store_error())?;
    if changed != 1 {
        return Err(store_error());
    }
    Ok(())
}
fn increment(value: &mut u64) -> Result<(), Problem> {
    *value = value.checked_add(1).ok_or_else(store_error)?;
    Ok(())
}

pub(super) fn sync_record(
    tx: &rusqlite::Transaction<'_>,
    record: &StoredJob,
    json_bytes: usize,
) -> Result<(), Problem> {
    let next = Projection::from_record(record, json_bytes)?;
    // A queue tombstone is not usable membership, even though its FK anchor exists.
    let queue_live: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM queues WHERE id=?1 AND record IS NOT NULL)",
            [&next.queue_id],
            |r| r.get(0),
        )
        .map_err(|_| store_error())?;
    if !queue_live {
        return Err(store_error());
    }
    let old = row(tx, record.job.id)?;
    if old.as_ref() == Some(&next) {
        return Ok(());
    }
    let (mut epochs, mut records, mut bytes) = local_counts(tx)?;
    if let Some(old) = &old {
        if old.state != next.state {
            increment(&mut epochs.states)?;
        }
        if old.search_text != next.search_text {
            increment(&mut epochs.names)?;
        }
        if old.queue_id != next.queue_id
            || old.priority != next.priority
            || old.enqueue_order != next.enqueue_order
        {
            increment(&mut epochs.queues)?;
        }
        bytes = bytes
            .checked_sub(unsigned(old.json_bytes)?)
            .and_then(|n| n.checked_add(unsigned(next.json_bytes).ok()?))
            .ok_or_else(store_error)?;
        tx.execute("UPDATE job_catalog SET state=?2,revision=?3,generation=?4,queue_id=?5,priority=?6,enqueue_order=?7,search_text=?8,url_digest=?9,destination_digest=?10,json_bytes=?11,runtime_dirty=?12 WHERE job_id=?1",params![record.job.id.to_string(),next.state,next.revision,next.generation,next.queue_id,next.priority,next.enqueue_order,next.search_text,next.url_digest,next.destination_digest,next.json_bytes,next.runtime_dirty]).map_err(|_|store_error())?;
    } else {
        increment(&mut epochs.membership)?;
        increment(&mut records)?;
        bytes = bytes
            .checked_add(unsigned(next.json_bytes)?)
            .ok_or_else(store_error)?;
        tx.execute("INSERT INTO job_catalog(job_id,state,revision,generation,queue_id,priority,enqueue_order,search_text,url_digest,destination_digest,json_bytes,runtime_dirty)VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",params![record.job.id.to_string(),next.state,next.revision,next.generation,next.queue_id,next.priority,next.enqueue_order,next.search_text,next.url_digest,next.destination_digest,next.json_bytes,next.runtime_dirty]).map_err(|_|store_error())?;
    }
    save_counts(tx, epochs, records, bytes)
}

pub(super) fn remove(tx: &rusqlite::Transaction<'_>, id: Uuid) -> Result<(), Problem> {
    let old = row(tx, id)?.ok_or_else(store_error)?;
    let (mut epochs, records, bytes) = local_counts(tx)?;
    increment(&mut epochs.membership)?;
    let records = records.checked_sub(1).ok_or_else(store_error)?;
    let bytes = bytes
        .checked_sub(unsigned(old.json_bytes)?)
        .ok_or_else(store_error)?;
    if tx
        .execute("DELETE FROM job_catalog WHERE job_id=?1", [id.to_string()])
        .map_err(|_| store_error())?
        != 1
    {
        return Err(store_error());
    }
    save_counts(tx, epochs, records, bytes)
}

pub(super) fn counts(connection: &mut Connection) -> Result<CatalogCounts, Problem> {
    let tx = connection.transaction().map_err(|_| store_error())?;
    let result = counts_at(&tx)?;
    tx.commit().map_err(|_| store_error())?;
    Ok(result)
}
pub(super) fn epochs_at(connection: &Connection) -> Result<CatalogEpochs, Problem> {
    Ok(local_counts(connection)?.0)
}
pub(super) fn validate_record(
    connection: &Connection,
    record: &StoredJob,
    json_bytes: usize,
) -> Result<(), Problem> {
    if row(connection, record.job.id)?.as_ref()
        != Some(&Projection::from_record(record, json_bytes)?)
    {
        return Err(store_error());
    }
    Ok(())
}
pub(super) fn counts_at(connection: &Connection) -> Result<CatalogCounts, Problem> {
    let (epochs, records, metadata_bytes) = local_counts(connection)?;
    let (actual,bytes,identities,requests,retired):(i64,i64,i64,i64,i64)=connection.query_row("SELECT (SELECT COUNT(*)FROM job_catalog),(SELECT COALESCE(SUM(json_bytes),0)FROM job_catalog),(SELECT COUNT(*)FROM jobs),(SELECT COUNT(*)FROM requests),(SELECT COUNT(*)FROM retired_jobs)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).map_err(|_|store_error())?;
    let identities = unsigned(identities)?;
    if records != unsigned(actual)?
        || metadata_bytes != unsigned(bytes)?
        || identities.checked_sub(unsigned(retired)?) != Some(records)
    {
        return Err(store_error());
    }
    Ok(CatalogCounts {
        records,
        metadata_bytes,
        identities,
        requests: unsigned(requests)?,
        epochs,
    })
}
pub(super) fn queue_counts(connection: &Connection) -> Result<Vec<QueueCatalogCounts>, Problem> {
    let mut statement=connection.prepare("SELECT queue_id,COUNT(*),SUM(state='held'),SUM(state='queued')FROM job_catalog GROUP BY queue_id ORDER BY queue_id LIMIT ?1").map_err(|_|store_error())?;
    let rows = statement
        .query_map(
            [i64::try_from(MAX_QUEUES + 1).map_err(|_| store_error())?],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            },
        )
        .map_err(|_| store_error())?;
    let mut result = Vec::new();
    for row in rows {
        let (id, total, held, queued) = row.map_err(|_| store_error())?;
        result.push(QueueCatalogCounts {
            queue_id: Uuid::parse_str(&id).map_err(|_| store_error())?,
            total: unsigned(total)?,
            held: unsigned(held)?,
            queued: unsigned(queued)?,
        });
    }
    if result.len() > MAX_QUEUES {
        return Err(store_error());
    }
    Ok(result)
}
pub(super) fn candidates(connection: &Connection) -> Result<Vec<CatalogCandidate>, Problem> {
    candidates_excluding(connection, &[])
}
pub(super) fn validate_exclusions(active: &[Uuid]) -> Result<(), Problem> {
    if active.len() > 64 {
        return Err(Problem::new(
            "invalid_catalog_exclusions",
            "La consulta excede64 propietarios",
            "Usa los identificadores de las ejecuciones actuales; no agregues el catálogo completo",
        ));
    }
    Ok(())
}
pub(super) fn candidates_excluding(
    connection: &Connection,
    active: &[Uuid],
) -> Result<Vec<CatalogCandidate>, Problem> {
    validate_exclusions(active)?;
    let excluded = serde_json::to_string(&active.iter().map(Uuid::to_string).collect::<Vec<_>>())
        .map_err(|_| store_error())?;
    let mut statement=connection.prepare("SELECT c.job_id,c.ordinal,c.revision,c.generation,c.queue_id,c.priority,c.enqueue_order FROM job_catalog c WHERE c.state='queued' AND NOT EXISTS(SELECT 1 FROM json_each(?1) x WHERE x.value=c.job_id) AND NOT EXISTS(SELECT 1 FROM job_catalog p WHERE p.state='queued' AND p.queue_id=c.queue_id AND p.priority=c.priority AND NOT EXISTS(SELECT 1 FROM json_each(?1) x WHERE x.value=p.job_id) AND(p.enqueue_order<c.enqueue_order OR(p.enqueue_order=c.enqueue_order AND(p.ordinal<c.ordinal OR(p.ordinal=c.ordinal AND p.job_id<c.job_id)))))ORDER BY c.queue_id,c.priority,c.enqueue_order,c.ordinal,c.job_id LIMIT ?2").map_err(|_|store_error())?;
    let rows = statement
        .query_map(
            params![
                excluded,
                i64::try_from(MAX_QUEUES * 3 + 1).map_err(|_| store_error())?
            ],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, i64>(6)?,
                ))
            },
        )
        .map_err(|_| store_error())?;
    let mut result = Vec::new();
    for row in rows {
        let (id, ordinal, revision, generation, queue_id, level, order) =
            row.map_err(|_| store_error())?;
        let revision = unsigned(revision)?;
        if revision == 0 || ordinal <= 0 {
            return Err(store_error());
        }
        result.push(CatalogCandidate {
            id: Uuid::parse_str(&id).map_err(|_| store_error())?,
            ordinal: unsigned(ordinal)?,
            revision,
            generation: unsigned(generation)?,
            queue_id: Uuid::parse_str(&queue_id).map_err(|_| store_error())?,
            priority: priority(&level)?,
            enqueue_order: unsigned(order)?,
        });
    }
    if result.len() > MAX_QUEUES * 3 {
        return Err(store_error());
    }
    Ok(result)
}
