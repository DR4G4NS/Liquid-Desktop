use super::*;
use liquid_protocol::packages::PackageEdit;
use std::collections::BTreeMap;

async fn create(store: &Store, dir: &Path, count: usize) -> StoredBatch {
    let text = (1..=count)
        .map(|i| format!("https://example.test/{i}.bin"))
        .collect::<Vec<_>>()
        .join("\n");
    store
        .create_batch(
            crate::batch::create(text, dir.into(), "Review".into(), Uuid::new_v4()).unwrap(),
        )
        .await
        .unwrap()
}
async fn edit(store: &Store, b: &StoredBatch, e: PackageEdit) -> StoredBatch {
    store
        .edit_batch_packages(b.id, b.revision, e)
        .await
        .unwrap()
}

#[tokio::test]
async fn accepted_labels_survive_partial_submit_rename_retirement_and_worker_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let initial = create(&store, dir.path(), 3).await;
    let grouped = edit(
        &store,
        &initial,
        PackageEdit::Create {
            name: "Fotos".into(),
        },
    )
    .await;
    let id = grouped.packages[0].id;
    let draft = edit(
        &store,
        &grouped,
        PackageEdit::Assign {
            package: Some(id),
            rows: vec![1, 3],
        },
    )
    .await;
    let noop = edit(
        &store,
        &draft,
        PackageEdit::Assign {
            package: Some(id),
            rows: vec![1],
        },
    )
    .await;
    assert_eq!(noop.revision, draft.revision);
    assert_eq!(
        store
            .edit_batch_packages(draft.id, grouped.revision, PackageEdit::Remove { id })
            .await
            .err()
            .unwrap()
            .code,
        "revision_conflict"
    );
    std::fs::write(&draft.entries[2].destination, b"occupied").unwrap();
    let plan = crate::batch::plan(&draft, &[], draft.revision, StartMode::Held).unwrap();
    let commit = store.submit_batch(plan).await.unwrap();
    let b = commit.batch;
    let grouped_job = commit
        .jobs
        .iter()
        .find(|j| j.job.id == b.entries[0].job_id.unwrap())
        .unwrap()
        .clone();
    let origin = grouped_job.batch_origin.as_ref().unwrap();
    assert_eq!((origin.batch_id, origin.entry_id), (draft.id, 1));
    assert_eq!(origin.package.as_ref(), Some(&grouped.packages[0]));
    assert_eq!(b.accepted_packages.get(&1), Some(&origin.package));
    assert_eq!(b.accepted_packages.get(&2), Some(&None));
    assert_eq!(b.accepted_packages.get(&3), None);
    assert_eq!(b.assignments, BTreeMap::from([(3, id)]));
    let renamed = edit(
        &store,
        &b,
        PackageEdit::Rename {
            id,
            name: "Viaje".into(),
        },
    )
    .await;
    assert_eq!(
        store
            .edit_batch_packages(
                b.id,
                renamed.revision,
                PackageEdit::Assign {
                    package: None,
                    rows: vec![3, 1]
                }
            )
            .await
            .err()
            .unwrap()
            .code,
        "package_entry_accepted"
    );
    assert_eq!(
        store
            .edit_batch_packages(b.id, renamed.revision, PackageEdit::Remove { id })
            .await
            .err()
            .unwrap()
            .code,
        "package_not_empty"
    );
    let moved = edit(
        &store,
        &renamed,
        PackageEdit::Assign {
            package: None,
            rows: vec![3],
        },
    )
    .await;
    let removed = edit(&store, &moved, PackageEdit::Remove { id }).await;
    let recreated = edit(
        &store,
        &removed,
        PackageEdit::Create {
            name: "Fotos".into(),
        },
    )
    .await;
    assert_ne!(recreated.packages[0].id, id);
    let replay = store
        .submit_batch(BatchSubmissionPlan {
            id: b.id,
            expected_revision: draft.revision,
            start_mode: StartMode::Held,
            entries: Vec::new(),
        })
        .await
        .unwrap();
    assert_eq!(replay.batch.accepted_packages, b.accepted_packages);
    assert_eq!(replay.cursor, commit.cursor);
    let mut fake = grouped_job.clone();
    fake.batch_origin = None;
    assert_eq!(
        store.update(fake).await.err().unwrap().code,
        "invalid_batch_edit"
    );
    store.remove_batch(b.id, recreated.revision).await.unwrap();
    store.close().await.unwrap();
    let store = Store::open(&path).unwrap();
    let (jobs, _) = store.load().await.unwrap();
    assert_eq!(
        jobs.iter()
            .find(|j| j.job.id == grouped_job.job.id)
            .unwrap()
            .batch_origin
            .as_ref(),
        Some(origin)
    );
    let tombstone = store
        .batch_by_create_key(initial.create_key)
        .await
        .unwrap()
        .unwrap();
    assert!(
        tombstone.removed
            && tombstone.packages.is_empty()
            && tombstone.assignments.is_empty()
            && tombstone.accepted_packages.is_empty()
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn failed_final_batch_write_rolls_back_job_origin_keys_and_journal_credit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let initial = create(&store, dir.path(), 2).await;
    let b = edit(
        &store,
        &initial,
        PackageEdit::Create {
            name: "\\".repeat(128),
        },
    )
    .await;
    let b = edit(
        &store,
        &b,
        PackageEdit::Assign {
            package: Some(b.packages[0].id),
            rows: vec![1, 2],
        },
    )
    .await;
    let before = store.storage_usage().await.unwrap();
    let funded = store
        .begin_batch_acceptance(b.id, b.revision, StartMode::Held)
        .await
        .unwrap();
    assert_eq!(funded.funded.len(), 2);
    let reserved = store.storage_budget().await.unwrap();
    let sql = Connection::open(&path).unwrap();
    sql.execute_batch("CREATE TRIGGER fail_package_commit BEFORE UPDATE OF record ON batches WHEN json_extract(NEW.record,'$.accepted_packages') IS NOT NULL BEGIN SELECT RAISE(ABORT,'fixture'); END").unwrap();
    let plan = crate::batch::plan(&b, &[], b.revision, StartMode::Held).unwrap();
    assert_eq!(
        store.submit_batch(plan).await.err().unwrap().code,
        "storage_failure"
    );
    assert_eq!(store.storage_budget().await.unwrap(), reserved);
    assert_eq!(sql.query_row("SELECT(SELECT COUNT(*) FROM jobs)+(SELECT COUNT(*) FROM events)+(SELECT COUNT(*) FROM requests)",[],|r|r.get::<_,i64>(0)).unwrap(),0);
    let unchanged = store.load_batches().await.unwrap().remove(0);
    assert_eq!(unchanged.revision, b.revision);
    assert_eq!(unchanged.assignments, b.assignments);
    assert!(unchanged.accepted_packages.is_empty() && unchanged.last_submission.is_none());
    store.release_acceptance(b.id).await.unwrap();
    let after = store.storage_usage().await.unwrap();
    assert_eq!(
        (
            after.metadata_bytes,
            after.job_json_bytes,
            after.event_bytes
        ),
        (
            before.metadata_bytes,
            before.job_json_bytes,
            before.event_bytes
        )
    );
    sql.execute_batch("DROP TRIGGER fail_package_commit")
        .unwrap();
    drop(sql);
    store.close().await.unwrap();
}

#[test]
fn schema23_with_active_queue_cap_gets_exact_backup_without_inventing_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let mut db = open_database(&path).unwrap();
    let mut queue = read_queue(&db, GENERAL_QUEUE_ID).unwrap().unwrap();
    queue.config.aggregate_bytes_per_second = Some(16384);
    let rev = queue.revision;
    execute(
        &mut db,
        Operation::SaveQueue {
            queue,
            expected_revision: rev,
        },
    )
    .unwrap();
    let batch = crate::batch::create(
        "https://example.test/legacy".into(),
        dir.path().into(),
        "legacy".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    let key = batch.create_key;
    execute(&mut db, Operation::CreateBatch(batch)).unwrap();
    usage::remove_publications_for_legacy_fixture(&db);
    db.execute_batch("DROP TABLE browser_captures").unwrap();
    db.pragma_update(None, "user_version", 23).unwrap();
    let source = capacity_policy::fingerprint22(&db).unwrap();
    drop(db);
    let db = open_database(&path).unwrap();
    let backup = Connection::open_with_flags(
        path.with_extension("v23-backup.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    for (conn, ver) in [(&db, SCHEMA_VERSION), (&backup, 23)] {
        assert_eq!(
            conn.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            ver
        );
        let observed = if ver == SCHEMA_VERSION {
            capacity_policy::fingerprint_before_capture_schema(conn)
        } else {
            capacity_policy::fingerprint22(conn).unwrap()
        };
        assert_eq!(observed, source);
        let b = read_batch_by_key(conn, key).unwrap().unwrap();
        assert!(
            b.packages.is_empty() && b.assignments.is_empty() && b.accepted_packages.is_empty()
        );
    }
}

#[tokio::test]
async fn catalog_limit_and_metadata_quota_reject_without_changing_ids_or_revisions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    // Eight legal private URLs (under both URL and aggregate caps) make
    // the existing real metadata exceed the minimum configurable quota.
    let text = (0..8)
        .map(|i| format!("https://example.test/{i}.bin?q={}", "a".repeat(8140)))
        .collect::<Vec<_>>()
        .join("\n");
    let mut b = store
        .create_batch(
            crate::batch::create(text, dir.path().into(), "quota".into(), Uuid::new_v4()).unwrap(),
        )
        .await
        .unwrap();
    for _ in 0..liquid_protocol::packages::MAX_PACKAGES {
        b = edit(&store, &b, PackageEdit::Create { name: "x".into() }).await;
    }
    assert_eq!(
        store
            .edit_batch_packages(
                b.id,
                b.revision,
                PackageEdit::Create {
                    name: "excess".into()
                }
            )
            .await
            .err()
            .unwrap()
            .code,
        "package_capacity"
    );
    let usage = store.storage_usage().await.unwrap();
    let before = store.storage_budget().await.unwrap();
    let exact = before.commitment(&usage).unwrap().metadata_bytes;
    assert!(exact >= 65536);
    store
        .set_storage_quotas(
            liquid_protocol::storage::StorageQuotas {
                metadata_bytes: exact,
                ..before.quotas
            },
            Some(before.revision),
        )
        .await
        .unwrap();
    let before_usage = store.storage_usage().await.unwrap();
    let id = b.packages[0].id;
    assert_eq!(
        store
            .edit_batch_packages(
                b.id,
                b.revision,
                PackageEdit::Rename {
                    id,
                    name: "\\".repeat(128)
                }
            )
            .await
            .err()
            .unwrap()
            .code,
        "storage_quota_exceeded"
    );
    assert_eq!(store.storage_usage().await.unwrap(), before_usage);
    let reopened = store.load_batches().await.unwrap().remove(0);
    assert_eq!(reopened.revision, b.revision);
    assert_eq!(reopened.packages, b.packages);
    let noop = edit(
        &store,
        &b,
        PackageEdit::Rename {
            id,
            name: "x".into(),
        },
    )
    .await;
    assert_eq!(noop.revision, b.revision);
    store.close().await.unwrap();
}

#[tokio::test]
async fn journal_reserves_escaped_copies_for_every_possible_acceptance() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("state.sqlite")).unwrap();
    let initial = create(&store, dir.path(), 8).await;
    let b = edit(&store, &initial, PackageEdit::Create { name: "a".into() }).await;
    let id = b.packages[0].id;
    let b = edit(
        &store,
        &b,
        PackageEdit::Assign {
            package: Some(id),
            rows: (1..=8).collect(),
        },
    )
    .await;
    let reserve = async |draft: &StoredBatch| {
        assert_eq!(
            store
                .begin_batch_acceptance(draft.id, draft.revision, StartMode::Held)
                .await
                .unwrap()
                .funded
                .len(),
            8
        );
        let reserved = store
            .storage_budget()
            .await
            .unwrap()
            .reserved
            .metadata_bytes;
        store.release_acceptance(draft.id).await.unwrap();
        reserved
    };
    let short = reserve(&b).await;
    let b = edit(
        &store,
        &b,
        PackageEdit::Rename {
            id,
            name: "\\".repeat(128),
        },
    )
    .await;
    let long = reserve(&b).await;
    // Escaping each backslash takes two bytes; the catalog name already
    // existed before Submit and is not evidence of funding the frozen copies.
    assert!(long >= short + 8 * (256 - 1), "short={short}, long={long}");
    assert!(store.load().await.unwrap().0.is_empty());
    store.close().await.unwrap();
}
