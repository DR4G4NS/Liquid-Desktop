use super::*;
const DEFAULT_DAYS: u16 = 30;
pub(super) fn init(db: &Connection) -> Result<(), Problem> {
    db.execute_batch("
        CREATE TABLE IF NOT EXISTS observations(
            day INTEGER PRIMARY KEY, measured_ns INTEGER NOT NULL DEFAULT 0,
            measured_bytes INTEGER NOT NULL DEFAULT 0, last_rate INTEGER, peak_rate INTEGER,
            profile_limits TEXT, changes INTEGER NOT NULL DEFAULT 0, errors INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS observation_cursor(
            singleton INTEGER PRIMARY KEY, session TEXT NOT NULL, day INTEGER NOT NULL,
            elapsed_ns INTEGER NOT NULL, network INTEGER NOT NULL
        );").map_err(db_err)
}

pub(super) fn count_error(db: &Connection, day: i64) -> Result<(), Problem> {
    db.execute(
        "INSERT INTO observations(day, errors) VALUES(?, 1)
         ON CONFLICT(day) DO UPDATE SET errors = errors + 1",
        [day],
    )
    .map_err(db_err)?;
    Ok(())
}
fn keep(db: &Connection) -> Result<u16, Problem> {
    Ok(db
        .query_row("SELECT v FROM settings WHERE k='retention'", [], |r| {
            r.get::<_, String>(0)
        })
        .optional()
        .map_err(db_err)?
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_DAYS))
}
pub(super) fn prune(db: &Connection, days: u16) -> Result<(), Problem> {
    let first = now() / 86400 - i64::from(days) + 1;
    db.execute("DELETE FROM daily WHERE day<?", [first])
        .map_err(db_err)?;
    db.execute("DELETE FROM observations WHERE day < ?", [first])
        .map_err(db_err)?;
    db.execute("DELETE FROM sample WHERE day<?", [first])
        .map_err(db_err)?;
    db.execute("DELETE FROM artifacts WHERE day<?", [first])
        .map_err(db_err)?;
    db.execute(
        "DELETE FROM deliveries
         WHERE due < ? AND state IN ('delivered', 'failed', 'cancelled') AND stage = 0",
        [first * 86400],
    )
    .map_err(db_err)?;
    Ok(())
}
#[cfg(target_os = "linux")]
fn processes(stats: &mut LocalStats) {
    use std::{
        collections::{HashMap, HashSet},
        fs,
    };

    struct Reading {
        rss: u64,
        cpu: u64,
        reaped: u64,
    }

    // sysconf returns the units used by /proc; neither call takes a pointer.
    let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    let page_bytes = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if ticks_per_second <= 0 || page_bytes <= 0 {
        return;
    }
    let Ok(procfs) = fs::read_dir("/proc") else {
        return;
    };
    let mut metrics = HashMap::new();
    let mut children = HashMap::<u32, Vec<u32>>::new();
    let mut visited = 0;
    for entry in procfs.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        visited += 1;
        if visited > 32768 {
            return;
        }
        let Ok(raw) = fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        // The process name is parenthesized and can contain spaces or parentheses.
        let Some((_, fields)) = raw.rsplit_once(") ") else {
            continue;
        };
        let fields: Vec<_> = fields.split_whitespace().collect();
        let get = |index: usize| fields.get(index).and_then(|s| s.parse::<u64>().ok());
        let (
            Some(parent),
            Some(pages),
            Some(user_ticks),
            Some(system_ticks),
            Some(child_user_ticks),
            Some(child_system_ticks),
        ) = (get(1), get(21), get(11), get(12), get(13), get(14))
        else {
            continue;
        };
        children.entry(parent as u32).or_default().push(pid);
        metrics.insert(
            pid,
            Reading {
                rss: pages.saturating_mul(page_bytes as u64),
                cpu: user_ticks.saturating_add(system_ticks),
                reaped: child_user_ticks.saturating_add(child_system_ticks),
            },
        );
    }
    let root = std::process::id();
    let Some(daemon) = metrics.get(&root) else {
        return;
    };
    let milliseconds = |ticks: u64| ticks.saturating_mul(1000) / ticks_per_second as u64;
    stats.daemon_cpu_ms = Some(milliseconds(daemon.cpu));
    stats.daemon_rss_bytes = Some(daemon.rss);
    let mut seen = HashSet::from([root]);
    let mut stack = children.remove(&root).unwrap_or_default();
    let mut helper_rss = 0_u64;
    let mut helper_ticks = daemon.reaped;
    let mut helper_count = 0_u32;
    while let Some(pid) = stack.pop() {
        if !seen.insert(pid) {
            continue;
        }
        if seen.len() > 512 {
            return;
        }
        if let Some(reading) = metrics.get(&pid) {
            helper_rss = helper_rss.saturating_add(reading.rss);
            helper_ticks = helper_ticks
                .saturating_add(reading.cpu)
                .saturating_add(reading.reaped);
            helper_count += 1;
        }
        if let Some(descendants) = children.remove(&pid) {
            stack.extend(descendants);
        }
    }
    stats.helper_cpu_ms = Some(milliseconds(helper_ticks));
    stats.helper_rss_bytes = Some(helper_rss);
    stats.helper_count = Some(helper_count);
}
#[cfg(windows)]
use crate::sidecars::windows::accounting::processes;
#[cfg(not(any(target_os = "linux", windows)))]
fn processes(_: &mut LocalStats) {}
struct Observation<'a> {
    day: i64,
    session: &'a str,
    elapsed_ns: i64,
    network: u64,
    repeated: u64,
    limits: &'a liquid_protocol::GlobalLimits,
}

fn bytes_per_second(bytes: u64, ns: u64) -> Option<u64> {
    if ns == 0 {
        return None;
    }
    let rate = u128::from(bytes) * 1_000_000_000 / u128::from(ns);
    Some(rate.min(i64::MAX as u128) as u64)
}

fn observe(db: &Connection, current: &Observation<'_>) -> Result<(), Problem> {
    let network = i64::try_from(current.network).map_err(|_| invalid())?;
    let previous: Option<(i64, i64)> = db
        .query_row(
            "SELECT elapsed_ns, network FROM observation_cursor
         WHERE singleton = 1 AND session = ? AND day = ?",
            params![current.session, current.day],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(db_err)?;
    // The counters are monotonic only within a session. A cross-midnight
    // interval cannot be attributed to a single day without guessing.
    let interval = previous.and_then(|(time, bytes)| {
        let ns = current.elapsed_ns.checked_sub(time)?;
        let delta = network.checked_sub(bytes)?;
        (ns > 0 && delta >= 0).then_some((ns, delta))
    });
    let (ns, bytes) = interval.unwrap_or_default();
    let rate = bytes_per_second(bytes as u64, ns as u64).map(|v| v as i64);
    db.execute(
        "INSERT INTO observations(day, measured_ns, measured_bytes, last_rate, peak_rate, profile_limits)
         VALUES(?, ?, ?, ?, ?, ?)
         ON CONFLICT(day) DO UPDATE SET
             measured_ns = measured_ns + excluded.measured_ns,
             measured_bytes = measured_bytes + excluded.measured_bytes,
             last_rate = COALESCE(excluded.last_rate, last_rate),
             peak_rate = CASE WHEN excluded.last_rate IS NULL THEN peak_rate
                              ELSE MAX(COALESCE(peak_rate, 0), excluded.last_rate) END,
             changes = changes + CASE WHEN profile_limits IS NOT NULL
                                           AND profile_limits != excluded.profile_limits THEN 1 ELSE 0 END,
             profile_limits = excluded.profile_limits",
        params![current.day,ns,bytes,rate,rate,encode(current.limits)?],
    ).map_err(db_err)?;
    db.execute(
        "INSERT OR REPLACE INTO observation_cursor VALUES(1, ?, ?, ?, ?)",
        params![current.session, current.day, current.elapsed_ns, network],
    )
    .map_err(db_err)?;
    Ok(())
}

fn read_observation(row: &rusqlite::Row<'_>) -> rusqlite::Result<Option<DayObservation>> {
    let number = |column: &str| -> rusqlite::Result<Option<u64>> {
        let index = row.as_ref().column_index(column)?;
        row.get::<_, Option<i64>>(index)?
            .map(|n| {
                u64::try_from(n).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(index, n))
            })
            .transpose()
    };
    let Some(ns) = number("measured_ns")? else {
        return Ok(None);
    };
    let bytes = number("measured_bytes")?.ok_or(rusqlite::Error::InvalidQuery)?;
    let limits_column = row.as_ref().column_index("profile_limits")?;
    let limits = row
        .get::<_, Option<String>>(limits_column)?
        .map(|text| {
            serde_json::from_str(&text).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    limits_column,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })
        })
        .transpose()?;
    Ok(Some(DayObservation {
        observed_payload_bytes: bytes,
        observed_duration_ms: ns / 1_000_000,
        mean_payload_bps: bytes_per_second(bytes, ns),
        last_payload_bps: number("last_rate")?,
        peak_payload_bps: number("peak_rate")?,
        last_limits: limits,
        limit_changes: row.get("changes")?,
        automation_errors: number("errors")?.ok_or(rusqlite::Error::InvalidQuery)?,
    }))
}
// CPU counters are cumulative within a daemon session. A missing observation
// leaves its last known baseline in place for the next valid delta.
fn record_sample(
    db: &mut Connection,
    observation: &Observation<'_>,
    current: &LocalStats,
) -> Result<(), Problem> {
    let tx = db.transaction().map_err(db_err)?;
    observe(&tx, observation)?;
    let Observation {
        day,
        session,
        network,
        repeated,
        ..
    } = *observation;
    let (last_network, last_repeated, last_cpu, last_helper_cpu) = tx
        .query_row(
            "SELECT network, repeated, cpu, helper_cpu FROM sample_cursor
         WHERE singleton = 1 AND session = ?",
            [session],
            |row| {
                Ok((
                    row.get::<_, i64>(0)? as u64,
                    row.get::<_, i64>(1)? as u64,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, Option<i64>>(3)?,
                ))
            },
        )
        .optional()
        .map_err(db_err)?
        .unwrap_or_default();
    let cpu_delta = |current: Option<u64>, last: Option<i64>| {
        current.map(|value| value.saturating_sub(last.unwrap_or(0).max(0) as u64) as i64)
    };
    tx.execute(
        "INSERT INTO sample VALUES(?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(day) DO UPDATE SET
             network = network + excluded.network,
             repeated = repeated + excluded.repeated,
             cpu = CASE WHEN excluded.cpu IS NULL THEN cpu
                            ELSE COALESCE(cpu, 0) + excluded.cpu END,
             helper_cpu = CASE WHEN excluded.helper_cpu IS NULL THEN helper_cpu
                                   ELSE COALESCE(helper_cpu, 0) + excluded.helper_cpu END,
             rss = CASE WHEN excluded.rss IS NULL THEN rss
                            ELSE MAX(COALESCE(rss, 0), excluded.rss) END,
             helper_rss = CASE WHEN excluded.helper_rss IS NULL THEN helper_rss
                                   ELSE MAX(COALESCE(helper_rss, 0), excluded.helper_rss) END",
        params![
            day,
            network.saturating_sub(last_network) as i64,
            repeated.saturating_sub(last_repeated) as i64,
            cpu_delta(current.daemon_cpu_ms, last_cpu),
            cpu_delta(current.helper_cpu_ms, last_helper_cpu),
            current.daemon_rss_bytes.map(|v| v as i64),
            current.helper_rss_bytes.map(|v| v as i64),
        ],
    )
    .map_err(db_err)?;
    tx.execute(
        "INSERT OR REPLACE INTO sample_cursor VALUES(1, ?, ?, ?, ?, ?)",
        params![
            session,
            network as i64,
            repeated as i64,
            current.daemon_cpu_ms.map(|v| v as i64).or(last_cpu),
            current.helper_cpu_ms.map(|v| v as i64).or(last_helper_cpu),
        ],
    )
    .map_err(db_err)?;
    prune(&tx, keep(&tx)?)?;
    tx.commit().map_err(db_err)
}

impl AutomationService {
    /// Serialize sample and clear so a pre-clear observation cannot reappear.
    pub(crate) async fn sample(&self) -> Result<(), Problem> {
        let _serial = self.observation.lock().await;
        let session = self.session.to_string();
        let (network, repeated) = self.engine.payload_totals();
        let elapsed_ns =
            i64::try_from(self.session_start.elapsed().as_nanos()).map_err(|_| invalid())?;
        let limits = self.engine.effective_limits()?;
        let day = now() / 86400;
        self.op(move |db| {
            let mut current = LocalStats::default();
            processes(&mut current);
            let observation = Observation {
                day,
                session: &session,
                elapsed_ns,
                network,
                repeated,
                limits: &limits,
            };
            record_sample(db, &observation, &current)
        })
        .await
    }
    pub(super) async fn stats(&self) -> Result<LocalStats, Problem> {
        self.sample().await?;
        let primary_path = self.primary_db.clone();
        let mut stats = self
            .op(move |db| {
                let days = keep(db)?;
                prune(db, days)?;
                let mut stats = db
                    .query_row(
                        "SELECT COALESCE(SUM(files), 0), COALESCE(SUM(useful), 0),
                        COALESCE(SUM(durable), 0),
                        (SELECT COUNT(*) FROM deliveries WHERE state = 'pending'),
                        (SELECT COUNT(*) FROM items WHERE status = 'pending')
                 FROM daily",
                        [],
                        |row| {
                            Ok(LocalStats {
                                published_files: row.get::<_, i64>(0)? as u64,
                                useful_bytes: row.get::<_, i64>(1)? as u64,
                                durable_bytes: row.get::<_, i64>(2)? as u64,
                                queued_hooks: row.get(3)?,
                                pending_items: row.get(4)?,
                                retention_days: days,
                                ..Default::default()
                            })
                        },
                    )
                    .map_err(db_err)?;
                let mut query = db
                    .prepare(
                        "WITH days(day) AS (SELECT day FROM sample UNION SELECT day FROM daily
                                    UNION SELECT day FROM observations)
                 SELECT days.day, COALESCE(d.files, 0), COALESCE(d.useful, 0),
                        COALESCE(d.durable, 0), COALESCE(t.network, 0), COALESCE(t.repeated, 0),
                        t.cpu, t.helper_cpu, t.rss, t.helper_rss,
                        o.measured_ns, o.measured_bytes, o.last_rate, o.peak_rate, o.profile_limits, o.changes, o.errors
                 FROM days
                 LEFT JOIN daily d ON days.day = d.day
                 LEFT JOIN sample t ON days.day = t.day
                 LEFT JOIN observations o ON days.day = o.day
                 ORDER BY days.day DESC LIMIT 365",
                    )
                    .map_err(db_err)?;
                stats.history = query
                    .query_map([], |row| {
                        let optional = |column| {
                            row.get::<_, Option<i64>>(column)
                                .map(|value| value.map(|n| n as u64))
                        };
                        Ok(DayStats {
                            unix_day: row.get(0)?,
                            files: row.get::<_, i64>(1)? as u64,
                            useful_bytes: row.get::<_, i64>(2)? as u64,
                            durable_bytes: row.get::<_, i64>(3)? as u64,
                            accounted_payload_bytes: row.get::<_, i64>(4)? as u64,
                            repeated_range_bytes: row.get::<_, i64>(5)? as u64,
                            daemon_cpu_ms: optional(6)?,
                            helper_cpu_ms: optional(7)?,
                            peak_daemon_rss: optional(8)?,
                            peak_helper_rss: optional(9)?,
                            observation: read_observation(row)?,
                        })
                    })
                    .map_err(db_err)?
                    .collect::<Result<_, _>>()
                    .map_err(db_err)?;
                let primary = Connection::open_with_flags(
                    &*primary_path,
                    rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY
                        | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
                )
                .map_err(db_err)?;
                primary
                    .busy_timeout(Duration::from_secs(2))
                    .map_err(db_err)?;
                let partial: i64 = primary
                    .query_row(
                        "SELECT COALESCE(SUM(json_extract(j.record, '$.job.durable_bytes')), 0)
                 FROM job_catalog c JOIN jobs j ON j.id = c.job_id
                 WHERE c.state IN ('transferring', 'pausing', 'paused', 'cancelling',
                                   'queued', 'finalizing', 'failed', 'interrupted')",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(db_err)?;
                stats.incomplete_http_durable_bytes = partial.try_into().map_err(|_| invalid())?;
                processes(&mut stats);
                Ok(stats)
            })
            .await?;
        (
            stats.session_network_payload_bytes,
            stats.session_retransmitted_range_bytes,
        ) = self.engine.payload_totals();
        stats.last_background_error = self
            .diagnostics
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        Ok(stats)
    }
    pub(super) async fn export(&self, path: PathBuf) -> Result<AutomationReply, Problem> {
        if !path.is_absolute() {
            return Err(invalid());
        }
        let data = serde_json::to_vec_pretty(&self.stats().await?).map_err(|_| invalid())?;
        let target = path.clone();
        tokio::task::spawn_blocking(move || {
            use std::io::Write;
            let io = || {
                problem(
                    "stats_export_failed",
                    "No se pudo publicar el informe local",
                    "Elige un archivo nuevo en un directorio existente con permiso de escritura",
                )
            };
            let parent = target.parent().ok_or_else(invalid)?;
            let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(|_| io())?;
            tmp.write_all(&data)
                .and_then(|_| tmp.as_file().sync_all())
                .map_err(|_| io())?;
            tmp.persist_noclobber(&target).map_err(|_| io())?;
            #[cfg(unix)]
            std::fs::File::open(parent)
                .and_then(|f| f.sync_all())
                .map_err(|_| io())?;
            Ok::<_, Problem>(())
        })
        .await
        .map_err(|_| busy())??;
        Ok(AutomationReply::Exported { path })
    }
    pub(super) async fn clear_stats(&self) -> Result<AutomationReply, Problem> {
        self.sample().await?;
        {
            let _serial = self.observation.lock().await;
            self.op(|db| {
                db.execute_batch(
                    "BEGIN IMMEDIATE;
                     DELETE FROM daily;
                     DELETE FROM sample;
                     DELETE FROM observations;
                     DELETE FROM observation_cursor;
                     UPDATE sample_cursor SET network = 0, repeated = 0;
                     COMMIT",
                )
                .map_err(db_err)
            })
            .await?;
            self.engine.reset_payload_totals();
            *self.diagnostics.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        Ok(AutomationReply::Stats(self.stats().await?))
    }
    pub(super) async fn retention(&self, days: u16) -> Result<AutomationReply, Problem> {
        if !(1..=365).contains(&days) {
            return Err(invalid());
        }
        self.op(move |db| {
            let tx = db.transaction().map_err(db_err)?;
            tx.execute(
                "INSERT OR REPLACE INTO settings VALUES('retention',?)",
                [days.to_string()],
            )
            .map_err(db_err)?;
            prune(&tx, days)?;
            tx.commit().map_err(db_err)
        })
        .await?;
        Ok(AutomationReply::Stats(self.stats().await?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn missing_counters_preserve_daily_totals_peaks_and_session_baseline() {
        let profile = tempfile::tempdir().unwrap();
        let service = AutomationService::open(
            profile.path(),
            Arc::new(profile.path().join("main.sqlite")),
            ProviderService::open(profile.path()).await.unwrap(),
            Engine::new().unwrap(),
        )
        .await
        .unwrap();

        service
            .op(|db| {
                let day = now() / 86400;
                let observed = |daemon, helper| LocalStats {
                    daemon_cpu_ms: daemon,
                    helper_cpu_ms: helper,
                    daemon_rss_bytes: daemon,
                    helper_rss_bytes: helper,
                    ..LocalStats::default()
                };
                let record_sample = |db: &mut Connection,
                                     day,
                                     session: &str,
                                     network,
                                     repeated,
                                     current: &LocalStats| {
                    let limits = liquid_protocol::GlobalLimits::default();
                    super::record_sample(
                        db,
                        &Observation {
                            day,
                            session,
                            elapsed_ns: 0,
                            network,
                            repeated,
                            limits: &limits,
                        },
                        current,
                    )
                };
                let daily = |db: &Connection| {
                    db.query_row(
                        "SELECT cpu, helper_cpu, rss, helper_rss FROM sample WHERE day = ?",
                        [day],
                        |row| {
                            Ok((
                                row.get::<_, Option<i64>>(0)?,
                                row.get::<_, Option<i64>>(1)?,
                                row.get::<_, Option<i64>>(2)?,
                                row.get::<_, Option<i64>>(3)?,
                            ))
                        },
                    )
                    .map_err(db_err)
                };

                record_sample(db, day, "first", 0, 0, &observed(None, None))?;
                assert_eq!(daily(db)?, (None, None, None, None));
                record_sample(db, day, "first", 0, 0, &observed(Some(10), Some(40)))?;
                record_sample(db, day, "first", 0, 0, &observed(None, None))?;
                assert_eq!(daily(db)?, (Some(10), Some(40), Some(10), Some(40)));

                let mut partial = observed(Some(15), None);
                partial.daemon_rss_bytes = Some(2);
                record_sample(db, day, "first", 0, 0, &partial)?;
                assert_eq!(daily(db)?, (Some(15), Some(40), Some(10), Some(40)));
                record_sample(db, day, "first", 0, 0, &observed(None, Some(42)))?;
                assert_eq!(daily(db)?, (Some(15), Some(42), Some(10), Some(42)));

                // A new daemon has fresh cumulative counters even if its first reading failed.
                record_sample(db, day, "second", 0, 0, &observed(None, None))?;
                record_sample(db, day, "second", 0, 0, &observed(Some(3), Some(2)))?;
                assert_eq!(daily(db)?, (Some(18), Some(44), Some(10), Some(42)));
                Ok(())
            })
            .await
            .unwrap();
    }

    #[test]
    fn rates_use_only_measured_intervals_and_limits_follow_the_live_engine() {
        use liquid_protocol::GlobalLimits;
        let db = Connection::open_in_memory().unwrap();
        init(&db).unwrap();
        let engine = Engine::new().unwrap();
        let policy = GlobalLimits {
            global_bytes_per_second: Some(8192),
            host_bytes_per_second: Some(16384),
            ..Default::default()
        };
        engine.set_limits(&policy).unwrap();
        let measure = |day, session: &str, seconds, network| {
            let limits = engine.effective_limits().unwrap();
            observe(
                &db,
                &Observation {
                    day,
                    session,
                    elapsed_ns: seconds * 1_000_000_000_i64,
                    network,
                    repeated: 0,
                    limits: &limits,
                },
            )
            .unwrap()
        };
        let daily = |day| {
            db.query_row(
                "SELECT * FROM observations WHERE day = ?",
                [day],
                read_observation,
            )
            .unwrap()
            .unwrap()
        };
        measure(7, "first", 1_i64, 100);
        assert_eq!(daily(7).mean_payload_bps, None);
        assert_eq!(daily(7).last_limits.as_ref(), Some(&policy));
        measure(7, "first", 2, 200);
        engine.set_environment_cap(Some(4096)).unwrap();
        measure(7, "first", 5, 260);
        count_error(&db, 7).unwrap();
        let observed = daily(7);
        assert_eq!(
            (
                observed.last_payload_bps,
                observed.mean_payload_bps,
                observed.peak_payload_bps
            ),
            (Some(20), Some(40), Some(100))
        );
        assert_eq!(
            (
                observed.observed_payload_bytes,
                observed.observed_duration_ms
            ),
            (160, 4000)
        );
        let effective = observed.last_limits.unwrap();
        assert_eq!(effective.global_bytes_per_second, Some(4096));
        assert_eq!(
            effective.host_bytes_per_second,
            policy.host_bytes_per_second
        );
        assert_eq!((observed.limit_changes, observed.automation_errors), (1, 1));

        measure(7, "second", 1, 8000);
        assert_eq!(daily(7).observed_payload_bytes, 160);
        measure(7, "second", 2, 8200);
        assert_eq!(daily(7).mean_payload_bps, Some(72));
        measure(8, "second", 3, 10000);
        assert_eq!(daily(8).peak_payload_bps, None);
        measure(8, "second", 4, 10000);
        assert_eq!(daily(8).peak_payload_bps, Some(0));
        count_error(&db, 9).unwrap();
        assert_eq!(daily(9).last_limits, None);
        assert_eq!(daily(9).last_payload_bps, None);
    }

    #[tokio::test]
    async fn upgrade_keeps_v1_sample_and_marks_legacy_observations_unknown() {
        let profile = tempfile::tempdir().unwrap();
        let file = profile.path().join("automation.sqlite");
        let legacy_day = now() / 86400 - 1;
        {
            let db = Connection::open(&file).unwrap();
            db.execute_batch("
                CREATE TABLE sample(day INTEGER PRIMARY KEY, network INTEGER NOT NULL,
                    repeated INTEGER NOT NULL, cpu INTEGER,helper_cpu INTEGER,rss INTEGER,helper_rss INTEGER);
                PRAGMA user_version=1;").unwrap();
            db.execute(
                "INSERT INTO sample VALUES(?, 512, 8, 17, NULL, NULL, NULL)",
                [legacy_day],
            )
            .unwrap();
        }
        let service = AutomationService::open(
            profile.path(),
            Arc::new(profile.path().join("state.sqlite")),
            ProviderService::open(profile.path()).await.unwrap(),
            Engine::new().unwrap(),
        )
        .await
        .unwrap();
        service
            .op(move |db| {
                let version: i64 = db
                    .pragma_query_value(None, "user_version", |r| r.get(0))
                    .unwrap();
                assert_eq!(version, 2);
                let (network, obs) = db
                    .query_row(
                        "SELECT sample.network,o.* FROM sample LEFT JOIN observations o USING(day)
                 WHERE sample.day = ?",
                        [legacy_day],
                        |row| Ok((row.get::<_, i64>(0)?, read_observation(row)?)),
                    )
                    .unwrap();
                assert_eq!(network, 512);
                assert_eq!(obs, None);
                count_error(db, legacy_day).unwrap();
                prune(db, 1).unwrap();
                let rows: i64 = db
                    .query_row("SELECT COUNT(*) FROM observations", [], |r| r.get(0))
                    .unwrap();
                assert_eq!(rows, 0);
                Ok(())
            })
            .await
            .unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn windows_sampler_reports_the_daemon_and_separate_helper_counters() {
        let mut stats = LocalStats::default();
        processes(&mut stats);
        assert!(stats.daemon_rss_bytes.unwrap() > 0);
        assert!(stats.daemon_cpu_ms.is_some());
        assert!(stats.helper_cpu_ms.is_some());
        assert!(stats.helper_count.is_some());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_live_child_is_measured_separately_from_the_daemon() {
        let mut worker = std::process::Command::new("/bin/sleep")
            .arg("15")
            .spawn()
            .unwrap();
        let sample = (0..30).find_map(|_| {
            let mut s = LocalStats::default();
            processes(&mut s);
            if s.helper_rss_bytes.unwrap_or(0) > 0 && s.helper_count.unwrap_or(0) > 0 {
                return Some(s);
            }
            std::thread::sleep(Duration::from_millis(20));
            None
        });
        let _ = worker.kill();
        worker.wait().unwrap();
        let s = sample.expect("expected resident helper process");
        assert!(s.daemon_rss_bytes.unwrap() > 0);
    }
}
