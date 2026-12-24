//! Exact logical column accounting, independent of quotas and physical SQLite
//! size. Only these 25 product tables are billed; indexes, SQLite internals,
//! WAL, backups and the accounting table itself are deliberately excluded.
use super::*;
use liquid_protocol::storage::StorageUsage;

struct Table {
    name: &'static str,
    text: &'static str,
    integers: &'static str,
    bytes: &'static str,
    count: Option<&'static str>,
}

// Identifiers are compile-time literals, never SQL supplied by a client. Job
// JSON is split from jobs.id; all other columns belong to exactly one pool.
const TABLES: &[Table] = &[
    Table {
        name: "jobs",
        text: "id",
        integers: "",
        bytes: "metadata_bytes",
        count: Some("job_anchors"),
    },
    Table {
        name: "requests",
        text: "key,fingerprint,job_id",
        integers: "",
        bytes: "metadata_bytes",
        count: Some("accepted_requests"),
    },
    Table {
        name: "request_intents",
        text: "request_key,raw_digest,canonical_destination",
        integers: "kind,evidence",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "retired_legacy",
        text: "request_key,raw_digest",
        integers: "evidence",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "retired_jobs",
        text: "id",
        integers: "previous_revision,revision,sequence",
        bytes: "metadata_bytes",
        count: Some("retired_jobs"),
    },
    Table {
        name: "job_catalog",
        text: "job_id,state,queue_id,priority,search_text,url_digest,destination_digest",
        integers: "ordinal,revision,generation,enqueue_order,json_bytes,runtime_dirty",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "catalog_state",
        text: "",
        integers: "id,membership_epoch,states_epoch,names_epoch,queues_epoch,records,metadata_bytes",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "library_items",
        text: "job_id,search_text,metadata_fingerprint",
        integers: "ordinal,recorded_at",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "library_state",
        text: "",
        integers: "id,max_enqueue_order",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "library_revision",
        text: "",
        integers: "id,revision",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "settings",
        text: "limits",
        integers: "id,revision",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "transfer_defaults",
        text: "record",
        integers: "id",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "queues",
        text: "id,create_key,fingerprint,record",
        integers: "",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "transfer_profiles",
        text: "id,create_key,fingerprint,record",
        integers: "",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "batches",
        text: "id,create_key,record",
        integers: "",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "events",
        text: "job",
        integers: "sequence",
        bytes: "event_bytes",
        count: Some("events"),
    },
    Table {
        name: "blocks",
        text: "job_id,sha256",
        integers: "generation,block_index,length",
        bytes: "ledger_bytes",
        count: Some("ledger_blocks"),
    },
    Table {
        name: "block_generations",
        text: "job_id",
        integers: "generation,coverage,block_count",
        bytes: "ledger_bytes",
        count: Some("ledger_generations"),
    },
    Table {
        name: "storage_quotas",
        text: "pending_key",
        integers: "id,revision,job_json_bytes,metadata_bytes,ledger_bytes,event_bytes,pending_json,pending_metadata",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "storage_reservations",
        text: "job_id",
        integers: "normal_limit,stop_limit,generation,owner_active,quiesce_json,quiesce_metadata,owner_json,owner_metadata,owner_ledger,ledger_target",
        bytes: "metadata_bytes",
        count: None,
    },
    // Append only: the first18/20 tables retain their historical contracts.
    Table {
        name: "profile_control",
        text: "request_id",
        integers: "id,revision,epoch,gate,action",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "profile_pause_slots",
        text: "job_id",
        integers: "slot,generation,revision,phase",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "schedule_state",
        text: "record",
        integers: "id",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "browser_captures",
        text: "capture_id,binding_id,browser_instance,request_key,fingerprint,offer",
        integers: "download_id,phase",
        bytes: "metadata_bytes",
        count: None,
    },
    Table {
        name: "published_outbox",
        text: "id,path,sha,origin,queue",
        integers: "bytes,published_ms,retry_at",
        bytes: "metadata_bytes",
        count: None,
    },
];
const COLUMNS: &str = "revision,job_json_bytes,metadata_bytes,ledger_bytes,event_bytes,job_anchors,accepted_requests,retired_jobs,ledger_blocks,ledger_generations,events";

fn invalid() -> Problem {
    Problem::new(
        "storage_usage_invalid",
        "La contabilidad local no coincide con el estado guardado",
        "Conserva el perfil y su copia previa; no se reparan ni recortan registros automáticamente",
    )
}

fn columns(value: &str) -> impl Iterator<Item = &str> {
    value.split(',').filter(|column| !column.is_empty())
}
fn qualified(alias: &str, column: &str) -> String {
    if alias.is_empty() {
        column.to_owned()
    } else {
        format!("{alias}.{column}")
    }
}
fn text_cost(alias: &str, column: &str) -> String {
    format!(
        "COALESCE(length(CAST({} AS BLOB)),0)",
        qualified(alias, column)
    )
}
impl Table {
    fn cost(&self, alias: &str) -> String {
        columns(self.text)
            .map(|column| text_cost(alias, column))
            .chain(columns(self.integers).map(|column| {
                format!(
                    "CASE WHEN {} IS NULL THEN 0 ELSE 8 END",
                    qualified(alias, column)
                )
            }))
            .collect::<Vec<_>>()
            .join("+")
    }
    fn valid(&self, alias: &str) -> String {
        let text = columns(self.text).chain((self.name == "jobs").then_some("record"));
        text.map(|column| {
            // The fixed scheduling record is bytes, not mutable job JSON.
            // Existing table/trigger SQL remains byte-for-byte unchanged.
            let kinds = if self.name == "schedule_state" && column == "record" {
                "'blob'"
            } else {
                "'text','null'"
            };
            format!("typeof({}) IN({kinds})", qualified(alias, column))
        })
        .chain(
            columns(self.integers)
                .map(|column| format!("typeof({}) IN('integer','null')", qualified(alias, column))),
        )
        .collect::<Vec<_>>()
        .join(" AND ")
    }
    fn trigger(&self, action: &str) -> (String, String) {
        let name = format!("storage_usage_{}_{}", self.name, action.to_lowercase());
        let old = if action == "INSERT" {
            "0".into()
        } else {
            self.cost("OLD")
        };
        let new = if action == "DELETE" {
            "0".into()
        } else {
            self.cost("NEW")
        };
        let mut deltas = vec![(self.bytes, old, new)];
        if self.name == "jobs" {
            deltas.push((
                "job_json_bytes",
                if action == "INSERT" {
                    "0".into()
                } else {
                    text_cost("OLD", "record")
                },
                if action == "DELETE" {
                    "0".into()
                } else {
                    text_cost("NEW", "record")
                },
            ));
        }
        if let Some(count) = self.count {
            deltas.push((
                count,
                if action == "INSERT" {
                    "0".into()
                } else {
                    "1".into()
                },
                if action == "DELETE" {
                    "0".into()
                } else {
                    "1".into()
                },
            ));
        }
        let validation = ["OLD", "NEW"]
            .into_iter()
            .filter(|alias| {
                !(action == "INSERT" && *alias == "OLD" || action == "DELETE" && *alias == "NEW")
            })
            .map(|alias| {
                format!(
                    "SELECT CASE WHEN NOT({}) THEN RAISE(ABORT,'liquid_storage_usage_type') END;",
                    self.valid(alias)
                )
            })
            .collect::<String>();
        let guard = deltas
            .iter()
            .map(|(column, old, _)| format!("{column}>=({old})"))
            .collect::<Vec<_>>()
            .join(" AND ");
        let assignments = deltas
            .iter()
            .map(|(column, old, new)| format!("{column}={column}-({old})+({new})"))
            .collect::<Vec<_>>()
            .join(",");
        // An outer INSERT OR IGNORE propagates its conflict policy into the
        // trigger's UPDATE. CHECK alone could skip accounting while retaining
        // the inserted block. Explicit RAISE(ABORT) cannot be downgraded to that
        // IGNORE policy: validate every resulting counter and total first.
        let next = |column: &str| {
            if column == "revision" {
                "revision+1".to_owned()
            } else {
                deltas
                    .iter()
                    .find(|(field, _, _)| *field == column)
                    .map_or_else(
                        || column.to_owned(),
                        |(_, old, new)| format!("{column}-({old})+({new})"),
                    )
            }
        };
        let arithmetic = columns(COLUMNS)
            .map(|column| {
                let value = next(column);
                format!(
                    "typeof({value})='integer' AND ({value})>=0 AND ({value})<=9223372036854775807"
                )
            })
            .collect::<Vec<_>>()
            .join(" AND ");
        let total = [
            "job_json_bytes",
            "metadata_bytes",
            "ledger_bytes",
            "event_bytes",
        ]
        .into_iter()
        .map(|column| format!("({})", next(column)))
        .collect::<Vec<_>>()
        .join("+");
        let receipts = format!("({})<=({})", next("retired_jobs"), next("job_anchors"));
        let sql = format!(
            "CREATE TRIGGER {name} AFTER {action} ON {} BEGIN {validation}SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM storage_usage WHERE id=1 AND {guard}) THEN RAISE(ABORT,'liquid_storage_usage_underflow') END;SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM storage_usage WHERE id=1 AND {arithmetic} AND typeof({total})='integer' AND ({total})>=0 AND ({total})<=9223372036854775807 AND {receipts}) THEN RAISE(ABORT,'liquid_storage_usage_overflow') END;UPDATE storage_usage SET revision=revision+1,{assignments} WHERE id=1;END",
            self.name
        );
        (name, sql)
    }
}

pub(super) fn read_at(connection: &Connection) -> Result<StorageUsage, Problem> {
    let count: i64 = connection
        .query_row("SELECT COUNT(*)FROM storage_usage", [], |row| row.get(0))
        .map_err(|_| invalid())?;
    if count != 1 {
        return Err(invalid());
    }
    let values = connection
        .query_row(
            &format!("SELECT {COLUMNS} FROM storage_usage WHERE id=1"),
            [],
            |row| {
                let mut values = [0_i64; 11];
                for (index, value) in values.iter_mut().enumerate() {
                    *value = row.get(index)?;
                }
                Ok(values)
            },
        )
        .map_err(|_| invalid())?;
    let mut unsigned = [0_u64; 11];
    for (value, destination) in values.into_iter().zip(&mut unsigned) {
        *destination = u64::try_from(value).map_err(|_| invalid())?;
    }
    let [
        revision,
        job_json_bytes,
        metadata_bytes,
        ledger_bytes,
        event_bytes,
        job_anchors,
        accepted_requests,
        retired_jobs,
        ledger_blocks,
        ledger_generations,
        events,
    ] = unsigned;
    let usage = StorageUsage {
        revision,
        job_json_bytes,
        metadata_bytes,
        ledger_bytes,
        event_bytes,
        job_anchors,
        accepted_requests,
        retired_jobs,
        ledger_blocks,
        ledger_generations,
        events,
    };
    usage.validate().map_err(|_| invalid())?;
    Ok(usage)
}

// SUM over original columns keeps memory independent of catalogue size and
// preserves whitespace/escaping/legacy payloads. SQLite SUM rejects INTEGER
// overflow; checked additions also reject overflow across tables and pools.
fn recompute(connection: &Connection) -> Result<StorageUsage, Problem> {
    recompute_tables(connection, TABLES)
}
fn recompute_tables(connection: &Connection, tables: &[Table]) -> Result<StorageUsage, Problem> {
    let mut usage = StorageUsage::default();
    for table in tables {
        let invalid_rows: i64 = connection
            .query_row(
                &format!(
                    "SELECT COUNT(*)FROM {} WHERE NOT({})",
                    table.name,
                    table.valid("")
                ),
                [],
                |row| row.get(0),
            )
            .map_err(|_| invalid())?;
        if invalid_rows != 0 {
            return Err(invalid());
        }
        let job = if table.name == "jobs" {
            text_cost("", "record")
        } else {
            "0".into()
        };
        let (bytes, count, job): (i64, i64, i64) = connection
            .query_row(
                &format!(
                    "SELECT COALESCE(SUM({}),0),COUNT(*),COALESCE(SUM({job}),0)FROM {}",
                    table.cost(""),
                    table.name
                ),
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(|_| invalid())?;
        let bytes = u64::try_from(bytes).map_err(|_| invalid())?;
        let count = u64::try_from(count).map_err(|_| invalid())?;
        usage.job_json_bytes = usage
            .job_json_bytes
            .checked_add(u64::try_from(job).map_err(|_| invalid())?)
            .ok_or_else(invalid)?;
        let destination = match table.bytes {
            "metadata_bytes" => &mut usage.metadata_bytes,
            "ledger_bytes" => &mut usage.ledger_bytes,
            "event_bytes" => &mut usage.event_bytes,
            _ => return Err(invalid()),
        };
        *destination = destination.checked_add(bytes).ok_or_else(invalid)?;
        if let Some(column) = table.count {
            *match column {
                "job_anchors" => &mut usage.job_anchors,
                "accepted_requests" => &mut usage.accepted_requests,
                "retired_jobs" => &mut usage.retired_jobs,
                "ledger_blocks" => &mut usage.ledger_blocks,
                "ledger_generations" => &mut usage.ledger_generations,
                "events" => &mut usage.events,
                _ => return Err(invalid()),
            } = count;
        }
    }
    usage.validate().map_err(|_| invalid())?;
    Ok(usage)
}

pub(super) fn initialize(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    let mut fields = String::from("id INTEGER PRIMARY KEY CHECK(id=1)");
    for column in columns(COLUMNS) {
        fields.push_str(&format!(
            ",{column} INTEGER NOT NULL CHECK(typeof({column})='integer' AND {column}>=0)"
        ));
    }
    tx.execute_batch(&format!("CREATE TABLE storage_usage({fields},CHECK(typeof(job_json_bytes+metadata_bytes+ledger_bytes+event_bytes)='integer'),CHECK(retired_jobs<=job_anchors))")).map_err(|_| invalid())?;
    let usage = recompute(tx)?;
    tx.execute(
        &format!(
            "INSERT INTO storage_usage(id,{COLUMNS})VALUES(1,?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)"
        ),
        params![
            i64::try_from(usage.revision).map_err(|_| invalid())?,
            i64::try_from(usage.job_json_bytes).map_err(|_| invalid())?,
            i64::try_from(usage.metadata_bytes).map_err(|_| invalid())?,
            i64::try_from(usage.ledger_bytes).map_err(|_| invalid())?,
            i64::try_from(usage.event_bytes).map_err(|_| invalid())?,
            i64::try_from(usage.job_anchors).map_err(|_| invalid())?,
            i64::try_from(usage.accepted_requests).map_err(|_| invalid())?,
            i64::try_from(usage.retired_jobs).map_err(|_| invalid())?,
            i64::try_from(usage.ledger_blocks).map_err(|_| invalid())?,
            i64::try_from(usage.ledger_generations).map_err(|_| invalid())?,
            i64::try_from(usage.events).map_err(|_| invalid())?
        ],
    )
    .map_err(|_| invalid())?;
    for table in TABLES {
        for action in ["INSERT", "UPDATE", "DELETE"] {
            tx.execute_batch(&table.trigger(action).1)
                .map_err(|_| invalid())?;
        }
    }
    Ok(())
}

pub(super) fn read(connection: &mut Connection) -> Result<StorageUsage, Problem> {
    let tx = connection.transaction().map_err(|_| invalid())?;
    let usage = read_at(&tx)?;
    tx.commit().map_err(|_| invalid())?;
    Ok(usage)
}

pub(super) fn validate(connection: &mut Connection) -> Result<(), Problem> {
    validate_tables(connection, TABLES)
}
pub(super) fn validate_legacy(connection: &mut Connection) -> Result<(), Problem> {
    validate_tables(connection, &TABLES[..18])
}
fn validate_tables(connection: &mut Connection, tables: &[Table]) -> Result<(), Problem> {
    let tx = connection.transaction().map_err(|_| invalid())?;
    validate_tables_at(&tx, tables)?;
    tx.commit().map_err(|_| invalid())?;
    Ok(())
}
pub(super) fn validate_before_publications(connection: &mut Connection) -> Result<(), Problem> {
    validate_tables(connection, &TABLES[..24])
}
pub(super) fn install_publication_triggers(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    // The new table is empty when migrating. Installing its three triggers
    // leaves every old product byte and accounting revision intact.
    for action in ["INSERT", "UPDATE", "DELETE"] {
        tx.execute_batch(&TABLES[24].trigger(action).1)
            .map_err(|_| invalid())?;
    }
    Ok(())
}
pub(super) fn install_capture_triggers(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    for action in ["INSERT", "UPDATE", "DELETE"] {
        tx.execute_batch(&TABLES[23].trigger(action).1)
            .map_err(|_| invalid())?;
    }
    Ok(())
}

/// Schema19/20 accounts the original20 tables and60 triggers only.
pub(super) fn validate_policy20_at(connection: &Connection) -> Result<(), Problem> {
    validate_tables_at(connection, &TABLES[..20])
}
pub(super) fn validate_policy21_at(connection: &Connection) -> Result<(), Problem> {
    validate_tables_at(connection, &TABLES[..22])
}
pub(super) fn validate_policy22_at(connection: &Connection) -> Result<(), Problem> {
    validate_tables_at(connection, &TABLES[..23])
}
fn validate_tables_at(connection: &Connection, tables: &[Table]) -> Result<(), Problem> {
    let tx = connection;
    let observed = read_at(tx)?;
    let mut actual = recompute_tables(tx, tables)?;
    actual.revision = observed.revision;
    if actual != observed {
        return Err(invalid());
    }
    let count: i64 = tx.query_row("SELECT COUNT(*)FROM sqlite_schema WHERE type='trigger' AND substr(name,1,14)='storage_usage_'", [], |row| row.get(0)).map_err(|_| invalid())?;
    if count != i64::try_from(tables.len() * 3).map_err(|_| invalid())? {
        return Err(invalid());
    }
    for table in tables {
        for action in ["INSERT", "UPDATE", "DELETE"] {
            let (name, expected) = table.trigger(action);
            let sql: String = tx
                .query_row(
                    "SELECT sql FROM sqlite_schema WHERE type='trigger' AND name=?1",
                    [name],
                    |row| row.get(0),
                )
                .map_err(|_| invalid())?;
            if sql != expected {
                return Err(invalid());
            }
        }
    }
    Ok(())
}

/// Adds the two newly charged tables without reserializing a legacy Job or
/// reseeding any existing counter. Their rows are the only accounting delta.
pub(super) fn upgrade_budget(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    let before = read_at(tx)?;
    // Profile-control rows, if already created in this migration, have their
    // own fixed, explicit delta below. Never fold them into the budget19 delta.
    let actual = recompute_tables(tx, &TABLES[..20])?;
    if before.job_json_bytes != actual.job_json_bytes
        || before.ledger_bytes != actual.ledger_bytes
        || before.event_bytes != actual.event_bytes
        || before.job_anchors != actual.job_anchors
        || before.accepted_requests != actual.accepted_requests
        || before.retired_jobs != actual.retired_jobs
        || before.ledger_blocks != actual.ledger_blocks
        || before.ledger_generations != actual.ledger_generations
        || before.events != actual.events
        || actual.metadata_bytes < before.metadata_bytes
    {
        return Err(invalid());
    }
    let rows:i64=tx.query_row("SELECT (SELECT COUNT(*) FROM storage_quotas)+(SELECT COUNT(*) FROM storage_reservations)",[],|r|r.get(0)).map_err(|_|invalid())?;
    let revision = before
        .revision
        .checked_add(u64::try_from(rows).map_err(|_| invalid())?)
        .ok_or_else(invalid)?;
    tx.execute(
        "UPDATE storage_usage SET revision=?1,metadata_bytes=?2 WHERE id=1",
        params![
            i64::try_from(revision).map_err(|_| invalid())?,
            i64::try_from(actual.metadata_bytes).map_err(|_| invalid())?
        ],
    )
    .map_err(|_| invalid())?;
    for table in &TABLES[18..20] {
        for action in ["INSERT", "UPDATE", "DELETE"] {
            tx.execute_batch(&table.trigger(action).1)
                .map_err(|_| invalid())?;
        }
    }
    Ok(())
}

/// Charge exactly the65 newly seeded fixed-width control rows, once. This
/// migration may inherit debt; it does not edit any quota or job reservation.
pub(super) fn upgrade_profile_control(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    let before = read_at(tx)?;
    let mut actual = recompute_tables(tx, &TABLES[..22])?;
    let expected_metadata = before
        .metadata_bytes
        .checked_add(profile_control::CONTROL_LOGICAL_BYTES)
        .ok_or_else(invalid)?;
    actual.revision = before.revision;
    let mut expected = before.clone();
    expected.metadata_bytes = expected_metadata;
    if actual != expected {
        return Err(invalid());
    }
    let revision = before.revision.checked_add(65).ok_or_else(invalid)?;
    tx.execute(
        "UPDATE storage_usage SET revision=?1,metadata_bytes=?2 WHERE id=1",
        params![
            i64::try_from(revision).map_err(|_| invalid())?,
            i64::try_from(expected_metadata).map_err(|_| invalid())?
        ],
    )
    .map_err(|_| invalid())?;
    for table in &TABLES[20..22] {
        for action in ["INSERT", "UPDATE", "DELETE"] {
            tx.execute_batch(&table.trigger(action).1)
                .map_err(|_| invalid())?;
        }
    }
    Ok(())
}

/// Add one bounded, preallocated scheduling record without reseeding credits.
pub(super) fn upgrade_schedule(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    let before = read_at(tx)?;
    let mut actual = recompute_tables(tx, &TABLES[..23])?;
    let mut expected = before.clone();
    expected.metadata_bytes = expected
        .metadata_bytes
        .checked_add(schedule::LOGICAL_BYTES)
        .ok_or_else(invalid)?;
    actual.revision = before.revision;
    if actual != expected {
        return Err(invalid());
    }
    tx.execute(
        "UPDATE storage_usage SET revision=?1,metadata_bytes=?2 WHERE id=1",
        params![
            i64::try_from(before.revision.checked_add(1).ok_or_else(invalid)?)
                .map_err(|_| invalid())?,
            i64::try_from(expected.metadata_bytes).map_err(|_| invalid())?
        ],
    )
    .map_err(|_| invalid())?;
    for action in ["INSERT", "UPDATE", "DELETE"] {
        tx.execute_batch(&TABLES[22].trigger(action).1)
            .map_err(|_| invalid())?;
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn remove_publications_for_legacy_fixture(connection: &Connection) {
    connection
        .execute_batch(
            "DROP TRIGGER IF EXISTS on_job_published; DROP TABLE IF EXISTS published_outbox;",
        )
        .unwrap();
}
#[cfg(test)]
pub(super) fn remove_schedule_for_legacy_fixture(connection: &Connection) {
    remove_publications_for_legacy_fixture(connection);
    connection
        .execute_batch("DROP TABLE IF EXISTS browser_captures")
        .unwrap();
    let exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='schedule_state')",
        [], |row| row.get(0),
    ).unwrap();
    if !exists {
        return;
    }
    for action in ["INSERT", "UPDATE", "DELETE"] {
        connection
            .execute_batch(&format!(
                "DROP TRIGGER IF EXISTS {}",
                TABLES[22].trigger(action).0
            ))
            .unwrap();
    }
    connection
        .execute_batch("DROP TABLE schedule_state")
        .unwrap();
    let observed = read_at(connection).unwrap();
    let actual = recompute_tables(connection, &TABLES[..22]).unwrap();
    assert_eq!(
        observed.metadata_bytes.checked_sub(schedule::LOGICAL_BYTES),
        Some(actual.metadata_bytes)
    );
    connection
        .execute(
            "UPDATE storage_usage SET metadata_bytes=?1 WHERE id=1",
            [i64::try_from(actual.metadata_bytes).unwrap()],
        )
        .unwrap();
}

/// Synthetic downgrade fixtures only. Product never drops control provenance
/// or reopens the admission gate to make an old binary accept a profile.
#[cfg(test)]
pub(super) fn remove_profile_control_for_legacy_fixture(connection: &Connection) {
    remove_schedule_for_legacy_fixture(connection);
    for table in &TABLES[20..22] {
        for action in ["INSERT", "UPDATE", "DELETE"] {
            connection
                .execute_batch(&format!(
                    "DROP TRIGGER IF EXISTS {}",
                    table.trigger(action).0
                ))
                .unwrap();
        }
    }
    connection
        .execute_batch("DROP TABLE profile_pause_slots;DROP TABLE profile_control;")
        .unwrap();
    let observed = read_at(connection).unwrap();
    let actual = recompute_tables(connection, &TABLES[..20]).unwrap();
    assert_eq!(
        observed.metadata_bytes.checked_sub(4428),
        Some(actual.metadata_bytes)
    );
    connection
        .execute(
            "UPDATE storage_usage SET metadata_bytes=?1 WHERE id=1",
            [i64::try_from(actual.metadata_bytes).unwrap()],
        )
        .unwrap();
}

/// Only synthetic downgrade fixtures starting from schema17 may remove the new
/// accounting objects before installing their historical schema/version. This
/// is never compiled into product migration or used to repair corrupt profiles.
#[cfg(test)]
pub(super) fn remove_for_legacy_fixture(connection: &Connection) {
    remove_publications_for_legacy_fixture(connection);
    for table in TABLES {
        for action in ["INSERT", "UPDATE", "DELETE"] {
            connection
                .execute_batch(&format!(
                    "DROP TRIGGER IF EXISTS {}",
                    table.trigger(action).0
                ))
                .unwrap();
        }
    }
    connection
        .execute_batch(
            "DROP TABLE IF EXISTS browser_captures;DROP TABLE IF EXISTS schedule_state;DROP TABLE IF EXISTS profile_pause_slots;DROP TABLE IF EXISTS profile_control;DROP TABLE IF EXISTS storage_reservations;DROP TABLE IF EXISTS storage_quotas;",
        )
        .unwrap();
    connection
        .execute_batch("DROP TABLE storage_usage")
        .unwrap();
}

/// Synthetic historical fixtures only: schema18's original18 charged tables
/// and54 triggers remain authoritative after removing the new budget objects.
#[cfg(test)]
pub(super) fn remove_budget_for_legacy_fixture(connection: &Connection) {
    let has_control: bool = connection
        .query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='profile_control')", [], |row| row.get(0))
        .unwrap();
    if has_control {
        remove_profile_control_for_legacy_fixture(connection);
    }
    for table in &TABLES[18..20] {
        for action in ["INSERT", "UPDATE", "DELETE"] {
            connection
                .execute_batch(&format!("DROP TRIGGER {}", table.trigger(action).0))
                .unwrap();
        }
    }
    connection
        .execute_batch("DROP TABLE storage_reservations;DROP TABLE storage_quotas;")
        .unwrap();
    let actual = recompute_tables(connection, &TABLES[..18]).unwrap();
    connection
        .execute(
            "UPDATE storage_usage SET metadata_bytes=?1 WHERE id=1",
            [i64::try_from(actual.metadata_bytes).unwrap()],
        )
        .unwrap();
}
