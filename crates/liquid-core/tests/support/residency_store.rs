//! Real SQLite metadata fixtures. They do not start owners or claim physical
//! recovery, production eviction,10000-row capacity or performance.
use super::tests::sample;
use super::*;
use liquid_protocol::catalog::{JobFilter, JobQuery, PageDirection};

async fn seed(store: &Store, count: usize, state: JobState) -> Vec<StoredJob> {
    let mut records = Vec::with_capacity(count);
    for n in 0..count {
        let mut record = sample();
        record.job.state = state.clone();
        record.job.name = format!("item-{n:03}.bin");
        record.job.placement.order = u64::try_from(n).unwrap();
        record.url = format!("http://localhost/file-{n}?token=private");
        record.job.destination = PathBuf::from(format!("output-{n}.bin"));
        records.push(
            store
                .insert(record, Uuid::new_v4(), format!("seed-{n}"))
                .await
                .unwrap()
                .0,
        );
    }
    records
}
fn next_query(query: &JobQuery, cursor: Option<liquid_protocol::catalog::JobCursor>) -> JobQuery {
    JobQuery {
        cursor,
        ..query.clone()
    }
}

#[tokio::test]
async fn startup_keeps_scalar_counts_and_retired_watermark_without_hydrating_receipts() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let mut record = seed(&store, 1, JobState::Held).await.remove(0);
    record.job.placement.order = 37;
    record.job.state = JobState::Completed;
    record.job.revision = 2;
    store.update(record.clone()).await.unwrap();
    let retired = store.retire_job(record.job.id, 2).await.unwrap();
    let startup = store.startup_catalog().await.unwrap();
    assert_eq!(startup.cursor, retired.cursor);
    assert_eq!(startup.max_enqueue_order, 37);
    assert_eq!(
        (
            startup.counts.records,
            startup.counts.identities,
            startup.counts.requests
        ),
        (0, 1, 1)
    );
    assert_eq!(startup.recovery_pending, 0);
    assert!(store.recovery_page(None).await.unwrap().entries.is_empty());
    assert_eq!(
        store
            .job_page(Uuid::new_v4(), JobQuery::default())
            .await
            .unwrap()
            .total,
        0
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn recovery_pages_cover_every_required_state_and_dirty_telemetry_without_skips() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let mut expected = std::collections::HashSet::new();
    for (n, mut record) in seed(&store, 83, JobState::Held)
        .await
        .into_iter()
        .enumerate()
    {
        record.job.state = match n % 6 {
            0 => JobState::Transferring,
            1 => JobState::Pausing,
            2 => JobState::Cancelling,
            3 => JobState::Finalizing,
            _ => JobState::Paused,
        };
        if n % 6 == 4 {
            record.job.metrics.useful_bytes_per_second = 128;
        }
        if n % 6 != 5 {
            expected.insert(record.job.id);
        }
        store.update(record).await.unwrap();
    }
    assert_eq!(
        store.startup_catalog().await.unwrap().recovery_pending,
        expected.len() as u64
    );
    let mut after = None;
    let mut seen = std::collections::HashSet::new();
    let mut previous = 0;
    loop {
        let page = store.recovery_page(after).await.unwrap();
        assert!(page.entries.len() <= 32);
        for mut entry in page.entries {
            assert!(entry.ordinal > previous);
            previous = entry.ordinal;
            assert!(seen.insert(entry.record.job.id));
            // Clearing this page changes the predicate before the next read.
            entry.record.job.state = JobState::Paused;
            entry.record.job.metrics = Default::default();
            store.update(entry.record).await.unwrap();
        }
        after = page.next;
        if after.is_none() {
            break;
        }
    }
    assert_eq!(seen, expected);
    assert_eq!(store.startup_catalog().await.unwrap().recovery_pending, 0);
    store.close().await.unwrap();
}

#[tokio::test]
async fn job_pages_walk_older_and_newer_with_only_edge_cursors_and_all_states() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let mut records = seed(&store, 75, JobState::Held).await;
    for (n, record) in records.iter_mut().enumerate() {
        record.job.state = match n % 4 {
            0 => JobState::Held,
            1 => JobState::Queued,
            2 => JobState::Failed,
            _ => JobState::Completed,
        };
        store.update(record.clone()).await.unwrap();
    }
    let query = JobQuery::default();
    let request = Uuid::new_v4();
    let first = store.job_page(request, query.clone()).await.unwrap();
    assert!(first.matches(request, &query));
    assert_eq!(
        first.event_cursor,
        store.startup_catalog().await.unwrap().cursor
    );
    assert_eq!(first.total, 75);
    assert_eq!(first.entries.len(), 32);
    assert!(first.newer.is_none());
    let second_query = next_query(&query, first.older.clone());
    let second = store.job_page(Uuid::new_v4(), second_query).await.unwrap();
    let third_query = next_query(&query, second.older.clone());
    let third = store.job_page(Uuid::new_v4(), third_query).await.unwrap();
    assert_eq!(third.entries.len(), 11);
    assert!(third.older.is_none());
    let back_query = next_query(&query, third.newer.clone());
    assert_eq!(
        back_query.cursor.as_ref().unwrap().direction,
        PageDirection::Newer
    );
    let back = store.job_page(Uuid::new_v4(), back_query).await.unwrap();
    assert_eq!(
        back.entries
            .iter()
            .map(|entry| entry.job.id)
            .collect::<Vec<_>>(),
        second
            .entries
            .iter()
            .map(|entry| entry.job.id)
            .collect::<Vec<_>>()
    );
    let ids: std::collections::HashSet<_> = first
        .entries
        .iter()
        .chain(&second.entries)
        .chain(&third.entries)
        .map(|entry| entry.job.id)
        .collect();
    assert_eq!(ids.len(), 75);
    assert!(
        first
            .entries
            .iter()
            .chain(&second.entries)
            .chain(&third.entries)
            .any(|entry| entry.job.state == JobState::Held)
    );
    assert!(
        first
            .entries
            .iter()
            .chain(&second.entries)
            .chain(&third.entries)
            .any(|entry| entry.job.state == JobState::Completed)
    );
    // A single-entry query crosses the old client's129-breadcrumb boundary;
    // these are metadata-only rows, not150 production acceptances or transfers.
    seed(&store, 75, JobState::Held).await;
    let tiny = JobQuery {
        limit: 1,
        ..Default::default()
    };
    let mut cursor = None;
    let mut count = 0;
    loop {
        let page = store
            .job_page(Uuid::new_v4(), next_query(&tiny, cursor))
            .await
            .unwrap();
        count += page.entries.len();
        cursor = page.older;
        if cursor.is_none() {
            break;
        }
    }
    assert_eq!(count, 150);
    store.close().await.unwrap();
}

#[tokio::test]
async fn filtered_literal_name_uuid_and_queue_pages_use_selective_epochs() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let mut records = seed(&store, 3, JobState::Held).await;
    records[0].job.name = "ΔΝΤ 日本語_100%!.bin".into();
    store.update(records[0].clone()).await.unwrap();
    let search = JobQuery {
        search: "δντ 日本語_100%!".into(),
        ..Default::default()
    };
    assert_eq!(
        store
            .job_page(Uuid::new_v4(), search)
            .await
            .unwrap()
            .entries[0]
            .job
            .id,
        records[0].job.id
    );
    let id_query = JobQuery {
        search: records[0].job.id.to_string()[..16].to_owned(),
        ..Default::default()
    };
    assert_eq!(
        store
            .job_page(Uuid::new_v4(), id_query)
            .await
            .unwrap()
            .total,
        1
    );
    assert_eq!(
        store
            .job_page(
                Uuid::new_v4(),
                JobQuery {
                    search: "token=private".into(),
                    ..Default::default()
                }
            )
            .await
            .unwrap()
            .total,
        0
    );
    let all = JobQuery {
        limit: 1,
        ..Default::default()
    };
    let all_page = store.job_page(Uuid::new_v4(), all.clone()).await.unwrap();
    let held = JobQuery {
        filter: JobFilter::State(JobState::Held),
        limit: 1,
        ..Default::default()
    };
    let held_page = store.job_page(Uuid::new_v4(), held.clone()).await.unwrap();
    let queue = JobQuery {
        queue_id: Some(GENERAL_QUEUE_ID),
        limit: 1,
        ..Default::default()
    };
    let queue_page = store.job_page(Uuid::new_v4(), queue.clone()).await.unwrap();
    records[0].job.received = 64;
    store.update(records[0].clone()).await.unwrap();
    let after_progress = store
        .job_page(Uuid::new_v4(), next_query(&all, all_page.older.clone()))
        .await
        .unwrap();
    assert_eq!(after_progress.revision, all_page.revision);
    assert!(
        after_progress.event_cursor > all_page.event_cursor,
        "durable event high-water advances without invalidating All pages"
    );
    records[0].job.state = JobState::Paused;
    store.update(records[0].clone()).await.unwrap();
    store
        .job_page(Uuid::new_v4(), next_query(&all, all_page.older.clone()))
        .await
        .unwrap();
    assert_eq!(
        store
            .job_page(Uuid::new_v4(), next_query(&held, held_page.older))
            .await
            .unwrap_err()
            .code,
        "job_cursor_stale"
    );
    records[0].job.placement.priority = Priority::High;
    store.update(records[0].clone()).await.unwrap();
    assert_eq!(
        store
            .job_page(Uuid::new_v4(), next_query(&queue, queue_page.older))
            .await
            .unwrap_err()
            .code,
        "job_cursor_stale"
    );
    let searched = JobQuery {
        search: "item-".into(),
        limit: 1,
        ..Default::default()
    };
    let old = store
        .job_page(Uuid::new_v4(), searched.clone())
        .await
        .unwrap();
    records[1].job.name = "renamed.bin".into();
    store.update(records[1].clone()).await.unwrap();
    assert_eq!(
        store
            .job_page(Uuid::new_v4(), next_query(&searched, old.older))
            .await
            .unwrap_err()
            .code,
        "job_cursor_stale"
    );
    seed(&store, 1, JobState::Held).await;
    assert_eq!(
        store
            .job_page(Uuid::new_v4(), next_query(&all, all_page.older))
            .await
            .unwrap_err()
            .code,
        "job_cursor_stale"
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn excluded_heads_promote_the_next_durable_fifo_candidate() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let mut records = seed(&store, 3, JobState::Queued).await;
    for record in &mut records {
        record.job.placement.order = 0;
        store.update(record.clone()).await.unwrap();
    }
    assert_eq!(
        store.catalog_candidates_excluding(vec![]).await.unwrap()[0].id,
        records[0].job.id
    );
    assert_eq!(
        store
            .catalog_candidates_excluding(vec![records[0].job.id])
            .await
            .unwrap()[0]
            .id,
        records[1].job.id
    );
    assert_eq!(
        store
            .catalog_candidates_excluding(vec![records[0].job.id, records[1].job.id])
            .await
            .unwrap()[0]
            .id,
        records[2].job.id
    );
    assert!(
        store
            .catalog_candidates_excluding(records.iter().map(|record| record.job.id).collect())
            .await
            .unwrap()
            .is_empty()
    );
    store.close().await.unwrap();
    assert_eq!(
        store
            .catalog_candidates_excluding(vec![Uuid::nil(); 65])
            .await
            .unwrap_err()
            .code,
        "invalid_catalog_exclusions"
    );
}

#[tokio::test]
async fn literal_matches_confirm_private_text_exclude_self_and_distinguish_blockers() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let mut records = seed(&store, 3, JobState::Held).await;
    records[0].job.state = JobState::Completed;
    records[1].url = records[0].url.clone();
    records[2].job.destination = records[0].job.destination.clone();
    for record in &records {
        store.update(record.clone()).await.unwrap();
    }
    let entry = 7;
    let probe = LiteralProbe {
        entry_id: entry,
        url: records[0].url.clone(),
        destination: records[0].job.destination.clone(),
        exclude_job_id: None,
    };
    let result = store
        .literal_matches(vec![probe.clone()])
        .await
        .unwrap()
        .remove(0);
    assert_eq!(
        result,
        LiteralMatches {
            entry_id: entry,
            same_url: Some(records[0].job.id),
            same_destination: Some(records[0].job.id),
            destination_blocker: Some(records[2].job.id)
        }
    );
    let mut excluding = probe;
    excluding.exclude_job_id = Some(records[0].job.id);
    let result = store
        .literal_matches(vec![excluding])
        .await
        .unwrap()
        .remove(0);
    assert_eq!(result.same_url, Some(records[1].job.id));
    assert_eq!(result.same_destination, Some(records[2].job.id));
    let different = LiteralProbe {
        entry_id: entry,
        url: records[0].url.replace("?token=private", "?TOKEN=private"),
        destination: "other.bin".into(),
        exclude_job_id: None,
    };
    assert_eq!(
        store.literal_matches(vec![different]).await.unwrap()[0].same_url,
        None
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn a_digest_candidate_without_equal_private_text_is_not_duplicate_evidence() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    seed(&store, 1, JobState::Held).await;
    let wanted = "http://localhost/another-literal?token=private";
    // Deliberately force a lookup digest collision in this metadata fixture.
    // It must not grant literal equality or content identity to the candidate.
    let collision = catalog::digest(b"liquid-catalog-url-v1\0", wanted.as_bytes());
    let connection = Connection::open(&path).unwrap();
    connection
        .execute("UPDATE job_catalog SET url_digest=?1", [collision])
        .unwrap();
    let probe = LiteralProbe {
        entry_id: 7,
        url: wanted.into(),
        destination: "different.bin".into(),
        exclude_job_id: None,
    };
    let result = store.literal_matches(vec![probe]).await.unwrap().remove(0);
    assert_eq!(result.same_url, None);
    assert_eq!(result.same_destination, None);
    assert_eq!(result.destination_blocker, None);
    store.close().await.unwrap();
}

#[tokio::test]
async fn bounded_inputs_fail_before_queueing_even_after_worker_has_closed() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    store.close().await.unwrap();
    assert_eq!(
        store.recovery_page(Some(u64::MAX)).await.unwrap_err().code,
        "invalid_job_query"
    );
    assert_eq!(
        store
            .job_page(
                Uuid::new_v4(),
                JobQuery {
                    limit: 0,
                    ..Default::default()
                }
            )
            .await
            .unwrap_err()
            .code,
        "invalid_job_query"
    );
    let valid = || LiteralProbe {
        entry_id: 7,
        url: "http://localhost/a".into(),
        destination: "fixture.bin".into(),
        exclude_job_id: None,
    };
    let probes = (0..129)
        .map(|index| {
            let mut probe = valid();
            probe.entry_id = index;
            probe
        })
        .collect();
    assert_eq!(
        store.literal_matches(probes).await.unwrap_err().code,
        "invalid_literal_probes"
    );
    let mut probes = vec![valid(); 2];
    probes[1].entry_id = probes[0].entry_id;
    assert_eq!(
        store.literal_matches(probes).await.unwrap_err().code,
        "invalid_literal_probes"
    );
    let mut probe = valid();
    probe.url = "x".repeat(8193);
    assert_eq!(
        store.literal_matches(vec![probe]).await.unwrap_err().code,
        "invalid_literal_probes"
    );
    let mut probe = valid();
    probe.destination = "x".repeat(1025).into();
    assert_eq!(
        store.literal_matches(vec![probe]).await.unwrap_err().code,
        "invalid_literal_probes"
    );
    let probes = (0..9)
        .map(|index| {
            let mut p = valid();
            p.entry_id = index;
            p.url = "x".repeat(8192);
            p
        })
        .collect();
    assert_eq!(
        store.literal_matches(probes).await.unwrap_err().code,
        "invalid_literal_probes"
    );
}

#[tokio::test]
async fn startup_rejects_missing_index_corrupt_json_tombstone_queue_and_receipt_anchor() {
    for fault in [
        "missing_index",
        "missing_url",
        "queue_tombstone",
        "retired_anchor",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let record = seed(&store, 1, JobState::Completed).await.remove(0);
        if fault == "retired_anchor" {
            store
                .retire_job(record.job.id, record.job.revision)
                .await
                .unwrap();
        }
        let connection = Connection::open(&path).unwrap();
        match fault {
            "missing_index" => {
                connection.execute("DELETE FROM job_catalog", []).unwrap();
            }
            "missing_url" => {
                connection
                    .execute("UPDATE jobs SET record=json_remove(record,'$.url')", [])
                    .unwrap();
                connection.execute("UPDATE job_catalog SET json_bytes=(SELECT length(CAST(record AS BLOB))FROM jobs WHERE id=job_id)",[]).unwrap();
                connection.execute("UPDATE catalog_state SET metadata_bytes=(SELECT SUM(json_bytes)FROM job_catalog)",[]).unwrap();
            }
            "queue_tombstone" => {
                connection
                    .execute(
                        "UPDATE queues SET record=NULL,create_key=?1",
                        [Uuid::new_v4().to_string()],
                    )
                    .unwrap();
            }
            "retired_anchor" => {
                connection
                    .execute("UPDATE jobs SET record=' { } '", [])
                    .unwrap();
            }
            _ => unreachable!(),
        }
        assert_eq!(
            store.startup_catalog().await.unwrap_err().code,
            "storage_failure",
            "fault: {fault}"
        );
        store.close().await.unwrap();
    }
}

#[tokio::test]
async fn typed_pages_recovery_and_matches_reject_projection_corruption_and_are_read_only() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let record = seed(&store, 1, JobState::Transferring).await.remove(0);
    store.close().await.unwrap();
    let mut connection = Connection::open(&path).unwrap();
    connection.pragma_update(None, "query_only", true).unwrap();
    let before = connection.total_changes();
    assert_eq!(
        job_pages::startup(&mut connection).unwrap().counts.records,
        1
    );
    assert_eq!(
        job_pages::recovery(&mut connection, None)
            .unwrap()
            .entries
            .len(),
        1
    );
    assert_eq!(
        job_pages::page(&mut connection, Uuid::new_v4(), JobQuery::default())
            .unwrap()
            .entries
            .len(),
        1
    );
    let probe = LiteralProbe {
        entry_id: 7,
        url: record.url.clone(),
        destination: record.job.destination.clone(),
        exclude_job_id: None,
    };
    assert_eq!(
        job_pages::literal_matches(&mut connection, vec![probe.clone()]).unwrap()[0].same_url,
        Some(record.job.id)
    );
    assert_eq!(connection.total_changes(), before);
    connection.pragma_update(None, "query_only", false).unwrap();
    connection
        .execute("UPDATE job_catalog SET search_text='corrupt'", [])
        .unwrap();
    assert_eq!(
        job_pages::page(&mut connection, Uuid::new_v4(), JobQuery::default())
            .unwrap_err()
            .code,
        "storage_failure"
    );
    assert_eq!(
        job_pages::recovery(&mut connection, None).unwrap_err().code,
        "storage_failure"
    );
    assert_eq!(
        job_pages::literal_matches(&mut connection, vec![probe])
            .unwrap_err()
            .code,
        "storage_failure"
    );
    assert_eq!(
        lookup::retained_job(&mut connection, record.job.id)
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(
        lookup::batch_references(&mut connection, vec![record.job.id])
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
}

#[tokio::test]
async fn retained_projection_uses_original_json_bytes_instead_of_reserializing_legacy_layout() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let record = seed(&store, 1, JobState::Held).await.remove(0);
    store.close().await.unwrap();
    let mut connection = Connection::open(&path).unwrap();
    let original: String = connection
        .query_row("SELECT record FROM jobs", [], |row| row.get(0))
        .unwrap();
    let pretty = serde_json::to_string_pretty(
        &serde_json::from_str::<serde_json::Value>(&original).unwrap(),
    )
    .unwrap();
    assert_ne!(original.len(), pretty.len());
    let tx = connection.transaction().unwrap();
    tx.execute("UPDATE jobs SET record=?1", [&pretty]).unwrap();
    tx.execute(
        "UPDATE job_catalog SET json_bytes=?1",
        [i64::try_from(pretty.len()).unwrap()],
    )
    .unwrap();
    tx.execute(
        "UPDATE catalog_state SET metadata_bytes=?1",
        [i64::try_from(pretty.len()).unwrap()],
    )
    .unwrap();
    tx.commit().unwrap();
    drop(connection);
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store.startup_catalog().await.unwrap().counts.metadata_bytes,
        pretty.len() as u64
    );
    assert_eq!(
        store
            .retained_job(record.job.id)
            .await
            .unwrap()
            .unwrap()
            .id(),
        record.job.id
    );
    assert_eq!(
        store.batch_references(vec![record.job.id]).await.unwrap()[0].id(),
        record.job.id
    );
    assert_eq!(
        store
            .job_page(Uuid::new_v4(), JobQuery::default())
            .await
            .unwrap()
            .entries[0]
            .job
            .id,
        record.job.id
    );
    store.close().await.unwrap();
}
