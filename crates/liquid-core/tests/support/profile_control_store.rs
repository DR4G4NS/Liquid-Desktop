//! Small historical metadata fixtures; no transfer, platform or benchmark claim.
use super::*;

#[test]
fn schema_twenty_adds_fixed_control_once_without_reseeding_quota_or_job_credit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    capacity_policy_tests::seed_jobs(&path, 3, true);
    let connection = Connection::open(&path).unwrap();
    usage::remove_profile_control_for_legacy_fixture(&connection);
    connection.pragma_update(None, "user_version", 20).unwrap();
    let before = capacity_policy::fingerprint(&connection).unwrap();
    let mut expected_usage = usage::read_at(&connection).unwrap();
    drop(connection);
    let mut migrated = open_database(&path).unwrap();
    expected_usage.metadata_bytes += 4428 + schedule::LOGICAL_BYTES;
    expected_usage.revision += 66;
    assert_eq!(usage::read_at(&migrated).unwrap(), expected_usage);
    assert_eq!(
        profile_control::read(&migrated).unwrap(),
        Default::default()
    );
    let measured: i64 = migrated
        .query_row(
            "SELECT (SELECT SUM(8*5+length(CAST(request_id AS BLOB)))FROM profile_control)
        +(SELECT SUM(8*4+length(CAST(job_id AS BLOB)))FROM profile_pause_slots)",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(measured, 4428);
    assert_eq!(
        migrated
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        SCHEMA_VERSION
    );
    usage::validate(&mut migrated).unwrap();
    let backup_path = path.with_extension("v20-backup.sqlite");
    let backup =
        Connection::open_with_flags(&backup_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    assert_eq!(
        backup
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        20
    );
    assert_eq!(capacity_policy::fingerprint(&backup).unwrap(), before);
    drop(backup);
    drop(migrated);
    let backup_bytes = std::fs::read(&backup_path).unwrap();
    let reopened = open_database(&path).unwrap();
    assert_eq!(usage::read_at(&reopened).unwrap(), expected_usage);
    assert_eq!(std::fs::read(&backup_path).unwrap(), backup_bytes);
}

#[test]
fn empty_profile_controls_keep_fixed_bytes_and_reconcile_only_the_latest_exact_request() {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = open_database(&dir.path().join("state.sqlite")).unwrap();
    let used = usage::read_at(&connection).unwrap();
    let request = Uuid::new_v4();
    let pause = profile_control::pause(&mut connection, request, 0, Vec::new()).unwrap();
    assert_eq!(pause.revision, 1);
    assert!(pause.barriers_complete() && pause.admission_paused);
    assert_eq!(
        profile_control::pause(&mut connection, request, 0, Vec::new()).unwrap(),
        pause
    );
    assert!(profile_control::continue_profile(&mut connection, request, 1).is_err());
    assert!(profile_control::continue_profile(&mut connection, Uuid::new_v4(), 0).is_err());
    assert_eq!(profile_control::read(&connection).unwrap(), pause);
    let continued = profile_control::continue_profile(&mut connection, Uuid::new_v4(), 1).unwrap();
    assert!(!continued.admission_paused);
    assert_eq!(continued.revision, 2);
    assert!(profile_control::pause(&mut connection, request, 0, Vec::new()).is_err());
    let after = usage::read_at(&connection).unwrap();
    assert_eq!(after.metadata_bytes, used.metadata_bytes);
    assert_eq!(after.job_json_bytes, used.job_json_bytes);
    assert_eq!(after.event_bytes, used.event_bytes);
    assert_eq!(after.ledger_bytes, used.ledger_bytes);
    profile_control::validate(&connection).unwrap();
    usage::validate(&mut connection).unwrap();
}
