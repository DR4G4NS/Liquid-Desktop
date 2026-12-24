use liquid_core::{service::Service, store::Store};
use liquid_protocol::{
    Command, Job, JobState, Reply, StartMode, Uuid,
    selection::{SelectionAction as Act, SelectionReport, SelectionTarget as Target},
};
use std::path::Path;

fn job(reply: Reply) -> Job {
    if let Reply::Job(job) = reply {
        job
    } else {
        panic!("job: {reply:?}")
    }
}
fn target(job: &Job) -> Target {
    Target {
        id: job.id,
        revision: job.revision,
    }
}
async fn add(service: &Service, path: &Path, n: u8) -> Job {
    job(service
        .call(Command::Add {
            start_mode: StartMode::Held,
            policy: Default::default(),
            url: format!("http://127.0.0.1:1/never-requested/{n}"),
            destination: path.join(format!("{n}.bin")),
            idempotency_key: Uuid::new_v4(),
            expected_sha256: None,
        })
        .await)
}
async fn group(service: &Service, action: Act, targets: &[Target]) -> SelectionReport {
    let request_id = Uuid::new_v4();
    let reply = service
        .call(Command::ControlSelection {
            request_id,
            action,
            targets: targets.to_vec(),
        })
        .await;
    let Reply::Selection(report) = reply else {
        panic!("group: {reply:?}")
    };
    assert!(report.matches(request_id, action, targets));
    report
}
async fn inspect(service: &Service, id: Uuid) -> Job {
    job(service.call(Command::Inspect { id }).await)
}

#[tokio::test]
async fn selected_controls_are_revision_guarded_independent_of_filters_and_survive_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let (s, task) = Service::start(store.clone()).await.unwrap();
    let Reply::ProfileControl(initial) = s.call(Command::GetProfileControl).await else {
        panic!()
    };
    assert!(
        matches!(s.call(Command::PauseProfile{expected_revision:initial.revision,request_id:Uuid::new_v4()}).await,Reply::ProfileControl(p) if p.admission_paused)
    );
    let a = add(&s, dir.path(), 1).await;
    let b = add(&s, dir.path(), 2).await;
    let unmarked = add(&s, dir.path(), 3).await;
    let invalid = s
        .call(Command::ControlSelection {
            request_id: Uuid::new_v4(),
            action: Act::Cancel,
            targets: vec![target(&a), target(&a)],
        })
        .await;
    assert!(matches!(invalid,Reply::Error(p) if p.code=="invalid_selection"));
    assert_eq!(inspect(&s, a.id).await.state, JobState::Held);
    let started = group(&s, Act::Start, &[target(&b)]).await;
    assert_eq!(
        started.rows[0].result.as_ref().unwrap().state,
        JobState::Queued
    );
    let missing = Target {
        id: Uuid::new_v4(),
        revision: 1,
    };
    let cancelled = group(&s, Act::Cancel, &[target(&a), target(&b), missing]).await;
    assert_eq!(
        cancelled.rows[0].result.as_ref().unwrap().state,
        JobState::Cancelled
    );
    assert_eq!(
        cancelled.rows[1].result.as_ref().unwrap_err().code,
        "revision_conflict"
    );
    assert_eq!(
        cancelled.rows[2].result.as_ref().unwrap_err().code,
        "not_found"
    );
    let paused = group(&s, Act::Pause, &[target(&inspect(&s, b.id).await)]).await;
    assert_eq!(
        paused.rows[0].result.as_ref().unwrap().state,
        JobState::Paused
    );
    let resumed = group(&s, Act::Resume, &[target(&inspect(&s, b.id).await)]).await;
    assert_eq!(
        resumed.rows[0].result.as_ref().unwrap().state,
        JobState::Queued
    );
    s.call(Command::Shutdown).await;
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
    let store = Store::open(&path).unwrap();
    let (s, task) = Service::start(store.clone()).await.unwrap();
    for (original, expected) in [
        (a, JobState::Cancelled),
        (b, JobState::Queued),
        (unmarked, JobState::Held),
    ] {
        let current = inspect(&s, original.id).await;
        assert_eq!(current.state, expected);
        assert_eq!(current.generation, 0);
        if expected == JobState::Held {
            assert_eq!(current.revision, original.revision);
        }
        assert!(!current.destination.exists());
    }
    s.call(Command::Shutdown).await;
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}

#[tokio::test]
async fn failed_store_write_preserves_confirmed_prefix_and_does_not_attempt_remaining_targets() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.sqlite");
    let store = Store::open(&path).unwrap();
    let (s, task) = Service::start(store.clone()).await.unwrap();
    let a = add(&s, dir.path(), 1).await;
    let b = add(&s, dir.path(), 2).await;
    let c = add(&s, dir.path(), 3).await;
    {
        let db = rusqlite::Connection::open(&path).unwrap();
        db.execute_batch(&format!("CREATE TRIGGER qa_reject_selected BEFORE UPDATE OF record ON jobs WHEN NEW.id='{}' BEGIN SELECT RAISE(ABORT,'injected selected write failure'); END;",b.id)).unwrap();
    }
    let report = group(&s, Act::Cancel, &[target(&a), target(&b), target(&c)]).await;
    assert_eq!(
        report.rows[0].result.as_ref().unwrap().state,
        JobState::Cancelled
    );
    assert_eq!(
        report.rows[1].result.as_ref().unwrap_err().code,
        "selection_row_uncertain"
    );
    assert_eq!(
        report.rows[2].result.as_ref().unwrap_err().code,
        "selection_not_attempted"
    );
    assert_eq!(inspect(&s, a.id).await.state, JobState::Cancelled);
    assert_eq!(inspect(&s, b.id).await.state, JobState::Held);
    assert_eq!(inspect(&s, c.id).await.revision, c.revision);
    s.call(Command::Shutdown).await;
    task.await.unwrap().unwrap();
    store.close().await.unwrap();
}
