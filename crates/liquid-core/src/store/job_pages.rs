//! Bounded durable control reads. No artifact I/O, owner creation or cache fill.
use super::*;
use liquid_protocol::catalog::{JobCursor, JobEntry, JobFilter, JobPage, JobQuery, PageDirection};

const RECOVERY_PAGE: usize = 32;
const RECOVERY_PREDICATE: &str =
    "(c.state IN('transferring','pausing','cancelling','finalizing') OR c.runtime_dirty=1)";

fn sql(value: u64) -> Result<i64, Problem> {
    i64::try_from(value).map_err(|_| store_error())
}
fn unsigned(value: i64) -> Result<u64, Problem> {
    u64::try_from(value).map_err(|_| store_error())
}
fn invalid_query() -> Problem {
    Problem::new(
        "invalid_job_query",
        "La consulta de Descargas no es válida",
        "Actualiza la primera página conservando la búsqueda y el filtro",
    )
}
fn stale_cursor() -> Problem {
    Problem::new(
        "job_cursor_stale",
        "El catálogo cambió durante la consulta",
        "Actualiza la primera página; se conserva la búsqueda y la selección por UUID",
    )
}
pub(super) fn validate_recovery_edge(after: Option<u64>) -> Result<(), Problem> {
    if after.is_some_and(|value| value == 0 || value > i64::MAX as u64) {
        return Err(invalid_query());
    }
    Ok(())
}

/// Global structural validation uses SQL scalar scans rather than retaining
/// every private JSON record or retirement receipt in the actor.
pub(super) fn startup(connection: &mut Connection) -> Result<CatalogStartup, Problem> {
    let tx = connection.transaction().map_err(|_| store_error())?;
    let state = startup_at(&tx)?;
    tx.commit().map_err(|_| store_error())?;
    Ok(state)
}
/// Read-only structural checks in the caller's consistent SQLite snapshot.
pub(super) fn startup_at(connection: &Connection) -> Result<CatalogStartup, Problem> {
    let tx = connection;
    {
        let mut statement = tx
            .prepare("PRAGMA foreign_key_check")
            .map_err(|_| store_error())?;
        if statement
            .query([])
            .map_err(|_| store_error())?
            .next()
            .map_err(|_| store_error())?
            .is_some()
        {
            return Err(store_error());
        }
    }
    let counts = catalog::counts_at(tx)?;
    let bad:bool=tx.query_row("SELECT EXISTS(
        SELECT 1 FROM jobs j LEFT JOIN retired_jobs r ON r.id=j.id
        LEFT JOIN job_catalog c ON c.job_id=j.id WHERE
        length(j.id)<>36 OR substr(j.id,9,1)<>'-' OR substr(j.id,14,1)<>'-'
        OR substr(j.id,19,1)<>'-' OR substr(j.id,24,1)<>'-'
        OR length(replace(j.id,'-',''))<>32 OR replace(j.id,'-','') GLOB '*[^0-9a-f]*'
        OR (r.id IS NOT NULL AND(j.record<>'{}' OR c.job_id IS NOT NULL
            OR typeof(r.previous_revision)<>'integer' OR r.previous_revision<0
            OR r.previous_revision>=9223372036854775807 OR typeof(r.revision)<>'integer'
            OR r.revision<>r.previous_revision+1 OR typeof(r.sequence)<>'integer' OR r.sequence<=0))
        OR (r.id IS NULL AND(c.job_id IS NULL OR json_valid(j.record)<>1
            OR json_type(j.record,'$.job.id') IS NOT 'text'
            OR json_extract(j.record,'$.job.id') IS NOT j.id
            OR json_type(j.record,'$.url') IS NOT 'text'
            OR json_type(j.record,'$.job.destination') IS NOT 'text'
            OR json_type(j.record,'$.job.name') IS NOT 'text'
            OR json_type(j.record,'$.job.state') IS NOT 'text'
            OR json_extract(j.record,'$.job.state') IS NOT c.state
            OR json_type(j.record,'$.job.revision') IS NOT 'integer'
            OR json_extract(j.record,'$.job.revision') IS NOT c.revision
            OR json_type(j.record,'$.job.generation') IS NOT 'integer'
            OR json_extract(j.record,'$.job.generation') IS NOT c.generation
            OR COALESCE(json_extract(j.record,'$.job.placement.queue_id'),'6c697175-6964-4000-8000-000000000001') IS NOT c.queue_id
            OR COALESCE(json_extract(j.record,'$.job.placement.priority'),'normal') IS NOT c.priority
            OR COALESCE(json_extract(j.record,'$.job.placement.order'),0) IS NOT c.enqueue_order
            OR length(CAST(j.record AS BLOB))<>c.json_bytes)))",[],|r|r.get(0)).map_err(|_|store_error())?;
    if bad {
        return Err(store_error());
    }
    let bad_queue:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM job_catalog c LEFT JOIN queues q ON q.id=c.queue_id WHERE q.id IS NULL OR q.record IS NULL)",[],|r|r.get(0)).map_err(|_|store_error())?;
    if bad_queue {
        return Err(store_error());
    }
    let max_order: i64 = tx
        .query_row(
            "SELECT COALESCE(MAX(enqueue_order),0)FROM job_catalog",
            [],
            |r| r.get(0),
        )
        .map_err(|_| store_error())?;
    let max_enqueue_order = unsigned(max_order)?.max(library::max_enqueue_order(tx)?);
    let recovery_pending: i64 = tx
        .query_row(
            &format!("SELECT COUNT(*)FROM job_catalog c WHERE {RECOVERY_PREDICATE}"),
            [],
            |r| r.get(0),
        )
        .map_err(|_| store_error())?;
    let state = CatalogStartup {
        cursor: cursor(tx)?,
        max_enqueue_order,
        counts,
        recovery_pending: unsigned(recovery_pending)?,
    };
    Ok(state)
}

pub(super) fn retained(connection: &Connection, id: Uuid) -> Result<Option<RetainedJob>, Problem> {
    let result = library::retained(connection, id)?;
    if let Some(RetainedJob::Job(record)) = &result {
        let bytes: i64 = connection
            .query_row(
                "SELECT length(CAST(record AS BLOB))FROM jobs WHERE id=?1",
                [id.to_string()],
                |r| r.get(0),
            )
            .map_err(|_| store_error())?;
        catalog::validate_record(
            connection,
            record,
            usize::try_from(bytes).map_err(|_| store_error())?,
        )?;
    }
    Ok(result)
}
fn record(connection: &Connection, id: Uuid) -> Result<StoredJob, Problem> {
    match retained(connection, id)?.ok_or_else(store_error)? {
        RetainedJob::Job(record) => Ok(*record),
        RetainedJob::Retired(_) => Err(store_error()),
    }
}

pub(super) fn recovery(
    connection: &mut Connection,
    after: Option<u64>,
) -> Result<RecoveryPage, Problem> {
    validate_recovery_edge(after)?;
    let tx = connection.transaction().map_err(|_| store_error())?;
    let mut statement=tx.prepare(&format!("SELECT c.job_id,c.ordinal,length(CAST(j.record AS BLOB)) FROM job_catalog c JOIN jobs j ON j.id=c.job_id WHERE {RECOVERY_PREDICATE} AND c.ordinal>?1 ORDER BY c.ordinal ASC LIMIT ?2")).map_err(|_|store_error())?;
    let rows = statement
        .query_map(
            params![
                sql(after.unwrap_or(0))?,
                i64::try_from(RECOVERY_PAGE + 1).map_err(|_| store_error())?
            ],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            },
        )
        .map_err(|_| store_error())?;
    let mut keys = Vec::with_capacity(RECOVERY_PAGE + 1);
    for row in rows {
        keys.push(row.map_err(|_| store_error())?)
    }
    drop(statement);
    let mut more = keys.len() > RECOVERY_PAGE;
    keys.truncate(RECOVERY_PAGE);
    let mut entries = Vec::with_capacity(keys.len());
    let mut private_bytes = 0;
    for (id, ordinal, bytes) in keys {
        if !metadata::take_private_bytes(&mut private_bytes, unsigned(bytes)?)? {
            more = true;
            break;
        }
        let id = Uuid::parse_str(&id).map_err(|_| store_error())?;
        let ordinal = unsigned(ordinal)?;
        if ordinal == 0 {
            return Err(store_error());
        }
        entries.push(RecoveryEntry {
            ordinal,
            record: record(&tx, id)?,
        });
    }
    let next = if more {
        Some(entries.last().ok_or_else(store_error)?.ordinal)
    } else {
        None
    };
    tx.commit().map_err(|_| store_error())?;
    Ok(RecoveryPage { entries, next })
}

pub(super) fn page(
    connection: &mut Connection,
    request_id: Uuid,
    query: JobQuery,
) -> Result<JobPage, Problem> {
    query.validate()?;
    let tx = connection.transaction().map_err(|_| store_error())?;
    let revision = catalog::epochs_at(&tx)?.revision_for(&query);
    if query
        .cursor
        .as_ref()
        .is_some_and(|cursor| cursor.revision != revision)
    {
        return Err(stale_cursor());
    }
    let state = match &query.filter {
        JobFilter::All => None,
        JobFilter::State(state) => Some(catalog::state_text(state)?),
    };
    let queue = query.queue_id.map(|id| id.to_string());
    let search = query.search.to_lowercase();
    let filter = "(?1 IS NULL OR c.state=?1)AND(?2 IS NULL OR c.queue_id=?2)AND(instr(c.search_text,?3)>0 OR instr(c.job_id,?3)>0)";
    let total: i64 = tx
        .query_row(
            &format!("SELECT COUNT(*)FROM job_catalog c WHERE {filter}"),
            params![state, queue, search],
            |r| r.get(0),
        )
        .map_err(|_| store_error())?;
    let newer = query
        .cursor
        .as_ref()
        .is_some_and(|cursor| cursor.direction == PageDirection::Newer);
    let comparison = if newer { ">" } else { "<" };
    let order = if newer { "ASC" } else { "DESC" };
    let edge = query
        .cursor
        .as_ref()
        .map(|cursor| sql(cursor.edge_ordinal))
        .transpose()?;
    let mut statement=tx.prepare(&format!("SELECT c.job_id,c.ordinal,length(CAST(j.record AS BLOB)) FROM job_catalog c JOIN jobs j ON j.id=c.job_id WHERE {filter} AND(?4 IS NULL OR c.ordinal{comparison}?4)ORDER BY c.ordinal {order} LIMIT ?5")).map_err(|_|store_error())?;
    let rows = statement
        .query_map(
            params![state, queue, search, edge, i64::from(query.limit)],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            },
        )
        .map_err(|_| store_error())?;
    let mut entries = Vec::with_capacity(usize::from(query.limit));
    let mut private_bytes = 0;
    for row in rows {
        let (id, ordinal, bytes) = row.map_err(|_| store_error())?;
        if !metadata::take_private_bytes(&mut private_bytes, unsigned(bytes)?)? {
            break;
        }
        let id = Uuid::parse_str(&id).map_err(|_| store_error())?;
        let ordinal = unsigned(ordinal)?;
        if ordinal == 0 {
            return Err(store_error());
        }
        entries.push(JobEntry {
            job: metadata::project_job(&record(&tx, id)?.job)?,
            ordinal,
            observed_cursor: 0,
        });
    }
    drop(statement);
    if newer {
        entries.reverse()
    }
    let cursor_for = |direction: PageDirection,
                      ordinal: u64|
     -> Result<Option<JobCursor>, Problem> {
        let comparison = if direction == PageDirection::Newer {
            ">"
        } else {
            "<"
        };
        let exists:bool=tx.query_row(&format!("SELECT EXISTS(SELECT 1 FROM job_catalog c WHERE {filter} AND c.ordinal{comparison}?4)"),params![state,queue,search,sql(ordinal)?],|r|r.get(0)).map_err(|_|store_error())?;
        Ok(exists.then(|| JobCursor {
            revision,
            query_fingerprint: query.fingerprint(),
            edge_ordinal: ordinal,
            direction,
        }))
    };
    let older = entries
        .last()
        .map(|entry| cursor_for(PageDirection::Older, entry.ordinal))
        .transpose()?
        .flatten();
    let newer = entries
        .first()
        .map(|entry| cursor_for(PageDirection::Newer, entry.ordinal))
        .transpose()?
        .flatten();
    let event_cursor = cursor(&tx)?;
    for entry in &mut entries {
        entry.observed_cursor = event_cursor;
    }
    tx.commit().map_err(|_| store_error())?;
    Ok(JobPage {
        request_id,
        query,
        revision,
        event_cursor,
        total: unsigned(total)?,
        entries,
        older,
        newer,
    })
}

pub(super) fn validate_probes(probes: &[LiteralProbe]) -> Result<(), Problem> {
    let invalid = || {
        Problem::new(
            "invalid_literal_probes",
            "La consulta literal del lote excede sus límites",
            "Recarga un lote de hasta128 entradas y64KiB de URLs; conserva sus identidades y rutas",
        )
    };
    if probes.len() > MAX_BATCH_ENTRIES {
        return Err(invalid());
    }
    let mut ids = std::collections::HashSet::with_capacity(probes.len());
    let mut url_bytes = 0usize;
    for probe in probes {
        let destination = probe.destination.to_str().ok_or_else(invalid)?;
        url_bytes = url_bytes.checked_add(probe.url.len()).ok_or_else(invalid)?;
        if !ids.insert(probe.entry_id)
            || probe.url.len() > 8192
            || url_bytes > MAX_BATCH_TEXT_BYTES
            || destination.len() > 1024
            || destination.chars().any(char::is_control)
        {
            return Err(invalid());
        }
    }
    Ok(())
}

pub(super) fn literal_matches(
    connection: &mut Connection,
    probes: Vec<LiteralProbe>,
) -> Result<Vec<LiteralMatches>, Problem> {
    validate_probes(&probes)?;
    let tx = connection.transaction().map_err(|_| store_error())?;
    let mut matches = Vec::with_capacity(probes.len());
    for probe in probes {
        let exclude = probe.exclude_job_id.map(|id| id.to_string());
        let destination = probe.destination.to_str().ok_or_else(store_error)?;
        let url_digest = catalog::digest(b"liquid-catalog-url-v1\0", probe.url.as_bytes());
        let destination_digest =
            catalog::digest(b"liquid-catalog-destination-v1\0", destination.as_bytes());
        let select = |column: &str,
                      path: &str,
                      digest: &str,
                      literal: &str,
                      blocker: bool|
         -> Result<Option<Uuid>, Problem> {
            let extra = if blocker {
                "AND c.state NOT IN('completed','cancelled','failed','interrupted')"
            } else {
                ""
            };
            let text:Option<String>=tx.query_row(&format!("SELECT c.job_id FROM job_catalog c JOIN jobs j ON j.id=c.job_id WHERE c.{column}=?1 AND json_extract(j.record,'{path}')=?2 AND(?3 IS NULL OR c.job_id<>?3){extra} ORDER BY c.ordinal ASC LIMIT 1"),params![digest,literal,exclude],|r|r.get(0)).optional().map_err(|_|store_error())?;
            text.map(|id| {
                let id = Uuid::parse_str(&id).map_err(|_| store_error())?;
                record(&tx, id)?;
                Ok(id)
            })
            .transpose()
        };
        matches.push(LiteralMatches {
            entry_id: probe.entry_id,
            same_url: select("url_digest", "$.url", &url_digest, &probe.url, false)?,
            same_destination: select(
                "destination_digest",
                "$.job.destination",
                &destination_digest,
                destination,
                false,
            )?,
            destination_blocker: select(
                "destination_digest",
                "$.job.destination",
                &destination_digest,
                destination,
                true,
            )?,
        });
    }
    tx.commit().map_err(|_| store_error())?;
    Ok(matches)
}
