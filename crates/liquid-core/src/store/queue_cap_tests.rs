use super::*;

fn version(db: &Connection) -> u32 {
    db.pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap()
}

#[test]
fn queue_cap_migration_changes_only_version_and_saves_exact_backup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    // Schema23 has the same tables as 22. Use an actual literal 22 record;
    // the separate binary compatibility run covers the historical writer.
    let conn = open_database(&path).unwrap();
    usage::remove_publications_for_legacy_fixture(&conn);
    conn.execute_batch("DROP TABLE browser_captures").unwrap();
    conn.pragma_update(None, "user_version", 22).unwrap();
    let original = r#"{ "id":"6c697175-6964-4000-8000-000000000001", "revision":7, "config":{"name":"General","priority":"normal","active_jobs":3,"directory":null,"policy":null} }"#;
    conn.execute(
        "UPDATE queues SET record=?1 WHERE id=?2",
        params![original, GENERAL_QUEUE_ID.to_string()],
    )
    .unwrap();
    let raw_before = capacity_policy::fingerprint22(&conn).unwrap();
    drop(conn);
    let mut db = open_database(&path).unwrap();
    assert_eq!(version(&db), SCHEMA_VERSION);
    assert_eq!(
        capacity_policy::fingerprint_before_capture_schema(&db),
        raw_before
    );
    let copy = Connection::open_with_flags(
        path.with_extension("v22-backup.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    assert_eq!(version(&copy), 22);
    assert_eq!(capacity_policy::fingerprint22(&copy).unwrap(), raw_before);
    let mut queue = read_queue(&db, GENERAL_QUEUE_ID).unwrap().unwrap();
    assert_eq!(
        (queue.revision, queue.config.aggregate_bytes_per_second),
        (7, None)
    );
    let initial_usage = usage::read(&mut db).unwrap();
    queue.config.aggregate_bytes_per_second = Some(123_456);
    // A failed SQL transaction must not leak either new bytes or a revision.
    db.execute_batch("CREATE TEMP TRIGGER injected BEFORE UPDATE OF record ON queues BEGIN SELECT RAISE(ABORT,'fixture'); END;").unwrap();
    let update = || Operation::SaveQueue {
        queue: queue.clone(),
        expected_revision: 7,
    };
    assert!(execute(&mut db, update()).is_err());
    assert_eq!(usage::read(&mut db).unwrap(), initial_usage);
    assert_eq!(
        capacity_policy::fingerprint_before_capture_schema(&db),
        raw_before
    );
    db.execute_batch("DROP TRIGGER injected").unwrap();
    let Output::Queue(saved) = execute(&mut db, update()).unwrap() else {
        panic!("Queue receipt expected")
    };
    let delta = config_json(saved.as_ref()).unwrap().len() as i64 - original.len() as i64;
    let after = usage::read(&mut db).unwrap();
    assert_eq!(
        after.metadata_bytes as i64 - initial_usage.metadata_bytes as i64,
        delta
    );
    assert_eq!(saved.revision, 8);
    assert_eq!(
        execute(&mut db, update()).err().unwrap().code,
        "revision_conflict"
    );
    drop(db);
    let reopened = open_database(&path).unwrap();
    assert_eq!(load_queues(&reopened).unwrap(), vec![*saved]);
    assert_eq!(capacity_policy::fingerprint22(&copy).unwrap(), raw_before);
}

#[test]
fn queue_cap_fence_rejects_backup_even_if_only_schedule_payload_differs() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let backup = path.with_extension("v22-backup.sqlite");
    let conn = open_database(&path).unwrap();
    usage::remove_publications_for_legacy_fixture(&conn);
    conn.execute_batch("DROP TABLE browser_captures").unwrap();
    conn.pragma_update(None, "user_version", 22).unwrap();
    let reference = capacity_policy::fingerprint22(&conn).unwrap();
    conn.execute("VACUUM INTO ?1", [backup.to_str().unwrap()])
        .unwrap();
    let copy = Connection::open(&backup).unwrap();
    // Same 2048-byte JSON and same semantic ScheduleState, but not the
    // original serialized bytes. Keep the accounting revision unchanged in
    // this isolated backup so older fingerprint21 alone cannot detect it.
    let rev: i64 = copy
        .query_row("SELECT revision FROM storage_usage WHERE id=1", [], |r| {
            r.get(0)
        })
        .unwrap();
    copy.execute(
        "UPDATE schedule_state SET record=CAST(x'20'||substr(record,1,2047) AS BLOB) WHERE id=1",
        [],
    )
    .unwrap();
    copy.execute("UPDATE storage_usage SET revision=?1 WHERE id=1", [rev])
        .unwrap();
    assert_eq!(
        schedule::read(&copy).unwrap(),
        schedule::read(&conn).unwrap()
    );
    assert_eq!(
        capacity_policy::fingerprint21(&copy).unwrap(),
        capacity_policy::fingerprint21(&conn).unwrap()
    );
    assert_ne!(capacity_policy::fingerprint22(&copy).unwrap(), reference);
    drop(copy);
    drop(conn);
    assert_eq!(
        open_database(&path).err().unwrap().code,
        "migration_backup_invalid"
    );
    let original = Connection::open(&path).unwrap();
    assert_eq!(version(&original), 22);
    assert_eq!(
        capacity_policy::fingerprint22(&original).unwrap(),
        reference
    );
}
