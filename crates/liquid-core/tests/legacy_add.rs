//! Legacy intentions use real SQLite/actor/HTTP, including missing parents.
mod support;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{
    Command, Job, JobState, Reply, StartMode, TransferMode, TransferPolicy, Uuid, options::*,
    queues::QueueDestination,
};
use std::{path::Path, time::Duration};
use tokio::time::{sleep, timeout};

fn job(reply: Reply) -> Job {
    if let Reply::Job(job) = reply {
        job
    } else {
        panic!("{reply:?}")
    }
}
fn error(reply: Reply, code: &str) {
    assert!(
        matches!(reply,Reply::Error(ref problem) if problem.code==code),
        "{reply:?}"
    );
}
fn same(before: &Job, after: &Job) {
    assert_eq!(
        serde_json::to_value(before).unwrap(),
        serde_json::to_value(after).unwrap()
    );
}
async fn snapshot(service: &Service) -> liquid_protocol::Snapshot {
    let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
        panic!("snapshot")
    };
    snapshot
}
fn add(url: &str, path: &Path) -> Command {
    Command::Add {
        start_mode: StartMode::Held,
        url: url.into(),
        destination: path.into(),
        idempotency_key: Uuid::new_v4(),
        expected_sha256: None,
        policy: TransferPolicy::default(),
    }
}

#[tokio::test]
async fn immutable_intent_replays_current_job_without_parent_order_events_or_network_through_restart()
 {
    timeout(Duration::from_secs(35), async {
        let fixture = support::Fixture::start(1024 * 1024).await;
        let root = tempfile::tempdir().unwrap();
        let original = root.path().join("original");
        let new = root.path().join("new");
        tokio::fs::create_dir_all(original.join("sub"))
            .await
            .unwrap();
        tokio::fs::create_dir(&new).await.unwrap();
        let database = root.path().join("state.sqlite");
        let store = Store::open(&database).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        let command = add(
            &fixture.url,
            &original.join("sub").join("..").join("file.bin"),
        );
        let first = job(service.call(command.clone()).await);
        assert_eq!(first.state, JobState::Held);
        assert_eq!(first.generation, 0);
        let cursor = snapshot(&service).await.cursor;
        tokio::fs::rename(&original, root.path().join("away"))
            .await
            .unwrap();
        for _ in 0..5 {
            same(&first, &job(service.call(command.clone()).await));
        }
        assert_eq!(snapshot(&service).await.cursor, cursor);
        assert!(fixture.requests.lock().unwrap().is_empty());
        for field in 0..4 {
            let mut changed = command.clone();
            if let Command::Add {
                url,
                expected_sha256,
                policy,
                start_mode,
                ..
            } = &mut changed
            {
                match field {
                    0 => url.push_str("&changed=1"),
                    1 => *expected_sha256 = Some("ab".repeat(32)),
                    2 => policy.max_streams = 4,
                    _ => *start_mode = StartMode::Immediate,
                }
            }
            error(service.call(changed).await, "idempotency_conflict");
        }
        let second = job(service
            .call(add(&fixture.url, &new.join("second.bin")))
            .await);
        assert_eq!(second.placement.order, first.placement.order + 1);
        let patch = JobOptionsPatch {
            policy: PolicyPatch {
                mode: Some(Override::Set(TransferMode::Sequential)),
                max_streams: Some(Override::Set(3)),
                ..Default::default()
            },
            directory: Some(QueueDestination::Explicit {
                path: new.join("moved.bin"),
            }),
        };
        let Reply::Options(preview) = service
            .call(Command::PreviewJobOptions {
                request_id: Uuid::new_v4(),
                id: first.id,
                expected_revision: first.revision,
                patch: patch.clone(),
            })
            .await
        else {
            panic!("preview")
        };
        let moved = job(service
            .call(Command::ApplyJobOptions {
                id: first.id,
                expected_revision: first.revision,
                patch,
                stamp: preview.resolved.stamp,
            })
            .await);
        assert_ne!(moved.destination, first.destination);
        assert_ne!(moved.policy, first.policy);
        same(&moved, &job(service.call(command.clone()).await));
        let before = snapshot(&service).await;
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
        drop(service);
        store.close().await.unwrap();
        drop(store);
        let store = Store::open(&database).unwrap();
        let (service, task) = Service::start(store.clone()).await.unwrap();
        same(&moved, &job(service.call(command.clone()).await));
        assert_eq!(snapshot(&service).await.cursor, before.cursor);
        assert!(fixture.requests.lock().unwrap().is_empty());
        job(service
            .call(Command::Start {
                id: first.id,
                expected_revision: Some(moved.revision),
            })
            .await);
        loop {
            let current = job(service.call(Command::Inspect { id: first.id }).await);
            assert_ne!(current.state, JobState::Failed, "{current:?}");
            if current.state == JobState::Completed {
                assert_eq!(current.generation, 1);
                assert_eq!(
                    tokio::fs::read(&current.destination).await.unwrap(),
                    support::payload(0, 1024 * 1024)
                );
                let cursor = snapshot(&service).await.cursor;
                let requests = fixture.requests.lock().unwrap().len();
                same(&current, &job(service.call(command).await));
                assert_eq!(snapshot(&service).await.cursor, cursor);
                assert_eq!(fixture.requests.lock().unwrap().len(), requests);
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
        store.close().await.unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn schema_thirteen_without_raw_evidence_uses_only_proven_spelling_then_enrolls_atomically() {
    timeout(Duration::from_secs(25),async {
        let fixture=support::Fixture::start(1024).await;let root=tempfile::tempdir().unwrap();
        let exact_parent=root.path().join("exact");let fs_parent=root.path().join("observed");
        for parent in [&exact_parent,&fs_parent] {tokio::fs::create_dir_all(parent.join("sub")).await.unwrap();}
        let database=root.path().join("state.sqlite");let store=Store::open(&database).unwrap();
        let raw=add(&fixture.url,&exact_parent.join("sub").join("..").join("file.bin"));
        let observed=add(&fixture.url,&fs_parent.join("sub").join("..").join("file.bin"));
        let mut originals=Vec::new();
        for (index,command) in [&raw,&observed].into_iter().enumerate() {
            let Command::Add{start_mode,url,destination,idempotency_key,expected_sha256,policy}=command.clone() else{unreachable!()};
            let canonical=destination.parent().unwrap().canonicalize().unwrap().join(destination.file_name().unwrap());
            let intent=liquid_core::legacy_add::Intent::new(start_mode,url,destination,expected_sha256,policy).unwrap();
            let (mut record,fingerprint)=intent.prepare(canonical).unwrap();record.job.placement.order=17+index as u64;
            let (record,_)=store.insert(record,idempotency_key,fingerprint).await.unwrap();originals.push(record.job);
        }
        store.close().await.unwrap();drop(store);
        {
            let connection=rusqlite::Connection::open(&database).unwrap();
            // This fixture starts with the current Store, then removes the
            // capture25 and the later accounting, policy and scheduling layers
            // before simulating missing schema13 evidence.
            // Production must never repair such a mixed-version database.
            connection.execute_batch("DROP TRIGGER on_job_published; DROP TABLE published_outbox; DROP TABLE browser_captures").unwrap();
            let triggers=connection.prepare("SELECT name FROM sqlite_schema WHERE type='trigger' AND name GLOB 'storage_usage_*'").unwrap()
                .query_map([],|row|row.get::<_,String>(0)).unwrap()
                .collect::<Result<Vec<_>,_>>().unwrap();
            assert_eq!(triggers.len(),69);
            for name in triggers {
                assert!(name.bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'_'));
                connection.execute_batch(&format!("DROP TRIGGER {name};")).unwrap();
            }
            connection.execute_batch("DROP TABLE schedule_state; DROP TABLE profile_pause_slots; DROP TABLE profile_control; DROP TABLE storage_reservations; DROP TABLE storage_quotas; DROP TABLE storage_usage; DROP TABLE request_intents; PRAGMA user_version=13;").unwrap();
        }
        tokio::fs::rename(&exact_parent,root.path().join("away-exact")).await.unwrap();
        let store=Store::open(&database).unwrap();let(service,task)=Service::start(store.clone()).await.unwrap();let before=snapshot(&service).await;
        let failed=service.call(raw.clone()).await;assert!(matches!(&failed,Reply::Error(p) if p.code=="legacy_replay_unverifiable" && p.action.contains(&originals[0].id.to_string())));
        assert_eq!(snapshot(&service).await.cursor,before.cursor);
        let mut canonical=raw.clone();if let Command::Add{destination,..}=&mut canonical{*destination=originals[0].destination.clone();}
        same(&originals[0],&job(service.call(canonical.clone()).await));
        // An unobserved alias is not invented from the current Job destination.
        error(service.call(raw).await,"legacy_replay_unverifiable");
        same(&originals[1],&job(service.call(observed.clone()).await));
        tokio::fs::rename(&fs_parent,root.path().join("away-observed")).await.unwrap();
        same(&originals[1],&job(service.call(observed).await));same(&originals[0],&job(service.call(canonical).await));
        assert_eq!(snapshot(&service).await.cursor,before.cursor);assert!(fixture.requests.lock().unwrap().is_empty());
        let next=job(service.call(add(&fixture.url,&root.path().join("next.bin"))).await);assert_eq!(next.placement.order,19);
        assert!(matches!(service.call(Command::Shutdown).await,Reply::Accepted));task.await.unwrap().unwrap();store.close().await.unwrap();drop(store);
        let connection=rusqlite::Connection::open(&database).unwrap();
        let enrolled:i64=connection.query_row("SELECT COUNT(*) FROM request_intents WHERE evidence=2",[],|r|r.get(0)).unwrap();assert_eq!(enrolled,2);
        assert!(database.with_extension("v13-backup.sqlite").exists());
    }).await.unwrap();
}

#[tokio::test]
async fn failed_intent_commit_installs_no_cache_job_event_or_admission_order() {
    let root = tempfile::tempdir().unwrap();
    let database = root.path().join("state.sqlite");
    let store = Store::open(&database).unwrap();
    let (service, task) = Service::start(store.clone()).await.unwrap();
    let connection = rusqlite::Connection::open(&database).unwrap();
    connection.execute_batch("CREATE TRIGGER fail_intent BEFORE INSERT ON request_intents BEGIN SELECT RAISE(ABORT,'fixture'); END;").unwrap();
    let command = add(
        "https://example.test/private?token=fixture",
        &root.path().join("file.bin"),
    );
    error(service.call(command.clone()).await, "storage_failure");
    let empty = snapshot(&service).await;
    assert!(empty.jobs.is_empty());
    assert_eq!(empty.catalog.total, 0);
    assert_eq!(empty.cursor, 0);
    connection
        .execute_batch("DROP TRIGGER fail_intent;")
        .unwrap();
    let accepted = job(service.call(command).await);
    assert_eq!(accepted.placement.order, 1);
    assert_eq!(snapshot(&service).await.cursor, 1);
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}
