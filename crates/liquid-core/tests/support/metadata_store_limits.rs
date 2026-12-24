//! Bounded synthetic schema17 metadata. No HTTP, owners, payload or power-loss
//! claims. The schema18 change is a fence over the unchanged accounting tables.
use super::tests::sample;
use super::*;
use liquid_protocol::{
    catalog::{JobQuery, PageDirection},
    library::{LibraryFilter, LibraryQuery},
    storage::*,
};

fn padded_json(record: &mut StoredJob, target: usize, pretty: bool) -> String {
    record.job.problem = Some(Problem::new("fixture", "", "synthetic metadata"));
    let encode = |record: &StoredJob| {
        if pretty {
            serde_json::to_string_pretty(record).unwrap()
        } else {
            serde_json::to_string(record).unwrap()
        }
    };
    let initial = encode(record).len();
    record.job.problem.as_mut().unwrap().message = "x".repeat(target.checked_sub(initial).unwrap());
    let raw = encode(record);
    assert_eq!(raw.len(), target);
    raw
}

fn legacy_seventeen(
    path: &Path,
    specs: &[(usize, JobState, bool, bool)],
) -> Vec<(StoredJob, String, Uuid)> {
    // Schema18 adds no table/trigger. Explicitly tag this identically shaped
    // synthetic fixture17 and write raw historical JSON, not new acceptance.
    let mut connection = open_database(path).unwrap();
    usage::remove_budget_for_legacy_fixture(&connection);
    let tx = connection.transaction().unwrap();
    let mut result = Vec::new();
    for (index, (bytes, state, dirty, pretty)) in specs.iter().enumerate() {
        let mut record = sample();
        record.job.name = format!("legacy-{index}.bin");
        record.job.state = state.clone();
        if *dirty {
            record.job.metrics.reason = "fixture".into();
        }
        let raw = padded_json(&mut record, *bytes, *pretty);
        let key = Uuid::new_v4();
        tx.execute(
            "INSERT INTO jobs(id,record)VALUES(?1,?2)",
            params![record.job.id.to_string(), &raw],
        )
        .unwrap();
        catalog::sync_record(&tx, &record, raw.len()).unwrap();
        library::sync_index(&tx, &record.job).unwrap();
        tx.execute(
            "INSERT INTO requests(key,fingerprint,job_id)VALUES(?1,'legacy fixture',?2)",
            params![key.to_string(), record.job.id.to_string()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO events(job)VALUES(?1)",
            [serde_json::to_string(&record.job).unwrap()],
        )
        .unwrap();
        result.push((record, raw, key));
    }
    tx.pragma_update(None, "user_version", 17).unwrap();
    tx.commit().unwrap();
    connection.close().unwrap();
    result
}

#[tokio::test]
async fn exact_new_bound_cannot_ratchet_on_update_and_rejection_changes_no_durable_effect() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut record = sample();
    record.job.state = JobState::Held;
    let raw = padded_json(&mut record, MAX_JOB_JSON_BYTES, false);
    let key = Uuid::new_v4();
    store
        .insert(record.clone(), key, "accepted".into())
        .await
        .unwrap();
    let usage = store.storage_usage().await.unwrap();
    let startup = store.startup_catalog().await.unwrap();
    let mut rejected = record.clone();
    rejected.job.problem.as_mut().unwrap().message.push('x');
    assert_eq!(
        store.update(rejected.clone()).await.err().unwrap().code,
        "metadata_limit"
    );
    assert_eq!(
        store
            .insert(rejected.clone(), Uuid::new_v4(), "new".into())
            .await
            .err()
            .unwrap()
            .code,
        "metadata_limit"
    );
    // Known acceptance wins before the new-object limit, without accepting a
    // different fingerprint or allocating a second request/order/event.
    assert_eq!(
        store
            .insert(rejected.clone(), key, "accepted".into())
            .await
            .unwrap()
            .0
            .job
            .id,
        record.job.id
    );
    assert_eq!(
        store
            .insert(rejected, key, "changed".into())
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    assert_eq!(store.storage_usage().await.unwrap(), usage);
    assert_eq!(
        store.startup_catalog().await.unwrap().cursor,
        startup.cursor
    );
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        library::raw_job_json(&connection, record.job.id)
            .unwrap()
            .unwrap(),
        raw
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn migration_preserves_large_pretty_bytes_and_allows_safe_legacy_transition_then_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let initial_len = 8 * 1024 * 1024 - MAX_METADATA_TRANSITION_BYTES;
    let (mut record, raw, key) =
        legacy_seventeen(&path, &[(initial_len, JobState::Interrupted, false, true)]).remove(0);
    let mut before = Connection::open(&path).unwrap();
    let usage_before = usage::read(&mut before).unwrap();
    let event_before = cursor(&before).unwrap();
    before.close().unwrap();
    let store = Store::open(&path).unwrap();
    let observed = store.storage_usage().await.unwrap();
    assert_eq!(observed.job_json_bytes, usage_before.job_json_bytes);
    assert_eq!(observed.ledger_bytes, usage_before.ledger_bytes);
    assert_eq!(observed.event_bytes, usage_before.event_bytes);
    assert!(observed.metadata_bytes > usage_before.metadata_bytes);
    assert_eq!(store.startup_catalog().await.unwrap().cursor, event_before);
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        library::raw_job_json(&connection, record.job.id)
            .unwrap()
            .unwrap(),
        raw
    );
    let replay = store
        .job_by_key(key, "legacy fixture".into())
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(replay, RetainedJob::Job(saved) if saved.job.id == record.job.id));
    let observed = store.storage_usage().await.unwrap();
    assert_eq!(observed.job_json_bytes, usage_before.job_json_bytes);
    assert_eq!(observed.ledger_bytes, usage_before.ledger_bytes);
    assert_eq!(observed.event_bytes, usage_before.event_bytes);
    assert!(observed.metadata_bytes > usage_before.metadata_bytes);
    record.job.state = JobState::Cancelled;
    record.job.revision += 1;
    // Formatting shrinks on a deliberate mutation. Add enough bounded private
    // diagnostic text to cross the migration threshold while staying≤8MiB.
    let current = serde_json::to_string(&record).unwrap().len();
    let target = initial_len + 1024;
    record
        .job
        .problem
        .as_mut()
        .unwrap()
        .action
        .push_str(&"y".repeat(target - current));
    store.update_quiescent(record.clone()).await.unwrap();
    let usage_after = store.storage_usage().await.unwrap();
    assert_eq!(usage_after.job_json_bytes, target as u64);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.storage_usage().await.unwrap(), usage_after);
    assert_eq!(
        reopened
            .retained_job(record.job.id)
            .await
            .unwrap()
            .unwrap()
            .as_job()
            .unwrap()
            .job
            .state,
        JobState::Cancelled
    );
    reopened.close().await.unwrap();
    let backup = Connection::open_with_flags(
        path.with_extension("v17-backup.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    assert_eq!(
        library::raw_job_json(&backup, record.job.id)
            .unwrap()
            .unwrap(),
        raw
    );
    assert_eq!(
        backup
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        17
    );
}

#[test]
fn over_eligible_legacy_record_rejects_before_backup_version_or_original_byte_change() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    legacy_seventeen(
        &path,
        &[(
            8 * 1024 * 1024 - MAX_METADATA_TRANSITION_BYTES + 1,
            JobState::Held,
            false,
            false,
        )],
    );
    let original = std::fs::read(&path).unwrap();
    let error = match open_database(&path) {
        Ok(_) => panic!("oversized legacy imported"),
        Err(error) => error,
    };
    assert_eq!(error.code, "metadata_limit");
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert!(!path.with_extension("v17-backup.sqlite").exists());
    let connection =
        Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert_eq!(
        connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
            .unwrap(),
        17
    );
}

#[tokio::test]
async fn byte_cut_pages_keep_all_edges_and_nonpaged_reads_fail_without_a_prefix() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let rows = legacy_seventeen(
        &path,
        &vec![(3 * 1024 * 1024, JobState::Failed, true, false); 3],
    );
    let ids = rows
        .iter()
        .map(|(record, _, _)| record.job.id)
        .collect::<Vec<_>>();
    let store = Store::open(&path).unwrap();
    let usage = store.storage_usage().await.unwrap();
    let initial_query = JobQuery::default();
    let request = Uuid::new_v4();
    let first = store
        .job_page(request, initial_query.clone())
        .await
        .unwrap();
    assert!(first.matches(request, &initial_query));
    assert_eq!(first.total, 3);
    assert_eq!(first.entries.len(), 2);
    assert!(
        first
            .entries
            .iter()
            .all(|entry| entry.job.problem.as_ref().unwrap().abbreviated)
    );
    let older_query = JobQuery {
        cursor: first.older.clone(),
        ..initial_query.clone()
    };
    let request = Uuid::new_v4();
    let last = store.job_page(request, older_query.clone()).await.unwrap();
    assert!(last.matches(request, &older_query));
    assert_eq!(last.entries.len(), 1);
    assert!(last.older.is_none());
    assert_eq!(last.entries[0].job.id, ids[0]);
    let newer_query = JobQuery {
        cursor: last.newer.clone(),
        ..initial_query.clone()
    };
    assert_eq!(
        newer_query.cursor.as_ref().unwrap().direction,
        PageDirection::Newer
    );
    let request = Uuid::new_v4();
    let back = store.job_page(request, newer_query.clone()).await.unwrap();
    assert!(back.matches(request, &newer_query));
    assert_eq!(
        back.entries
            .iter()
            .map(|entry| entry.job.id)
            .collect::<Vec<_>>(),
        first
            .entries
            .iter()
            .map(|entry| entry.job.id)
            .collect::<Vec<_>>()
    );
    let recovery = store.recovery_page(None).await.unwrap();
    assert_eq!(recovery.entries.len(), 2);
    let rest = store.recovery_page(recovery.next).await.unwrap();
    assert_eq!(rest.entries.len(), 1);
    assert!(rest.next.is_none());
    assert_eq!(rest.entries[0].record.job.id, ids[2]);
    let mut library_query = LibraryQuery {
        filter: LibraryFilter::History,
        ..Default::default()
    };
    let request = Uuid::new_v4();
    let history = store
        .library_page(request, library_query.clone())
        .await
        .unwrap();
    assert!(history.matches(request, &library_query));
    assert_eq!(history.entries.len(), 2);
    library_query.cursor = history.older;
    let request = Uuid::new_v4();
    let history_rest = store
        .library_page(request, library_query.clone())
        .await
        .unwrap();
    assert!(history_rest.matches(request, &library_query));
    assert_eq!(history_rest.entries.len(), 1);
    assert!(history_rest.older.is_none());
    let (event_cursor, reset, events) = store.events(0).await.unwrap();
    assert!(!reset);
    assert_eq!(events.len(), 2);
    let (last_cursor, reset, remaining) = store.events(event_cursor).await.unwrap();
    assert!(!reset);
    assert_eq!(remaining.len(), 1);
    assert_eq!(last_cursor, 3);
    assert_eq!(store.load().await.err().unwrap().code, "metadata_limit");
    assert_eq!(
        store
            .batch_references(ids.clone())
            .await
            .err()
            .unwrap()
            .code,
        "metadata_limit"
    );
    let private = store.retained_job(ids[0]).await.unwrap().unwrap();
    assert!(
        !private
            .as_job()
            .unwrap()
            .job
            .problem
            .as_ref()
            .unwrap()
            .abbreviated
    );
    assert_eq!(store.storage_usage().await.unwrap(), usage);
    store.close().await.unwrap();
}

#[tokio::test]
async fn private_lookup_checks_sql_length_before_parsing_an_external_oversized_row() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let record = sample();
    store
        .insert(record.clone(), Uuid::new_v4(), "fixture".into())
        .await
        .unwrap();
    let connection = Connection::open(&path).unwrap();
    connection
        .execute(
            "UPDATE jobs SET record=CAST(zeroblob(?1)AS TEXT)WHERE id=?2",
            params![
                i64::try_from(MAX_LEGACY_RECORD_BYTES + 1).unwrap(),
                record.job.id.to_string()
            ],
        )
        .unwrap();
    assert_eq!(
        store.retained_job(record.job.id).await.err().unwrap().code,
        "metadata_limit"
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn library_newer_uses_proximal_byte_cut_and_sql_position_instead_of_previous_chunk_shape() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    // Synthetic legacy metadata only: ascending ordinal sizes4,4,3,2,2,1,7MiB.
    // Descending pages pack8MiB then7MiB then8MiB; the reverse middle read
    // also fits the preceding1MiB row and intentionally has a different shape.
    let specs =
        [4, 4, 3, 2, 2, 1, 7].map(|mib| (mib * 1024 * 1024, JobState::Failed, false, false));
    let originals = legacy_seventeen(&path, &specs);
    let store = Store::open(&path).unwrap();
    let usage = store.storage_usage().await.unwrap();
    let mut q = LibraryQuery {
        filter: LibraryFilter::History,
        ..Default::default()
    };
    let read = |query: LibraryQuery| {
        let store = &store;
        async move {
            let request = Uuid::new_v4();
            let page = store.library_page(request, query.clone()).await.unwrap();
            assert!(page.matches(request, &query));
            page
        }
    };
    let first = read(q.clone()).await;
    assert_eq!((first.offset, first.entries.len(), first.total), (0, 2, 7));
    q.cursor = first.older;
    let middle = read(q.clone()).await;
    assert_eq!((middle.offset, middle.entries.len()), (2, 3));
    q.cursor = middle.older;
    let oldest = read(q.clone()).await;
    assert_eq!((oldest.offset, oldest.entries.len()), (5, 2));
    assert!(oldest.older.is_none());
    q.cursor = oldest.newer;
    let back = read(q.clone()).await;
    assert_eq!((back.offset, back.entries.len()), (1, 4));
    assert_eq!(back.entries[0].job.id, originals[5].0.job.id);
    assert_eq!(back.entries.last().unwrap().job.id, originals[2].0.job.id);
    q.cursor = back.newer;
    let newest = read(q.clone()).await;
    assert_eq!((newest.offset, newest.entries.len()), (0, 1));
    assert_eq!(newest.entries[0].job.id, originals[6].0.job.id);
    assert!(newest.newer.is_none());
    assert_eq!(store.storage_usage().await.unwrap(), usage);
    store.close().await.unwrap();
}
