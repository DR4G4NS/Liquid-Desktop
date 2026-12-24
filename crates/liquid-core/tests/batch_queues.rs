//! Real HTTP/SQLite acceptance of frozen queue options across partial batches.
mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{
    Command, Job, JobState, Reply, StartMode, TransferMode, TransferPolicy, Uuid,
    batch::{Batch, BatchDirectory, BatchEntryPatch, BatchQueueOptions},
    queues::{GENERAL_QUEUE_ID, OptionOrigin, Priority, Queue, QueueConfig, QueueSelection},
};
use std::{path::Path, time::Duration};
use tokio::time::{sleep, timeout};

fn batch(reply: Reply) -> Batch {
    if let Reply::Batch(batch) = reply {
        batch
    } else {
        panic!("batch: {reply:?}")
    }
}
fn job(reply: Reply) -> Job {
    if let Reply::Job(job) = reply {
        job
    } else {
        panic!("job: {reply:?}")
    }
}
fn queue(reply: Reply) -> Queue {
    if let Reply::Queue(queue) = reply {
        queue
    } else {
        panic!("queue: {reply:?}")
    }
}
fn error(reply: Reply, code: &str) {
    assert!(
        matches!(reply, Reply::Error(ref problem) if problem.code == code),
        "{reply:?}"
    );
}
fn options(queue: &Queue) -> BatchQueueOptions {
    BatchQueueOptions {
        fields: None,
        configuration_stamp: None,
        patch: None,
        selection: queue.selection(),
        priority: Priority::High,
        policy_override: None,
    }
}
fn select(id: u16, value: bool) -> BatchEntryPatch {
    BatchEntryPatch {
        entry_id: id,
        selected: Some(value),
        destination: None,
        url: None,
    }
}
async fn create_queue(service: &Service, directory: &Path, name: &str, streams: u16) -> Queue {
    queue(
        service
            .call(Command::CreateQueue {
                config: QueueConfig {
                    aggregate_bytes_per_second: None,
                    profile: None,
                    overrides: Default::default(),
                    name: name.into(),
                    priority: Priority::Normal,
                    active_jobs: 1,
                    directory: Some(directory.into()),
                    policy: Some(TransferPolicy {
                        mode: TransferMode::Sequential,
                        max_streams: streams,
                        bytes_per_second: None,
                    }),
                },
                idempotency_key: Uuid::new_v4(),
            })
            .await,
    )
}

#[tokio::test]
async fn partial_batch_reconfiguration_keeps_accepted_jobs_and_frozen_pending_options_through_restart()
 {
    timeout(Duration::from_secs(40), async {
        let fixture = support::Fixture::start(2 * 1024 * 1024).await;
        let directory = tempfile::tempdir().unwrap();
        let a = directory.path().join("a");
        let b = directory.path().join("b");
        let c = directory.path().join("c");
        for path in [&a, &b, &c] {
            tokio::fs::create_dir(path).await.unwrap();
        }
        let state = directory.path().join("state.sqlite");
        let store = Store::open(&state).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let first_queue = create_queue(&service, &a, "First", 1).await;
        let second_queue = create_queue(&service, &b, "Second", 2).await;
        let key = Uuid::new_v4();
        let create = Command::CreateBatchToQueue {
            text: format!(
                "{}\n{}",
                fixture.url.replace("/file?", "/first.bin?"),
                fixture.url.replace("/file?", "/second.bin?")
            ),
            directory: BatchDirectory::Inherited,
            name: "Two queues".into(),
            idempotency_key: key,
            options: options(&first_queue),
        };
        let original = batch(service.call(create.clone()).await);
        assert_eq!(
            original.placement.as_ref().unwrap().queue_id,
            first_queue.id
        );
        assert_eq!(original.directory_origin, first_queue.policy_origin());
        assert!(
            original
                .entries
                .iter()
                .all(|row| row.job_id.is_none() && row.placement.queue_id == first_queue.id)
        );
        error(
            service
                .call(Command::RemoveQueue {
                    id: first_queue.id,
                    expected_revision: first_queue.revision,
                })
                .await,
            "queue_in_use",
        );
        let chosen = batch(
            service
                .call(Command::PatchBatch {
                    id: original.id,
                    expected_revision: original.revision,
                    entries: vec![select(2, false)],
                })
                .await,
        );
        let submitted_revision = chosen.revision;
        let held = batch(
            service
                .call(Command::SubmitBatch {
                    id: chosen.id,
                    expected_revision: submitted_revision,
                    start_mode: StartMode::Held,
                })
                .await,
        );
        let first_id = held.entries[0].job_id.unwrap();
        let accepted = job(service.call(Command::Inspect { id: first_id }).await);
        assert_eq!(accepted.state, JobState::Held);
        assert_eq!(accepted.generation, 0);
        assert_eq!(accepted.policy.max_streams, 1);
        assert!(fixture.requests.lock().unwrap().is_empty());
        let mut renamed_config = first_queue.config.clone();
        renamed_config.name = "First renamed".into();
        // Live queue caps change independently of the accepted row and CreateBatch key.
        renamed_config.aggregate_bytes_per_second = Some(1);
        let current_first_queue = queue(
            service
                .call(Command::PatchQueue {
                    id: first_queue.id,
                    expected_revision: first_queue.revision,
                    config: renamed_config,
                })
                .await,
        );

        // An accepted row's unavailable directory is never revalidated or moved.
        let hidden_a = directory.path().join("a-temporarily-moved");
        tokio::fs::rename(&a, &hidden_a).await.unwrap();
        let configured = batch(
            service
                .call(Command::ConfigureBatchQueue {
                    id: held.id,
                    expected_revision: held.revision,
                    options: options(&second_queue),
                    inherit_directory: true,
                })
                .await,
        );
        assert_eq!(configured.entries[0].destination, accepted.destination);
        assert_eq!(
            configured.entries[0]
                .current_job
                .as_ref()
                .unwrap()
                .placement,
            accepted.placement
        );
        assert_eq!(
            configured.entries[0].current_job.as_ref().unwrap().policy,
            accepted.policy
        );
        assert_eq!(
            configured.entries[0].placement.queue_id, second_queue.id,
            "draft configuration is separate from the accepted Job"
        );
        assert_eq!(
            configured.entries[1].destination,
            b.canonicalize().unwrap().join("second.bin")
        );
        assert_eq!(
            configured.entries[1].directory_origin,
            second_queue.policy_origin()
        );
        assert_eq!(configured.entries[1].placement.queue_id, second_queue.id);
        assert!(configured.entries[1].job_id.is_none());
        assert_eq!(
            configured
                .last_submission
                .as_ref()
                .unwrap()
                .expected_revision,
            submitted_revision
        );
        assert_eq!(batch(service.call(create.clone()).await).id, original.id);
        let mut observed_again = create.clone();
        if let Command::CreateBatchToQueue { options, .. } = &mut observed_again {
            options.selection = current_first_queue.selection();
        }
        assert_eq!(batch(service.call(observed_again).await).id, original.id);
        let cached = batch(
            service
                .call(Command::SubmitBatch {
                    id: original.id,
                    expected_revision: submitted_revision,
                    start_mode: StartMode::Held,
                })
                .await,
        );
        assert!(cached.entries[1].job_id.is_none());
        assert_eq!(cached.entries[0].job_id, Some(first_id));
        tokio::fs::rename(&hidden_a, &a).await.unwrap();

        // Row overrides survive keeping destinations, while policy takes a new snapshot.
        let manual = c.join("manual.bin");
        let edited = batch(
            service
                .call(Command::PatchBatch {
                    id: configured.id,
                    expected_revision: configured.revision,
                    entries: vec![BatchEntryPatch {
                        entry_id: 2,
                        selected: None,
                        destination: Some(manual.clone()),
                        url: None,
                    }],
                })
                .await,
        );
        assert_eq!(edited.entries[1].directory_origin, OptionOrigin::Explicit);
        let mut next_config = second_queue.config.clone();
        next_config.policy.as_mut().unwrap().max_streams = 3;
        next_config.directory = Some(c.clone());
        let updated_queue = queue(
            service
                .call(Command::PatchQueue {
                    id: second_queue.id,
                    expected_revision: second_queue.revision,
                    config: next_config,
                })
                .await,
        );
        error(
            service
                .call(Command::ConfigureBatchQueue {
                    id: edited.id,
                    expected_revision: edited.revision,
                    options: options(&second_queue),
                    inherit_directory: false,
                })
                .await,
            "revision_conflict",
        );
        let refreshed = batch(
            service
                .call(Command::ConfigureBatchQueue {
                    id: edited.id,
                    expected_revision: edited.revision,
                    options: options(&updated_queue),
                    inherit_directory: false,
                })
                .await,
        );
        assert!(!manual.exists());
        assert_eq!(
            refreshed.entries[1].destination,
            c.canonicalize().unwrap().join("manual.bin")
        );
        assert_eq!(
            refreshed.entries[1].directory_origin,
            OptionOrigin::Explicit
        );
        assert_eq!(
            refreshed.entries[0].current_job.as_ref().unwrap().placement,
            accepted.placement
        );
        assert_eq!(refreshed.placement.as_ref().unwrap().policy.max_streams, 3);
        let mut changed_again = updated_queue.config.clone();
        changed_again.policy.as_mut().unwrap().max_streams = 4;
        changed_again.aggregate_bytes_per_second = Some(1);
        let final_queue = queue(
            service
                .call(Command::PatchQueue {
                    id: updated_queue.id,
                    expected_revision: updated_queue.revision,
                    config: changed_again,
                })
                .await,
        );
        let chosen = batch(
            service
                .call(Command::PatchBatch {
                    id: refreshed.id,
                    expected_revision: refreshed.revision,
                    entries: vec![select(1, false), select(2, true)],
                })
                .await,
        );
        let two_held = batch(
            service
                .call(Command::SubmitBatch {
                    id: chosen.id,
                    expected_revision: chosen.revision,
                    start_mode: StartMode::Held,
                })
                .await,
        );
        let second_id = two_held.entries[1].job_id.unwrap();
        let second_job = job(service.call(Command::Inspect { id: second_id }).await);
        assert_eq!(second_job.policy.bytes_per_second, None); // Shared cap never becomes a job setting.
        assert_eq!(second_job.policy.max_streams, 3); // Queue now requests4, draft still applies3.
        assert_eq!(
            second_job.placement.policy_origin,
            updated_queue.policy_origin()
        );
        assert_eq!(
            second_job.placement.directory_origin,
            OptionOrigin::Explicit
        );
        assert_eq!(second_job.placement.queue_id, second_queue.id);
        assert_eq!(
            job(service.call(Command::Inspect { id: first_id }).await).placement,
            accepted.placement
        );
        assert!(fixture.requests.lock().unwrap().is_empty());

        // Historical defaults no longer hold a queue once all rows are accepted.
        for id in [first_id, second_id] {
            let moved = job(service
                .call(Command::SetJobQueue {
                    id,
                    expected_revision: None,
                    selection: QueueSelection {
                        queue_id: GENERAL_QUEUE_ID,
                        expected_revision: 1,
                    },
                    priority: Priority::Normal,
                    inherit_policy: false,
                })
                .await);
            assert_eq!(moved.state, JobState::Held);
            assert_eq!(moved.generation, 0);
        }
        for q in [&current_first_queue, &final_queue] {
            assert!(matches!(
                service
                    .call(Command::RemoveQueue {
                        id: q.id,
                        expected_revision: q.revision
                    })
                    .await,
                Reply::QueueRemoved { .. }
            ));
        }
        assert_eq!(batch(service.call(create.clone()).await).id, original.id); // Replay before removed-queue lookup.
        let mut new_intent = create;
        if let Command::CreateBatchToQueue {
            idempotency_key, ..
        } = &mut new_intent
        {
            *idempotency_key = Uuid::new_v4();
        }
        error(service.call(new_intent).await, "queue_not_found");
        service.call(Command::Shutdown).await;
        task.await.unwrap().unwrap();
        store.close().await.unwrap();

        let store = Store::open(&state).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        assert!(fixture.requests.lock().unwrap().is_empty());
        let reopened = batch(
            service
                .call(Command::InspectBatch { id: original.id })
                .await,
        );
        assert_eq!(
            reopened.placement.as_ref().unwrap().queue_id,
            second_queue.id
        ); // Historical snapshot remains inspectable.
        assert!(reopened.entries.iter().all(|entry| {
            entry
                .current_job
                .as_ref()
                .is_some_and(|job| job.placement.queue_id == GENERAL_QUEUE_ID)
        }));
        let selected = batch(
            service
                .call(Command::PatchBatch {
                    id: reopened.id,
                    expected_revision: reopened.revision,
                    entries: vec![select(1, true), select(2, true)],
                })
                .await,
        );
        let start_revision = selected.revision;
        let started = batch(
            service
                .call(Command::SubmitBatch {
                    id: selected.id,
                    expected_revision: start_revision,
                    start_mode: StartMode::Immediate,
                })
                .await,
        );
        assert_eq!(started.entries[0].job_id, Some(first_id));
        assert_eq!(started.entries[1].job_id, Some(second_id));
        loop {
            let first = job(service.call(Command::Inspect { id: first_id }).await);
            let second = job(service.call(Command::Inspect { id: second_id }).await);
            assert!(first.state != JobState::Failed && second.state != JobState::Failed);
            if first.state == JobState::Completed && second.state == JobState::Completed {
                for finished in [&first, &second] {
                    assert_eq!(finished.generation, 1);
                    assert_eq!(
                        tokio::fs::read(&finished.destination).await.unwrap(),
                        support::payload(0, 2 * 1024 * 1024)
                    );
                }
                assert_eq!(first.destination, accepted.destination);
                assert_eq!(second.destination, second_job.destination);
                assert_eq!(first.policy.max_streams, 1);
                assert_eq!(second.policy.max_streams, 3);
                break;
            }
            sleep(Duration::from_millis(15)).await;
        }
        batch(
            service
                .call(Command::SubmitBatch {
                    id: selected.id,
                    expected_revision: start_revision,
                    start_mode: StartMode::Immediate,
                })
                .await,
        );
        assert_eq!(fixture.requests.lock().unwrap().len(), 2);
        service.call(Command::Shutdown).await;
        task.await.unwrap().unwrap();
        store.close().await.unwrap();
    })
    .await
    .unwrap();
}
