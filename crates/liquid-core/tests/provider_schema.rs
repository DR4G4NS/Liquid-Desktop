//! The schema fence prevents older clients from accepting a Metalink without its supplied reference.
use liquid_core::store::Store;
use rusqlite::{Connection, OptionalExtension};

#[tokio::test]
async fn schema_25_is_backed_up_and_experimental_profiles_are_never_relabelled() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("state.sqlite");
    Store::open(&db).unwrap().close().await.unwrap();
    let version = |path: &std::path::Path| {
        Connection::open(path)
            .unwrap()
            .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
            .unwrap()
    };
    for unsupported in [26, 27] {
        Connection::open(&db)
            .unwrap()
            .pragma_update(None, "user_version", unsupported)
            .unwrap();
        assert!(Store::open(&db).is_err());
        assert_eq!(version(&db), unsupported);
    }
    // Build the actual prior schema for this fixture. Its accounting predates
    // the publication queue and its three byte-accounting triggers.
    let historical = Connection::open(&db).unwrap();
    historical
        .execute_batch(
            "DROP TRIGGER on_job_published; DROP TABLE published_outbox; PRAGMA user_version=25;",
        )
        .unwrap();
    historical.execute_batch("CREATE TABLE published_outbox(untrusted TEXT); INSERT INTO published_outbox VALUES('external');").unwrap();
    assert_eq!(
        Store::open(&db).err().unwrap().code,
        "publication_schema_invalid"
    );
    assert_eq!(version(&db), 25);
    assert!(!db.with_extension("v25-backup.sqlite").exists());
    assert_eq!(
        historical
            .query_row("SELECT untrusted FROM published_outbox", [], |row| row
                .get::<_, String>(
                0
            ))
            .unwrap(),
        "external"
    );
    historical
        .execute_batch("DROP TABLE published_outbox;")
        .unwrap();
    drop(historical);
    Store::open(&db).unwrap().close().await.unwrap();
    assert_eq!(version(&db), 29);
    assert_eq!(version(&db.with_extension("v25-backup.sqlite")), 25);
}

#[tokio::test]
async fn schema_29_rejects_removed_or_replaced_publication_triggers_without_repair() {
    for (name, table) in [
        ("on_job_published", "jobs"),
        ("published_capacity", "published_outbox"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        Store::open(&path).unwrap().close().await.unwrap();
        let connection = Connection::open(&path).unwrap();
        let definition = || {
            connection
                .query_row(
                    "SELECT sql FROM sqlite_schema WHERE type='trigger' AND name=?1",
                    [name],
                    |r| r.get::<_, String>(0),
                )
                .optional()
                .unwrap()
        };
        connection
            .execute_batch(&format!("DROP TRIGGER {name}"))
            .unwrap();
        assert_eq!(
            Store::open(&path).err().unwrap().code,
            "publication_schema_invalid"
        );
        assert_eq!(definition(), None);
        let substitute =
            format!("CREATE TRIGGER {name} AFTER DELETE ON {table} BEGIN SELECT 1; END");
        connection.execute_batch(&substitute).unwrap();
        assert_eq!(
            Store::open(&path).err().unwrap().code,
            "publication_schema_invalid"
        );
        assert_eq!(definition().as_deref(), Some(substitute.as_str()));
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            29
        );
    }
}
