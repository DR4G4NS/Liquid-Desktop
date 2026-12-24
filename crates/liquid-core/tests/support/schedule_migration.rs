//! Small migration oracles compare original typed SQL cells, including the
//! gate, cohort, quotas, pending acceptance and stop credit. No UI claim.
use super::*;

fn historical21(path: &Path) -> Connection {
    capacity_policy_tests::seed_jobs(path, 3, true);
    let mut connection = Connection::open(path).unwrap();
    profile_control::pause(&mut connection, Uuid::new_v4(), 0, Vec::new()).unwrap();
    budget::begin_acceptance(&mut connection, Uuid::new_v4()).unwrap();
    budget::set_quotas(
        &mut connection,
        liquid_protocol::storage::StorageQuotas {
            job_json_bytes: 65_536,
            metadata_bytes: 65_536,
            ledger_bytes: 65_536,
            event_bytes: 65_536,
        },
        None,
    )
    .unwrap();
    usage::remove_schedule_for_legacy_fixture(&connection);
    connection.pragma_update(None, "user_version", 21).unwrap();
    connection
}

#[test]
fn schema21_preserves_every_original_cell_and_adds_one_fixed_schedule_record() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let connection = historical21(&path);
    let original = capacity_policy_tests::original_cells(&connection);
    let fingerprint = capacity_policy::fingerprint21(&connection).unwrap();
    let mut expected_usage = usage::read_at(&connection).unwrap();
    let gate = profile_control::read(&connection).unwrap();
    let budget_before = budget::read_at(&connection).unwrap();
    drop(connection);
    let mut migrated = open_database(&path).unwrap();
    assert_eq!(profile_control::read(&migrated).unwrap(), gate);
    assert_eq!(budget::read_at(&migrated).unwrap(), budget_before);
    let after = capacity_policy_tests::original_cells(&migrated);
    for (table, cells) in &original {
        if table != "storage_usage" {
            assert_eq!(
                after.iter().find(|row| row.0 == *table).unwrap().1,
                *cells,
                "{table}"
            );
        }
    }
    expected_usage.metadata_bytes += schedule::LOGICAL_BYTES;
    expected_usage.revision += 1;
    assert_eq!(usage::read_at(&migrated).unwrap(), expected_usage);
    assert_eq!(schedule::read(&migrated).unwrap(), Default::default());
    let measured: i64 = migrated
        .query_row(
            "SELECT 8+length(record) FROM schedule_state WHERE id=1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(measured, 2056);
    usage::validate(&mut migrated).unwrap();
    let backup_path = path.with_extension("v21-backup.sqlite");
    let backup =
        Connection::open_with_flags(&backup_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    assert_eq!(
        capacity_policy::fingerprint21(&backup).unwrap(),
        fingerprint
    );
    assert_eq!(capacity_policy_tests::original_cells(&backup), original);
    drop(backup);
    drop(migrated);
    let bytes = std::fs::read(&backup_path).unwrap();
    let reopened = open_database(&path).unwrap();
    assert_eq!(usage::read_at(&reopened).unwrap(), expected_usage);
    assert_eq!(profile_control::read(&reopened).unwrap(), gate);
    assert_eq!(std::fs::read(backup_path).unwrap(), bytes);
}

#[test]
fn a_stale_schema21_backup_differing_only_in_gate_cells_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let connection = historical21(&path);
    let backup_path = path.with_extension("v21-backup.sqlite");
    connection
        .execute("VACUUM INTO ?1", [backup_path.to_str().unwrap()])
        .unwrap();
    let base_fingerprint = capacity_policy::fingerprint(&connection).unwrap();
    let before_revision = usage::read_at(&connection).unwrap().revision;
    connection
        .execute(
            "UPDATE profile_control SET request_id=?1,revision=revision+1",
            [Uuid::new_v4().to_string()],
        )
        .unwrap();
    // A typed-cell witness is needed even when accounting totals and revision
    // match. This is an isolated fixture edit, never a product repair path.
    connection
        .execute(
            "UPDATE storage_usage SET revision=?1",
            [i64::try_from(before_revision).unwrap()],
        )
        .unwrap();
    assert_eq!(
        capacity_policy::fingerprint(&connection).unwrap(),
        base_fingerprint
    );
    let changed = capacity_policy_tests::original_cells(&connection);
    drop(connection);
    let backup_bytes = std::fs::read(&backup_path).unwrap();
    assert_eq!(
        open_database(&path).err().unwrap().code,
        "migration_backup_invalid"
    );
    let original = Connection::open(&path).unwrap();
    assert_eq!(
        original
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        21
    );
    assert_eq!(capacity_policy_tests::original_cells(&original), changed);
    assert_eq!(std::fs::read(backup_path).unwrap(), backup_bytes);
}

#[test]
fn a_corrupt_fixed_width_schedule_is_rejected_without_discarding_it() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let connection = open_database(&path).unwrap();
    let invalid = vec![b'{'; 2048];
    connection
        .execute("UPDATE schedule_state SET record=?1 WHERE id=1", [&invalid])
        .unwrap();
    let before = capacity_policy_tests::original_cells(&connection);
    drop(connection);
    assert!(open_database(&path).is_err());
    let connection = Connection::open(path).unwrap();
    assert_eq!(capacity_policy_tests::original_cells(&connection), before);
}
