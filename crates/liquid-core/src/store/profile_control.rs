//! Fixed-size durable profile gate and provenance, independent of Job JSON.
use super::*;
use liquid_protocol::profile_control::{ProfileControl, ProfileControlAction, ProfileControlPhase};

pub(super) const CONTROL_LOGICAL_BYTES: u64 = 76 + 64 * 68;
const SLOTS: usize = 64;
const NIL: &str = "00000000-0000-0000-0000-000000000000";
const EMPTY: i64 = 0;
const PENDING: i64 = 1;
const PAUSED: i64 = 2;
const PUBLISHING: i64 = 3;
const CONTINUED: i64 = 4;
const SKIPPED: i64 = 5;
// An individual stop owns the intention, but its worker/publication must still
// cross the barrier. This member can never be resumed by ContinueProfile.
const DECLINED_PENDING: i64 = 6;

#[derive(Clone, Copy, Debug)]
pub struct ProfileOwner {
    pub id: Uuid,
    pub generation: u64,
    pub revision: u64,
    pub publishing: bool,
    pub individually_stopping: bool,
}

#[derive(Clone, Copy)]
struct Slot {
    slot: i64,
    id: Uuid,
    generation: u64,
    revision: u64,
    phase: i64,
}

fn invalid() -> Problem {
    Problem::new(
        "profile_control_invalid",
        "La pausa del perfil no es coherente con sus registros durables",
        "Conserva el perfil y su copia; no se abre la admisión ni se descarta la procedencia automáticamente",
    )
}
fn conflict() -> Problem {
    Problem::new(
        "profile_control_conflict",
        "La política de pausa del perfil cambió",
        "Actualiza su revisión y conserva la misma solicitud si su respuesta se perdió",
    )
}
fn integer(value: u64) -> Result<i64, Problem> {
    i64::try_from(value).map_err(|_| invalid())
}
fn unsigned(value: i64) -> Result<u64, Problem> {
    u64::try_from(value).map_err(|_| invalid())
}
fn canonical(value: &str) -> Result<Uuid, Problem> {
    let id = Uuid::parse_str(value).map_err(|_| invalid())?;
    if id.to_string() != value {
        return Err(invalid());
    }
    Ok(id)
}

/// Called once before fresh accounting initialization or its migration delta.
/// Every integer is non-null/eight logical bytes and each UUID is36 UTF-8 bytes.
pub(super) fn create(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    tx.execute_batch(
        "CREATE TABLE profile_control(
          id INTEGER PRIMARY KEY CHECK(id=1),
          revision INTEGER NOT NULL CHECK(typeof(revision)='integer' AND revision>=0),
          epoch INTEGER NOT NULL CHECK(typeof(epoch)='integer' AND epoch>=0 AND epoch<=revision),
          gate INTEGER NOT NULL CHECK(typeof(gate)='integer' AND gate IN(0,1)),
          action INTEGER NOT NULL CHECK(typeof(action)='integer' AND action IN(0,1,2)),
          request_id TEXT NOT NULL CHECK(typeof(request_id)='text' AND length(CAST(request_id AS BLOB))=36),
          CHECK((action=0 AND revision=0 AND epoch=0 AND gate=0 AND request_id='00000000-0000-0000-0000-000000000000')
            OR(action IN(1,2) AND revision>0 AND request_id<>'00000000-0000-0000-0000-000000000000')),
          CHECK(action<>1 OR(gate=1 AND epoch>0)),CHECK(action<>2 OR gate=0));
        CREATE TABLE profile_pause_slots(
          slot INTEGER PRIMARY KEY CHECK(slot>=0 AND slot<64),
          job_id TEXT NOT NULL CHECK(typeof(job_id)='text' AND length(CAST(job_id AS BLOB))=36),
          generation INTEGER NOT NULL CHECK(typeof(generation)='integer' AND generation>=0),
          revision INTEGER NOT NULL CHECK(typeof(revision)='integer' AND revision>=0),
          phase INTEGER NOT NULL CHECK(typeof(phase)='integer' AND phase BETWEEN 0 AND 6),
          CHECK(phase<>0 OR(job_id='00000000-0000-0000-0000-000000000000' AND generation=0 AND revision=0)),
          CHECK(phase=0 OR revision>0));
        CREATE UNIQUE INDEX profile_pause_member ON profile_pause_slots(job_id) WHERE phase<>0;
        INSERT INTO profile_control VALUES(1,0,0,0,0,'00000000-0000-0000-0000-000000000000');",
    )
    .map_err(|_| invalid())?;
    for slot in 0..SLOTS {
        tx.execute(
            "INSERT INTO profile_pause_slots VALUES(?1,?2,0,0,0)",
            params![i64::try_from(slot).map_err(|_| invalid())?, NIL],
        )
        .map_err(|_| invalid())?;
    }
    Ok(())
}

fn slots(connection: &Connection) -> Result<Vec<Slot>, Problem> {
    let mut statement = connection
        .prepare("SELECT slot,job_id,generation,revision,phase FROM profile_pause_slots ORDER BY slot LIMIT 65")
        .map_err(|_| invalid())?;
    let mut rows = statement.query([]).map_err(|_| invalid())?;
    let mut values = Vec::with_capacity(SLOTS);
    while let Some(row) = rows.next().map_err(|_| invalid())? {
        let slot: i64 = row.get(0).map_err(|_| invalid())?;
        let id: String = row.get(1).map_err(|_| invalid())?;
        let generation = unsigned(row.get(2).map_err(|_| invalid())?)?;
        let revision = unsigned(row.get(3).map_err(|_| invalid())?)?;
        let phase: i64 = row.get(4).map_err(|_| invalid())?;
        if slot != i64::try_from(values.len()).map_err(|_| invalid())?
            || !(EMPTY..=DECLINED_PENDING).contains(&phase)
            || (phase == EMPTY && (id != NIL || generation != 0 || revision != 0))
            || (phase != EMPTY && revision == 0)
            || values.len() == SLOTS
        {
            return Err(invalid());
        }
        values.push(Slot {
            slot,
            id: canonical(&id)?,
            generation,
            revision,
            phase,
        });
    }
    if values.len() != SLOTS {
        return Err(invalid());
    }
    Ok(values)
}

pub(super) fn read(connection: &Connection) -> Result<ProfileControl, Problem> {
    let count: i64 = connection
        .query_row("SELECT COUNT(*) FROM profile_control", [], |row| row.get(0))
        .map_err(|_| invalid())?;
    if count != 1 {
        return Err(invalid());
    }
    let (revision, epoch, gate, action, request): (i64, i64, i64, i64, String) = connection
        .query_row(
            "SELECT revision,epoch,gate,action,request_id FROM profile_control WHERE id=1",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .map_err(|_| invalid())?;
    let request = canonical(&request)?;
    if !(0..=1).contains(&gate) || !(0..=2).contains(&action) {
        return Err(invalid());
    }
    let mut state = ProfileControl {
        revision: unsigned(revision)?,
        epoch: unsigned(epoch)?,
        admission_paused: gate == 1,
        phase: ProfileControlPhase::Running,
        cohort_total: 0,
        pending: 0,
        paused: 0,
        skipped: 0,
        continued: 0,
        request_id: (!request.is_nil()).then_some(request),
        action: match action {
            0 => None,
            1 => Some(ProfileControlAction::Pause),
            2 => Some(ProfileControlAction::Continue),
            _ => return Err(invalid()),
        },
    };
    for slot in slots(connection)? {
        if slot.phase != EMPTY {
            state.cohort_total += 1;
        }
        match slot.phase {
            EMPTY => (),
            PENDING | PUBLISHING | DECLINED_PENDING => state.pending += 1,
            PAUSED => state.paused += 1,
            SKIPPED => state.skipped += 1,
            CONTINUED => state.continued += 1,
            _ => return Err(invalid()),
        }
    }
    state.phase = if !state.admission_paused {
        ProfileControlPhase::Running
    } else if state.pending != 0 {
        ProfileControlPhase::Pausing
    } else {
        ProfileControlPhase::Paused
    };
    state.validate().map_err(|_| invalid())?;
    Ok(state)
}

fn replay(
    current: &ProfileControl,
    request: Uuid,
    expected: u64,
    action: ProfileControlAction,
) -> Result<bool, Problem> {
    if request.is_nil() {
        return Err(invalid());
    }
    if current.request_id == Some(request) {
        return if current.matches_operation(request, action, expected) {
            Ok(true)
        } else {
            Err(conflict())
        };
    }
    if current.revision != expected {
        return Err(conflict());
    }
    Ok(false)
}

#[cfg(test)]
pub(super) fn pause(
    connection: &mut Connection,
    request: Uuid,
    expected: u64,
    owners: Vec<ProfileOwner>,
) -> Result<ProfileControl, Problem> {
    pause_at(
        connection,
        request,
        expected,
        owners,
        crate::clock::utc_now_ms()?,
    )
}

pub(super) fn pause_at(
    connection: &mut Connection,
    request: Uuid,
    expected: u64,
    owners: Vec<ProfileOwner>,
    now_ms: i64,
) -> Result<ProfileControl, Problem> {
    let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
    super::schedule::guard_manual(&tx, request)?;
    let current = read(&tx)?;
    if replay(&current, request, expected, ProfileControlAction::Pause)? {
        return Ok(current);
    }
    let result = pause_in_tx(&tx, request, expected, owners)?;
    super::schedule::manual_override(&tx, now_ms)?;
    tx.commit()?;
    Ok(result)
}

/// Shared atomic primitive. The caller owns acceptance, provenance and commit.
pub(super) fn pause_in_tx(
    tx: &rusqlite::Transaction<'_>,
    request: Uuid,
    expected: u64,
    owners: Vec<ProfileOwner>,
) -> Result<ProfileControl, Problem> {
    let current = read(tx)?;
    if replay(&current, request, expected, ProfileControlAction::Pause)? {
        return Ok(current);
    }
    let revision = integer(current.revision.checked_add(1).ok_or_else(invalid)?)?;
    let mut epoch = current.epoch;
    if !current.admission_paused {
        epoch = epoch.checked_add(1).ok_or_else(invalid)?;
        if owners.len() > SLOTS {
            return Err(invalid());
        }
        let mut ids = std::collections::HashSet::with_capacity(owners.len());
        for owner in &owners {
            if owner.revision == 0 || !ids.insert(owner.id) {
                return Err(invalid());
            }
            let head: Option<(String, i64, i64)> = tx
                .query_row(
                    "SELECT state,generation,revision FROM job_catalog WHERE job_id=?1",
                    [owner.id.to_string()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()
                .map_err(|_| invalid())?;
            let Some((state, generation, revision)) = head else {
                return Err(conflict());
            };
            let valid_state = match (owner.publishing, owner.individually_stopping) {
                (false, true) => matches!(state.as_str(), "pausing" | "cancelling"),
                (true, false) => state == "finalizing",
                (false, false) => state == "transferring",
                (true, true) => false,
            };
            if !valid_state
                || generation != integer(owner.generation)?
                || revision != integer(owner.revision)?
            {
                return Err(conflict());
            }
        }
        tx.execute(
            "UPDATE profile_pause_slots SET job_id=?1,generation=0,revision=0,phase=0",
            [NIL],
        )
        .map_err(|_| invalid())?;
        for (slot, owner) in owners.iter().enumerate() {
            tx.execute("UPDATE profile_pause_slots SET job_id=?2,generation=?3,revision=?4,phase=?5 WHERE slot=?1",
                params![i64::try_from(slot).map_err(|_| invalid())?,owner.id.to_string(),integer(owner.generation)?,integer(owner.revision)?,if owner.individually_stopping { DECLINED_PENDING } else if owner.publishing { PUBLISHING } else { PENDING }])
                .map_err(|_| invalid())?;
        }
    }
    tx.execute(
        "UPDATE profile_control SET revision=?1,epoch=?2,gate=1,action=1,request_id=?3 WHERE id=1",
        params![revision, integer(epoch)?, request.to_string()],
    )
    .map_err(|_| invalid())?;
    read(tx)
}

#[cfg(test)]
pub(super) fn continue_profile(
    connection: &mut Connection,
    request: Uuid,
    expected: u64,
) -> Result<ProfileControl, Problem> {
    continue_at(connection, request, expected, crate::clock::utc_now_ms()?)
}

pub(super) fn continue_at(
    connection: &mut Connection,
    request: Uuid,
    expected: u64,
    now_ms: i64,
) -> Result<ProfileControl, Problem> {
    let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
    super::schedule::guard_manual(&tx, request)?;
    let current = read(&tx)?;
    if replay(&current, request, expected, ProfileControlAction::Continue)? {
        return Ok(current);
    }
    let result = continue_in_tx(&tx, request, expected)?;
    super::schedule::manual_override(&tx, now_ms)?;
    tx.commit()?;
    Ok(result)
}

pub(super) fn continue_in_tx(
    tx: &rusqlite::Transaction<'_>,
    request: Uuid,
    expected: u64,
) -> Result<ProfileControl, Problem> {
    let current = read(tx)?;
    if replay(&current, request, expected, ProfileControlAction::Continue)? {
        return Ok(current);
    }
    if current.pending != 0 {
        return Err(Problem::new(
            "profile_pause_pending",
            "Hay transferencias o publicaciones que aún están cerrando",
            "Espera su barrera; la admisión permanece detenida y no se reinicia ningún archivo",
        ));
    }
    let revision = integer(current.revision.checked_add(1).ok_or_else(invalid)?)?;
    let mut order = library::max_enqueue_order(tx)?;
    let live_order: i64 = tx
        .query_row(
            "SELECT COALESCE(MAX(enqueue_order),0) FROM job_catalog",
            [],
            |row| row.get(0),
        )
        .map_err(|_| invalid())?;
    order = order.max(unsigned(live_order)?);
    for slot in slots(tx)? {
        if slot.phase != PAUSED {
            continue;
        }
        // Exactly one bounded private record is retained per iteration.
        let record = library::retained(tx, slot.id)?;
        let Some(RetainedJob::Job(mut record)) = record else {
            set_phase(tx, slot, SKIPPED, slot.revision)?;
            continue;
        };
        if record.job.generation != slot.generation
            || record.job.revision != slot.revision
            || !matches!(record.job.state, JobState::Paused | JobState::Interrupted)
            || !record.job.resumable
        {
            set_phase(tx, slot, SKIPPED, slot.revision)?;
            continue;
        }
        record.job.revision = record.job.revision.checked_add(1).ok_or_else(invalid)?;
        order = order
            .checked_add(1)
            .filter(|value| *value <= i64::MAX as u64)
            .ok_or_else(invalid)?;
        record.job.placement.order = order;
        record.job.state = JobState::Queued;
        record.job.problem = None;
        record.job.metrics = liquid_protocol::TransferMetrics::default();
        record.resume_pending = record.checkpoint.is_some();
        // Mark first so the common writer's observe hook ignores this durable
        // Continue operation. Any later error rolls back every slot/job/gate.
        set_phase(tx, slot, CONTINUED, record.job.revision)?;
        write_job_policy(tx, &record, false, false)?;
        append_event(tx, &record.job)?;
    }
    tx.execute(
        "UPDATE profile_control SET revision=?1,epoch=?2,gate=0,action=2,request_id=?3 WHERE id=1",
        params![revision, integer(current.epoch)?, request.to_string()],
    )
    .map_err(|_| invalid())?;
    read(tx)
}

fn set_phase(
    connection: &Connection,
    slot: Slot,
    phase: i64,
    revision: u64,
) -> Result<(), Problem> {
    if connection.execute("UPDATE profile_pause_slots SET phase=?2,revision=?3 WHERE slot=?1 AND job_id=?4 AND generation=?5 AND revision=?6 AND phase=?7",
        params![slot.slot,phase,integer(revision)?,slot.id.to_string(),integer(slot.generation)?,integer(slot.revision)?,slot.phase])
        .map_err(|_| invalid())? != 1 { return Err(invalid()); }
    Ok(())
}

/// Manual controls win even when their Job transition is an idempotent no-op.
/// Policy revision identifies requests, so this progress does not advance it.
pub(super) fn forget(connection: &mut Connection, id: Uuid) -> Result<ProfileControl, Problem> {
    let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
    tx.execute(
        "UPDATE profile_pause_slots SET phase=CASE WHEN phase=2 THEN ?2 ELSE ?3 END WHERE job_id=?1 AND phase IN(1,2,3)",
        params![id.to_string(), SKIPPED, DECLINED_PENDING],
    )
    .map_err(|_| invalid())?;
    let result = read(&tx)?;
    tx.commit()?;
    Ok(result)
}

/// Called by the common Job writer in its existing budget transaction, after
/// catalog sync. Checkpoint writes with the same control revision are harmless.
pub(super) fn observe(tx: &rusqlite::Transaction<'_>, record: &StoredJob) -> Result<(), Problem> {
    let member = member(tx, record.job.id)?;
    let Some(slot) = member else {
        return Ok(());
    };
    if record.job.generation < slot.generation
        || (record.job.generation == slot.generation && record.job.revision < slot.revision)
    {
        return Ok(()); // An older worker never consumes newer provenance.
    }
    let next = slot.revision.checked_add(1);
    let same = record.job.generation == slot.generation && record.job.revision == slot.revision;
    let advances = record.job.generation == slot.generation && Some(record.job.revision) == next;
    let phase = match slot.phase {
        PENDING
            if same && matches!(record.job.state, JobState::Transferring | JobState::Pausing) =>
        {
            return Ok(());
        }
        PENDING if advances && record.job.state == JobState::Pausing => PENDING,
        PENDING if advances && record.job.state == JobState::Cancelling => DECLINED_PENDING,
        PENDING
            if advances && matches!(record.job.state, JobState::Paused | JobState::Interrupted) =>
        {
            PAUSED
        }
        PENDING if advances && record.job.state == JobState::Finalizing => PUBLISHING,
        PUBLISHING if same && record.job.state == JobState::Finalizing => return Ok(()),
        PUBLISHING if advances && record.job.state == JobState::Finalizing => PUBLISHING,
        PAUSED if same && matches!(record.job.state, JobState::Paused | JobState::Interrupted) => {
            return Ok(());
        }
        DECLINED_PENDING
            if (same || advances)
                && matches!(
                    record.job.state,
                    JobState::Transferring
                        | JobState::Pausing
                        | JobState::Cancelling
                        | JobState::Finalizing
                ) =>
        {
            if same {
                return Ok(());
            }
            DECLINED_PENDING
        }
        DECLINED_PENDING
            if advances
                && matches!(
                    record.job.state,
                    JobState::Paused
                        | JobState::Interrupted
                        | JobState::Failed
                        | JobState::Cancelled
                        | JobState::Completed
                ) =>
        {
            SKIPPED
        }
        // Do not infer a completed barrier from an unrelated revision/state.
        DECLINED_PENDING => return Err(invalid()),
        _ => SKIPPED,
    };
    set_phase(tx, slot, phase, record.job.revision)
}

// Hot Job writes use the bounded unique-member lookup, not a64-slot scan.
fn member(connection: &Connection, id: Uuid) -> Result<Option<Slot>, Problem> {
    let mut statement = connection.prepare(
        "SELECT slot,job_id,generation,revision,phase FROM profile_pause_slots WHERE job_id=?1 AND phase<>0 AND phase IN(1,2,3,6) LIMIT 2")
        .map_err(|_| invalid())?;
    let mut rows = statement.query([id.to_string()]).map_err(|_| invalid())?;
    let Some(row) = rows.next().map_err(|_| invalid())? else {
        return Ok(None);
    };
    let slot = Slot {
        slot: row.get(0).map_err(|_| invalid())?,
        id: canonical(&row.get::<_, String>(1).map_err(|_| invalid())?)?,
        generation: unsigned(row.get(2).map_err(|_| invalid())?)?,
        revision: unsigned(row.get(3).map_err(|_| invalid())?)?,
        phase: row.get(4).map_err(|_| invalid())?,
    };
    if !(0..64).contains(&slot.slot)
        || slot.id != id
        || slot.revision == 0
        || !matches!(slot.phase, PENDING | PAUSED | PUBLISHING | DECLINED_PENDING)
        || rows.next().map_err(|_| invalid())?.is_some()
    {
        return Err(invalid());
    }
    Ok(Some(slot))
}

pub(super) fn validate(connection: &Connection) -> Result<(), Problem> {
    read(connection)?;
    for slot in slots(connection)? {
        if !matches!(slot.phase, PENDING | PAUSED | PUBLISHING | DECLINED_PENDING) {
            continue;
        }
        let head: Option<(String, i64, i64)> = connection
            .query_row(
                "SELECT state,generation,revision FROM job_catalog WHERE job_id=?1",
                [slot.id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|_| invalid())?;
        let Some((state, generation, revision)) = head else {
            return Err(invalid());
        };
        if unsigned(generation)? != slot.generation
            || unsigned(revision)? != slot.revision
            || match slot.phase {
                PENDING => !matches!(state.as_str(), "transferring" | "pausing"),
                PUBLISHING => state != "finalizing",
                PAUSED => !matches!(state.as_str(), "paused" | "interrupted"),
                DECLINED_PENDING => !matches!(
                    state.as_str(),
                    "transferring" | "pausing" | "cancelling" | "finalizing"
                ),
                _ => true,
            }
        {
            return Err(invalid());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::types::ValueRef;

    // Independent original-cell oracle: no Table::cost or metadata formula
    // from the accounting implementation participates in this measurement.
    fn cell_bytes(connection: &Connection, table: &str) -> (usize, u64) {
        let mut statement = connection
            .prepare(&format!("SELECT * FROM {table}"))
            .unwrap();
        let columns = statement.column_count();
        let mut rows = statement.query([]).unwrap();
        let mut count = 0;
        let mut bytes = 0;
        while let Some(row) = rows.next().unwrap() {
            count += 1;
            for column in 0..columns {
                bytes += match row.get_ref(column).unwrap() {
                    ValueRef::Null => 0,
                    ValueRef::Integer(_) => 8,
                    ValueRef::Text(value) => u64::try_from(value.len()).unwrap(),
                    _ => panic!("Unexpected control-cell SQL type"),
                };
            }
        }
        (count, bytes)
    }

    #[test]
    fn fixed_original_control_cells_charge4428_without_width_growth() {
        let mut connection = Connection::open_in_memory().unwrap();
        let tx = connection.transaction().unwrap();
        create(&tx).unwrap();
        tx.commit().unwrap();
        assert_eq!(read(&connection).unwrap(), ProfileControl::default());
        assert_eq!(cell_bytes(&connection, "profile_control"), (1, 76));
        assert_eq!(cell_bytes(&connection, "profile_pause_slots"), (64, 4352));
        assert_eq!(76 + 4352, CONTROL_LOGICAL_BYTES);
        connection
            .execute(
                "UPDATE profile_control SET revision=1,epoch=1,gate=1,action=1,request_id=?1",
                [Uuid::new_v4().to_string()],
            )
            .unwrap();
        for slot in 0..64 {
            connection.execute("UPDATE profile_pause_slots SET job_id=?2,generation=?3,revision=?4,phase=1 WHERE slot=?1",
                params![slot,Uuid::new_v4().to_string(),i64::MAX-1,i64::MAX]).unwrap();
        }
        let pending = read(&connection).unwrap();
        assert_eq!((pending.cohort_total, pending.pending), (64, 64));
        connection
            .execute("UPDATE profile_pause_slots SET phase=2", [])
            .unwrap();
        assert_eq!(
            read(&connection).unwrap().phase,
            ProfileControlPhase::Paused
        );
        connection
            .execute("UPDATE profile_pause_slots SET phase=5", [])
            .unwrap();
        connection
            .execute(
                "UPDATE profile_control SET revision=2,gate=0,action=2,request_id=?1",
                [Uuid::new_v4().to_string()],
            )
            .unwrap();
        let running = read(&connection).unwrap();
        assert_eq!(
            (running.pending, running.skipped, running.revision),
            (0, 64, 2)
        );
        assert_eq!(cell_bytes(&connection, "profile_control"), (1, 76));
        assert_eq!(cell_bytes(&connection, "profile_pause_slots"), (64, 4352));
    }

    // Metadata-only Store fixture: real encoders, catalog, budget and SQLite
    // transitions, but no HTTP or disk-writer barrier is simulated as passed.
    fn metadata_owner(connection: &mut Connection) -> StoredJob {
        let record = super::super::tests::sample();
        let Output::Saved(record, _) = execute(
            connection,
            Operation::Insert {
                record,
                key: Uuid::new_v4(),
                fingerprint: "profile-barrier-metadata-fixture".into(),
            },
        )
        .unwrap() else {
            panic!("Expected durable fixture insertion");
        };
        let mut record = *record;
        record.job.generation += 1;
        record.job.revision += 1;
        record.job.state = JobState::Transferring;
        // Deliberately resumable metadata makes accidental global resume
        // observable; no actual download checkpoint is claimed by this test.
        record.job.resumable = true;
        budget::admit(connection, record).unwrap().0
    }

    #[test]
    fn manual_decline_keeps_pending_until_the_simulated_finished_transition() {
        let dir = tempfile::tempdir().unwrap();
        let mut connection = open_database(&dir.path().join("state.sqlite")).unwrap();
        let mut record = metadata_owner(&mut connection);
        let request = Uuid::new_v4();
        let control = pause(
            &mut connection,
            request,
            0,
            vec![ProfileOwner {
                id: record.job.id,
                generation: record.job.generation,
                revision: record.job.revision,
                publishing: false,
                individually_stopping: false,
            }],
        )
        .unwrap();
        assert_eq!((control.pending, control.skipped), (1, 0));
        assert!(replay(&control, request, 0, ProfileControlAction::Pause).unwrap());
        assert!(replay(&control, request, 1, ProfileControlAction::Pause).unwrap());
        assert!(replay(&control, request, 100, ProfileControlAction::Pause).is_err());
        record.job.state = JobState::Pausing;
        record.job.revision += 1;
        update_record(&mut connection, record.clone(), true).unwrap();
        let declined = forget(&mut connection, record.job.id).unwrap();
        assert_eq!(declined.phase, ProfileControlPhase::Pausing);
        assert_eq!(
            (declined.pending, declined.paused, declined.skipped),
            (1, 0, 0)
        );
        assert_eq!(
            member(&connection, record.job.id).unwrap().unwrap().phase,
            DECLINED_PENDING
        );
        validate(&connection).unwrap();
        assert_eq!(
            continue_profile(&mut connection, Uuid::new_v4(), 1)
                .unwrap_err()
                .code,
            "profile_pause_pending"
        );
        // Only the real worker's Finished path may perform this transition in
        // product. Engine tests separately hold an actual write barrier open.
        record.job.state = JobState::Paused;
        record.job.revision += 1;
        update_record(&mut connection, record.clone(), true).unwrap();
        budget::release_execution(&mut connection, record.job.id, record.job.generation).unwrap();
        let done = read(&connection).unwrap();
        assert_eq!(
            (done.pending, done.paused, done.skipped, done.revision),
            (0, 0, 1, 1)
        );
        let continued = continue_profile(&mut connection, Uuid::new_v4(), 1).unwrap();
        assert_eq!((continued.continued, continued.skipped), (0, 1));
        assert_eq!(
            library::retained(&connection, record.job.id)
                .unwrap()
                .unwrap()
                .as_job()
                .unwrap()
                .job
                .state,
            JobState::Paused
        );
        assert_eq!(
            cell_bytes(&connection, "profile_control").1
                + cell_bytes(&connection, "profile_pause_slots").1,
            CONTROL_LOGICAL_BYTES
        );
    }

    #[test]
    fn preexisting_individual_stops_are_pending_barriers_without_global_resume() {
        for stopping in [JobState::Pausing, JobState::Cancelling] {
            let dir = tempfile::tempdir().unwrap();
            let mut connection = open_database(&dir.path().join("state.sqlite")).unwrap();
            let mut record = metadata_owner(&mut connection);
            record.job.state = stopping.clone();
            record.job.revision += 1;
            update_record(&mut connection, record.clone(), true).unwrap();
            let paused = pause(
                &mut connection,
                Uuid::new_v4(),
                0,
                vec![ProfileOwner {
                    id: record.job.id,
                    generation: record.job.generation,
                    revision: record.job.revision,
                    publishing: false,
                    individually_stopping: true,
                }],
            )
            .unwrap();
            assert_eq!(paused.phase, ProfileControlPhase::Pausing);
            assert_eq!((paused.pending, paused.skipped), (1, 0));
            assert_eq!(
                member(&connection, record.job.id).unwrap().unwrap().phase,
                DECLINED_PENDING
            );
            validate(&connection).unwrap();
            // A checkpoint of the same control revision cannot end the barrier.
            update_record(&mut connection, record.clone(), true).unwrap();
            assert_eq!(read(&connection).unwrap().pending, 1);
            record.job.state = if stopping == JobState::Pausing {
                JobState::Paused
            } else {
                JobState::Cancelled
            };
            record.job.revision += 1;
            update_record(&mut connection, record.clone(), true).unwrap();
            budget::release_execution(&mut connection, record.job.id, record.job.generation)
                .unwrap();
            let done = read(&connection).unwrap();
            assert_eq!((done.pending, done.paused, done.skipped), (0, 0, 1));
            let continued = continue_profile(&mut connection, Uuid::new_v4(), 1).unwrap();
            assert_eq!((continued.continued, continued.skipped), (0, 1));
            assert_eq!(
                library::retained(&connection, record.job.id)
                    .unwrap()
                    .unwrap()
                    .as_job()
                    .unwrap()
                    .job
                    .state,
                record.job.state
            );
        }
    }
}
