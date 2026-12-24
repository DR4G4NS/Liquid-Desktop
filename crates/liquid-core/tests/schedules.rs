//! Controlled civil time drives the real daemon, HTTP engine, files and SQLite.
//! This tests reconciliation, not physical suspend or the system clock service.
#![cfg(feature = "bench-fixtures")]
mod support;
use liquid_core::{engine::Engine, service::Service, store::Store};
use liquid_protocol::{
    Command, FoldPolicy, GapPolicy, GlobalLimits, Job, JobState, MisfirePolicy, Reply,
    ScheduleChange, SchedulePreview, ScheduleResult, ScheduleState, StartMode, TransferMode,
    TransferPolicy, Uuid, WeeklySchedule,
};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};
use tokio::time::{sleep, timeout};

const REFERENCE: &str = "27d70f4f8c646b4857888c1a9acf33dd9eb46473bcc6f1b0e5de5e07551ac222";
fn ms(value: &str) -> i64 {
    value.parse::<jiff::Timestamp>().unwrap().as_millisecond()
}
fn spec() -> WeeklySchedule {
    WeeklySchedule {
        days: 127,
        start_minute: 721,
        end_minute: 722,
        zone: "UTC".into(),
        gap: GapPolicy::SkipWindow,
        fold: FoldPolicy::Earlier,
        misfire: MisfirePolicy::ReconcileLatest,
    }
}
fn job(reply: Reply) -> Job {
    match reply {
        Reply::Job(value) => value,
        other => panic!("Job: {other:?}"),
    }
}
fn state(reply: Reply) -> ScheduleState {
    match reply {
        Reply::Schedule(value) => value,
        other => panic!("Schedule: {other:?}"),
    }
}
async fn current(service: &Service) -> ScheduleState {
    state(service.call(Command::GetSchedule).await)
}
async fn update(service: &Service, expected: u64, change: ScheduleChange) -> ScheduleState {
    state(
        service
            .call(Command::UpdateSchedule {
                request_id: Uuid::new_v4(),
                expected_revision: expected,
                change,
            })
            .await,
    )
}
async fn preview(service: &Service) -> SchedulePreview {
    match service
        .call(Command::PreviewSchedule {
            request_id: Uuid::new_v4(),
            spec: spec(),
            limit: 4,
        })
        .await
    {
        Reply::SchedulePreview(value) => value,
        other => panic!("Preview: {other:?}"),
    }
}
async fn configure(service: &Service) -> ScheduleState {
    let saved = update(service, 0, ScheduleChange::Save { spec: spec() }).await;
    assert!(!saved.enabled);
    let forecast = preview(service).await;
    let control = match service.call(Command::GetProfileControl).await {
        Reply::ProfileControl(value) => value,
        other => panic!("Control: {other:?}"),
    };
    update(
        service,
        saved.revision,
        ScheduleChange::Enable {
            expected_profile_revision: control.revision,
            preview_stamp: forecast.stamp,
        },
    )
    .await
}
fn add(url: &str, destination: &Path, mode: StartMode) -> Command {
    Command::Add {
        url: url.into(),
        destination: destination.into(),
        start_mode: mode,
        idempotency_key: Uuid::new_v4(),
        expected_sha256: Some(REFERENCE.into()),
        policy: TransferPolicy {
            mode: TransferMode::Sequential,
            bytes_per_second: Some(512 * 1024),
            ..Default::default()
        },
    }
}
async fn wait_job(service: &Service, id: Uuid, predicate: impl Fn(&Job) -> bool) -> Job {
    timeout(Duration::from_secs(20), async {
        loop {
            let value = job(service.call(Command::Inspect { id }).await);
            if predicate(&value) {
                return value;
            }
            assert!(
                !matches!(value.state, JobState::Failed | JobState::Cancelled),
                "{value:?}"
            );
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("bounded real transfer wait")
}
async fn wait_state(
    service: &Service,
    predicate: impl Fn(&ScheduleState) -> bool,
) -> ScheduleState {
    timeout(Duration::from_secs(10), async {
        loop {
            let value = current(service).await;
            if predicate(&value) {
                return value;
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("bounded scheduling wait")
}
async fn stop(
    service: &Service,
    task: tokio::task::JoinHandle<Result<(), liquid_protocol::Problem>>,
) {
    assert!(matches!(
        service.call(Command::Shutdown).await,
        Reply::Accepted
    ));
    timeout(Duration::from_secs(15), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn scheduled_http_pause_survives_restart_and_resumes_only_its_own_cohort() {
    let fixture = support::Fixture::start(1024 * 1024).await;
    let directory = tempfile::tempdir().unwrap();
    let database = directory.path().join("state.sqlite");
    let clock = Arc::new(AtomicI64::new(ms("2026-11-02T12:01:30Z")));
    let store = Store::open(&database).unwrap();
    let (service, task) =
        Service::start_with_test_clock(store.clone(), Engine::new().unwrap(), clock.clone())
            .await
            .unwrap();
    assert!(matches!(
        service
            .call(Command::SetLimits {
                limits: GlobalLimits {
                    active_jobs: 1,
                    ..Default::default()
                },
                expected_revision: 0
            })
            .await,
        Reply::Limits { .. }
    ));
    assert!(configure(&service).await.enabled);
    let first = job(service
        .call(add(
            &fixture.url,
            &directory.path().join("first.bin"),
            StartMode::Immediate,
        ))
        .await);
    let manual = job(service
        .call(add(
            &fixture.url,
            &directory.path().join("manual.bin"),
            StartMode::Immediate,
        ))
        .await);
    let manual = job(service
        .call(Command::Pause {
            id: manual.id,
            expected_revision: Some(manual.revision),
        })
        .await);
    assert_eq!(manual.state, JobState::Paused);
    let held = job(service
        .call(add(
            &fixture.url,
            &directory.path().join("held.bin"),
            StartMode::Held,
        ))
        .await);
    wait_job(&service, first.id, |value| {
        value.received >= 65_536 && value.received < 1024 * 1024
    })
    .await;
    clock.store(ms("2026-11-02T12:02:05Z"), Ordering::SeqCst);
    let paused = wait_state(&service, |value| {
        value.last_result == ScheduleResult::Paused
    })
    .await;
    assert!(paused.owned_pause.is_some());
    let first_partial = wait_job(&service, first.id, |value| value.state == JobState::Paused).await;
    assert!(
        first_partial.resumable
            && first_partial.durable_bytes >= 65_536
            && first_partial.durable_bytes < 1024 * 1024
    );
    let queued = job(service
        .call(add(
            &fixture.url,
            &directory.path().join("queued.bin"),
            StartMode::Immediate,
        ))
        .await);
    let request_count = fixture.requests.lock().unwrap().len();
    stop(&service, task).await;
    store.close().await.unwrap();
    let store = Store::open(&database).unwrap();
    let (service, task) =
        Service::start_with_test_clock(store.clone(), Engine::new().unwrap(), clock.clone())
            .await
            .unwrap();
    // The daemon reconciles the stored gate before admitting any queued job.
    sleep(Duration::from_millis(300)).await;
    assert_eq!(fixture.requests.lock().unwrap().len(), request_count);
    assert_eq!(
        job(service.call(Command::Inspect { id: queued.id }).await).generation,
        0
    );
    clock.store(ms("2026-11-03T12:01:30Z"), Ordering::SeqCst);
    wait_state(&service, |value| {
        value.last_result == ScheduleResult::Continued
    })
    .await;
    for value in [&first, &queued] {
        let complete = wait_job(&service, value.id, |value| {
            value.state == JobState::Completed
        })
        .await;
        assert_eq!(
            complete.verification,
            liquid_protocol::Verification::Matched
        );
        let bytes = std::fs::read(&complete.destination).unwrap();
        assert_eq!(bytes, support::payload(0, 1024 * 1024));
    }
    assert_eq!(
        job(service.call(Command::Inspect { id: manual.id }).await).state,
        JobState::Paused
    );
    assert_eq!(
        job(service.call(Command::Inspect { id: held.id }).await).state,
        JobState::Held
    );
    assert!(!directory.path().join("manual.bin").exists());
    assert!(!directory.path().join("held.bin").exists());
    assert!(fixture.requests.lock().unwrap().iter().any(|request| {
        let lower = request.to_ascii_lowercase();
        lower.contains(&format!("range: bytes={}-", first_partial.durable_bytes))
            && lower.contains("if-range: \"v1\"")
    }));
    stop(&service, task).await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn manual_profile_pause_wins_at_the_next_opening_and_disabling_never_continues() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let clock = Arc::new(AtomicI64::new(ms("2026-11-02T12:02:05Z")));
    let (service, task) =
        Service::start_with_test_clock(store.clone(), Engine::new().unwrap(), clock.clone())
            .await
            .unwrap();
    let configured = configure(&service).await;
    assert!(configured.owned_pause.is_some());
    let control = match service.call(Command::GetProfileControl).await {
        Reply::ProfileControl(value) => value,
        other => panic!("{other:?}"),
    };
    let manual = Command::PauseProfile {
        request_id: Uuid::new_v4(),
        expected_revision: control.revision,
    };
    let receipt = match service.call(manual.clone()).await {
        Reply::ProfileControl(value) => value,
        other => panic!("{other:?}"),
    };
    let overridden = current(&service).await;
    assert!(overridden.owned_pause.is_none());
    assert_eq!(
        overridden.override_until_ms,
        Some(ms("2026-11-03T12:01:00Z"))
    );
    service.call(manual).await;
    assert_eq!(
        current(&service).await.override_until_ms,
        overridden.override_until_ms
    );
    clock.store(ms("2026-11-03T12:01:30Z"), Ordering::SeqCst);
    wait_state(&service, |value| {
        value.last_result == ScheduleResult::SkippedManual
    })
    .await;
    assert!(
        matches!(service.call(Command::GetProfileControl).await, Reply::ProfileControl(value) if value == receipt && value.admission_paused)
    );
    let disabled = update(&service, configured.revision, ScheduleChange::Disable).await;
    assert!(!disabled.enabled);
    update(&service, disabled.revision, ScheduleChange::Remove).await;
    assert!(
        matches!(service.call(Command::GetProfileControl).await, Reply::ProfileControl(value) if value == receipt)
    );
    stop(&service, task).await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn activating_with_a_preview_from_before_the_boundary_changes_neither_policy_nor_gate() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(&directory.path().join("state.sqlite")).unwrap();
    let clock = Arc::new(AtomicI64::new(ms("2026-11-02T12:01:30Z")));
    let (service, task) =
        Service::start_with_test_clock(store.clone(), Engine::new().unwrap(), clock.clone())
            .await
            .unwrap();
    let saved = update(&service, 0, ScheduleChange::Save { spec: spec() }).await;
    let old = preview(&service).await;
    clock.store(ms("2026-11-02T12:02:05Z"), Ordering::SeqCst);
    assert!(matches!(
        service
            .call(Command::UpdateSchedule {
                request_id: Uuid::new_v4(),
                expected_revision: saved.revision,
                change: ScheduleChange::Enable {
                    expected_profile_revision: 0,
                    preview_stamp: old.stamp
                }
            })
            .await,
        Reply::Error(_)
    ));
    assert_eq!(current(&service).await, saved);
    assert!(
        matches!(service.call(Command::GetProfileControl).await, Reply::ProfileControl(value) if value == Default::default())
    );
    stop(&service, task).await;
    store.close().await.unwrap();
}

#[tokio::test]
async fn a_failure_after_atomic_activation_is_indeterminate_and_recovers_with_the_gate_closed() {
    let fixture = support::Fixture::start(1024 * 1024).await;
    let directory = tempfile::tempdir().unwrap();
    let database = directory.path().join("state.sqlite");
    let store = Store::open(&database).unwrap();
    let clock = Arc::new(AtomicI64::new(ms("2026-11-02T12:02:05Z")));
    let (service, task) =
        Service::start_with_test_clock(store.clone(), Engine::new().unwrap(), clock.clone())
            .await
            .unwrap();
    let added = job(service
        .call(add(
            &fixture.url,
            &directory.path().join("partial.bin"),
            StartMode::Immediate,
        ))
        .await);
    wait_job(&service, added.id, |value| {
        value.received >= 65_536 && value.received < 1024 * 1024
    })
    .await;
    let saved = update(&service, 0, ScheduleChange::Save { spec: spec() }).await;
    let forecast = preview(&service).await;
    // This fault is after the gate/policy acceptance transaction and before
    // the daemon's separate stop write. It leaves ordinary final writes valid.
    let injection = rusqlite::Connection::open(&database).unwrap();
    injection
        .execute_batch(
            "CREATE TRIGGER schedule_test_abort_stop BEFORE UPDATE OF record ON jobs
        WHEN json_extract(NEW.record,'$.job.state')='pausing'
        BEGIN SELECT RAISE(ABORT,'test post-activation stop'); END;",
        )
        .unwrap();
    let request_id = Uuid::new_v4();
    let change = ScheduleChange::Enable {
        expected_profile_revision: 0,
        preview_stamp: forecast.stamp,
    };
    let response = service
        .call(Command::UpdateSchedule {
            request_id,
            expected_revision: saved.revision,
            change: change.clone(),
        })
        .await;
    assert!(matches!(response, Reply::Error(problem) if problem.code == "schedule_indeterminate"));
    let accepted = store.schedule().await.unwrap();
    assert!(accepted.matches_update(request_id, saved.revision, &change));
    assert!(accepted.owned_pause.is_some() && accepted.enabled);
    assert!(store.profile_control().await.unwrap().admission_paused);
    timeout(Duration::from_secs(15), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    injection
        .execute_batch("DROP TRIGGER schedule_test_abort_stop")
        .unwrap();
    drop(injection);
    store.close().await.unwrap();
    let store = Store::open(&database).unwrap();
    let (service, task) =
        Service::start_with_test_clock(store.clone(), Engine::new().unwrap(), clock)
            .await
            .unwrap();
    let reconciled = wait_state(&service, |value| {
        value.last_result == ScheduleResult::Paused
    })
    .await;
    assert!(reconciled.matches_update(request_id, saved.revision, &change));
    let partial = job(service.call(Command::Inspect { id: added.id }).await);
    assert!(matches!(
        partial.state,
        JobState::Paused | JobState::Interrupted
    ));
    assert!(partial.durable_bytes >= 65_536 && partial.durable_bytes < 1024 * 1024);
    assert!(!directory.path().join("partial.bin").exists());
    assert!(
        matches!(service.call(Command::GetProfileControl).await, Reply::ProfileControl(value) if value.admission_paused && value.pending == 0)
    );
    stop(&service, task).await;
    store.close().await.unwrap();
}
