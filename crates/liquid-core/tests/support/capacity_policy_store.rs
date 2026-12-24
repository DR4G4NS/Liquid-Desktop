//! Deterministic SQLite metadata fixtures, not downloads or capacity benchmarks.
use super::*;
use liquid_protocol::storage::{MAX_JOB_IDENTITIES, MAX_RETAINED_JOBS, StorageQuotas};

/// One bounded fixture transaction avoids16K actor/RPC/sync round trips. It
/// writes real Job/catalog/reservation/request rows using production encoders.
/// Tests request enough logical quota explicitly; defaults stay unchanged.
pub(super) fn seed_jobs(path: &Path, count: usize, events: bool) {
    assert!(count <= MAX_JOB_IDENTITIES + 1);
    let mut connection = open_database(path).unwrap();
    let quota = StorageQuotas {
        job_json_bytes: 1024 * 1024 * 1024,
        metadata_bytes: 1024 * 1024 * 1024,
        ..Default::default()
    };
    budget::set_quotas(&mut connection, quota, None).unwrap();
    let tx = connection.transaction().unwrap();
    for _ in 0..count {
        let record = super::tests::sample();
        write_job(&tx, &record, true).unwrap();
        tx.execute(
            "INSERT INTO requests(key,fingerprint,job_id)VALUES(?1,'capacity-fixture',?2)",
            params![Uuid::new_v4().to_string(), record.job.id.to_string()],
        )
        .unwrap();
        if events {
            append_event(&tx, &record.job).unwrap();
        }
    }
    tx.commit().unwrap();
    usage::validate(&mut connection).unwrap();
    budget::validate(&mut connection).unwrap();
    job_pages::startup(&mut connection).unwrap();
}

// Independent small-fixture oracle: enumerate every table and original typed
// SQL cells, including accounting and sqlite_sequence, instead of re-encoding
// Job JSON or relying only on the production fingerprint.
pub(super) fn original_cells(connection: &Connection) -> Vec<(String, Vec<Vec<String>>)> {
    let names = connection
        .prepare("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    names
        .into_iter()
        .map(|name| {
            assert!(name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
            let mut query = connection
                .prepare(&format!("SELECT * FROM {name} ORDER BY 1"))
                .unwrap();
            let columns = query.column_count();
            let rows = query
                .query_map([], |row| {
                    Ok((0..columns)
                        .map(|i| format!("{:?}", row.get_ref(i).unwrap()))
                        .collect::<Vec<_>>())
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            (name, rows)
        })
        .collect()
}
fn schema_sql(connection: &Connection) -> Vec<(String, String, Option<String>)> {
    connection
        .prepare("SELECT type,name,sql FROM sqlite_schema ORDER BY type,name")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}
fn version(connection: &Connection) -> u32 {
    connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap()
}

#[test]
fn schema_nineteen_migration_preserves_product_cells_and_adds_fixed_profile_control() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    drop(open_database(&path).unwrap());
    seed_jobs(&path, 5, true);
    let mut connection = Connection::open(&path).unwrap();
    let id: String = connection
        .query_row("SELECT id FROM jobs ORDER BY id LIMIT 1", [], |row| {
            row.get(0)
        })
        .unwrap();
    let id = Uuid::parse_str(&id).unwrap();
    let mut record = library::retained(&connection, id)
        .unwrap()
        .unwrap()
        .into_job()
        .unwrap();
    record.job.revision += 1;
    record.job.generation += 1;
    record.job.state = JobState::Transferring;
    budget::admit(&mut connection, record).unwrap();
    budget::begin_acceptance(&mut connection, Uuid::new_v4()).unwrap();
    // A fixed, already-granted legacy stop margin is not reseeded on20.
    connection.execute("UPDATE storage_reservations SET normal_limit=1048576,stop_limit=1064960 WHERE owner_active=0", []).unwrap();
    budget::set_quotas(
        &mut connection,
        StorageQuotas {
            job_json_bytes: 65536,
            metadata_bytes: 65536,
            ledger_bytes: 65536,
            event_bytes: 65536,
        },
        None,
    )
    .unwrap();
    assert!(
        budget::read_at(&connection)
            .unwrap()
            .commitment(&usage::read_at(&connection).unwrap())
            .unwrap()
            .metadata_bytes
            > 65536
    );
    // Remove only the explicitly synthetic21 addition before representing19.
    usage::remove_profile_control_for_legacy_fixture(&connection);
    // Explicit historical19 fixture: columns/triggers were unchanged by20.
    // This is not a product downgrade or a procedure to edit real profiles.
    connection.pragma_update(None, "user_version", 19).unwrap();
    let expected = original_cells(&connection);
    let schema = schema_sql(&connection);
    let fingerprint = capacity_policy::fingerprint(&connection).unwrap();
    let before_usage = usage::read_at(&connection).unwrap();
    drop(connection);
    let connection = open_database(&path).unwrap();
    assert_eq!(version(&connection), SCHEMA_VERSION);
    let current_cells = original_cells(&connection);
    for (name, cells) in &expected {
        if name != "storage_usage" {
            assert_eq!(
                &current_cells.iter().find(|item| &item.0 == name).unwrap().1,
                cells,
                "original table {name}"
            );
        }
    }
    let mut expected_usage = before_usage;
    expected_usage.metadata_bytes += 4428 + schedule::LOGICAL_BYTES;
    expected_usage.revision += 66;
    assert_eq!(usage::read_at(&connection).unwrap(), expected_usage);
    let current_schema = schema_sql(&connection);
    // The outbox adds its table, primary-key index, two publication triggers and three accounting triggers.
    assert_eq!(current_schema.len(), schema.len() + 20 + 7);
    assert!(schema.iter().all(|entry| current_schema.contains(entry)));
    assert_eq!(connection.query_row("SELECT COUNT(*)FROM sqlite_schema WHERE type='trigger' AND substr(name,1,14)='storage_usage_'", [], |row| row.get::<_, i64>(0)).unwrap(), 75);
    let backup_path = path.with_extension("v19-backup.sqlite");
    let backup =
        Connection::open_with_flags(&backup_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    assert_eq!(version(&backup), 19);
    assert_eq!(original_cells(&backup), expected);
    assert_eq!(schema_sql(&backup), schema);
    assert_eq!(capacity_policy::fingerprint(&backup).unwrap(), fingerprint);
    drop(backup);
    let backup_bytes = std::fs::read(&backup_path).unwrap();
    drop(connection);
    drop(open_database(&path).unwrap());
    assert_eq!(std::fs::read(&backup_path).unwrap(), backup_bytes);
}

#[test]
fn stale_or_incomplete_nineteen_backup_never_advances_or_gets_overwritten() {
    for stale in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let connection = open_database(&path).unwrap();
        usage::remove_profile_control_for_legacy_fixture(&connection);
        connection.pragma_update(None, "user_version", 19).unwrap();
        let backup = path.with_extension("v19-backup.sqlite");
        if stale {
            connection
                .execute("VACUUM INTO ?1", [backup.to_str().unwrap()])
                .unwrap();
            connection
                .execute("UPDATE settings SET revision=revision+1", [])
                .unwrap();
        } else {
            std::fs::write(&backup, []).unwrap();
        }
        let before = original_cells(&connection);
        let backup_bytes = std::fs::read(&backup).unwrap();
        drop(connection);
        assert_eq!(
            open_database(&path).err().unwrap().code,
            "migration_backup_invalid"
        );
        let original = Connection::open(&path).unwrap();
        assert_eq!(version(&original), 19);
        assert_eq!(original_cells(&original), before);
        assert_eq!(std::fs::read(&backup).unwrap(), backup_bytes);
    }
}

#[test]
fn ineligible_nineteen_structure_is_rejected_before_wal_backup_or_version_change() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let connection = open_database(&path).unwrap();
    usage::remove_profile_control_for_legacy_fixture(&connection);
    connection.pragma_update(None, "user_version", 19).unwrap();
    connection
        .execute(
            "UPDATE storage_usage SET metadata_bytes=metadata_bytes+1",
            [],
        )
        .unwrap();
    connection
        .pragma_update(None, "journal_mode", "DELETE")
        .unwrap();
    drop(connection);
    let before = std::fs::read(&path).unwrap();
    assert_eq!(
        open_database(&path).err().unwrap().code,
        "storage_usage_invalid"
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!path.with_extension("v19-backup.sqlite").exists());
    assert!(!path.with_extension("sqlite-wal").exists());
    assert!(!path.with_extension("sqlite-shm").exists());
}

// Counts-only structural boundary fixture. It deliberately has no Job JSON,
// actor, network or performance claim; production startup validates those too.
#[test]
fn quantity_frontiers_are_independent_and_accept_exactly_the_technical_limit() {
    for frontier in ["retained", "anchors", "requests"] {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE jobs(id TEXT);CREATE TABLE requests(key TEXT);CREATE TABLE retired_jobs(id TEXT);").unwrap();
        let jobs = if frontier == "requests" {
            1
        } else if frontier == "anchors" {
            MAX_JOB_IDENTITIES
        } else {
            MAX_RETAINED_JOBS
        };
        let requests = if frontier == "requests" {
            MAX_JOB_IDENTITIES
        } else {
            1
        };
        connection.execute("WITH RECURSIVE n(x)AS(SELECT 1 UNION ALL SELECT x+1 FROM n WHERE x<?1) INSERT INTO jobs SELECT CAST(x AS TEXT) FROM n", [jobs as i64]).unwrap();
        connection.execute("WITH RECURSIVE n(x)AS(SELECT 1 UNION ALL SELECT x+1 FROM n WHERE x<?1) INSERT INTO requests SELECT CAST(x AS TEXT) FROM n", [requests as i64]).unwrap();
        if frontier == "anchors" {
            connection
                .execute(
                    "INSERT INTO retired_jobs SELECT id FROM jobs LIMIT ?1",
                    [(MAX_JOB_IDENTITIES - MAX_RETAINED_JOBS) as i64],
                )
                .unwrap();
        }
        capacity_policy::validate_quantities(&connection).unwrap();
        if frontier == "requests" {
            connection
                .execute("INSERT INTO requests VALUES('extra')", [])
                .unwrap();
        } else {
            connection
                .execute("INSERT INTO jobs VALUES('extra')", [])
                .unwrap();
            if frontier == "anchors" {
                connection
                    .execute("INSERT INTO retired_jobs VALUES('extra')", [])
                    .unwrap();
            }
        }
        assert_eq!(
            capacity_policy::validate_quantities(&connection)
                .unwrap_err()
                .code,
            "storage_quantity_limit"
        );
    }
}
