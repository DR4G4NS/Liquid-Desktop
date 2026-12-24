//! One preallocated, billed policy cell. Calendar calculations are pure and
//! profile effects share this SQLite transaction; no transfer bytes live here.
use super::*;
use liquid_protocol::{
    ProfileControl, ScheduleChange, ScheduleEdgeKind, SchedulePause, SchedulePreview,
    ScheduleRequest, ScheduleResult, ScheduleState,
};
use rusqlite::Transaction;

pub(super) const LOGICAL_BYTES: u64 = 2056;
const RECORD_BYTES: usize = 2048;

fn invalid() -> Problem {
    Problem::new(
        "schedule_state_invalid",
        "El registro durable de programación no es coherente",
        "Conserva el perfil y su copia previa; no se reemplaza automáticamente el horario",
    )
}

fn conflict() -> Problem {
    Problem::new(
        "schedule_conflict",
        "El horario o la intención cambió desde la última observación",
        "Consulta el mismo perfil y conserva el borrador antes de enviar una solicitud nueva",
    )
}

fn stale_preview() -> Problem {
    Problem::new(
        "schedule_preview_stale",
        "La vista previa ya no corresponde al horario, al perfil o a sus datos de zona",
        "Conserva el horario y revisa una vista previa nueva antes de activarlo",
    )
}

fn encode(state: &ScheduleState) -> Result<Vec<u8>, Problem> {
    state.validate_structural()?;
    let mut bytes = serde_json::to_vec(state).map_err(|_| invalid())?;
    if bytes.len() > RECORD_BYTES {
        return Err(invalid());
    }
    bytes.resize(RECORD_BYTES, b' ');
    Ok(bytes)
}

pub(super) fn create(tx: &Transaction<'_>) -> Result<(), Problem> {
    tx.execute_batch(
        "CREATE TABLE schedule_state(
      id INTEGER PRIMARY KEY CHECK(id=1),
      record BLOB NOT NULL CHECK(typeof(record)='blob' AND length(record)=2048));",
    )
    .map_err(|_| invalid())?;
    tx.execute(
        "INSERT INTO schedule_state(id,record) VALUES(1,?1)",
        [encode(&ScheduleState::default())?],
    )
    .map_err(|_| invalid())?;
    Ok(())
}

pub(super) fn read(connection: &Connection) -> Result<ScheduleState, Problem> {
    let count: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM(SELECT 1 FROM schedule_state LIMIT 2)",
            [],
            |row| row.get(0),
        )
        .map_err(|_| invalid())?;
    if count != 1 {
        return Err(invalid());
    }
    // CASE caps the value BEFORE Vec allocation, even if a corrupted fixture
    // bypassed the schema CHECK. A second unconstrained SELECT would race.
    let bytes: Option<Vec<u8>> = connection.query_row(
        "SELECT CASE WHEN typeof(record)='blob' AND length(record)=2048 THEN record ELSE NULL END FROM schedule_state WHERE id=1",
        [], |row| row.get(0),
    ).map_err(|_| invalid())?;
    let bytes = bytes.ok_or_else(invalid)?;
    if bytes.len() != RECORD_BYTES {
        return Err(invalid());
    }
    let state: ScheduleState = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    state.validate_structural()?;
    Ok(state)
}

pub(super) fn validate(connection: &Connection) -> Result<(), Problem> {
    read(connection).map(|_| ())
}

pub(super) fn write(tx: &Transaction<'_>, state: &ScheduleState) -> Result<(), Problem> {
    if tx
        .execute(
            "UPDATE schedule_state SET record=?1 WHERE id=1",
            [encode(state)?],
        )
        .map_err(|_| invalid())?
        != 1
    {
        return Err(invalid());
    }
    Ok(())
}

fn replay(
    state: &ScheduleState,
    request: Uuid,
    expected: u64,
    change: &ScheduleChange,
) -> Result<bool, Problem> {
    if let Some(previous) = &state.last_request
        && previous.request_id == request
    {
        return if previous.expected_revision == expected
            && previous.action == change.action()
            && previous.intent_digest == change.digest(expected)
        {
            Ok(true)
        } else {
            Err(conflict())
        };
    }
    if request.is_nil() || state.revision != expected {
        return Err(conflict());
    }
    Ok(false)
}

fn owner_limit(owners: &[ProfileOwner]) -> Result<(), Problem> {
    if owners.len() > 64 {
        return Err(Problem::new(
            "schedule_owner_limit",
            "La cohorte del horario excede 64 propietarios",
            "Conserva el estado del perfil y espera a que el daemon reconcilie sus propietarios activos",
        ));
    }
    Ok(())
}

fn clear_runtime(state: &mut ScheduleState) {
    state.watermark = None;
    state.owned_pause = None;
    state.override_until_ms = None;
    // Keep the last automatic nonce across Save/Disable/Remove: a client must
    // not turn the current automatic ProfileControl receipt into manual replay.
}

pub(super) fn mutate(
    connection: &mut Connection,
    request: Uuid,
    expected: u64,
    change: ScheduleChange,
    owners: Vec<ProfileOwner>,
    now_ms: i64,
) -> Result<ScheduleState, Problem> {
    change.validate_structural()?;
    let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
    let mut state = read(&tx)?;
    // Exact receipt reconciliation precedes every clock, provider and preview
    // check. An acknowledged Enable can be replayed after runtime progress.
    if replay(&state, request, expected, &change)? {
        return Ok(state);
    }
    owner_limit(&owners)?;
    let next_revision = state
        .revision
        .checked_add(1)
        .filter(|value| *value <= i64::MAX as u64)
        .ok_or_else(invalid)?;
    let receipt = ScheduleRequest {
        request_id: request,
        action: change.action(),
        expected_revision: expected,
        intent_digest: change.digest(expected),
    };
    let mut activation = None;
    match change {
        ScheduleChange::Save { spec } => {
            let forecast = crate::calendar::preview(request, spec.clone(), now_ms, 4)?;
            state.spec = Some(spec);
            state.enabled = false;
            state.tzdb_version = forecast.tzdb_version;
            state.tzdb_sha256 = forecast.tzdb_sha256;
            clear_runtime(&mut state);
            state.last_result = ScheduleResult::Saved;
        }
        ScheduleChange::Enable {
            expected_profile_revision,
            preview_stamp,
        } => {
            let spec = state.spec.clone().ok_or_else(stale_preview)?;
            let forecast = crate::calendar::preview(request, spec, now_ms, 4)?;
            let profile = profile_control::read(&tx)?;
            if profile.revision != expected_profile_revision
                || forecast.stamp != preview_stamp
                || forecast.tzdb_version != state.tzdb_version
                || forecast.tzdb_sha256 != state.tzdb_sha256
            {
                return Err(stale_preview());
            }
            if !state.enabled {
                clear_runtime(&mut state);
            }
            state.enabled = true;
            activation = Some(forecast);
        }
        ScheduleChange::Disable => {
            state.enabled = false;
            clear_runtime(&mut state);
            state.last_result = ScheduleResult::Disabled;
        }
        ScheduleChange::Remove => {
            state.spec = None;
            state.enabled = false;
            state.tzdb_version.clear();
            state.tzdb_sha256.clear();
            clear_runtime(&mut state);
            state.last_result = ScheduleResult::Removed;
        }
    }
    state.revision = next_revision;
    state.last_request = Some(receipt);
    if let Some(forecast) = activation {
        apply(&tx, &mut state, owners, now_ms, Some(forecast))?;
    }
    write(&tx, &state)?;
    tx.commit()?;
    Ok(state)
}

pub(super) fn reconcile(
    connection: &mut Connection,
    owners: Vec<ProfileOwner>,
    now_ms: i64,
) -> Result<ScheduleState, Problem> {
    owner_limit(&owners)?;
    let observed = read(connection)?;
    // The unconfigured/default path avoids an ordinary-budget aggregate scan.
    if !observed.enabled {
        return Ok(observed);
    }
    let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
    let before = read(&tx)?;
    let mut state = before.clone();
    if state.enabled {
        apply(&tx, &mut state, owners, now_ms, None)?;
    }
    state.validate_progress_from(&before)?;
    if state != before {
        write(&tx, &state)?;
    }
    tx.commit()?;
    Ok(state)
}

fn apply(
    tx: &budget::BudgetTx<'_>,
    state: &mut ScheduleState,
    owners: Vec<ProfileOwner>,
    now_ms: i64,
    activation: Option<SchedulePreview>,
) -> Result<(), Problem> {
    let forecast = if let Some(forecast) = activation {
        forecast
    } else {
        let spec = state.spec.clone().ok_or_else(invalid)?;
        match crate::calendar::preview(Uuid::new_v4(), spec, now_ms, 1) {
            Ok(forecast) => forecast,
            Err(_) => {
                // Pure-calendar errors mean data/zone/clock needs review, not
                // permission to keep using a previous or host-based forecast.
                state.last_result = ScheduleResult::NeedsReview;
                return Ok(());
            }
        }
    };
    if forecast.tzdb_version != state.tzdb_version || forecast.tzdb_sha256 != state.tzdb_sha256 {
        state.last_result = ScheduleResult::NeedsReview;
        return Ok(());
    }
    let latest = forecast.current.last_transition;
    let fresh_edge = match &state.watermark {
        Some(previous) if latest.at_ms < previous.at_ms => {
            state.last_result = ScheduleResult::ClockBehind;
            return Ok(());
        }
        Some(previous) if latest.at_ms == previous.at_ms => {
            if latest != *previous {
                state.last_result = ScheduleResult::NeedsReview;
                return Ok(());
            }
            false
        }
        _ => true,
    };
    if fresh_edge {
        state.watermark = Some(latest.clone());
    }
    if let Some(until) = state.override_until_ms {
        if now_ms < until {
            state.last_result = ScheduleResult::ManualOverride;
            return Ok(());
        }
        state.override_until_ms = None;
    }
    let profile = profile_control::read(tx)?;
    if state
        .owned_pause
        .as_ref()
        .is_some_and(|owner| !owner.matches_profile(&profile))
    {
        state.owned_pause = None;
    }
    match latest.kind {
        ScheduleEdgeKind::Close => {
            if profile.admission_paused {
                state.last_result = if state.owned_pause.is_some() {
                    if profile.pending > 0 {
                        ScheduleResult::WaitingBarrier
                    } else {
                        ScheduleResult::Paused
                    }
                } else {
                    ScheduleResult::SkippedManual
                };
            } else if fresh_edge {
                let request = Uuid::new_v4();
                let paused = profile_control::pause_in_tx(tx, request, profile.revision, owners)?;
                state.owned_pause = Some(SchedulePause {
                    request_id: request,
                    profile_revision: paused.revision,
                    epoch: paused.epoch,
                });
                state.last_effect_request_id = Some(request);
                state.last_result = if paused.pending > 0 {
                    ScheduleResult::WaitingBarrier
                } else {
                    ScheduleResult::Paused
                };
            } else {
                // A consumed Close is never recaptured after a manual opening,
                // even if the civil clock has moved backwards and recovered.
                state.last_result = ScheduleResult::SkippedManual;
            }
        }
        ScheduleEdgeKind::Open => {
            if state.owned_pause.is_none() {
                if !fresh_edge
                    && state.last_result == ScheduleResult::Continued
                    && !profile.admission_paused
                {
                    return Ok(());
                }
                state.last_result = if profile.admission_paused {
                    ScheduleResult::SkippedManual
                } else {
                    ScheduleResult::Idle
                };
            } else if profile.pending > 0 {
                state.last_result = ScheduleResult::WaitingBarrier;
            } else {
                continue_owned(tx, state, &profile)?;
            }
        }
    }
    Ok(())
}

fn continue_owned(
    tx: &budget::BudgetTx<'_>,
    state: &mut ScheduleState,
    profile: &ProfileControl,
) -> Result<(), Problem> {
    tx.execute_batch("SAVEPOINT liquid_schedule_continue")
        .map_err(|_| invalid())?;
    let request = Uuid::new_v4();
    let result =
        profile_control::continue_in_tx(tx, request, profile.revision).and_then(|control| {
            tx.check()?;
            Ok(control)
        });
    match result {
        Ok(_) => {
            tx.execute_batch("RELEASE liquid_schedule_continue")
                .map_err(|_| invalid())?;
            state.owned_pause = None;
            state.last_effect_request_id = Some(request);
            state.last_result = ScheduleResult::Continued;
        }
        Err(error) if error.code == "storage_quota_exceeded" => {
            tx.execute_batch(
                "ROLLBACK TO liquid_schedule_continue; RELEASE liquid_schedule_continue",
            )
            .map_err(|_| invalid())?;
            state.last_result = ScheduleResult::DeferredQuota;
        }
        Err(error) => return Err(error),
    }
    Ok(())
}

/// Prevent a public manual command from adopting the scheduler's current
/// automatic receipt as an idempotent manual replay without its override hook.
pub(super) fn guard_manual(tx: &Transaction<'_>, request: Uuid) -> Result<(), Problem> {
    let state = read(tx)?;
    if state.last_effect_request_id == Some(request)
        && profile_control::read(tx)?.request_id == Some(request)
    {
        return Err(Problem::new(
            "schedule_automatic_request_conflict",
            "La solicitud pertenece al último efecto automático del horario",
            "Consulta el perfil y usa una solicitud manual nueva para cambiar su control",
        ));
    }
    Ok(())
}

pub(super) fn manual_override(tx: &Transaction<'_>, now_ms: i64) -> Result<(), Problem> {
    let before = read(tx)?;
    if !before.enabled {
        return Ok(());
    }
    let mut state = before.clone();
    state.owned_pause = None;
    state.override_until_ms = None;
    let forecast = state
        .spec
        .clone()
        .and_then(|spec| crate::calendar::preview(Uuid::new_v4(), spec, now_ms, 1).ok());
    match forecast {
        Some(forecast)
            if forecast.tzdb_version == state.tzdb_version
                && forecast.tzdb_sha256 == state.tzdb_sha256 =>
        {
            state.override_until_ms = Some(forecast.next[0].at_ms);
            state.last_result = ScheduleResult::ManualOverride;
        }
        _ => state.last_result = ScheduleResult::NeedsReview,
    }
    // Clock/provider errors cannot roll back a user's manual Pause/Continue.
    // SQL/invalid state errors still propagate and roll back the outer intent.
    state.validate_progress_from(&before)?;
    if state != before {
        write(tx, &state)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{FoldPolicy, GapPolicy, MisfirePolicy, WeeklySchedule};

    fn spec() -> WeeklySchedule {
        WeeklySchedule {
            days: 127,
            start_minute: 540,
            end_minute: 600,
            zone: "Etc/UTC".into(),
            gap: GapPolicy::SkipWindow,
            fold: FoldPolicy::Earlier,
            misfire: MisfirePolicy::ReconcileLatest,
        }
    }
    fn now(text: &str) -> i64 {
        text.parse::<jiff::Timestamp>().unwrap().as_millisecond()
    }
    fn database() -> (tempfile::TempDir, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let connection = open_database(&dir.path().join("state.sqlite")).unwrap();
        (dir, connection)
    }
    fn enable(
        connection: &mut Connection,
        owners: Vec<ProfileOwner>,
    ) -> (Uuid, ScheduleChange, ScheduleState) {
        let time = now("2026-11-01T12:00:00Z");
        mutate(
            connection,
            Uuid::new_v4(),
            0,
            ScheduleChange::Save { spec: spec() },
            Vec::new(),
            time,
        )
        .unwrap();
        let forecast = crate::calendar::preview(Uuid::new_v4(), spec(), time, 4).unwrap();
        let change = ScheduleChange::Enable {
            expected_profile_revision: profile_control::read(connection).unwrap().revision,
            preview_stamp: forecast.stamp,
        };
        let request = Uuid::new_v4();
        let state = mutate(connection, request, 1, change.clone(), owners, time).unwrap();
        (request, change, state)
    }

    #[test]
    fn padded_cell_has_constant2056_logical_bytes_and_rejects_oversized_corruption() {
        let mut connection = Connection::open_in_memory().unwrap();
        let tx = connection.transaction().unwrap();
        create(&tx).unwrap();
        tx.commit().unwrap();
        assert_eq!(read(&connection).unwrap(), ScheduleState::default());
        let measured: (String, i64, i64) = connection
            .query_row(
                "SELECT typeof(record),length(record),8+length(record)FROM schedule_state",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(measured, ("blob".into(), 2048, LOGICAL_BYTES as i64));
        connection.execute_batch("PRAGMA ignore_check_constraints=ON; UPDATE schedule_state SET record=zeroblob(2049);").unwrap();
        assert!(read(&connection).is_err());
        assert!(validate(&connection).is_err());
    }

    #[test]
    fn automatic_empty_cohort_is_atomic_and_replay_precedes_invalid_clock() {
        let (_dir, mut connection) = database();
        let (request, change, enabled) = enable(&mut connection, Vec::new());
        assert_eq!(enabled.last_result, ScheduleResult::Paused);
        assert!(enabled.owned_pause.is_some());
        let profile = profile_control::read(&connection).unwrap();
        assert!(profile.admission_paused && profile.pending == 0);
        let continued =
            reconcile(&mut connection, Vec::new(), now("2026-11-02T09:30:00Z")).unwrap();
        assert_eq!(continued.last_result, ScheduleResult::Continued);
        assert_eq!(continued.revision, enabled.revision);
        assert!(continued.owned_pause.is_none());
        assert!(!profile_control::read(&connection).unwrap().admission_paused);
        assert_eq!(
            mutate(&mut connection, request, 1, change, Vec::new(), i64::MAX).unwrap(),
            continued
        );
        assert!(
            mutate(
                &mut connection,
                request,
                1,
                ScheduleChange::Disable,
                Vec::new(),
                0
            )
            .is_err()
        );
        usage::validate(&mut connection).unwrap();
    }

    #[test]
    fn manual_override_excludes_automatic_provenance_and_replays_do_not_extend_it() {
        let (_dir, mut connection) = database();
        let (_, _, enabled) = enable(&mut connection, Vec::new());
        let automatic = enabled.last_effect_request_id.unwrap();
        assert!(profile_control::pause_at(&mut connection, automatic, 1, Vec::new(), 0).is_err());
        let manual = Uuid::new_v4();
        let time = now("2026-11-01T12:10:00Z");
        profile_control::pause_at(&mut connection, manual, 1, Vec::new(), time).unwrap();
        let overridden = read(&connection).unwrap();
        assert!(overridden.owned_pause.is_none());
        assert_eq!(overridden.last_result, ScheduleResult::ManualOverride);
        assert_eq!(
            overridden.override_until_ms,
            Some(now("2026-11-02T09:00:00Z"))
        );
        profile_control::pause_at(
            &mut connection,
            manual,
            1,
            Vec::new(),
            now("2026-11-02T10:30:00Z"),
        )
        .unwrap();
        assert_eq!(read(&connection).unwrap(), overridden);
        let open = reconcile(&mut connection, Vec::new(), now("2026-11-02T09:30:00Z")).unwrap();
        assert_eq!(open.last_result, ScheduleResult::SkippedManual);
        assert!(profile_control::read(&connection).unwrap().admission_paused);
        let removed = mutate(
            &mut connection,
            Uuid::new_v4(),
            open.revision,
            ScheduleChange::Remove,
            Vec::new(),
            time,
        )
        .unwrap();
        assert!(removed.spec.is_none());
        assert!(profile_control::read(&connection).unwrap().admission_paused);
    }

    #[test]
    fn remove_does_not_allow_adopting_the_current_automatic_nonce() {
        let (_dir, mut connection) = database();
        let (_, _, enabled) = enable(&mut connection, Vec::new());
        let nonce = enabled.last_effect_request_id.unwrap();
        let removed = mutate(
            &mut connection,
            Uuid::new_v4(),
            enabled.revision,
            ScheduleChange::Remove,
            Vec::new(),
            0,
        )
        .unwrap();
        assert_eq!(removed.last_effect_request_id, Some(nonce));
        assert!(profile_control::continue_at(&mut connection, nonce, 1, 0).is_err());
        assert!(profile_control::read(&connection).unwrap().admission_paused);
    }

    #[test]
    fn clock_rollback_keeps_watermark_and_never_replays_a_consumed_close() {
        let (_dir, mut connection) = database();
        let (_, _, enabled) = enable(&mut connection, Vec::new());
        let behind = reconcile(&mut connection, Vec::new(), now("2026-11-01T08:00:00Z")).unwrap();
        assert_eq!(behind.last_result, ScheduleResult::ClockBehind);
        assert_eq!(behind.watermark, enabled.watermark);
        assert_eq!(profile_control::read(&connection).unwrap().revision, 1);
        reconcile(&mut connection, Vec::new(), now("2026-11-02T09:30:00Z")).unwrap();
        let before = profile_control::read(&connection).unwrap();
        reconcile(&mut connection, Vec::new(), now("2026-11-01T12:00:00Z")).unwrap();
        assert_eq!(profile_control::read(&connection).unwrap(), before);
        assert!(!before.admission_paused);
    }

    #[test]
    fn stale_enable_and_data_mismatch_never_change_profile_control() {
        let (_dir, mut connection) = database();
        let time = now("2026-11-01T12:00:00Z");
        mutate(
            &mut connection,
            Uuid::new_v4(),
            0,
            ScheduleChange::Save { spec: spec() },
            Vec::new(),
            time,
        )
        .unwrap();
        let stale = ScheduleChange::Enable {
            expected_profile_revision: 0,
            preview_stamp: "0".repeat(64),
        };
        assert!(mutate(&mut connection, Uuid::new_v4(), 1, stale, Vec::new(), time).is_err());
        assert_eq!(
            profile_control::read(&connection).unwrap(),
            ProfileControl::default()
        );
        let mut state = read(&connection).unwrap();
        state.enabled = true;
        state.watermark = Some(
            crate::calendar::preview(Uuid::new_v4(), spec(), time, 1)
                .unwrap()
                .current
                .last_transition,
        );
        state.tzdb_sha256 = "0".repeat(64);
        let tx = connection.transaction().unwrap();
        write(&tx, &state).unwrap();
        tx.commit().unwrap();
        let review = reconcile(&mut connection, Vec::new(), time).unwrap();
        assert_eq!(review.last_result, ScheduleResult::NeedsReview);
        assert_eq!(
            profile_control::read(&connection).unwrap(),
            ProfileControl::default()
        );
        profile_control::pause_at(&mut connection, Uuid::new_v4(), 0, Vec::new(), i64::MAX)
            .unwrap();
        assert_eq!(
            read(&connection).unwrap().last_result,
            ScheduleResult::NeedsReview
        );
        assert!(profile_control::read(&connection).unwrap().admission_paused);
    }

    // Production SQLite encoders/catalog/reservations, but metadata-only Job
    // transitions: engine tests separately prove actual write/sync barriers.
    fn metadata_owner_revision_seven(connection: &mut Connection) -> StoredJob {
        let Output::Saved(record, _) = execute(
            connection,
            Operation::Insert {
                record: super::super::tests::sample(),
                key: Uuid::new_v4(),
                fingerprint: "schedule-quota-metadata-fixture".into(),
            },
        )
        .unwrap() else {
            panic!("Expected metadata fixture insertion");
        };
        let mut record = *record;
        record.job.generation += 1;
        record.job.revision += 1;
        record.job.state = JobState::Transferring;
        record.job.resumable = true;
        record = budget::admit(connection, record).unwrap().0;
        while record.job.revision < 7 {
            record.job.revision += 1;
            update_record(connection, record.clone(), false).unwrap();
        }
        record
    }

    fn job_cells(connection: &Connection) -> Vec<(String, String)> {
        connection
            .prepare("SELECT id,record FROM jobs ORDER BY id")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    }

    #[test]
    fn real_metadata_debt_rolls_back_all_four_resume_jobs_and_recovers_after_quota_change() {
        let (_dir, mut connection) = database();
        let mut records: Vec<_> = (0..4)
            .map(|_| metadata_owner_revision_seven(&mut connection))
            .collect();
        let owners = records
            .iter()
            .map(|record| ProfileOwner {
                id: record.job.id,
                generation: record.job.generation,
                revision: record.job.revision,
                publishing: false,
                individually_stopping: false,
            })
            .collect();
        let (_, _, enabled) = enable(&mut connection, owners);
        assert_eq!(enabled.last_result, ScheduleResult::WaitingBarrier);
        for record in &mut records {
            record.job.state = JobState::Pausing;
            record.job.revision = 8;
            update_record(&mut connection, record.clone(), true).unwrap();
            record.job.state = JobState::Paused;
            record.job.revision = 9;
            update_record(&mut connection, record.clone(), true).unwrap();
            budget::release_execution(&mut connection, record.job.id, record.job.generation)
                .unwrap();
        }
        let settled = reconcile(&mut connection, Vec::new(), now("2026-11-01T12:01:00Z")).unwrap();
        assert_eq!(settled.last_result, ScheduleResult::Paused);
        assert_eq!(settled.owned_pause, enabled.owned_pause);
        let mut quotas = budget::read_at(&connection).unwrap().quotas;
        quotas.job_json_bytes = 65536;
        budget::set_quotas(&mut connection, quotas, None).unwrap();
        let before_usage = usage::read_at(&connection).unwrap();
        let before_budget = budget::read_at(&connection).unwrap();
        assert!(before_usage.job_json_bytes + before_budget.reserved.job_json_bytes > 65536);
        let before_jobs = job_cells(&connection);
        let before_profile = profile_control::read(&connection).unwrap();
        let event_cursor: i64 = connection
            .query_row("SELECT COALESCE(MAX(sequence),0)FROM events", [], |row| {
                row.get(0)
            })
            .unwrap();
        let deferred = reconcile(&mut connection, Vec::new(), now("2026-11-02T09:30:00Z")).unwrap();
        assert_eq!(deferred.last_result, ScheduleResult::DeferredQuota);
        assert_eq!(deferred.revision, enabled.revision);
        assert_eq!(deferred.owned_pause, enabled.owned_pause);
        assert_eq!(job_cells(&connection), before_jobs);
        assert_eq!(profile_control::read(&connection).unwrap(), before_profile);
        assert_eq!(
            serde_json::to_value(budget::read_at(&connection).unwrap()).unwrap(),
            serde_json::to_value(before_budget).unwrap()
        );
        let after_usage = usage::read_at(&connection).unwrap();
        assert_eq!(after_usage.job_json_bytes, before_usage.job_json_bytes);
        assert_eq!(after_usage.event_bytes, before_usage.event_bytes);
        let after_cursor: i64 = connection
            .query_row("SELECT COALESCE(MAX(sequence),0)FROM events", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(after_cursor, event_cursor);
        budget::validate(&mut connection).unwrap();
        usage::validate(&mut connection).unwrap();
        budget::set_quotas(
            &mut connection,
            liquid_protocol::storage::StorageQuotas::default(),
            None,
        )
        .unwrap();
        let continued =
            reconcile(&mut connection, Vec::new(), now("2026-11-02T09:31:00Z")).unwrap();
        assert_eq!(continued.last_result, ScheduleResult::Continued);
        assert_eq!(profile_control::read(&connection).unwrap().continued, 4);
        for record in &records {
            let (state, revision): (String, i64) = connection
                .query_row(
                    "SELECT state,revision FROM job_catalog WHERE job_id=?1",
                    [record.job.id.to_string()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .unwrap();
            assert_eq!((state, revision), ("queued".into(), 10));
        }
    }

    #[test]
    fn maximum_typed_scalar_width_and_longest_real_zone_fit_the_fixed_record() {
        let (_dir, mut connection) = database();
        let (_, _, mut state) = enable(&mut connection, Vec::new());
        let mut longest = spec();
        longest.zone = "America/Argentina/ComodRivadavia".into();
        let forecast = crate::calendar::preview(
            Uuid::new_v4(),
            longest.clone(),
            now("9999-12-15T12:00:00Z"),
            4,
        )
        .unwrap();
        state.spec = Some(longest);
        state.watermark = Some(forecast.current.last_transition);
        state.revision = i64::MAX as u64;
        state.last_request.as_mut().unwrap().expected_revision = state.revision - 1;
        let owner = state.owned_pause.as_mut().unwrap();
        owner.profile_revision = i64::MAX as u64;
        owner.epoch = i64::MAX as u64;
        state.last_result = ScheduleResult::WaitingBarrier;
        // This is a serialization-width envelope, not a claimed execution of
        // 2^63 commands or a live paused worker with these synthetic counters.
        state.validate_structural().unwrap();
        assert!(serde_json::to_vec(&state).unwrap().len() < RECORD_BYTES);
        let encoded = encode(&state).unwrap();
        assert_eq!(encoded.len(), RECORD_BYTES);
        let tx = connection.transaction().unwrap();
        write(&tx, &state).unwrap();
        tx.commit().unwrap();
        assert_eq!(read(&connection).unwrap(), state);
        let logical: i64 = connection
            .query_row("SELECT 8+length(record)FROM schedule_state", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(logical, LOGICAL_BYTES as i64);
    }
}
