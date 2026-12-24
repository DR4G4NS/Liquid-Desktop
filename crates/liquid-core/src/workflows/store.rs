use super::*;
use rusqlite::{Connection, OptionalExtension, params};

pub(super) fn encode<T: serde::Serialize>(v: &T) -> Result<String, Problem> {
    serde_json::to_string(v).map_err(|_| db_error())
}
fn decode<T: serde::de::DeserializeOwned>(raw: String) -> Result<T, Problem> {
    serde_json::from_str(&raw).map_err(|_| db_error())
}
pub(super) const MAX_RUNS: i64 = 16_384;
#[derive(Clone)]
pub(super) struct Db(PathBuf);
impl Db {
    pub(super) fn open(profile: &Path) -> Result<Self, Problem> {
        let store = Self(profile.join("workflows.sqlite"));
        let mut c = store.conn()?;
        let version: u32 = c
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(sql)?;
        match version {
            0 => c.execute_batch("BEGIN IMMEDIATE;
                CREATE TABLE rules(id TEXT PRIMARY KEY, detail TEXT NOT NULL, active_ms INTEGER NOT NULL);
                CREATE TABLE retention(slot INTEGER PRIMARY KEY CHECK(slot=1), before_ms INTEGER NOT NULL);
                INSERT INTO retention VALUES(1,-1);
                CREATE TABLE needs_part(path TEXT NOT NULL,run TEXT NOT NULL,PRIMARY KEY(path,run));
                CREATE INDEX run_parts ON needs_part(run);
                CREATE TABLE scratch(slot INTEGER PRIMARY KEY CHECK(slot=1), name TEXT NOT NULL, identity TEXT NOT NULL);
                CREATE TABLE previews(digest TEXT PRIMARY KEY, expires INTEGER NOT NULL, detail TEXT NOT NULL);
                CREATE TABLE artifacts(id TEXT PRIMARY KEY, path TEXT NOT NULL, detail TEXT NOT NULL);
                CREATE INDEX by_path ON artifacts(path);
                CREATE TABLE runs(id TEXT PRIMARY KEY, rule TEXT NOT NULL, artifact TEXT NOT NULL, phase TEXT NOT NULL, state TEXT NOT NULL, due INTEGER NOT NULL, detail TEXT NOT NULL, UNIQUE(rule,artifact));
                CREATE INDEX by_root ON runs(artifact,state);
                CREATE INDEX ready ON runs(state,due);
                PRAGMA user_version=1; COMMIT;").map_err(sql)?,
            1 => (),
            _ => return Err(problem("workflow_schema","La versión del registro de etapas requiere otra versión de Liquid","Abre el perfil con su versión original")),
        }
        c.pragma_update(None, "journal_mode", "WAL").map_err(sql)?;
        let tx = c.transaction().map_err(sql)?;
        clean_scratch(&tx, profile)?;
        let affected = {
            let mut q = tx
                .prepare("SELECT detail FROM runs WHERE state='running' LIMIT 2")
                .map_err(sql)?;
            q.query_map([], |r| r.get::<_, String>(0))
                .map_err(sql)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(sql)?
        };
        if affected.len() > 1 {
            return Err(db_error());
        }
        for raw in affected {
            let mut r: Record = decode(raw)?;
            if r.run.stage == Some(Phase::Command) {
                r.run.state = RunState::OutcomeUnknown;
                r.run.result_code = Some("post_command_interrupted".into());
            } else {
                r.run.state = RunState::Queued;
            }
            save(&tx, &mut r, 0)?;
        }
        tx.commit().map_err(sql)?;
        Ok(store)
    }
    pub(super) fn scratch(&self, profile: &Path) -> Result<tempfile::TempDir, Problem> {
        let mut c = self.conn()?;
        let tx = c
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(sql)?;
        clean_scratch(&tx, profile)?;
        let name = format!(".liquid-work-{}", Uuid::new_v4());
        let scratch = tempfile::Builder::new()
            .prefix(&name)
            .rand_bytes(0)
            .tempdir_in(profile)
            .map_err(|_| disk())?;
        let identity = liquid_protocol::file_identity::identify(&publish::dir(scratch.path())?)
            .map_err(|_| disk())?;
        tx.execute(
            "INSERT INTO scratch VALUES(1,?,?)",
            params![name, encode(&identity)?],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
        Ok(scratch)
    }
    fn conn(&self) -> Result<Connection, Problem> {
        let c = Connection::open_with_flags(
            &self.0,
            rusqlite::OpenFlags::default() | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(sql)?;
        c.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(sql)?;
        c.pragma_update(None, "synchronous", "FULL").map_err(sql)?;
        Ok(c)
    }
    pub(super) async fn tx<T: Send + 'static>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, Problem> + Send + 'static,
    ) -> Result<T, Problem> {
        let me = self.clone();
        tokio::task::spawn_blocking(move || {
            let mut c = me.conn()?;
            let tx = c
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(sql)?;
            let v = f(&tx)?;
            tx.commit().map_err(sql)?;
            Ok(v)
        })
        .await
        .map_err(|_| db_error())?
    }
}
fn clean_scratch(db: &Connection, profile: &Path) -> Result<(), Problem> {
    let row: Option<(String, String)> = db
        .query_row("SELECT name,identity FROM scratch WHERE slot=1", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()
        .map_err(sql)?;
    if let Some((name, raw)) = row {
        let id = name.strip_prefix(".liquid-work-").ok_or_else(changed)?;
        Uuid::parse_str(id).map_err(|_| changed())?;
        let path = profile.join(name);
        match std::fs::symlink_metadata(&path) {
            Ok(_) => {
                let current = liquid_protocol::file_identity::identify(&publish::dir(&path)?)
                    .map_err(|_| disk())?;
                if current != decode(raw)? {
                    return Err(changed());
                }
                std::fs::remove_dir_all(&path).map_err(|_| disk())?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err(disk()),
        }
        db.execute("DELETE FROM scratch WHERE slot=1", [])
            .map_err(sql)?;
    }
    Ok(())
}
pub(super) fn sql(_: rusqlite::Error) -> Problem {
    db_error()
}
pub(super) fn rule(db: &Connection, id: &str) -> Result<Option<Rule>, Problem> {
    db.query_row("SELECT detail FROM rules WHERE id=?", [id], |r| r.get(0))
        .optional()
        .map_err(sql)?
        .map(decode)
        .transpose()
}
pub(super) fn rules(db: &Connection) -> Result<Vec<Rule>, Problem> {
    let mut q = db
        .prepare("SELECT detail FROM rules ORDER BY id LIMIT 33")
        .map_err(sql)?;
    let rows = q.query_map([], |r| r.get::<_, String>(0)).map_err(sql)?;
    let all = rows
        .map(|r| decode(r.map_err(sql)?))
        .collect::<Result<Vec<_>, _>>()?;
    if all.len() > 32 {
        return Err(db_error());
    }
    Ok(all)
}
pub(super) fn preview(db: &Connection, digest: &str, rule: &Rule) -> Result<(), Problem> {
    db.execute("DELETE FROM previews WHERE expires<?", [now()])
        .map_err(sql)?;
    db.execute("INSERT INTO previews VALUES(?,?,?) ON CONFLICT(digest) DO UPDATE SET expires=excluded.expires",params![digest,now()+600_000,encode(rule)?]).map_err(sql)?;
    db.execute("DELETE FROM previews WHERE rowid NOT IN (SELECT rowid FROM previews ORDER BY expires DESC,rowid DESC LIMIT 32)",[]).map_err(sql)?;
    Ok(())
}
pub(super) fn read_preview(db: &Connection, digest: &str) -> Result<Rule, Problem> {
    decode(
        db.query_row(
            "SELECT detail FROM previews WHERE digest=? AND expires>=?",
            params![digest, now()],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?
        .ok_or_else(stale)?,
    )
}
pub(super) fn put_rule(
    db: &Connection,
    rule: &Rule,
    expected_revision: u64,
) -> Result<(), Problem> {
    let current = self::rule(db, &rule.spec.id)?;
    if current.as_ref() == Some(rule) {
        return Ok(());
    }
    if current.as_ref().map(|r| r.revision).unwrap_or(0) != expected_revision {
        return Err(stale());
    }
    if current.is_none() && rules(db)?.len() >= 32 {
        return Err(limit());
    }
    db.execute("INSERT INTO rules VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET detail=excluded.detail,active_ms=excluded.active_ms",params![rule.spec.id,encode(rule)?,now()]).map_err(sql)?;
    Ok(())
}
pub(super) fn artifact(db: &Connection, id: Uuid) -> Result<PublishedArtifact, Problem> {
    decode(
        db.query_row(
            "SELECT detail FROM artifacts WHERE id=?",
            [id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?
        .ok_or_else(missing)?,
    )
}
fn cutoff(db: &Connection) -> Result<i64, Problem> {
    db.query_row("SELECT before_ms FROM retention WHERE slot=1", [], |r| {
        r.get(0)
    })
    .map_err(sql)
}
pub(super) fn prune(db: &Connection, before: i64) -> Result<WorkflowReply, Problem> {
    let before_ms = before.max(cutoff(db)?);
    db.execute("UPDATE retention SET before_ms=? WHERE slot=1", [before_ms])
        .map_err(sql)?;
    let runs = db
        .execute(
            "DELETE FROM runs WHERE state IN ('completed','aborted') AND artifact IN
        (SELECT id FROM artifacts WHERE json_extract(detail,'$.published_ms')<=?)",
            [before_ms],
        )
        .map_err(sql)?;
    let artifacts = db
        .execute(
            "DELETE FROM artifacts WHERE json_extract(detail,'$.published_ms')<=?
        AND NOT EXISTS(SELECT 1 FROM runs WHERE artifact=artifacts.id)
        AND NOT EXISTS(SELECT 1 FROM needs_part WHERE path=artifacts.path)",
            [before_ms],
        )
        .map_err(sql)?;
    Ok(WorkflowReply::Pruned {
        runs: runs as u32,
        artifacts: artifacts as u32,
        before_ms,
    })
}
fn history_full() -> Problem {
    problem(
        "workflow_history_full",
        "Está lleno el historial de automatización",
        "Usa workflows prune para retirar registros cerrados. Revisa las etapas pendientes en workflows runs",
    )
}
pub(super) fn published(db: &Connection, a: &PublishedArtifact) -> Result<(), Problem> {
    let raw = encode(a)?;
    if let Some(old) = db
        .query_row(
            "SELECT detail FROM artifacts WHERE id=?",
            [a.id.to_string()],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(sql)?
    {
        return if old == raw { Ok(()) } else { Err(changed()) };
    }
    let retired = a.published_ms <= cutoff(db)?;
    if retired {
        let needed: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM needs_part WHERE path=?)",
                [a.path.to_str().ok_or_else(bad)?],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if !needed {
            return Ok(());
        }
    }
    let n: i64 = db
        .query_row("SELECT count(*) FROM artifacts", [], |r| r.get(0))
        .map_err(sql)?;
    if n >= MAX_RUNS {
        return Err(history_full());
    }
    db.execute(
        "INSERT INTO artifacts VALUES(?,?,?)",
        params![a.id.to_string(), a.path.to_str().ok_or_else(bad)?, raw],
    )
    .map_err(sql)?;
    let mut eligible = db
        .prepare("SELECT detail FROM rules WHERE active_ms<=? ORDER BY id")
        .map_err(sql)?;
    let items = eligible
        .query_map([a.published_ms], |r| r.get::<_, String>(0))
        .map_err(sql)?;
    for row in items {
        let rev: Rule = decode(row.map_err(sql)?)?;
        if !retired && rev.spec.enabled && matches(&rev.spec.scope, a) {
            create(db, rev, a.clone())?;
        }
    }
    // A multipart run is eligible again only after a new published artifact.
    db.execute("UPDATE runs SET due=0 WHERE state='waiting_parts' AND id IN (SELECT run FROM needs_part WHERE path=?)", [a.path.to_str().ok_or_else(bad)?])
        .map_err(sql)?;
    Ok(())
}
pub(super) fn create(
    db: &Connection,
    rule: Rule,
    a: PublishedArtifact,
) -> Result<WorkflowRun, Problem> {
    if let Some(raw) = db
        .query_row(
            "SELECT detail FROM runs WHERE rule=? AND artifact=?",
            params![rule.spec.id, a.id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?
    {
        let r: Record = decode(raw)?;
        return Ok(r.run);
    }
    if a.published_ms <= cutoff(db)? {
        return Err(problem(
            "workflow_retired",
            "La publicación pertenece al historial retirado",
            "Selecciona un artefacto posterior al corte de mantenimiento",
        ));
    }
    let n: i64 = db
        .query_row("SELECT count(*) FROM runs", [], |r| r.get(0))
        .map_err(sql)?;
    if n >= MAX_RUNS {
        return Err(history_full());
    }
    let id = Uuid::new_v4();
    let stage = phases(&rule.spec).into_iter().next();
    let record = Record {
        run: WorkflowRun {
            id,
            artifact: a,
            rule,
            stage,
            state: RunState::Queued,
            revision: 1,
            result_code: None,
            extracted: None,
            history: vec![],
        },
        stage_id: Uuid::new_v4(),
        retry: false,
        publication: None,
    };
    db.execute(
        "INSERT INTO runs VALUES(?,?,?,?,?,?,?)",
        params![
            id.to_string(),
            record.run.rule.spec.id,
            record.run.artifact.id.to_string(),
            phase(stage),
            state(record.run.state),
            0,
            encode(&record)?
        ],
    )
    .map_err(sql)?;
    if let Some(e) = &record.run.rule.spec.extract {
        for part in 2..=e.parts {
            let path = record
                .run
                .artifact
                .path
                .with_extension(format!("{part:03}"));
            db.execute(
                "INSERT INTO needs_part VALUES(?,?)",
                params![path.to_str().ok_or_else(bad)?, id.to_string()],
            )
            .map_err(sql)?;
        }
    }
    Ok(record.run)
}
pub(super) fn load(db: &Connection, id: Uuid) -> Result<Record, Problem> {
    decode(
        db.query_row(
            "SELECT detail FROM runs WHERE id=?",
            [id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?
        .ok_or_else(missing)?,
    )
}
pub(super) fn save(db: &Connection, r: &mut Record, due: i64) -> Result<(), Problem> {
    if r.run.stage != Some(Phase::Extract) || r.run.state == RunState::Aborted {
        db.execute("DELETE FROM needs_part WHERE run=?", [r.run.id.to_string()])
            .map_err(sql)?;
    }
    r.run.revision = r.run.revision.checked_add(1).ok_or_else(limit)?;
    let n = db
        .execute(
            "UPDATE runs SET phase=?,state=?,due=?,detail=? WHERE id=?",
            params![
                phase(r.run.stage),
                state(r.run.state),
                due,
                encode(r)?,
                r.run.id.to_string()
            ],
        )
        .map_err(sql)?;
    if n != 1 {
        return Err(missing());
    }
    Ok(())
}
pub(super) fn next(db: &Connection) -> Result<Option<Record>, Problem> {
    let raw=db.query_row("SELECT detail FROM runs WHERE state IN ('queued','waiting_parts','waiting_delivery') AND due<=? ORDER BY due,rowid LIMIT 1",[now()],|r|r.get(0)).optional().map_err(sql)?;
    let Some(raw) = raw else { return Ok(None) };
    let mut r: Record = decode(raw)?;
    r.run.state = RunState::Running;
    save(db, &mut r, 0)?;
    Ok(Some(r))
}
pub(super) fn roots(
    db: &Connection,
    before: Option<i64>,
    rule_id: Option<String>,
) -> Result<WorkflowReply, Problem> {
    let rule = rule_id
        .map(|id| rule(db, &id)?.ok_or_else(missing))
        .transpose()?;
    let mut q = db
        .prepare("SELECT rowid,detail FROM artifacts WHERE rowid<? ORDER BY rowid DESC LIMIT 33")
        .map_err(sql)?;
    let mut rows = q.query([before.unwrap_or(i64::MAX)]).map_err(sql)?;
    let mut entries = Vec::new();
    let mut last = None;
    while let Some(row) = rows.next().map_err(sql)? {
        if entries.len() == 32 {
            return Ok(WorkflowReply::Artifacts {
                entries,
                before: last,
                rule,
            });
        }
        last = Some(row.get(0).map_err(sql)?);
        let artifact = decode(row.get(1).map_err(sql)?)?;
        let matches_rule = rule.as_ref().map(|r| matches(&r.spec.scope, &artifact));
        entries.push(Candidate {
            artifact,
            matches_rule,
        });
    }
    Ok(WorkflowReply::Artifacts {
        entries,
        before: None,
        rule,
    })
}
pub(super) fn page(db: &Connection, before: Option<i64>) -> Result<WorkflowReply, Problem> {
    let mut q = db
        .prepare("SELECT rowid,detail FROM runs WHERE rowid<? ORDER BY rowid DESC LIMIT 9")
        .map_err(sql)?;
    let mut rows = q.query([before.unwrap_or(i64::MAX)]).map_err(sql)?;
    let mut all = Vec::new();
    let mut last = None;
    while let Some(row) = rows.next().map_err(sql)? {
        if all.len() == 8 {
            return Ok(WorkflowReply::Runs {
                entries: all,
                before: last,
            });
        }
        last = Some(row.get(0).map_err(sql)?);
        let r: Record = decode(row.get(1).map_err(sql)?)?;
        all.push(r.run);
    }
    Ok(WorkflowReply::Runs {
        entries: all,
        before: None,
    })
}
pub(super) fn pieces(
    db: &Connection,
    a: &PublishedArtifact,
    count: u8,
) -> Result<Option<Vec<PublishedArtifact>>, Problem> {
    if count == 1 {
        return Ok(Some(vec![a.clone()]));
    }
    if a.path.extension().and_then(|p| p.to_str()) != Some("001") {
        return Err(bad());
    }
    let mut out = vec![a.clone()];
    for i in 2..=count {
        let p = a.path.with_extension(format!("{i:03}"));
        let raw = db
            .query_row(
                "SELECT detail FROM artifacts WHERE path=? ORDER BY rowid DESC LIMIT 1",
                [p.to_str().ok_or_else(bad)?],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        let Some(raw) = raw else { return Ok(None) };
        let part: PublishedArtifact = decode(raw)?;
        if part.origin != a.origin || part.queue != a.queue {
            return Err(changed());
        }
        out.push(part);
    }
    Ok(Some(out))
}
