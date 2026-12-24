//! Real SQLite/actor/HTTP coverage of queue inheritance and admission barriers.
mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{
    Command, GlobalLimits, Job, JobState, Reply, StartMode, TransferMode, TransferPolicy, Uuid,
    queues::{
        GENERAL_QUEUE_ID, OptionOrigin, Priority, Queue, QueueAddOptions, QueueConfig,
        QueueDestination, QueueSelection,
    },
};
use std::time::Duration;
use tokio::time::{sleep, timeout};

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
        matches!(reply, Reply::Error(ref p) if p.code == code),
        "{reply:?}"
    );
}

#[tokio::test]
async fn queue_snapshots_replay_and_reduced_caps_preserve_owners_and_exact_files() {
    timeout(Duration::from_secs(40), async {
        let fixture = support::Fixture::start(2 * 1024 * 1024).await;
        let directory = tempfile::tempdir().unwrap();
        let downloads = directory.path().join("downloads");
        tokio::fs::create_dir(&downloads).await.unwrap();
        let state = directory.path().join("state.sqlite");
        let store = Store::open(&state).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let Reply::Snapshot(initial) = service.call(Command::List).await else {
            panic!("snapshot")
        };
        assert_eq!(initial.queues.len(), 1);
        assert_eq!(initial.queues[0].queue.id, GENERAL_QUEUE_ID);
        let config = QueueConfig {
            aggregate_bytes_per_second: None,
            profile: None,
            overrides: Default::default(),
            name: "Vídeos".into(),
            priority: Priority::High,
            active_jobs: 2,
            directory: Some(downloads.clone()),
            policy: Some(TransferPolicy {
                mode: TransferMode::Sequential,
                max_streams: 1,
                bytes_per_second: Some(1024 * 1024),
            }),
        };
        let create_key = Uuid::new_v4();
        let create = Command::CreateQueue {
            config: config.clone(),
            idempotency_key: create_key,
        };
        let first = queue(service.call(create.clone()).await);
        assert_eq!(queue(service.call(create.clone()).await).id, first.id);
        let mut changed = config.clone();
        changed.policy.as_mut().unwrap().max_streams = 2;
        let second = queue(
            service
                .call(Command::PatchQueue {
                    id: first.id,
                    expected_revision: first.revision,
                    config: changed,
                })
                .await,
        );
        let other = queue(
            service
                .call(Command::CreateQueue {
                    config: QueueConfig {
                        name: "Otros".into(),
                        priority: Priority::Low,
                        active_jobs: 1,
                        ..config.clone()
                    },
                    idempotency_key: Uuid::new_v4(),
                })
                .await,
        );
        let mut intentions = Vec::new();
        let mut jobs = Vec::new();
        for index in 0..4 {
            let selected = if index == 3 { &other } else { &second };
            let command = Command::AddToQueue {
                start_mode: StartMode::Held,
                url: format!("{}&queue_case={index}", fixture.url),
                idempotency_key: Uuid::new_v4(),
                expected_sha256: None,
                options: QueueAddOptions {
                    fields: None,
                    configuration_stamp: None,
                    selection: selected.selection(),
                    priority: Priority::Normal,
                    destination: QueueDestination::Inherited {
                        name: format!("queue-{index}.bin"),
                    },
                    policy_override: None,
                },
            };
            let added = job(service.call(command.clone()).await);
            assert_eq!(added.state, JobState::Held);
            assert_eq!(added.generation, 0);
            assert_eq!(added.placement.policy_origin, selected.policy_origin());
            assert_eq!(
                added.destination,
                downloads
                    .canonicalize()
                    .unwrap()
                    .join(format!("queue-{index}.bin"))
            );
            intentions.push(command);
            jobs.push(added);
        }
        assert!(fixture.requests.lock().unwrap().is_empty());
        error(
            service
                .call(Command::RemoveQueue {
                    id: second.id,
                    expected_revision: second.revision,
                })
                .await,
            "queue_in_use",
        );
        let mut newest_config = second.config.clone();
        newest_config.policy.as_mut().unwrap().max_streams = 3;
        let newest = queue(
            service
                .call(Command::PatchQueue {
                    id: second.id,
                    expected_revision: second.revision,
                    config: newest_config,
                })
                .await,
        );
        let renamed = directory.path().join("downloads-moved");
        tokio::fs::rename(&downloads, &renamed).await.unwrap();
        assert_eq!(
            job(service.call(intentions[0].clone()).await).id,
            jobs[0].id
        );
        let mut freshly_observed_retry = intentions[0].clone();
        if let Command::AddToQueue { options, .. } = &mut freshly_observed_retry {
            options.selection = newest.selection();
        }
        assert_eq!(
            job(service.call(freshly_observed_retry).await).id,
            jobs[0].id
        );
        assert_eq!(
            job(service.call(Command::Inspect { id: jobs[0].id }).await)
                .policy
                .max_streams,
            2
        );
        assert_eq!(queue(service.call(create).await).revision, newest.revision);
        tokio::fs::rename(&renamed, &downloads).await.unwrap();
        let mut stale = intentions[0].clone();
        if let Command::AddToQueue {
            idempotency_key, ..
        } = &mut stale
        {
            *idempotency_key = Uuid::new_v4();
        }
        error(service.call(stale).await, "revision_conflict");
        let refreshed = job(service
            .call(Command::SetJobQueue {
                id: jobs[0].id,
                expected_revision: Some(jobs[0].revision),
                selection: newest.selection(),
                priority: Priority::Low,
                inherit_policy: true,
            })
            .await);
        assert_eq!(refreshed.policy.max_streams, 3);
        assert_eq!(refreshed.destination, jobs[0].destination);
        assert_eq!(refreshed.generation, 0);
        service.call(Command::Shutdown).await;
        task.await.unwrap().unwrap();
        store.close().await.unwrap();

        let store = Store::open(&state).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        assert!(fixture.requests.lock().unwrap().is_empty());
        for old in &jobs {
            let current = job(service.call(Command::Inspect { id: old.id }).await);
            assert_eq!(current.state, JobState::Held);
            assert_eq!(current.placement.queue_id, old.placement.queue_id);
        }
        let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
            panic!("snapshot")
        };
        let limits = GlobalLimits {
            active_jobs: 3,
            ..snapshot.limits
        };
        assert!(matches!(
            service
                .call(Command::SetLimits {
                    limits,
                    expected_revision: snapshot.limits_revision
                })
                .await,
            Reply::Limits { .. }
        ));
        for old in &jobs[..2] {
            job(service
                .call(Command::Start {
                    id: old.id,
                    expected_revision: None,
                })
                .await);
        }
        let Reply::Snapshot(before) = service.call(Command::List).await else {
            panic!("snapshot")
        };
        assert_eq!(
            before
                .queues
                .iter()
                .find(|q| q.queue.id == newest.id)
                .unwrap()
                .active,
            2
        );
        let mut reduced_config = newest.config.clone();
        reduced_config.active_jobs = 1;
        let reduced = queue(
            service
                .call(Command::PatchQueue {
                    id: newest.id,
                    expected_revision: newest.revision,
                    config: reduced_config,
                })
                .await,
        );
        for old in &jobs[2..] {
            job(service
                .call(Command::Start {
                    id: old.id,
                    expected_revision: None,
                })
                .await);
        }
        let mut saw_two_queue_owners = false;
        let mut saw_third_queue_owner = false;
        loop {
            let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
                panic!("snapshot")
            };
            let a = snapshot
                .queues
                .iter()
                .find(|q| q.queue.id == reduced.id)
                .unwrap();
            let b = snapshot
                .queues
                .iter()
                .find(|q| q.queue.id == other.id)
                .unwrap();
            assert!(a.active <= 2 && b.active <= 1 && a.active + b.active <= 3);
            saw_two_queue_owners |= a.active > 0 && b.active == 1;
            // Owner counts and the pinned third job come from one control
            // snapshot. Completed predecessors are cold and require Inspect.
            if let Some(third) = snapshot.jobs.iter().find(|j| j.id == jobs[2].id)
                && third.generation > 0
            {
                saw_third_queue_owner = true;
                assert!(a.active <= 1);
                for earlier in &jobs[..2] {
                    assert_eq!(
                        job(service.call(Command::Inspect { id: earlier.id }).await).state,
                        JobState::Completed
                    );
                }
            }
            assert!(snapshot.jobs.iter().all(|j| j.state != JobState::Failed));
            let mut all_completed = true;
            for accepted in &jobs {
                let current = job(service.call(Command::Inspect { id: accepted.id }).await);
                assert_ne!(current.state, JobState::Failed, "{:?}", current.problem);
                all_completed &= current.state == JobState::Completed;
            }
            if all_completed {
                break;
            }
            sleep(Duration::from_millis(15)).await;
        }
        assert!(saw_two_queue_owners); // Owner admission, not a bandwidth/concurrency benchmark.
        assert!(
            saw_third_queue_owner,
            "the reduced queue must admit its remaining job"
        );
        for old in jobs {
            let current = job(service.call(Command::Inspect { id: old.id }).await);
            assert_eq!(current.generation, 1);
            assert_eq!(
                tokio::fs::read(&current.destination).await.unwrap(),
                support::payload(0, 2 * 1024 * 1024)
            );
            let moved = job(service
                .call(Command::SetJobQueue {
                    id: current.id,
                    expected_revision: Some(current.revision),
                    selection: QueueSelection {
                        queue_id: GENERAL_QUEUE_ID,
                        expected_revision: 1,
                    },
                    priority: Priority::Normal,
                    inherit_policy: false,
                })
                .await);
            assert_eq!(moved.state, JobState::Completed);
            assert_eq!(moved.destination, current.destination);
            assert_eq!(moved.policy, current.policy);
            assert_eq!(moved.generation, 1);
            assert_ne!(moved.placement.directory_origin, OptionOrigin::Explicit);
        }
        assert!(matches!(
            service
                .call(Command::RemoveQueue {
                    id: reduced.id,
                    expected_revision: reduced.revision
                })
                .await,
            Reply::QueueRemoved { .. }
        ));
        error(
            service
                .call(Command::CreateQueue {
                    config,
                    idempotency_key: create_key,
                })
                .await,
            "queue_removed",
        );
        for index in 0..4 {
            assert!(downloads.join(format!("queue-{index}.bin")).is_file());
        }
        service.call(Command::Shutdown).await;
        task.await.unwrap().unwrap();
        store.close().await.unwrap();
    })
    .await
    .unwrap();
}
