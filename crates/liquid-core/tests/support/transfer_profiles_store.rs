//! Real SQLite recipe/default transactions. Hashes/ledger records here are
//! identified metadata fixtures, not HTTP or physical-device evidence.
use super::tests::sample;
use super::*;
use liquid_protocol::{
    TransferMode, TransferPolicy,
    batch::BatchPlacement,
    options::{
        ConfigurationStamp, Override, PolicyOrigins, PolicyOverrides, ProfileSelection,
        TransferOverrides, TransferProfileConfig,
    },
};

fn profile(name: &str, directory: &Path) -> TransferProfile {
    TransferProfile {
        id: Uuid::new_v4(),
        revision: 1,
        config: TransferProfileConfig {
            name: name.into(),
            overrides: TransferOverrides {
                policy: PolicyOverrides {
                    mode: Override::Set(TransferMode::Manual),
                    max_streams: Override::Set(4),
                    bytes_per_second: Override::Inherit,
                },
                directory: Override::Set(Some(directory.to_path_buf())),
            },
        },
    }
}

async fn create_profile(store: &Store, directory: &Path, name: &str) -> TransferProfile {
    store
        .create_transfer_profile(
            profile(name, directory),
            Uuid::new_v4(),
            format!("profile-{name}"),
        )
        .await
        .unwrap()
}

async fn create_queue(store: &Store, profile: Option<Uuid>) -> Queue {
    let mut queue = Queue::general();
    queue.id = Uuid::new_v4();
    queue.config.name = "Recipe consumer".into();
    queue.config.profile = profile;
    store
        .create_queue(queue, Uuid::new_v4(), "consumer".into())
        .await
        .unwrap()
}

fn profile_origin(profile: &TransferProfile) -> OptionOrigin {
    OptionOrigin::Profile {
        id: profile.id,
        revision: profile.revision,
    }
}

fn origins(profile: &TransferProfile) -> PolicyOrigins {
    PolicyOrigins {
        mode: profile_origin(profile),
        max_streams: profile_origin(profile),
        bytes_per_second: OptionOrigin::GlobalRevision { revision: 1 },
    }
}

fn placed_batch(
    directory: &Path,
    queue: &Queue,
    profile: &TransferProfile,
    count: usize,
) -> StoredBatch {
    let text = (0..count)
        .map(|index| format!("https://example.test/profile-{index}.bin?token=private"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut batch = crate::batch::create(
        text,
        directory.to_path_buf(),
        "Recipe snapshot".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    let map = origins(profile);
    batch.placement = Some(BatchPlacement {
        policy_origins: Some(map.clone()),
        configuration_stamp: Some(ConfigurationStamp {
            global_revision: 1,
            queue: queue.selection(),
            profile: Some(ProfileSelection {
                id: profile.id,
                revision: profile.revision,
            }),
        }),
        queue_id: queue.id,
        queue_revision: queue.revision,
        priority: Priority::Normal,
        policy: TransferPolicy {
            mode: TransferMode::Manual,
            max_streams: 4,
            bytes_per_second: None,
        },
        policy_origin: map.summary(),
    });
    batch.directory_origin = profile_origin(profile);
    for entry in &mut batch.entries {
        entry.directory_origin = profile_origin(profile);
    }
    batch
}

fn plan(batch: &StoredBatch, jobs: &[StoredJob], mode: StartMode) -> BatchSubmissionPlan {
    let mut plan = crate::batch::plan(batch, jobs, batch.revision, mode).unwrap();
    for (index, entry) in plan.entries.iter_mut().enumerate() {
        if let BatchPlannedEntry::New { record, .. } | BatchPlannedEntry::Start { record, .. } =
            entry
        {
            record.job.placement.order =
                batch.revision.checked_mul(100).unwrap() + u64::try_from(index).unwrap();
        }
    }
    plan
}

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).unwrap()
}

#[tokio::test]
async fn transfer_defaults_seed_once_and_updates_are_validated_revision_checked_and_durable() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store.transfer_defaults().await.unwrap(),
        TransferDefaults::default()
    );
    assert!(store.load_transfer_profiles().await.unwrap().is_empty());
    let supplied = TransferDefaults {
        revision: 999,
        policy: TransferPolicy {
            mode: TransferMode::Sequential,
            max_streams: 4,
            bytes_per_second: Some(64 * 1024),
        },
        directory: Some(directory.path().to_path_buf()),
    };
    let saved = store
        .set_transfer_defaults(supplied.clone(), 1)
        .await
        .unwrap();
    assert_eq!(saved.revision, 2);
    assert_eq!(saved.policy, supplied.policy);
    assert_eq!(
        store
            .set_transfer_defaults(supplied, 1)
            .await
            .err()
            .unwrap()
            .code,
        "revision_conflict"
    );
    let mut invalid = saved.clone();
    invalid.policy.max_streams = 0;
    assert_eq!(
        store
            .set_transfer_defaults(invalid, 2)
            .await
            .err()
            .unwrap()
            .code,
        "invalid_limits"
    );
    let mut invalid = saved.clone();
    invalid.directory = Some("relative".into());
    assert_eq!(
        store
            .set_transfer_defaults(invalid, 2)
            .await
            .err()
            .unwrap()
            .code,
        "invalid_transfer_directory"
    );
    assert_eq!(store.transfer_defaults().await.unwrap(), saved);
    assert!(store.load().await.unwrap().0.is_empty());
    assert_eq!(store.events(0).await.unwrap().0, 0);
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.transfer_defaults().await.unwrap(), saved);
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn profile_crud_keeps_override_intent_identity_and_minimal_tombstones() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let key = Uuid::new_v4();
    assert!(
        store
            .profile_by_create_key(key, "intent".into())
            .await
            .unwrap()
            .is_none()
    );
    let mut supplied = profile("Red limitada ñ", directory.path());
    supplied.revision = 999;
    supplied.config.overrides.policy.bytes_per_second = Override::Set(None);
    let saved = store
        .create_transfer_profile(supplied.clone(), key, "intent".into())
        .await
        .unwrap();
    assert_eq!(saved.revision, 1);
    let mut regenerated = supplied.clone();
    regenerated.id = Uuid::new_v4();
    assert_eq!(
        store
            .create_transfer_profile(regenerated, key, "intent".into())
            .await
            .unwrap(),
        saved
    );
    assert_eq!(
        store
            .create_transfer_profile(supplied.clone(), key, "changed".into())
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    let mut edited = saved.clone();
    edited.config.overrides.policy.bytes_per_second = Override::Inherit;
    edited.config.overrides.directory = Override::Set(None);
    let edited = store.save_transfer_profile(edited, 1).await.unwrap();
    assert_eq!(edited.revision, 2);
    assert_eq!(
        edited.config.overrides.policy.bytes_per_second,
        Override::Inherit
    );
    assert_eq!(edited.config.overrides.directory, Override::Set(None));
    assert_eq!(
        store
            .profile_by_create_key(key, "intent".into())
            .await
            .unwrap(),
        Some(edited.clone())
    );
    assert_eq!(
        store
            .save_transfer_profile(saved, 1)
            .await
            .err()
            .unwrap()
            .code,
        "revision_conflict"
    );
    assert_eq!(
        store
            .remove_transfer_profile(edited.id, 1)
            .await
            .err()
            .unwrap()
            .code,
        "revision_conflict"
    );
    let mut invalid = edited.clone();
    invalid.config.name.clear();
    assert_eq!(
        store
            .save_transfer_profile(invalid, 2)
            .await
            .err()
            .unwrap()
            .code,
        "invalid_transfer_profile"
    );
    store.close().await.unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(
        reopened.load_transfer_profiles().await.unwrap(),
        vec![edited.clone()]
    );
    reopened
        .remove_transfer_profile(edited.id, 2)
        .await
        .unwrap();
    reopened
        .remove_transfer_profile(edited.id, 2)
        .await
        .unwrap();
    assert!(reopened.load_transfer_profiles().await.unwrap().is_empty());
    assert_eq!(
        reopened
            .profile_by_create_key(key, "intent".into())
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_removed"
    );
    assert_eq!(
        reopened
            .create_transfer_profile(supplied, key, "intent".into())
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_removed"
    );
    assert_eq!(
        reopened
            .profile_by_create_key(key, "changed".into())
            .await
            .err()
            .unwrap()
            .code,
        "idempotency_conflict"
    );
    reopened.close().await.unwrap();
    let connection = Connection::open(&path).unwrap();
    let (record, fingerprint): (Option<String>, String) = connection
        .query_row(
            "SELECT record,fingerprint FROM transfer_profiles WHERE create_key=?1",
            [key.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(
        record.is_none(),
        "No directory, overrides or name remain in a recipe tombstone"
    );
    assert_eq!(fingerprint, "intent");
}

#[tokio::test]
async fn only_live_queue_bindings_block_retirement_and_frozen_snapshots_remain_usable() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let recipe = create_profile(&store, directory.path(), "Shared").await;
    let mut missing = Queue::general();
    missing.id = Uuid::new_v4();
    missing.config.profile = Some(Uuid::new_v4());
    assert_eq!(
        store
            .create_queue(missing, Uuid::new_v4(), "missing".into())
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_not_found"
    );
    let queue = create_queue(&store, Some(recipe.id)).await;
    assert_eq!(
        store
            .remove_transfer_profile(recipe.id, recipe.revision)
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_in_use"
    );
    let mut invalid = queue.clone();
    invalid.config.profile = Some(Uuid::new_v4());
    assert_eq!(
        store
            .save_queue(invalid, queue.revision)
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_not_found"
    );
    assert_eq!(store.load_queues().await.unwrap()[1], queue);
    let mut held = sample();
    held.job.state = JobState::Held;
    held.job.policy = TransferPolicy {
        mode: TransferMode::Manual,
        max_streams: 4,
        bytes_per_second: None,
    };
    held.job.placement.queue_id = queue.id;
    held.job.placement.policy_origins = Some(origins(&recipe));
    held.job.placement.policy_origin = origins(&recipe).summary();
    held.job.placement.directory_origin = profile_origin(&recipe);
    let key = Uuid::new_v4();
    let (held, _) = store
        .insert(held, key, "historical-job".into())
        .await
        .unwrap();
    let batch = store
        .create_batch(placed_batch(directory.path(), &queue, &recipe, 1))
        .await
        .unwrap();
    let mut detached = queue.clone();
    detached.config.profile = None;
    let detached = store.save_queue(detached, queue.revision).await.unwrap();
    assert_eq!(detached.revision, 2);
    store
        .remove_transfer_profile(recipe.id, recipe.revision)
        .await
        .unwrap();
    assert!(store.load_transfer_profiles().await.unwrap().is_empty());
    assert_eq!(
        json(
            &store
                .job_by_key(key, "historical-job".into())
                .await
                .unwrap()
                .unwrap()
                .into_job()
                .expect("live retained job")
        ),
        json(&held)
    );
    let commit = store
        .submit_batch(plan(&batch, &[held], StartMode::Held))
        .await
        .unwrap();
    assert_eq!(
        commit.jobs[0].job.placement.policy_origins,
        batch.placement.as_ref().unwrap().policy_origins
    );
    assert_eq!(
        commit.jobs[0].job.placement.directory_origin,
        profile_origin(&recipe)
    );
    assert_eq!(commit.jobs[0].job.state, JobState::Held);
    assert_eq!(commit.jobs[0].job.generation, 0);
    let mut invalid = detached;
    invalid.config.profile = Some(recipe.id);
    assert_eq!(
        store.save_queue(invalid, 2).await.err().unwrap().code,
        "transfer_profile_removed"
    );
    assert_eq!(store.load().await.unwrap().0.len(), 2);
    store.close().await.unwrap();
}

#[tokio::test]
async fn profile_active_and_history_budgets_never_evict_accepted_keys() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let first_key = Uuid::new_v4();
    let first = store
        .create_transfer_profile(
            profile("First", directory.path()),
            first_key,
            "first".into(),
        )
        .await
        .unwrap();
    let mut rest = Vec::new();
    for index in 1..MAX_TRANSFER_PROFILES {
        rest.push(create_profile(&store, directory.path(), &format!("Recipe {index}")).await);
    }
    assert_eq!(
        store.load_transfer_profiles().await.unwrap().len(),
        MAX_TRANSFER_PROFILES
    );
    assert_eq!(
        store
            .create_transfer_profile(
                profile("Overflow", directory.path()),
                Uuid::new_v4(),
                "overflow".into()
            )
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_capacity"
    );
    let mut regenerated = first.clone();
    regenerated.id = Uuid::new_v4();
    assert_eq!(
        store
            .create_transfer_profile(regenerated, first_key, "first".into())
            .await
            .unwrap(),
        first
    );
    for recipe in rest {
        store
            .remove_transfer_profile(recipe.id, recipe.revision)
            .await
            .unwrap();
    }
    store.close().await.unwrap();
    let mut connection = Connection::open(&path).unwrap();
    let tx = connection.transaction().unwrap();
    // Synthetic, minimal tombstones exercise only the retained-key budget.
    for _ in MAX_TRANSFER_PROFILES..MAX_PROFILE_HISTORY {
        tx.execute("INSERT INTO transfer_profiles(id,create_key,fingerprint,record) VALUES(?1,?2,'retained',NULL)", params![Uuid::new_v4().to_string(),Uuid::new_v4().to_string()]).unwrap();
    }
    tx.commit().unwrap();
    connection.close().unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(
        store
            .create_transfer_profile(
                profile("Regenerated", directory.path()),
                first_key,
                "first".into()
            )
            .await
            .unwrap(),
        first
    );
    assert_eq!(
        store
            .create_transfer_profile(
                profile("History full", directory.path()),
                Uuid::new_v4(),
                "new".into()
            )
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_history_capacity"
    );
    store
        .remove_transfer_profile(first.id, first.revision)
        .await
        .unwrap();
    assert_eq!(
        store
            .profile_by_create_key(first_key, "first".into())
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_removed"
    );
    assert_eq!(
        store
            .create_transfer_profile(
                profile("Still full", directory.path()),
                Uuid::new_v4(),
                "other".into()
            )
            .await
            .err()
            .unwrap()
            .code,
        "transfer_profile_history_capacity"
    );
    assert!(store.load_transfer_profiles().await.unwrap().is_empty());
    store.close().await.unwrap();
    let connection = Connection::open(&path).unwrap();
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM transfer_profiles", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        i64::try_from(MAX_PROFILE_HISTORY).unwrap()
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM transfer_profiles WHERE record IS NOT NULL",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn sqlite_aborts_roll_back_defaults_profile_mutations_and_live_queue_references() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let connection = Connection::open(&path).unwrap();
    let initial = store.transfer_defaults().await.unwrap();
    let mut changed = initial.clone();
    changed.policy.max_streams = 3;
    connection.execute_batch("CREATE TRIGGER defaults_abort BEFORE UPDATE ON transfer_defaults BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    assert_eq!(
        store
            .set_transfer_defaults(changed.clone(), initial.revision)
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(store.transfer_defaults().await.unwrap(), initial);
    connection
        .execute_batch("DROP TRIGGER defaults_abort;")
        .unwrap();
    assert_eq!(
        store
            .set_transfer_defaults(changed, initial.revision)
            .await
            .unwrap()
            .revision,
        2
    );
    let key = Uuid::new_v4();
    let original = profile("Atomic recipe", directory.path());
    connection.execute_batch("CREATE TRIGGER profile_abort_insert BEFORE INSERT ON transfer_profiles BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    assert_eq!(
        store
            .create_transfer_profile(original.clone(), key, "atomic".into())
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert!(
        store
            .profile_by_create_key(key, "atomic".into())
            .await
            .unwrap()
            .is_none()
    );
    assert!(store.load_transfer_profiles().await.unwrap().is_empty());
    connection
        .execute_batch("DROP TRIGGER profile_abort_insert;")
        .unwrap();
    let original = store
        .create_transfer_profile(original, key, "atomic".into())
        .await
        .unwrap();
    let mut changed = original.clone();
    changed.config.overrides.policy.max_streams = Override::Set(3);
    connection.execute_batch("CREATE TRIGGER profile_abort_update BEFORE UPDATE ON transfer_profiles BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    assert_eq!(
        store
            .save_transfer_profile(changed, original.revision)
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(
        store
            .remove_transfer_profile(original.id, original.revision)
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(
        store
            .profile_by_create_key(key, "atomic".into())
            .await
            .unwrap(),
        Some(original.clone())
    );
    connection
        .execute_batch("DROP TRIGGER profile_abort_update;")
        .unwrap();
    let queue = create_queue(&store, None).await;
    let mut linked = queue.clone();
    linked.config.profile = Some(original.id);
    connection.execute_batch("CREATE TRIGGER queue_profile_abort_update BEFORE UPDATE ON queues BEGIN SELECT RAISE(ABORT,'injected'); END;").unwrap();
    assert_eq!(
        store
            .save_queue(linked, queue.revision)
            .await
            .err()
            .unwrap()
            .code,
        "storage_failure"
    );
    assert_eq!(store.load_queues().await.unwrap()[1], queue);
    store
        .remove_transfer_profile(original.id, original.revision)
        .await
        .unwrap();
    connection
        .execute_batch("DROP TRIGGER queue_profile_abort_update;")
        .unwrap();
    assert_eq!(store.events(0).await.unwrap().0, 0);
    assert!(store.load().await.unwrap().0.is_empty());
    connection.close().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn batch_origins_and_stamp_are_validated_and_partial_reconfiguration_preserves_accepted_maps()
{
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let recipe = create_profile(&store, directory.path(), "Origins").await;
    let queue = create_queue(&store, Some(recipe.id)).await;
    let original = placed_batch(directory.path(), &queue, &recipe, 2);
    for field in 0..4 {
        let mut invalid = original.clone();
        let applied = invalid.placement.as_mut().unwrap();
        match field {
            0 => applied.policy_origins.as_mut().unwrap().mode = OptionOrigin::Mixed,
            1 => applied.policy_origin = OptionOrigin::Explicit,
            2 => applied.configuration_stamp.as_mut().unwrap().queue.queue_id = Uuid::new_v4(),
            _ => {
                applied
                    .configuration_stamp
                    .as_mut()
                    .unwrap()
                    .queue
                    .expected_revision += 1
            }
        }
        assert_eq!(
            store.create_batch(invalid).await.err().unwrap().code,
            "invalid_batch_edit"
        );
        assert!(
            store
                .batch_by_create_key(original.create_key)
                .await
                .unwrap()
                .is_none()
        );
    }
    let batch = store.create_batch(original).await.unwrap();
    for map in [
        None,
        Some(PolicyOrigins::uniform(OptionOrigin::Explicit)),
        Some(PolicyOrigins::uniform(profile_origin(&recipe))),
    ] {
        let mut wrong = plan(&batch, &[], StartMode::Held);
        let BatchPlannedEntry::New { record, .. } = &mut wrong.entries[1] else {
            panic!("new row")
        };
        record.job.placement.policy_origins = map;
        assert_eq!(
            store.submit_batch(wrong).await.err().unwrap().code,
            "invalid_batch_edit"
        );
        assert!(store.load().await.unwrap().0.is_empty());
        assert_eq!(store.events(0).await.unwrap().0, 0);
    }
    let mut duplicate = batch.clone();
    duplicate.entries[1].destination = duplicate.entries[0].destination.clone();
    let duplicate = store.save_batch(duplicate, batch.revision).await.unwrap();
    let partial = store
        .submit_batch(plan(&duplicate, &[], StartMode::Held))
        .await
        .unwrap();
    assert_eq!(partial.jobs.len(), 1);
    assert_eq!(
        partial.batch.last_submission.as_ref().unwrap().results[1].status,
        BatchEntryStatus::Rejected
    );
    let accepted = partial.jobs[0].clone();
    let mut updated = recipe.clone();
    updated.config.overrides.policy.max_streams = Override::Set(5);
    let updated = store
        .save_transfer_profile(updated, recipe.revision)
        .await
        .unwrap();
    let mut configured = partial.batch.clone();
    let placement = configured.placement.as_mut().unwrap();
    let map = origins(&updated);
    placement.policy.max_streams = 5;
    placement.policy_origins = Some(map.clone());
    placement.policy_origin = map.summary();
    placement.configuration_stamp.as_mut().unwrap().profile = Some(ProfileSelection {
        id: updated.id,
        revision: updated.revision,
    });
    configured.entries[1].destination = configured.directory.join("second.bin");
    configured.entries[1].problem = None;
    configured.last_submission = None;
    let configured = store
        .save_batch(configured, partial.batch.revision)
        .await
        .unwrap();
    assert_eq!(
        json(&configured.last_submission),
        json(&partial.batch.last_submission)
    );
    assert_eq!(json(&store.load().await.unwrap().0[0]), json(&accepted));
    let replay = store
        .submit_batch(BatchSubmissionPlan {
            id: batch.id,
            expected_revision: duplicate.revision,
            start_mode: StartMode::Held,
            entries: Vec::new(),
        })
        .await
        .unwrap();
    assert_eq!(json(&replay.jobs[0]), json(&accepted));
    let mut start = plan(
        &configured,
        std::slice::from_ref(&accepted),
        StartMode::Immediate,
    );
    for entry in &mut start.entries {
        if let BatchPlannedEntry::Start { record, .. } = entry {
            record.job.placement.policy_origins = None;
            record.job.placement.policy_origin = OptionOrigin::Explicit;
            record.job.policy.max_streams = 1;
        }
    }
    let started = store.submit_batch(start).await.unwrap();
    let old = started
        .jobs
        .iter()
        .find(|job| job.job.id == accepted.job.id)
        .unwrap();
    let new = started
        .jobs
        .iter()
        .find(|job| job.job.id != accepted.job.id)
        .unwrap();
    assert_eq!(old.job.policy, accepted.job.policy);
    assert_eq!(
        old.job.placement.policy_origins,
        accepted.job.placement.policy_origins
    );
    assert_eq!(
        old.job.placement.policy_origin,
        accepted.job.placement.policy_origin
    );
    assert_eq!(old.job.destination, accepted.job.destination);
    assert_eq!(old.job.generation, 0);
    assert_eq!(old.job.state, JobState::Queued);
    assert_eq!(new.job.placement.policy_origins, Some(map));
    assert_eq!(new.job.policy.max_streams, 5);
    assert_eq!(
        new.job.placement.directory_origin,
        accepted.job.placement.directory_origin
    );
    assert_eq!(store.load().await.unwrap().0.len(), 2);
    store.close().await.unwrap();
}

fn metadata_rows(connection: &Connection) -> Vec<Vec<String>> {
    [
        "SELECT record FROM jobs ORDER BY rowid",
        "SELECT json_array(key,fingerprint,job_id) FROM requests ORDER BY rowid",
        "SELECT json_array(sequence,job) FROM events ORDER BY sequence",
        "SELECT json_array(id,create_key,record) FROM batches ORDER BY rowid",
        "SELECT json_array(id,create_key,fingerprint,record) FROM queues ORDER BY rowid",
        "SELECT json_array(id,revision,limits) FROM settings ORDER BY id",
        "SELECT json_array(job_id,generation,block_index,length,sha256) FROM blocks ORDER BY job_id,generation,block_index",
        "SELECT json_array(job_id,generation,coverage,block_count) FROM block_generations ORDER BY job_id,generation",
    ].into_iter().map(|sql| {
        connection.prepare(sql).unwrap().query_map([], |row| row.get::<_, String>(0)).unwrap().collect::<Result<Vec<_>, _>>().unwrap()
    }).collect()
}

async fn insert_metadata_ledger(store: &Store, directory: &Path) {
    let mut record = sample();
    record.job.destination = directory.join("ledger.bin");
    let total = crate::block_ledger::BLOCK_BYTES;
    record.job.total = Some(total);
    store
        .insert(record.clone(), Uuid::new_v4(), "legacy-ledger".into())
        .await
        .unwrap();
    record = super::tests::admit_metadata_record(store, record).await;
    store
        .reserve_ledger(record.job.id, record.job.generation, total)
        .await
        .unwrap();
    let representation = crate::representation::ObservedRepresentation {
        resource_url: record.url.clone(),
        metadata: crate::representation::Representation {
            strong_etag: "\"metadata-v1\"".into(),
            total,
        },
    };
    record.representation = Some(representation.clone());
    record.checkpoint = Some(crate::checkpoint::Checkpoint {
        segmented: true,
        ledger_generation: Some(1),
        recovery_generation: None,
        file_identity: crate::file_identity::LocalFileIdentity::Unix {
            device: 1,
            inode: 2,
        },
        durable_bytes: 0,
        prefix_sha256: "0".repeat(64),
        representation: Some(representation),
    });
    record.job.revision += 1;
    store
        .update_blocks(record.clone(), Vec::new(), true)
        .await
        .unwrap();
    record.job.revision += 1;
    record.job.durable_bytes = total;
    record.job.resumable = true;
    record.checkpoint.as_mut().unwrap().durable_bytes = total;
    store
        .update_blocks(
            record.clone(),
            vec![BlockRecord {
                index: 0,
                length: u32::try_from(total).unwrap(),
                sha256: "1".repeat(64),
            }],
            false,
        )
        .await
        .unwrap();
    record.job.state = JobState::Paused;
    record.job.revision += 1;
    store.update_quiescent(record.clone()).await.unwrap();
    store
        .release_execution(record.job.id, record.job.generation)
        .await
        .unwrap();
}

#[tokio::test]
async fn schema_twelve_migration_preserves_literal_legacy_records_ledgers_fingerprints_and_backup()
{
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let mut legacy_queue = Queue::general();
    legacy_queue.id = Uuid::new_v4();
    legacy_queue.config.name = "Legacy whole policy".into();
    legacy_queue.config.directory = Some(directory.path().to_path_buf());
    legacy_queue.config.policy = Some(TransferPolicy {
        max_streams: 3,
        ..Default::default()
    });
    let legacy_queue = store
        .create_queue(legacy_queue, Uuid::new_v4(), "queue-v1-preserved".into())
        .await
        .unwrap();
    let mut held = sample();
    held.job.state = JobState::Held;
    held.job.destination = directory.path().join("held.bin");
    held.job.policy = legacy_queue.effective_policy();
    held.job.placement.queue_id = legacy_queue.id;
    held.job.placement.policy_origin = legacy_queue.policy_origin();
    let key = Uuid::new_v4();
    let (held, _) = store
        .insert(held, key, "accepted-schema12".into())
        .await
        .unwrap();
    let mut batch = crate::batch::create(
        "https://example.test/legacy.bin?token=private".into(),
        directory.path().to_path_buf(),
        "Legacy queue batch".into(),
        Uuid::new_v4(),
    )
    .unwrap();
    batch.placement = Some(BatchPlacement {
        policy_origins: None,
        configuration_stamp: None,
        queue_id: legacy_queue.id,
        queue_revision: legacy_queue.revision,
        priority: Priority::Normal,
        policy: legacy_queue.effective_policy(),
        policy_origin: legacy_queue.policy_origin(),
    });
    batch.directory_origin = legacy_queue.policy_origin();
    for entry in &mut batch.entries {
        entry.directory_origin = batch.directory_origin;
    }
    let batch = store.create_batch(batch).await.unwrap();
    let accepted = store
        .submit_batch(plan(&batch, std::slice::from_ref(&held), StartMode::Held))
        .await
        .unwrap();
    assert!(accepted.jobs[0].job.placement.policy_origins.is_none());
    insert_metadata_ledger(&store, directory.path()).await;
    let limits = GlobalLimits {
        active_jobs: 5,
        ..Default::default()
    };
    store.set_limits(limits.clone(), 0).await.unwrap();
    store.close().await.unwrap();

    let connection = Connection::open(&path).unwrap();
    let queue_value: serde_json::Value = serde_json::from_str(
        &connection
            .query_row(
                "SELECT record FROM queues WHERE id=?1",
                [legacy_queue.id.to_string()],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
    )
    .unwrap();
    assert!(queue_value["config"].get("profile").is_none());
    assert!(queue_value["config"].get("overrides").is_none());
    let batch_value: serde_json::Value = serde_json::from_str(
        &connection
            .query_row(
                "SELECT record FROM batches WHERE id=?1",
                [batch.id.to_string()],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
    )
    .unwrap();
    assert!(batch_value["placement"].get("policy_origins").is_none());
    assert!(
        batch_value["placement"]
            .get("configuration_stamp")
            .is_none()
    );
    let job_value: serde_json::Value = serde_json::from_str(
        &connection
            .query_row(
                "SELECT record FROM jobs WHERE id=?1",
                [held.job.id.to_string()],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
    )
    .unwrap();
    assert!(
        job_value["job"]["placement"]
            .get("policy_origins")
            .is_none()
    );
    usage::remove_for_legacy_fixture(&connection);
    connection
        .execute_batch(
            "DROP TABLE transfer_profiles; DROP TABLE transfer_defaults; PRAGMA user_version=12;",
        )
        .unwrap();
    let before = metadata_rows(&connection);
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM blocks", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
    connection.close().unwrap();

    let migrated = Store::open(&path).unwrap();
    assert_eq!(
        migrated.transfer_defaults().await.unwrap(),
        TransferDefaults::default()
    );
    assert!(migrated.load_transfer_profiles().await.unwrap().is_empty());
    assert_eq!(migrated.limits().await.unwrap(), (limits, 1));
    let reconciled = migrated
        .job_by_key(key, "accepted-schema12".into())
        .await
        .unwrap()
        .unwrap()
        .into_job()
        .expect("live retained job");
    assert_eq!(json(&reconciled), json(&held));
    assert_eq!(reconciled.job.state, JobState::Held);
    assert_eq!(reconciled.job.generation, 0);
    assert!(reconciled.job.placement.policy_origins.is_none());
    let loaded = migrated.load_batches().await.unwrap();
    assert_eq!(loaded[0].placement, accepted.batch.placement);
    assert!(
        loaded[0]
            .placement
            .as_ref()
            .unwrap()
            .policy_origins
            .is_none()
    );
    assert!(
        loaded[0]
            .placement
            .as_ref()
            .unwrap()
            .configuration_stamp
            .is_none()
    );
    assert_eq!(migrated.load_queues().await.unwrap()[1], legacy_queue);
    migrated.close().await.unwrap();
    let backup_path = path.with_extension("v12-backup.sqlite");
    let backup_bytes = std::fs::read(&backup_path).unwrap();
    for (database, version, new_tables) in [(&path, SCHEMA_VERSION, 2), (&backup_path, 12, 0)] {
        let connection =
            Connection::open_with_flags(database, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap();
        assert_eq!(
            connection
                .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
                .unwrap(),
            version
        );
        assert_eq!(metadata_rows(&connection), before);
        assert_eq!(connection.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('transfer_profiles','transfer_defaults')", [], |row| row.get::<_, u32>(0)).unwrap(), new_tables);
        assert_eq!(
            connection
                .pragma_query_value(None, "integrity_check", |row| row.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
    }
    let reopened = Store::open(&path).unwrap();
    reopened.close().await.unwrap();
    assert_eq!(std::fs::read(&backup_path).unwrap(), backup_bytes);
}
