//! Real actor/SQLite/HTTP evidence for reusable recipes and applied snapshots.
mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{
    Command, Job, JobState, Reply, StartMode, TransferMode, Uuid, batch::*, options::*, queues::*,
};
use std::time::Duration;
use tokio::time::{sleep, timeout};

fn job(reply: Reply) -> Job {
    if let Reply::Job(value) = reply {
        value
    } else {
        panic!("{reply:?}")
    }
}
fn profile(reply: Reply) -> TransferProfile {
    if let Reply::TransferProfile(value) = reply {
        value
    } else {
        panic!("{reply:?}")
    }
}
fn as_queue(reply: Reply) -> Queue {
    if let Reply::Queue(value) = reply {
        value
    } else {
        panic!("{reply:?}")
    }
}
fn batch(reply: Reply) -> Batch {
    if let Reply::Batch(value) = reply {
        value
    } else {
        panic!("{reply:?}")
    }
}
fn preview(reply: Reply) -> OptionsPreview {
    if let Reply::Options(value) = reply {
        value
    } else {
        panic!("{reply:?}")
    }
}
fn error(reply: Reply, code: &str) {
    assert!(
        matches!(reply, Reply::Error(ref p) if p.code == code),
        "{reply:?}"
    );
}
async fn options(service: &Service, queue: &Queue, fields: PolicyOverrides) -> OptionsPreview {
    preview(
        service
            .call(Command::PreviewOptions {
                request_id: Uuid::new_v4(),
                selection: queue.selection(),
                fields,
            })
            .await,
    )
}

#[tokio::test]
async fn profiles_freeze_sources_reject_stale_previews_and_reset_only_selected_fields_through_restart()
 {
    timeout(Duration::from_secs(40), async {
        let fixture = support::Fixture::start(1024 * 1024).await;
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("downloads");
        tokio::fs::create_dir(&directory).await.unwrap();
        let path = root.path().join("state.sqlite");
        let store = Store::open(&path).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let create = Command::CreateTransferProfile {
            config: TransferProfileConfig {
                name: "Limited".into(),
                overrides: TransferOverrides {
                    policy: PolicyOverrides {
                        bytes_per_second: Override::Set(Some(1024 * 1024)),
                        ..Default::default()
                    },
                    directory: Override::Set(Some(directory.clone())),
                },
            },
            idempotency_key: Uuid::new_v4(),
        };
        let first = profile(service.call(create.clone()).await);
        assert_eq!(profile(service.call(create.clone()).await).id, first.id);
        let mut config = Queue::general().config;
        config.name = "Recipes".into();
        config.profile = Some(first.id);
        config.overrides.policy.max_streams = Override::Set(4);
        let queue = as_queue(
            service
                .call(Command::CreateQueue {
                    config,
                    idempotency_key: Uuid::new_v4(),
                })
                .await,
        );
        let fields = PolicyOverrides {
            mode: Override::Set(TransferMode::Sequential),
            ..Default::default()
        };
        let old = options(&service, &queue, fields.clone()).await;
        assert_eq!(old.resolved.policy.bytes_per_second, Some(1024 * 1024));
        assert_eq!(
            old.resolved.origins.bytes_per_second,
            OptionOrigin::Profile {
                id: first.id,
                revision: 1
            }
        );
        assert_eq!(old.resolved.origins.mode, OptionOrigin::Explicit);
        let key = Uuid::new_v4();
        let add = Command::AddToQueue {
            start_mode: StartMode::Held,
            url: fixture.url.clone(),
            idempotency_key: key,
            expected_sha256: None,
            options: QueueAddOptions {
                selection: queue.selection(),
                priority: Priority::Normal,
                destination: QueueDestination::Inherited {
                    name: "recipe.bin".into(),
                },
                policy_override: None,
                fields: Some(fields.clone()),
                configuration_stamp: Some(old.resolved.stamp.clone()),
            },
        };
        let held = job(service.call(add.clone()).await);
        assert_eq!(held.state, JobState::Held);
        assert_eq!(held.generation, 0);
        assert!(fixture.requests.lock().unwrap().is_empty());
        let mut changed = first.config.clone();
        changed.overrides.policy.bytes_per_second = Override::Set(Some(2 * 1024 * 1024));
        let second = profile(
            service
                .call(Command::PatchTransferProfile {
                    id: first.id,
                    expected_revision: 1,
                    config: changed,
                })
                .await,
        );
        assert_eq!(second.revision, 2);
        // Old ACK recovery is not a new configuration application.
        assert_eq!(job(service.call(add.clone()).await).id, held.id);
        let mut stale = add.clone();
        if let Command::AddToQueue {
            idempotency_key, ..
        } = &mut stale
        {
            *idempotency_key = Uuid::new_v4();
        }
        error(service.call(stale).await, "configuration_conflict");
        error(
            service
                .call(Command::RemoveTransferProfile {
                    id: first.id,
                    expected_revision: 2,
                })
                .await,
            "transfer_profile_in_use",
        );
        let patch = JobOptionsPatch {
            policy: PolicyPatch {
                bytes_per_second: Some(Override::Inherit),
                ..Default::default()
            },
            directory: None,
        };
        let reviewed = preview(
            service
                .call(Command::PreviewJobOptions {
                    request_id: Uuid::new_v4(),
                    id: held.id,
                    expected_revision: held.revision,
                    patch: patch.clone(),
                })
                .await,
        );
        assert_eq!(reviewed.resolved.policy.mode, TransferMode::Sequential);
        assert_eq!(reviewed.resolved.origins.mode, OptionOrigin::Explicit);
        assert_eq!(
            reviewed.resolved.policy.bytes_per_second,
            Some(2 * 1024 * 1024)
        );
        let applied = job(service
            .call(Command::ApplyJobOptions {
                id: held.id,
                expected_revision: held.revision,
                patch,
                stamp: reviewed.resolved.stamp,
            })
            .await);
        assert_eq!(applied.destination, held.destination);
        assert_eq!(
            applied
                .placement
                .policy_origins
                .as_ref()
                .unwrap()
                .max_streams,
            held.placement.policy_origins.as_ref().unwrap().max_streams
        );
        let unlimited = JobOptionsPatch {
            policy: PolicyPatch {
                bytes_per_second: Some(Override::Set(None)),
                ..Default::default()
            },
            directory: None,
        };
        let previewed = preview(
            service
                .call(Command::PreviewJobOptions {
                    request_id: Uuid::new_v4(),
                    id: held.id,
                    expected_revision: applied.revision,
                    patch: unlimited.clone(),
                })
                .await,
        );
        let applied = job(service
            .call(Command::ApplyJobOptions {
                id: held.id,
                expected_revision: applied.revision,
                patch: unlimited,
                stamp: previewed.resolved.stamp,
            })
            .await);
        assert_eq!(applied.policy.bytes_per_second, None);
        assert_eq!(
            applied
                .placement
                .policy_origins
                .as_ref()
                .unwrap()
                .bytes_per_second,
            OptionOrigin::Explicit
        );
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
        drop(service);
        drop(store);
        let store = Store::open(&path).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let restored = job(service.call(Command::Inspect { id: held.id }).await);
        assert_eq!(
            serde_json::to_value(&restored).unwrap(),
            serde_json::to_value(&applied).unwrap()
        );
        assert_eq!(profile(service.call(create).await).revision, 2);
        assert_eq!(job(service.call(add).await).id, held.id);
        job(service
            .call(Command::Start {
                id: held.id,
                expected_revision: Some(restored.revision),
            })
            .await);
        loop {
            let current = job(service.call(Command::Inspect { id: held.id }).await);
            assert_ne!(current.state, JobState::Failed, "{current:?}");
            if current.state == JobState::Completed {
                assert_eq!(current.generation, 1);
                assert_eq!(
                    tokio::fs::read(&current.destination).await.unwrap(),
                    support::payload(0, 1024 * 1024)
                );
                let patch = JobOptionsPatch {
                    directory: Some(QueueDestination::Explicit {
                        path: directory.join("other.bin"),
                    }),
                    ..Default::default()
                };
                error(
                    service
                        .call(Command::PreviewJobOptions {
                            request_id: Uuid::new_v4(),
                            id: held.id,
                            expected_revision: current.revision,
                            patch,
                        })
                        .await,
                    "job_options_busy",
                );
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn batch_field_patch_preserves_snapshots_accepted_jobs_and_replays_without_live_queue() {
    timeout(Duration::from_secs(30), async {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().canonicalize().unwrap();
        let store = Store::open(&directory.join("state.sqlite")).unwrap();
        let (service, task) = Service::start(store).await.unwrap();
        let mut config = Queue::general().config;
        config.name = "Batch recipe".into();
        config.overrides = TransferOverrides {
            directory: Override::Set(Some(directory.clone())),
            policy: PolicyOverrides {
                max_streams: Override::Set(4),
                ..Default::default()
            },
        };
        let queue = as_queue(
            service
                .call(Command::CreateQueue {
                    config,
                    idempotency_key: Uuid::new_v4(),
                })
                .await,
        );
        let fields = PolicyOverrides {
            bytes_per_second: Override::Set(None),
            ..Default::default()
        };
        let initial = options(&service, &queue, fields.clone()).await;
        let create = Command::CreateBatchToQueue {
            text: "https://example.test/a\nhttps://example.test/b".into(),
            directory: BatchDirectory::Inherited,
            name: "Snapshot".into(),
            idempotency_key: Uuid::new_v4(),
            options: BatchQueueOptions {
                fields: Some(fields),
                configuration_stamp: Some(initial.resolved.stamp),
                patch: None,
                selection: queue.selection(),
                priority: Priority::Normal,
                policy_override: None,
            },
        };
        let created = batch(service.call(create.clone()).await);
        assert_eq!(
            created
                .placement
                .as_ref()
                .unwrap()
                .policy_origins
                .as_ref()
                .unwrap()
                .bytes_per_second,
            OptionOrigin::Batch {
                id: created.id,
                revision: 1
            }
        );
        let edited = batch(
            service
                .call(Command::PatchBatch {
                    id: created.id,
                    expected_revision: created.revision,
                    entries: vec![BatchEntryPatch {
                        entry_id: 2,
                        selected: Some(false),
                        destination: None,
                        url: None,
                    }],
                })
                .await,
        );
        let accepted = batch(
            service
                .call(Command::SubmitBatch {
                    id: edited.id,
                    expected_revision: edited.revision,
                    start_mode: StartMode::Held,
                })
                .await,
        );
        let first = job(service
            .call(Command::Inspect {
                id: accepted.entries[0].job_id.unwrap(),
            })
            .await);
        let reset = PolicyPatch {
            max_streams: Some(Override::Set(2)),
            ..Default::default()
        };
        let reviewed = preview(
            service
                .call(Command::PreviewBatchOptions {
                    request_id: Uuid::new_v4(),
                    id: created.id,
                    expected_revision: accepted.revision,
                    selection: queue.selection(),
                    patch: reset.clone(),
                    inherit_directory: false,
                })
                .await,
        );
        let configured = batch(
            service
                .call(Command::ConfigureBatchQueue {
                    id: created.id,
                    expected_revision: accepted.revision,
                    options: BatchQueueOptions {
                        fields: None,
                        patch: Some(reset),
                        configuration_stamp: Some(reviewed.resolved.stamp),
                        selection: queue.selection(),
                        priority: Priority::High,
                        policy_override: None,
                    },
                    inherit_directory: false,
                })
                .await,
        );
        assert_eq!(configured.placement.as_ref().unwrap().policy.max_streams, 2);
        assert_eq!(
            configured
                .placement
                .as_ref()
                .unwrap()
                .policy_origins
                .as_ref()
                .unwrap()
                .bytes_per_second,
            created
                .placement
                .as_ref()
                .unwrap()
                .policy_origins
                .as_ref()
                .unwrap()
                .bytes_per_second
        );
        assert_eq!(
            serde_json::to_value(job(service.call(Command::Inspect { id: first.id }).await))
                .unwrap(),
            serde_json::to_value(&first).unwrap()
        );
        let edited = batch(
            service
                .call(Command::PatchBatch {
                    id: created.id,
                    expected_revision: configured.revision,
                    entries: vec![BatchEntryPatch {
                        entry_id: 2,
                        selected: Some(true),
                        destination: None,
                        url: None,
                    }],
                })
                .await,
        );
        let accepted = batch(
            service
                .call(Command::SubmitBatch {
                    id: created.id,
                    expected_revision: edited.revision,
                    start_mode: StartMode::Held,
                })
                .await,
        );
        let second = job(service
            .call(Command::Inspect {
                id: accepted.entries[1].job_id.unwrap(),
            })
            .await);
        assert_eq!(second.policy.max_streams, 2);
        assert_eq!(first.policy.max_streams, 4);
        for value in [first, second] {
            job(service
                .call(Command::SetJobQueue {
                    id: value.id,
                    expected_revision: Some(value.revision),
                    selection: Queue::general().selection(),
                    priority: Priority::Normal,
                    inherit_policy: false,
                })
                .await);
        }
        assert!(matches!(
            service
                .call(Command::RemoveQueue {
                    id: queue.id,
                    expected_revision: queue.revision
                })
                .await,
            Reply::QueueRemoved { .. }
        ));
        assert_eq!(batch(service.call(create).await).id, created.id);
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn field_clients_reconcile_legacy_fingerprints_before_configuration_and_filesystem() {
    timeout(Duration::from_secs(20), async {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("downloads");
        tokio::fs::create_dir(&directory).await.unwrap();
        let store = Store::open(&root.path().join("state.sqlite")).unwrap();
        let (service, task) = Service::start(store).await.unwrap();
        let mut config = Queue::general().config;
        config.name = "Legacy".into();
        config.directory = Some(directory.clone());
        config.policy = Some(Default::default());
        let create_queue = Command::CreateQueue {
            config: config.clone(),
            idempotency_key: Uuid::new_v4(),
        };
        let queue = as_queue(service.call(create_queue.clone()).await);
        let mut projected_queue = create_queue.clone();
        if let Command::CreateQueue { config, .. } = &mut projected_queue {
            config.overrides.policy = PolicyOverrides::from_policy(config.policy.as_ref().unwrap());
            config.policy = None;
            config.overrides.directory = Override::Set(config.directory.take());
        }
        assert_eq!(
            queue.id,
            as_queue(service.call(projected_queue.clone()).await).id
        );
        let add = Command::AddToQueue {
            start_mode: StartMode::Held,
            url: "https://example.test/legacy".into(),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: None,
            options: QueueAddOptions {
                selection: queue.selection(),
                priority: Priority::Normal,
                destination: QueueDestination::Inherited {
                    name: "legacy.bin".into(),
                },
                policy_override: None,
                fields: None,
                configuration_stamp: None,
            },
        };
        let first = job(service.call(add.clone()).await);
        let create_batch = Command::CreateBatchToQueue {
            text: "https://example.test/batch".into(),
            directory: BatchDirectory::Inherited,
            name: "Legacy batch".into(),
            idempotency_key: Uuid::new_v4(),
            options: BatchQueueOptions {
                selection: queue.selection(),
                priority: Priority::Normal,
                policy_override: None,
                fields: None,
                configuration_stamp: None,
                patch: None,
            },
        };
        let created = batch(service.call(create_batch.clone()).await);
        let accepted = batch(
            service
                .call(Command::SubmitBatch {
                    id: created.id,
                    expected_revision: created.revision,
                    start_mode: StartMode::Held,
                })
                .await,
        );
        let second = job(service
            .call(Command::Inspect {
                id: accepted.entries[0].job_id.unwrap(),
            })
            .await);
        for value in [&first, &second] {
            job(service
                .call(Command::SetJobQueue {
                    id: value.id,
                    expected_revision: Some(value.revision),
                    selection: Queue::general().selection(),
                    priority: Priority::Normal,
                    inherit_policy: false,
                })
                .await);
        }
        assert!(matches!(
            service
                .call(Command::RemoveQueue {
                    id: queue.id,
                    expected_revision: queue.revision
                })
                .await,
            Reply::QueueRemoved { .. }
        ));
        tokio::fs::rename(&directory, root.path().join("renamed"))
            .await
            .unwrap();
        let mut new_add = add;
        if let Command::AddToQueue { options, .. } = &mut new_add {
            options.fields = Some(Default::default());
            options.selection.expected_revision = 999;
        }
        assert_eq!(job(service.call(new_add.clone()).await).id, first.id);
        if let Command::AddToQueue { options, .. } = &mut new_add {
            options.fields.as_mut().unwrap().max_streams = Override::Set(8);
        }
        error(service.call(new_add).await, "idempotency_conflict"); // Partial fields never invent a V1 group.
        let mut new_batch = create_batch;
        if let Command::CreateBatchToQueue { options, .. } = &mut new_batch {
            options.fields = Some(Default::default());
            options.selection.expected_revision = 999;
        }
        assert_eq!(batch(service.call(new_batch).await).id, created.id);
        error(service.call(projected_queue).await, "queue_removed");
        let mut defaults = TransferDefaults::default();
        defaults.policy.max_streams = 2;
        assert!(matches!(
            service
                .call(Command::SetTransferDefaults {
                    defaults,
                    expected_revision: 1
                })
                .await,
            Reply::TransferDefaults(_)
        ));
        assert_eq!(
            job(service.call(Command::Inspect { id: first.id }).await)
                .policy
                .max_streams,
            first.policy.max_streams
        );
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
    })
    .await
    .unwrap();
}
