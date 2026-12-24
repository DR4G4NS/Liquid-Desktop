//! Real Store and actor commands with a deliberately empty actor residency
//! vector. This is a metadata/cache boundary fixture, not production eviction
//! or proof of 10000 rows. No transfer owner is started.
use super::*;

#[tokio::test]
async fn stored_inspection_and_batch_projection_survive_absent_residency_and_missing_directory() {
    let directory = tempfile::tempdir().unwrap();
    let output = directory.path().join("output");
    std::fs::create_dir(&output).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!(
        "http://{}/private.bin?secret=metadata-fixture",
        listener.local_addr().unwrap()
    );
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let mut actor = super::inactive_metrics_tests::actor(&store).await;
    let batch = match actor
        .command(Command::CreateBatch {
            text: url,
            directory: output.clone(),
            name: "Stored references".into(),
            idempotency_key: Uuid::new_v4(),
        })
        .await
        .unwrap()
    {
        Reply::Batch(batch) => batch,
        other => panic!("{other:?}"),
    };
    let batch = match actor
        .command(Command::SubmitBatch {
            id: batch.id,
            expected_revision: batch.revision,
            start_mode: StartMode::Held,
        })
        .await
        .unwrap()
    {
        Reply::Batch(batch) => batch,
        other => panic!("{other:?}"),
    };
    let id = batch.entries[0].job_id.unwrap();
    let capture = batch.entries[0].destination.clone();
    let journal = serde_json::to_vec(&batch.last_submission).unwrap();
    let mut record = store
        .retained_job(id)
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .unwrap();
    record.job.destination = output.join("changed, 日本語.bin");
    record.job.policy = TransferPolicy {
        mode: liquid_protocol::TransferMode::Sequential,
        max_streams: 1,
        bytes_per_second: Some(8192),
    };
    record.job.revision += 1;
    let (saved, _) = store.update(record).await.unwrap();
    actor.records.clear();
    std::fs::rename(&output, directory.path().join("moved")).unwrap();
    let Reply::Snapshot(snapshot) = actor.command(Command::List).await.unwrap() else {
        panic!("snapshot")
    };
    assert!(snapshot.jobs.is_empty());
    assert_eq!(
        snapshot.queues[0].held, 1,
        "queue counters use the durable catalog, not the intentionally empty residency fixture"
    );
    let Reply::Job(inspected) = actor.command(Command::Inspect { id }).await.unwrap() else {
        panic!("job")
    };
    assert_eq!(inspected.id, id);
    assert_eq!(inspected.revision, saved.job.revision);
    assert_eq!(inspected.destination, saved.job.destination);
    assert_eq!(inspected.policy, saved.job.policy);
    let Reply::Batch(view) = actor
        .command(Command::InspectBatch { id: batch.id })
        .await
        .unwrap()
    else {
        panic!("batch")
    };
    assert!(view.projections_valid());
    let current = view.entries[0].current_job.as_ref().unwrap();
    assert_eq!(current.id, id);
    assert_eq!(current.revision, saved.job.revision);
    assert_eq!(current.destination, saved.job.destination);
    assert_eq!(current.policy, saved.job.policy);
    assert_eq!(view.entries[0].destination, capture);
    assert_eq!(serde_json::to_vec(&view.last_submission).unwrap(), journal);
    assert!(
        actor.records.is_empty(),
        "reads do not hydrate or schedule records"
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(20), listener.accept())
            .await
            .is_err(),
        "inspection must not issue a GET"
    );
    assert_eq!(
        actor
            .command(Command::Inspect { id: Uuid::new_v4() })
            .await
            .unwrap_err()
            .code,
        "not_found"
    );
    store.close().await.unwrap();
}

#[tokio::test]
async fn retired_store_identity_overrides_stale_actor_cache_and_artifact_lookup() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let mut actor = super::inactive_metrics_tests::actor(&store).await;
    let Reply::Job(held) = actor
        .command(Command::Add {
            start_mode: StartMode::Held,
            url: "http://127.0.0.1:9/no-get".into(),
            destination: directory.path().join("untouched.bin"),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: None,
            policy: Default::default(),
        })
        .await
        .unwrap()
    else {
        panic!("add")
    };
    let Reply::Job(cancelled) = actor
        .command(Command::Cancel {
            id: held.id,
            expected_revision: Some(held.revision),
        })
        .await
        .unwrap()
    else {
        panic!("cancel")
    };
    // Production leaves stopped records cold. Deliberately create a stale cache
    // for this boundary test before retiring the authoritative durable record.
    actor.records.push(
        store
            .retained_job(cancelled.id)
            .await
            .unwrap()
            .unwrap()
            .into_job()
            .unwrap(),
    );
    let receipt = store
        .retire_job(cancelled.id, cancelled.revision)
        .await
        .unwrap()
        .receipt;
    assert!(
        actor
            .records
            .iter()
            .any(|record| record.job.id == cancelled.id),
        "explicit stale-cache fixture"
    );
    let Reply::RetiredRecord(seen) = actor
        .command(Command::Inspect { id: cancelled.id })
        .await
        .unwrap()
    else {
        panic!("receipt")
    };
    assert_eq!(seen, receipt);
    assert_eq!(
        actor
            .command(Command::ArtifactTarget {
                id: cancelled.id,
                expected_revision: cancelled.revision
            })
            .await
            .unwrap_err()
            .code,
        "record_retired"
    );
    assert!(!cancelled.destination.exists());
    store.close().await.unwrap();
}

#[tokio::test]
async fn cancelling_stable_recovery_states_retires_metadata_without_touching_owned_partial_bytes() {
    // Synthetic stopped-recovery metadata plus real owned files. This tests
    // the explicit abandonment transition, not physical power-loss durability.
    for state in [JobState::Failed, JobState::Interrupted] {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
        let (mut record, _) = prepare_add(
            StartMode::Held,
            "http://127.0.0.1:9/no-get".into(),
            directory.path().join("final.bin"),
            None,
            Default::default(),
        )
        .unwrap();
        record.job.state = state;
        record.job.generation = 1;
        record.job.revision = 3;
        let partial = record.temporary.clone();
        let contents = b"owned incomplete bytes; no durable-coverage claim";
        std::fs::write(&partial, contents).unwrap();
        let (saved, _) = store
            .insert(record, Uuid::new_v4(), "cancel-recovery-fixture".into())
            .await
            .unwrap();
        let mut actor = super::inactive_metrics_tests::actor(&store).await;
        let Reply::Job(cancelled) = actor
            .command(Command::Cancel {
                id: saved.job.id,
                expected_revision: Some(3),
            })
            .await
            .unwrap()
        else {
            panic!("cancel")
        };
        assert_eq!(cancelled.state, JobState::Cancelled);
        assert_eq!(cancelled.revision, 4);
        assert_eq!(cancelled.generation, 1);
        assert_eq!(std::fs::read(&partial).unwrap(), contents);
        assert!(!cancelled.destination.exists());
        let Reply::Job(repeated) = actor
            .command(Command::Cancel {
                id: cancelled.id,
                expected_revision: Some(4),
            })
            .await
            .unwrap()
        else {
            panic!("repeat")
        };
        assert_eq!(repeated.revision, 4);
        let Reply::RetiredRecord(receipt) = actor
            .command(Command::RetireRecord {
                id: cancelled.id,
                expected_revision: 4,
            })
            .await
            .unwrap()
        else {
            panic!("retire")
        };
        assert_eq!(receipt.previous_revision, 4);
        assert_eq!(std::fs::read(&partial).unwrap(), contents);
        assert_eq!(store.catalog_counts().await.unwrap().records, 0);
        store.close().await.unwrap();
    }
}
