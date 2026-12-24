//! Schema20 changes quantity policy only. No budget/table/trigger reseeding.
use super::*;
use liquid_protocol::storage::{MAX_JOB_IDENTITIES, MAX_RETAINED_JOBS};
use rusqlite::types::ValueRef;
use sha2::{Digest, Sha256};

pub(super) fn backup_invalid() -> Problem {
    Problem::new(
        "migration_backup_invalid",
        "La copia previa a la migración está incompleta o no corresponde al perfil",
        "Conserva la base y la copia; mueve la copia ajena o incompleta a otra ruta antes de reintentar",
    )
}

/// Counts do not interpret or rewrite private JSON and precede WAL/backup.
/// An exactly full existing profile is eligible; quota debt is independent.
pub(super) fn validate_quantities(connection: &Connection) -> Result<(), Problem> {
    let retired_exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='retired_jobs')",
            [],
            |row| row.get(0),
        )
        .map_err(|_| store_error())?;
    let (anchors, requests): (i64, i64) = connection
        .query_row(
            "SELECT(SELECT COUNT(*)FROM jobs),(SELECT COUNT(*)FROM requests)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|_| store_error())?;
    let retired: i64 = if retired_exists {
        connection
            .query_row("SELECT COUNT(*)FROM retired_jobs", [], |row| row.get(0))
            .map_err(|_| store_error())?
    } else {
        0
    };
    let anchors = u64::try_from(anchors).map_err(|_| store_error())?;
    let requests = u64::try_from(requests).map_err(|_| store_error())?;
    let retained = anchors
        .checked_sub(u64::try_from(retired).map_err(|_| store_error())?)
        .ok_or_else(store_error)?;
    if retained > MAX_RETAINED_JOBS as u64
        || anchors > MAX_JOB_IDENTITIES as u64
        || requests > MAX_JOB_IDENTITIES as u64
    {
        return Err(Problem::new(
            "storage_quantity_limit",
            "El perfil supera la política técnica de cantidad de esta versión",
            "Conserva el perfil original; no se truncan registros, anclas ni claves para abrirlo",
        ));
    }
    Ok(())
}

pub(super) fn validate_existing(connection: &mut Connection) -> Result<[u8; 32], Problem> {
    let tx = connection.transaction().map_err(|_| store_error())?;
    // One read transaction binds structure, accounting, credit and reference.
    // An external WAL writer cannot splice a later state between these checks.
    validate_quantities(&tx)?;
    usage::validate_policy20_at(&tx)?;
    budget::validate_at(&tx)?;
    job_pages::startup_at(&tx)?;
    let expected = fingerprint(&tx)?;
    tx.commit().map_err(|_| store_error())?;
    Ok(expected)
}

pub(super) fn validate_existing21(connection: &mut Connection) -> Result<[u8; 32], Problem> {
    let tx = connection.transaction().map_err(|_| store_error())?;
    validate_quantities(&tx)?;
    usage::validate_policy21_at(&tx)?;
    budget::validate_at(&tx)?;
    job_pages::startup_at(&tx)?;
    profile_control::validate(&tx)?;
    let expected = fingerprint21(&tx)?;
    tx.commit().map_err(|_| store_error())?;
    Ok(expected)
}

pub(super) fn validate_existing22_through24(
    connection: &mut Connection,
    version: u32,
) -> Result<[u8; 32], Problem> {
    let tx = connection.transaction().map_err(|_| store_error())?;
    validate_quantities(&tx)?;
    usage::validate_policy22_at(&tx)?;
    budget::validate_at(&tx)?;
    job_pages::startup_at(&tx)?;
    profile_control::validate(&tx)?;
    schedule::validate(&tx)?;
    for queue in load_queues(&tx)? {
        if version == 22 && queue.config.aggregate_bytes_per_second.is_some() {
            // A schema22 writer cannot attest a non-default queue budget.
            return Err(store_error());
        }
        validate_queue_profile(&tx, &queue)?;
    }
    let expected = fingerprint22(&tx)?;
    tx.commit().map_err(|_| store_error())?;
    Ok(expected)
}

// Read one SQLite-owned typed cell at a time. The hash is a reference to the
// original19 cells/schema, not external verification of downloaded contents.
fn query_fingerprint(hash: &mut Sha256, connection: &Connection, sql: &str) -> Result<(), Problem> {
    hash.update((sql.len() as u64).to_le_bytes());
    hash.update(sql.as_bytes());
    let mut statement = connection.prepare(sql).map_err(|_| store_error())?;
    let columns = statement.column_count();
    hash.update((columns as u64).to_le_bytes());
    let mut rows = statement.query([]).map_err(|_| store_error())?;
    while let Some(row) = rows.next().map_err(|_| store_error())? {
        hash.update([0xff]);
        for column in 0..columns {
            match row.get_ref(column).map_err(|_| store_error())? {
                ValueRef::Null => hash.update([0]),
                ValueRef::Integer(value) => {
                    hash.update([1]);
                    hash.update(value.to_le_bytes());
                }
                ValueRef::Real(value) => {
                    hash.update([2]);
                    hash.update(value.to_bits().to_le_bytes());
                }
                ValueRef::Text(bytes) => {
                    hash.update([3]);
                    hash.update((bytes.len() as u64).to_le_bytes());
                    hash.update(bytes);
                }
                ValueRef::Blob(bytes) => {
                    hash.update([4]);
                    hash.update((bytes.len() as u64).to_le_bytes());
                    hash.update(bytes);
                }
            }
        }
    }
    hash.update([0xfe]);
    Ok(())
}

/// Stable logical cells, not SQLite page layout/rowid that VACUUM can change.
/// Includes all20 billed tables, unbilled accounting and AUTOINCREMENT state,
/// plus exact schema SQL for tables, indexes and the60 accounting triggers.
pub(super) fn fingerprint(connection: &Connection) -> Result<[u8; 32], Problem> {
    let mut hash = Sha256::new();
    query_fingerprint(
        &mut hash,
        connection,
        "SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name",
    )?;
    for sql in [
        "SELECT * FROM jobs ORDER BY id",
        "SELECT * FROM requests ORDER BY key",
        "SELECT * FROM request_intents ORDER BY request_key",
        "SELECT * FROM retired_legacy ORDER BY request_key",
        "SELECT * FROM retired_jobs ORDER BY id",
        "SELECT * FROM job_catalog ORDER BY ordinal",
        "SELECT * FROM catalog_state ORDER BY id",
        "SELECT * FROM library_items ORDER BY ordinal",
        "SELECT * FROM library_state ORDER BY id",
        "SELECT * FROM library_revision ORDER BY id",
        "SELECT * FROM settings ORDER BY id",
        "SELECT * FROM transfer_defaults ORDER BY id",
        "SELECT * FROM queues ORDER BY id",
        "SELECT * FROM transfer_profiles ORDER BY id",
        "SELECT * FROM batches ORDER BY id",
        "SELECT * FROM events ORDER BY sequence",
        "SELECT * FROM blocks ORDER BY job_id,generation,block_index",
        "SELECT * FROM block_generations ORDER BY job_id,generation",
        "SELECT * FROM storage_quotas ORDER BY id",
        "SELECT * FROM storage_reservations ORDER BY job_id",
        "SELECT * FROM storage_usage ORDER BY id",
        "SELECT * FROM sqlite_sequence ORDER BY name,seq",
    ] {
        query_fingerprint(&mut hash, connection, sql)?;
    }
    Ok(hash.finalize().into())
}

/// Schema21 also owns the durable gate and every fixed cohort cell.
pub(super) fn fingerprint21(connection: &Connection) -> Result<[u8; 32], Problem> {
    let mut hash = Sha256::new();
    hash.update(b"liquid-schema21-migration-reference-v1\0");
    hash.update(fingerprint(connection)?);
    query_fingerprint(
        &mut hash,
        connection,
        "SELECT * FROM profile_control ORDER BY id",
    )?;
    query_fingerprint(
        &mut hash,
        connection,
        "SELECT * FROM profile_pause_slots ORDER BY slot",
    )?;
    Ok(hash.finalize().into())
}

pub(super) fn migration_backup(
    connection: &Connection,
    path: &Path,
    version: u32,
    expected: Option<[u8; 32]>,
) -> Result<(), Problem> {
    let backup = path.with_extension(format!("v{version}-backup.sqlite"));
    if !backup.try_exists().map_err(|_| store_error())? {
        connection
            .execute("VACUUM INTO ?1", [backup.to_str().ok_or_else(store_error)?])
            .map_err(|_| store_error())?;
    }
    // A stale but internally valid19 snapshot is also unsuitable. Never
    // overwrite it or accept mere existence as successful backup evidence.
    let snapshot = Connection::open_with_flags(&backup, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| store_error())?;
    let integrity: String = snapshot
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|_| store_error())?;
    let backup_version: u32 = snapshot
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| store_error())?;
    if integrity != "ok"
        || backup_version != version
        || expected.is_some_and(|value| {
            let actual = match version {
                25 | 28 => fingerprint25(&snapshot),
                22..=24 => fingerprint22(&snapshot),
                21 => fingerprint21(&snapshot),
                _ => fingerprint(&snapshot),
            };
            actual.ok() != Some(value)
        })
    {
        return Err(backup_invalid());
    }
    drop(snapshot);
    std::fs::OpenOptions::new()
        .write(true)
        .open(&backup)
        .and_then(|file| file.sync_all())
        .map_err(|_| store_error())?;
    Ok(())
}

pub(super) fn fingerprint25(connection: &Connection) -> Result<[u8; 32], Problem> {
    let mut hash = Sha256::new();
    hash.update(b"liquid-schema25-migration-reference-v1");
    hash.update(fingerprint22(connection)?);
    query_fingerprint(
        &mut hash,
        connection,
        "SELECT * FROM browser_captures ORDER BY capture_id",
    )?;
    Ok(hash.finalize().into())
}

pub(super) fn fingerprint22(connection: &Connection) -> Result<[u8; 32], Problem> {
    let mut hash = Sha256::new();
    hash.update(b"liquid-schema22-migration-reference-v1\0");
    hash.update(fingerprint21(connection)?);
    query_fingerprint(
        &mut hash,
        connection,
        "SELECT * FROM schedule_state ORDER BY id",
    )?;
    Ok(hash.finalize().into())
}

#[cfg(test)]
pub(super) fn fingerprint_before_capture_schema(connection: &Connection) -> [u8; 32] {
    let tx = connection.unchecked_transaction().unwrap();
    assert_eq!(
        tx.query_row("SELECT COUNT(*) FROM browser_captures", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    usage::remove_publications_for_legacy_fixture(&tx);
    tx.execute_batch("DROP TABLE browser_captures").unwrap();
    let digest = fingerprint22(&tx).unwrap();
    tx.rollback().unwrap();
    digest
}
