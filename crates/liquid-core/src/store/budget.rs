//! Durable logical commitments. A reservation is already part of the quota;
//! consuming it moves bytes from reserved to used without increasing either
//! pool's commitment. It is not physical disk space.
use super::*;
use liquid_protocol::storage::{StorageAmounts, StorageBudget, StorageQuotas, StorageUsage};
use std::ops::Deref;

pub(super) const QUIESCE: u64 = 16 * 1024;
const ACCEPT_METADATA: u64 = 64 * 1024;
const INTENT: u64 = 2 * 1024;
const MAX_QUOTA: u64 = 1024 * 1024 * 1024 * 1024;

fn invalid() -> Problem {
    Problem::new(
        "storage_budget_invalid",
        "Las reservas locales no son coherentes",
        "Conserva el perfil y su copia previa; no se descartan reservas ni registros automáticamente",
    )
}
pub(super) fn exhausted() -> Problem {
    Problem::new(
        "storage_quota_exceeded",
        "El perfil no tiene margen lógico suficiente para esta operación",
        "Retira metadatos que ya no necesites o aumenta la cuota; aceptar requiere reservar el margen completo antes de preparar archivos o iniciar la red",
    )
}
fn number(value: i64) -> Result<u64, Problem> {
    u64::try_from(value).map_err(|_| invalid())
}
fn integer(value: u64) -> Result<i64, Problem> {
    i64::try_from(value).map_err(|_| invalid())
}
fn add(a: u64, b: u64) -> Result<u64, Problem> {
    a.checked_add(b)
        .filter(|n| *n <= i64::MAX as u64)
        .ok_or_else(invalid)
}
fn amounts(values: [u64; 4]) -> StorageAmounts {
    StorageAmounts {
        job_json_bytes: values[0],
        metadata_bytes: values[1],
        ledger_bytes: values[2],
        event_bytes: values[3],
    }
}
fn values(value: &StorageAmounts) -> [u64; 4] {
    [
        value.job_json_bytes,
        value.metadata_bytes,
        value.ledger_bytes,
        value.event_bytes,
    ]
}
fn used(value: &StorageUsage) -> [u64; 4] {
    [
        value.job_json_bytes,
        value.metadata_bytes,
        value.ledger_bytes,
        value.event_bytes,
    ]
}
fn ceilings(value: &StorageQuotas) -> [u64; 4] {
    [
        value.job_json_bytes,
        value.metadata_bytes,
        value.ledger_bytes,
        value.event_bytes,
    ]
}
fn commitment(usage: &StorageUsage, reserved: &StorageAmounts) -> Result<[u64; 4], Problem> {
    let a = used(usage);
    let b = values(reserved);
    Ok([
        add(a[0], b[0])?,
        add(a[1], b[1])?,
        add(a[2], b[2])?,
        add(a[3], b[3])?,
    ])
}
pub(super) fn create(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    tx.execute_batch("CREATE TABLE storage_quotas(
      id INTEGER PRIMARY KEY CHECK(id=1), revision INTEGER NOT NULL CHECK(revision>=0),
      job_json_bytes INTEGER NOT NULL CHECK(job_json_bytes BETWEEN 65536 AND 1099511627776),
      metadata_bytes INTEGER NOT NULL CHECK(metadata_bytes BETWEEN 65536 AND 1099511627776),
      ledger_bytes INTEGER NOT NULL CHECK(ledger_bytes BETWEEN 65536 AND 1099511627776),
      event_bytes INTEGER NOT NULL CHECK(event_bytes BETWEEN 65536 AND 1099511627776),
      pending_key TEXT, pending_json INTEGER NOT NULL CHECK(pending_json>=0),
      pending_metadata INTEGER NOT NULL CHECK(pending_metadata>=0),
      CHECK((pending_key IS NULL AND pending_json=0 AND pending_metadata=0) OR
            (length(pending_key)=36 AND (pending_json>0 OR pending_metadata>0))));
      CREATE TABLE storage_reservations(
      job_id TEXT PRIMARY KEY NOT NULL REFERENCES jobs(id),
      normal_limit INTEGER NOT NULL CHECK(normal_limit>=524288),
      stop_limit INTEGER NOT NULL CHECK(stop_limit=normal_limit+16384 AND stop_limit<=8404992),
      generation INTEGER NOT NULL CHECK(generation>=0), owner_active INTEGER NOT NULL CHECK(owner_active IN(0,1)),
      quiesce_json INTEGER NOT NULL CHECK(quiesce_json BETWEEN 0 AND 16384),
      quiesce_metadata INTEGER NOT NULL CHECK(quiesce_metadata BETWEEN 0 AND 16384),
      owner_json INTEGER NOT NULL CHECK(owner_json>=0), owner_metadata INTEGER NOT NULL CHECK(owner_metadata BETWEEN 0 AND 16384),
      owner_ledger INTEGER NOT NULL CHECK(owner_ledger>=0), ledger_target INTEGER NOT NULL CHECK(ledger_target>=0),
      CHECK(owner_active=1 OR (owner_json=0 AND owner_metadata=0 AND owner_ledger=0 AND ledger_target=0)));"
    ).map_err(|_| invalid())?;
    let quota = StorageQuotas::default();
    tx.execute(
        "INSERT INTO storage_quotas VALUES(1,0,?1,?2,?3,?4,NULL,0,0)",
        params![
            integer(quota.job_json_bytes)?,
            integer(quota.metadata_bytes)?,
            integer(quota.ledger_bytes)?,
            integer(quota.event_bytes)?
        ],
    )
    .map_err(|_| invalid())?;
    // Original JSON is never reserialized to establish its fixed legacy limit.
    tx.execute(
        "INSERT INTO storage_reservations SELECT j.id,
       MAX(524288,length(CAST(j.record AS BLOB))),MAX(524288,length(CAST(j.record AS BLOB)))+16384,
       c.generation,0,16384,16384,0,0,0,0 FROM jobs j JOIN job_catalog c ON c.job_id=j.id
       WHERE NOT EXISTS(SELECT 1 FROM retired_jobs r WHERE r.id=j.id)",
        [],
    )
    .map_err(|_| invalid())?;
    Ok(())
}
pub(super) fn insert_job(
    tx: &rusqlite::Transaction<'_>,
    id: Uuid,
    generation: u64,
) -> Result<(), Problem> {
    tx.execute(
        "INSERT INTO storage_reservations VALUES(?1,524288,540672,?2,0,16384,16384,0,0,0,0)",
        params![id.to_string(), integer(generation)?],
    )
    .map_err(|_| invalid())?;
    Ok(())
}
pub(super) fn limits(connection: &Connection, id: Uuid) -> Result<(u64, u64), Problem> {
    let (normal, stop): (i64, i64) = connection
        .query_row(
            "SELECT normal_limit,stop_limit FROM storage_reservations WHERE job_id=?1",
            [id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| invalid())?;
    Ok((number(normal)?, number(stop)?))
}
pub(super) fn read_at(connection: &Connection) -> Result<StorageBudget, Problem> {
    let (revision,j,m,l,e,pj,pm,pending):(i64,i64,i64,i64,i64,i64,i64,i64)=connection.query_row("SELECT revision,job_json_bytes,metadata_bytes,ledger_bytes,event_bytes,pending_json,pending_metadata,pending_key IS NOT NULL FROM storage_quotas WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?))).map_err(|_|invalid())?;
    let (rj,rm,rl,active,legacy):(i64,i64,i64,i64,i64)=connection.query_row("SELECT COALESCE(SUM(quiesce_json+owner_json),0),COALESCE(SUM(quiesce_metadata+owner_metadata),0),COALESCE(SUM(owner_ledger),0),COALESCE(SUM(owner_active),0),COALESCE(SUM(normal_limit>524288),0) FROM storage_reservations",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).map_err(|_|invalid())?;
    let intents:i64=connection.query_row("SELECT COUNT(*) FROM requests r WHERE NOT EXISTS(SELECT 1 FROM request_intents i WHERE i.request_key=r.key) AND NOT EXISTS(SELECT 1 FROM retired_legacy i WHERE i.request_key=r.key)",[],|r|r.get(0)).map_err(|_|invalid())?;
    let intents = number(intents)?;
    let intent_bytes = intents.checked_mul(INTENT).ok_or_else(invalid)?;
    Ok(StorageBudget {
        quotas: StorageQuotas {
            job_json_bytes: number(j)?,
            metadata_bytes: number(m)?,
            ledger_bytes: number(l)?,
            event_bytes: number(e)?,
        },
        revision: number(revision)?,
        reserved: amounts([
            add(number(rj)?, number(pj)?)?,
            add(add(number(rm)?, number(pm)?)?, intent_bytes)?,
            number(rl)?,
            0,
        ]),
        active_reservations: number(active)?,
        pending_acceptances: number(pending)?,
        legacy_transition_records: number(legacy)?,
        legacy_intent_reservations: intents,
    })
}
pub(super) fn read(connection: &mut Connection) -> Result<StorageBudget, Problem> {
    let tx = connection.transaction().map_err(|_| invalid())?;
    let budget = read_at(&tx)?;
    commitment(&usage::read_at(&tx)?, &budget.reserved)?;
    tx.commit().map_err(|_| invalid())?;
    Ok(budget)
}
pub(super) fn validate(connection: &mut Connection) -> Result<(), Problem> {
    let tx = connection.transaction().map_err(|_| invalid())?;
    validate_at(&tx)?;
    tx.commit().map_err(|_| invalid())?;
    Ok(())
}
/// Read-only validation inside the caller's consistent SQLite snapshot.
pub(super) fn validate_at(connection: &Connection) -> Result<(), Problem> {
    let tx = connection;
    let invalid_rows:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM storage_reservations r LEFT JOIN job_catalog c ON c.job_id=r.job_id LEFT JOIN jobs j ON j.id=r.job_id WHERE c.job_id IS NULL OR j.id IS NULL OR r.generation!=c.generation OR r.normal_limit<524288 OR r.stop_limit!=r.normal_limit+16384 OR r.stop_limit>8404992 OR length(CAST(j.record AS BLOB))>r.stop_limit
OR r.quiesce_json<0 OR r.quiesce_json>16384 OR r.quiesce_metadata<0 OR r.quiesce_metadata>16384
OR r.quiesce_json+length(CAST(j.record AS BLOB))>r.stop_limit
OR r.owner_active NOT IN(0,1) OR r.owner_json<0 OR r.owner_metadata<0 OR r.owner_metadata>16384 OR r.owner_ledger<0 OR r.ledger_target<0
OR (r.owner_active=0 AND (r.owner_json!=0 OR r.owner_metadata!=0 OR r.owner_ledger!=0 OR r.ledger_target!=0))
OR (r.owner_active=1 AND (r.owner_json!=MAX(0,524288-length(CAST(j.record AS BLOB)))
OR r.owner_ledger+COALESCE((SELECT SUM(length(CAST(b.job_id AS BLOB))+length(CAST(b.sha256 AS BLOB))+24)FROM blocks b WHERE b.job_id=r.job_id AND b.generation=r.generation),0)+COALESCE((SELECT SUM(length(CAST(g.job_id AS BLOB))+24)FROM block_generations g WHERE g.job_id=r.job_id AND g.generation=r.generation),0)!=r.ledger_target))) OR EXISTS(SELECT 1 FROM job_catalog c WHERE NOT EXISTS(SELECT 1 FROM storage_reservations r WHERE r.job_id=c.job_id)) OR (SELECT COUNT(*) FROM storage_quotas)!=1",[],|r|r.get(0)).map_err(|_|invalid())?;
    if invalid_rows {
        return Err(invalid());
    }
    let budget = read_at(tx)?;
    commitment(&usage::read_at(tx)?, &budget.reserved)?;
    if ceilings(&budget.quotas)
        .into_iter()
        .any(|v| !(ACCEPT_METADATA..=MAX_QUOTA).contains(&v))
    {
        return Err(invalid());
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) enum Scope {
    Ordinary,
    Job {
        id: Uuid,
        generation: u64,
        quiescent: bool,
    },
}
/// Owns the only mutator commit. Helpers may borrow its SQL transaction, but
/// cannot move that borrowed transaction into rusqlite's unchecked commit.
pub(super) struct BudgetTx<'a> {
    tx: rusqlite::Transaction<'a>,
    before: [u64; 4],
    before_used: [u64; 4],
    scope: Scope,
}
impl<'a> Deref for BudgetTx<'a> {
    type Target = rusqlite::Transaction<'a>;
    fn deref(&self) -> &Self::Target {
        &self.tx
    }
}
impl<'a> BudgetTx<'a> {
    pub(super) fn new(connection: &'a mut Connection, scope: Scope) -> Result<Self, Problem> {
        let tx = connection.transaction().map_err(|_| store_error())?;
        let usage = usage::read_at(&tx)?;
        let before = commitment(&usage, &read_at(&tx)?.reserved)?;
        Ok(Self {
            tx,
            before,
            before_used: used(&usage),
            scope,
        })
    }
    pub(super) fn check(&self) -> Result<(), Problem> {
        check(&self.tx, self.before)
    }
    pub(super) fn commit(self) -> Result<(), Problem> {
        fund(&self.tx, self.scope, self.before_used)?;
        check(&self.tx, self.before)?;
        self.tx.commit().map_err(|_| store_error())
    }
}
fn check(tx: &Connection, before: [u64; 4]) -> Result<(), Problem> {
    let b = read_at(tx)?;
    let after = commitment(&usage::read_at(tx)?, &b.reserved)?;
    let limits = ceilings(&b.quotas);
    if (0..4).any(|i| after[i] > limits[i] && after[i] > before[i]) {
        return Err(exhausted());
    }
    Ok(())
}
// The private row follows the eight explicitly selected credit columns.
type ReservationCreditRow = (i64, i64, i64, i64, i64, i64, i64, i64);

fn fund(tx: &Connection, scope: Scope, before: [u64; 4]) -> Result<(), Problem> {
    let Scope::Job {
        id,
        generation,
        quiescent,
    } = scope
    else {
        return Ok(());
    };
    let old:Option<ReservationCreditRow>=tx.query_row("SELECT generation,owner_active,quiesce_json,quiesce_metadata,owner_json,owner_metadata,owner_ledger,ledger_target FROM storage_reservations WHERE job_id=?1",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?))).optional().map_err(|_|invalid())?;
    let Some((g, active, qj, qm, oj, om, ol, target)) = old else {
        return Ok(());
    };
    if number(g)? != generation {
        return Err(invalid());
    }
    let after = used(&usage::read_at(tx)?);
    let mut qj = number(qj)?;
    let mut qm = number(qm)?;
    let mut oj = number(oj)?;
    let mut om = number(om)?;
    let active = active == 1;
    let raw = library::raw_job_bytes(tx, id)?.ok_or_else(invalid)?;
    let owner_json_cap = if active {
        (liquid_protocol::storage::MAX_JOB_JSON_BYTES as u64).saturating_sub(raw)
    } else {
        0
    };
    for (index, owner, quiet, owner_cap) in [
        (0, &mut oj, &mut qj, owner_json_cap),
        (1, &mut om, &mut qm, if active { QUIESCE } else { 0 }),
    ] {
        if after[index] > before[index] {
            let mut debit = after[index] - before[index];
            // Ordinary edits of an idle job do not borrow protected credit.
            // Their positive delta is checked against the ordinary ceiling.
            if !active && !quiescent {
                continue;
            }
            if active {
                let n = debit.min(*owner);
                *owner -= n;
                debit -= n;
            }
            if quiescent {
                let n = debit.min(*quiet);
                *quiet -= n;
                debit -= n;
            }
            if debit != 0 {
                return Err(exhausted());
            }
        } else {
            let mut refund = before[index] - after[index];
            let n = refund.min(owner_cap.saturating_sub(*owner));
            *owner = add(*owner, n)?;
            refund -= n;
            let n = refund.min(QUIESCE.saturating_sub(*quiet));
            *quiet = add(*quiet, n)?;
        }
    }
    let target = number(target)?;
    let ledger = ledger_used(tx, id, generation)?;
    let ol = if active {
        target.checked_sub(ledger).ok_or_else(exhausted)?
    } else {
        if after[2] > before[2] {
            return Err(exhausted());
        }
        number(ol)?
    };
    tx.execute("UPDATE storage_reservations SET quiesce_json=?2,quiesce_metadata=?3,owner_json=?4,owner_metadata=?5,owner_ledger=?6 WHERE job_id=?1 AND generation=?7",params![id.to_string(),integer(qj)?,integer(qm)?,integer(oj)?,integer(om)?,integer(ol)?,integer(generation)?]).map_err(|_|invalid())?;
    Ok(())
}

fn ledger_used(tx: &Connection, id: Uuid, generation: u64) -> Result<u64, Problem> {
    let n:i64=tx.query_row("SELECT COALESCE((SELECT SUM(length(CAST(job_id AS BLOB))+length(CAST(sha256 AS BLOB))+24) FROM blocks WHERE job_id=?1 AND generation=?2),0)+COALESCE((SELECT SUM(length(CAST(job_id AS BLOB))+24) FROM block_generations WHERE job_id=?1 AND generation=?2),0)",params![id.to_string(),integer(generation)?],|r|r.get(0)).map_err(|_|invalid())?;
    number(n)
}
pub(super) fn update_scope(
    tx: &Connection,
    record: &StoredJob,
    quiescent: bool,
) -> Result<Scope, Problem> {
    let (generation, active): (i64, i64) = tx
        .query_row(
            "SELECT generation,owner_active FROM storage_reservations WHERE job_id=?1",
            [record.job.id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| invalid())?;
    if number(generation)? != record.job.generation {
        return Err(invalid());
    }
    if quiescent
        && !matches!(
            record.job.state,
            JobState::Pausing
                | JobState::Cancelling
                | JobState::Paused
                | JobState::Cancelled
                | JobState::Failed
                | JobState::Interrupted
                | JobState::Finalizing
                | JobState::Completed
        )
    {
        return Err(invalid());
    }
    let _ = active;
    Ok(Scope::Job {
        id: record.job.id,
        generation: record.job.generation,
        quiescent,
    })
}
pub(super) fn admit(
    connection: &mut Connection,
    record: StoredJob,
) -> Result<(StoredJob, u64), Problem> {
    let tx = BudgetTx::new(connection, Scope::Ordinary)?;
    let Some(RetainedJob::Job(old)) = library::retained(&tx, record.job.id)? else {
        return Err(invalid());
    };
    if old.job.state != JobState::Queued
        || record.job.state != JobState::Transferring
        || old.job.revision.checked_add(1) != Some(record.job.revision)
        || old.job.generation.checked_add(1) != Some(record.job.generation)
    {
        return Err(invalid());
    }
    crate::metadata::check_execution_base(&old)?;
    let raw = u64::try_from(metadata::encode_new_record(&record)?.len()).map_err(|_| invalid())?;
    let changed=tx.execute("UPDATE storage_reservations SET generation=?2,owner_active=1,quiesce_json=16384,quiesce_metadata=16384,owner_json=?3,owner_metadata=16384,owner_ledger=0,ledger_target=0 WHERE job_id=?1 AND generation=?4 AND owner_active=0",params![record.job.id.to_string(),integer(record.job.generation)?,integer((liquid_protocol::storage::MAX_JOB_JSON_BYTES as u64).checked_sub(raw).ok_or_else(exhausted)?)?,integer(old.job.generation)?]).map_err(|_|invalid())?;
    if changed != 1 {
        return Err(invalid());
    }
    write_job(&tx, &record, false)?;
    let cursor = append_event(&tx, &record.job)?;
    tx.commit()?;
    Ok((record, cursor))
}
pub(super) fn reserve_ledger(
    connection: &mut Connection,
    id: Uuid,
    generation: u64,
    total: u64,
) -> Result<(), Problem> {
    let blocks = total
        .checked_add(crate::block_ledger::BLOCK_BYTES - 1)
        .ok_or_else(invalid)?
        / crate::block_ledger::BLOCK_BYTES;
    if total == 0 || blocks > u64::from(MAX_BLOCKS) {
        return Err(invalid());
    }
    let target = blocks
        .checked_mul(124)
        .and_then(|n| n.checked_add(60))
        .ok_or_else(invalid)?;
    let tx = BudgetTx::new(connection, Scope::Ordinary)?;
    let written = ledger_used(&tx, id, generation)?;
    let remaining = target.checked_sub(written).ok_or_else(invalid)?;
    let n=tx.execute("UPDATE storage_reservations SET ledger_target=?3,owner_ledger=?4 WHERE job_id=?1 AND generation=?2 AND owner_active=1 AND (ledger_target=0 OR ledger_target=?3)",params![id.to_string(),integer(generation)?,integer(target)?,integer(remaining)?]).map_err(|_|invalid())?;
    if n != 1 {
        return Err(invalid());
    }
    tx.commit()
}
pub(super) fn require_ledger(
    connection: &Connection,
    id: Uuid,
    generation: u64,
    total: u64,
) -> Result<(), Problem> {
    let blocks = total
        .checked_add(crate::block_ledger::BLOCK_BYTES - 1)
        .ok_or_else(invalid)?
        / crate::block_ledger::BLOCK_BYTES;
    let target = blocks
        .checked_mul(124)
        .and_then(|n| n.checked_add(60))
        .ok_or_else(invalid)?;
    let valid:bool=connection.query_row("SELECT EXISTS(SELECT 1 FROM storage_reservations WHERE job_id=?1 AND generation=?2 AND owner_active=1 AND ledger_target=?3)",params![id.to_string(),integer(generation)?,integer(target)?],|r|r.get(0)).map_err(|_|invalid())?;
    if !valid {
        return Err(exhausted());
    }
    Ok(())
}
pub(super) fn release_execution(
    connection: &mut Connection,
    id: Uuid,
    generation: u64,
) -> Result<(), Problem> {
    let tx = BudgetTx::new(connection, Scope::Ordinary)?;
    tx.execute("UPDATE storage_reservations SET owner_active=0,owner_json=0,owner_metadata=0,owner_ledger=0,ledger_target=0 WHERE job_id=?1 AND generation=?2 AND owner_active=1",params![id.to_string(),integer(generation)?]).map_err(|_|invalid())?;
    tx.commit()
}
pub(super) fn reconcile(connection: &mut Connection) -> Result<(), Problem> {
    let tx = BudgetTx::new(connection, Scope::Ordinary)?;
    tx.execute("UPDATE storage_reservations SET owner_active=0,owner_json=0,owner_metadata=0,owner_ledger=0,ledger_target=0 WHERE owner_active=1 AND EXISTS(SELECT 1 FROM job_catalog c WHERE c.job_id=storage_reservations.job_id AND c.generation=storage_reservations.generation AND c.runtime_dirty=0 AND c.state NOT IN('transferring','pausing','cancelling','finalizing'))",[]).map_err(|_|invalid())?;
    tx.execute(
        "UPDATE storage_quotas SET pending_key=NULL,pending_json=0,pending_metadata=0 WHERE id=1 AND pending_key IS NOT NULL",
        [],
    )
    .map_err(|_| invalid())?;
    tx.commit()
}

pub(super) fn set_quotas(
    connection: &mut Connection,
    quotas: StorageQuotas,
    expected: Option<u64>,
) -> Result<(StorageQuotas, u64), Problem> {
    if ceilings(&quotas)
        .into_iter()
        .any(|v| !(ACCEPT_METADATA..=MAX_QUOTA).contains(&v))
    {
        return Err(Problem::new(
            "invalid_storage_quotas",
            "Cada cuota debe estar entre 64KiB y 1TiB",
            "Introduce cuatro techos ordinarios dentro del intervalo permitido",
        ));
    }
    let tx = BudgetTx::new(connection, Scope::Ordinary)?;
    let previous = read_at(&tx)?;
    if expected.is_some_and(|v| v != previous.revision) {
        return Err(Problem::new(
            "revision_conflict",
            "Las cuotas cambiaron",
            "Actualiza el presupuesto antes de volver a editarlo",
        ));
    }
    let next = add(previous.revision, 1)?;
    tx.execute("UPDATE storage_quotas SET revision=?1,job_json_bytes=?2,metadata_bytes=?3,ledger_bytes=?4,event_bytes=?5 WHERE id=1",params![integer(next)?,integer(quotas.job_json_bytes)?,integer(quotas.metadata_bytes)?,integer(quotas.ledger_bytes)?,integer(quotas.event_bytes)?]).map_err(|_|invalid())?;
    prune_events(&tx, 0, false)?;
    tx.commit()?;
    Ok((quotas, next))
}
pub(super) fn begin_acceptance(connection: &mut Connection, key: Uuid) -> Result<(), Problem> {
    let tx = BudgetTx::new(connection, Scope::Ordinary)?;
    let existing: Option<String> = tx
        .query_row(
            "SELECT pending_key FROM storage_quotas WHERE id=1",
            [],
            |r| r.get(0),
        )
        .map_err(|_| invalid())?;
    if let Some(existing) = existing {
        if existing == key.to_string() {
            return Ok(());
        }
        return Err(Problem::new(
            "acceptance_busy",
            "Hay otra aceptación pendiente",
            "Espera a que termine la solicitud anterior; reiniciar el daemon reconcilia su reserva",
        ));
    }
    library::capacity(&tx)?;
    tx.execute(
        "UPDATE storage_quotas SET pending_key=?1,pending_json=?2,pending_metadata=?3 WHERE id=1",
        params![
            key.to_string(),
            integer(add(
                liquid_protocol::storage::MAX_JOB_JSON_BYTES as u64,
                QUIESCE
            )?)?,
            integer(ACCEPT_METADATA)?
        ],
    )
    .map_err(|_| invalid())?;
    tx.commit()
}
pub(super) fn release_acceptance(
    connection: &mut Connection,
    key: Option<Uuid>,
) -> Result<(), Problem> {
    let tx = BudgetTx::new(connection, Scope::Ordinary)?;
    if let Some(key) = key {
        consume_acceptance(&tx, key)?;
    } else {
        tx.execute("UPDATE storage_quotas SET pending_key=NULL,pending_json=0,pending_metadata=0 WHERE id=1 AND pending_key IS NOT NULL",[]).map_err(|_|invalid())?;
    }
    tx.commit()
}
pub(super) fn consume_acceptance(tx: &Connection, key: Uuid) -> Result<(), Problem> {
    tx.execute("UPDATE storage_quotas SET pending_key=NULL,pending_json=0,pending_metadata=0 WHERE id=1 AND pending_key=?1",[key.to_string()]).map_err(|_|invalid())?;
    Ok(())
}
fn journal_credit(
    tx: &Connection,
    batch: &StoredBatch,
    expected: u64,
    mode: StartMode,
) -> Result<u64, Problem> {
    let mut worst = batch.clone();
    worst.revision = worst.revision.checked_add(1).ok_or_else(invalid)?;
    // Sizing witness: six-byte escapes cover each bounded new diagnostic. No
    // legacy field that survives the submission is abbreviated or discarded.
    let mut problem = Problem::new(
        &"\u{1}".repeat(liquid_protocol::storage::MAX_DIAGNOSTIC_CODE_BYTES),
        &"\u{1}".repeat(liquid_protocol::storage::MAX_DIAGNOSTIC_TEXT_BYTES),
        &"\u{1}".repeat(liquid_protocol::storage::MAX_DIAGNOSTIC_TEXT_BYTES),
    );
    problem.abbreviated = true;
    let mut results = Vec::new();
    // A mixed outcome can retain assignments on rejected rows and add frozen
    // names on accepted rows. Keep both in this upper bound (not on disk).
    for entry in batch
        .entries
        .iter()
        .filter(|e| e.selected && e.job_id.is_none())
    {
        let origin = crate::batch::pending_origin(batch, entry.id)?;
        worst.accepted_packages.insert(entry.id, origin.package);
    }
    for entry in worst.entries.iter_mut().filter(|e| e.selected) {
        entry.job_id = Some(Uuid::nil());
        entry.problem = Some(problem.clone());
        results.push(BatchEntryResult {
            entry_id: entry.id,
            status: BatchEntryStatus::AlreadyAccepted,
            job_id: entry.job_id,
            problem: Some(problem.clone()),
        });
    }
    worst.last_submission = Some(BatchSubmission {
        expected_revision: expected,
        start_mode: mode,
        results,
    });
    let bytes =
        metadata::encode_json_bounded(&worst, liquid_protocol::storage::MAX_PRIVATE_PAGE_BYTES)?
            .len();
    let old: i64 = tx
        .query_row(
            "SELECT length(CAST(record AS BLOB)) FROM batches WHERE id=?1",
            [batch.id.to_string()],
            |r| r.get(0),
        )
        .map_err(|_| invalid())?;
    Ok((u64::try_from(bytes).map_err(|_| invalid())?)
        .saturating_sub(number(old)?)
        .max(1))
}
pub(super) fn begin_batch(
    connection: &mut Connection,
    id: Uuid,
    expected: u64,
    mode: StartMode,
) -> Result<BatchAcceptanceBudget, Problem> {
    let tx = BudgetTx::new(connection, Scope::Ordinary)?;
    let batch = read_batch(&tx, id)?;
    if let Some(previous) = &batch.last_submission
        && previous.expected_revision == expected
    {
        if previous.start_mode != mode {
            return Err(batch_problem("idempotency_conflict"));
        }
        return Ok(BatchAcceptanceBudget {
            funded: Vec::new(),
            rejected: Vec::new(),
        });
    }
    if batch.removed || batch.revision != expected {
        return Err(batch_problem("revision_conflict"));
    }
    if !batch.entries.iter().any(|e| e.selected) {
        return Err(batch_problem("invalid_batch_edit"));
    }
    let pending: Option<String> = tx
        .query_row(
            "SELECT pending_key FROM storage_quotas WHERE id=1",
            [],
            |r| r.get(0),
        )
        .map_err(|_| invalid())?;
    if pending.is_some() {
        return Err(Problem::new(
            "acceptance_busy",
            "Hay otra aceptación pendiente",
            "Espera a que finalice la solicitud anterior",
        ));
    }
    let journal = journal_credit(&tx, &batch, expected, mode)?;
    let mut meta = journal;
    tx.execute(
        "UPDATE storage_quotas SET pending_key=?1,pending_metadata=?2,pending_json=0 WHERE id=1",
        params![id.to_string(), integer(meta)?],
    )
    .map_err(|_| invalid())?;
    tx.check()?;
    let current = read_at(&tx)?;
    let base = commitment(&usage::read_at(&tx)?, &current.reserved)?;
    let limits = ceilings(&current.quotas);
    let mut json = 0;
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    // Quantity capacity is part of preflight too: no unfinanced entry reaches
    // canonicalization, job UUID allocation or filesystem preparation.
    let unit = add(liquid_protocol::storage::MAX_JOB_JSON_BYTES as u64, QUIESCE)?;
    for entry in batch
        .entries
        .iter()
        .filter(|e| e.selected && e.job_id.is_none())
    {
        if let Err(problem) =
            library::capacity_for(&tx, u64::try_from(accepted.len()).map_err(|_| invalid())?)
        {
            rejected.push((entry.id, problem));
            continue;
        }
        let next_j = add(json, unit)?;
        let next_m = add(meta, ACCEPT_METADATA)?;
        if add(base[0], next_j)? > limits[0] || add(base[1], next_m - journal)? > limits[1] {
            rejected.push((entry.id, exhausted()));
            continue;
        }
        json = next_j;
        meta = next_m;
        accepted.push(entry.id);
    }
    tx.execute(
        "UPDATE storage_quotas SET pending_json=?1,pending_metadata=?2 WHERE id=1",
        params![integer(json)?, integer(meta)?],
    )
    .map_err(|_| invalid())?;
    tx.commit()?;
    Ok(BatchAcceptanceBudget {
        funded: accepted,
        rejected,
    })
}
pub(super) fn ensure_journal(
    tx: &BudgetTx<'_>,
    batch: &StoredBatch,
    expected: u64,
    mode: StartMode,
) -> Result<(), Problem> {
    let pending: Option<String> = tx
        .query_row(
            "SELECT pending_key FROM storage_quotas WHERE id=1",
            [],
            |r| r.get(0),
        )
        .map_err(|_| invalid())?;
    if pending.as_deref() == Some(batch.id.to_string().as_str()) {
        return Ok(());
    }
    if pending.is_some() {
        return Err(exhausted());
    }
    let credit = journal_credit(tx, batch, expected, mode)?;
    tx.execute(
        "UPDATE storage_quotas SET pending_key=?1,pending_metadata=?2,pending_json=0 WHERE id=1",
        params![batch.id.to_string(), integer(credit)?],
    )
    .map_err(|_| invalid())?;
    tx.check()
}
pub(super) fn consume_batch_entry(tx: &Connection, id: Uuid) -> Result<(), Problem> {
    let (j,m):(i64,i64)=tx.query_row("SELECT pending_json,pending_metadata FROM storage_quotas WHERE id=1 AND pending_key=?1",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|_|invalid())?;
    let unit = add(liquid_protocol::storage::MAX_JOB_JSON_BYTES as u64, QUIESCE)?;
    // Direct Store tests may submit an already prepared plan. Such entries
    // still pass the ordinary savepoint guard; clients preflight before FS.
    if number(j)? == 0 {
        return Ok(());
    }
    tx.execute(
        "UPDATE storage_quotas SET pending_json=?1,pending_metadata=?2 WHERE id=1",
        params![
            integer(number(j)?.checked_sub(unit).ok_or_else(exhausted)?)?,
            integer(
                number(m)?
                    .checked_sub(ACCEPT_METADATA)
                    .ok_or_else(exhausted)?
            )?
        ],
    )
    .map_err(|_| invalid())?;
    Ok(())
}
pub(super) fn prune_events(tx: &Connection, incoming: u64, append: bool) -> Result<(), Problem> {
    let ceiling: i64 = tx
        .query_row(
            "SELECT event_bytes FROM storage_quotas WHERE id=1",
            [],
            |r| r.get(0),
        )
        .map_err(|_| invalid())?;
    let ceiling = number(ceiling)?;
    if incoming > ceiling {
        return Err(exhausted());
    }
    let (mut bytes, mut count): (i64, i64) = tx
        .query_row(
            "SELECT event_bytes,events FROM storage_usage WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| invalid())?;
    while add(number(bytes)?, incoming)? > ceiling || number(count)? + u64::from(append) > 1024 {
        let oldest: Option<(i64, i64)> = tx
            .query_row(
                "SELECT sequence,length(CAST(job AS BLOB))+8 FROM events ORDER BY sequence LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|_| invalid())?;
        let Some((sequence, cost)) = oldest else {
            return Err(invalid());
        };
        tx.execute("DELETE FROM events WHERE sequence=?1", [sequence])
            .map_err(|_| invalid())?;
        bytes = bytes.checked_sub(cost).ok_or_else(invalid)?;
        count = count.checked_sub(1).ok_or_else(invalid)?;
    }
    Ok(())
}
