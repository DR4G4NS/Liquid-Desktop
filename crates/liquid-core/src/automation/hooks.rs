use super::*;
use crate::workflows::DeliveryState;
use ring::hmac;
use std::net::IpAddr;

fn secure(endpoint: &str) -> Result<Url, Problem> {
    let u = url(endpoint)?;
    if u.scheme() != "https"
        && !u
            .host_str()
            .and_then(|s| s.trim_matches(['[', ']']).parse::<IpAddr>().ok())
            .is_some_and(|ip| ip.is_loopback())
    {
        return Err(invalid());
    }
    Ok(u)
}
fn enqueue(
    db: &Connection,
    s: &HookSpec,
    event: Uuid,
    bytes: Option<u64>,
    stage: bool,
) -> Result<(Uuid, String), Problem> {
    if !s.enabled {
        return Err(problem(
            "hook_disabled",
            "El webhook está desactivado",
            "Actívalo y revisa la etapa antes de reintentar",
        ));
    }
    let key = event.to_string();
    let hook = s.id.to_string();
    if let Some((id, status)) = db
        .query_row(
            "SELECT id,state FROM deliveries WHERE hook=? AND event=?",
            params![hook, key],
            |r| Ok((r.get::<_, String>(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(db_err)?
    {
        return Ok((Uuid::parse_str(&id).map_err(|_| invalid())?, status));
    }
    if db
        .query_row("SELECT COUNT(*) FROM deliveries", [], |r| {
            r.get::<_, i64>(0)
        })
        .map_err(db_err)?
        >= 16384
    {
        return Err(full());
    }
    let id = Uuid::new_v4();
    let kind = if stage {
        "workflow.notification"
    } else {
        "artifact.published"
    };
    let mut data = serde_json::json!({"event_id":id,"type":kind,"version":1});
    if s.include_bytes
        && let Some(bytes) = bytes
    {
        data["bytes"] = bytes.into();
    }
    db.execute(
        "INSERT INTO deliveries(id, hook, event, state, tries, due, body, stage)
         VALUES(?, ?, ?, 'pending', 0, ?, ?, ?)",
        params![id.to_string(), hook, key, now(), encode(&data)?, stage],
    )
    .map_err(db_err)?;
    Ok((id, "pending".into()))
}
impl AutomationService {
    pub(super) async fn save_hook(&self, s: HookSpec) -> Result<AutomationReply, Problem> {
        if !title_ok(&s.name) || s.account.is_nil() || s.id.is_nil() {
            return Err(invalid());
        }
        let endpoint = secure(&s.endpoint)?;
        if s.enabled {
            self.providers.scoped_secret(s.account, &endpoint).await?;
        }
        let _serial = self.hooks.acquire().await.map_err(|_| busy())?;
        self.op(move |db| {
            let tx = db.transaction().map_err(db_err)?;
            let id = s.id.to_string();
            let existing = tx
                .query_row("SELECT spec FROM hooks WHERE id = ?", [&id], |row| {
                    row.get(0)
                })
                .optional()
                .map_err(db_err)?
                .map(decode::<HookSpec>)
                .transpose()?;
            if let Some(previous) = existing {
                if previous == s {
                    return Ok(());
                }
                if previous.endpoint != s.endpoint || previous.account != s.account {
                    return Err(problem(
                        "hook_identity_changed",
                        "La URL o la cuenta pertenecen a otra configuración",
                        "Crea un webhook nuevo para cambiar el destino",
                    ));
                }
            } else {
                let count: u32 = tx
                    .query_row("SELECT COUNT(*) FROM hooks", [], |row| row.get(0))
                    .map_err(db_err)?;
                if count >= 32 {
                    return Err(full());
                }
            }
            let born_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            tx.execute(
                "INSERT INTO hooks VALUES(?, ?, ?)
                 ON CONFLICT(id) DO UPDATE SET spec = excluded.spec, born = excluded.born",
                params![id, encode(&s)?, born_ms],
            )
            .map_err(db_err)?;
            if !s.enabled {
                tx.execute(
                    "UPDATE deliveries SET state = 'cancelled', error = 'hook_disabled'
                     WHERE hook = ? AND state = 'pending'",
                    [id],
                )
                .map_err(db_err)?;
            }
            tx.commit().map_err(db_err)
        })
        .await?;
        self.hook_list().await
    }
    pub(super) async fn hook_list(&self) -> Result<AutomationReply, Problem> {
        self.op(|db| {
            let mut q = db
                .prepare("SELECT spec FROM hooks ORDER BY id")
                .map_err(db_err)?;
            let mut out = vec![];
            let mut rows = q.query([]).map_err(db_err)?;
            while let Some(r) = rows.next().map_err(db_err)? {
                let s: HookSpec = decode(r.get(0).map_err(db_err)?)?;
                out.push(Hook {
                    id: s.id,
                    name: s.name,
                    origin: secure(&s.endpoint)?.origin().ascii_serialization(),
                    enabled: s.enabled,
                    on_publication: s.on_publication,
                    include_bytes: s.include_bytes,
                });
            }
            Ok(AutomationReply::Hooks(out))
        })
        .await
    }
    pub(super) async fn deliveries(&self) -> Result<AutomationReply, Problem> {
        self.op(|db| {
            let mut query = db
                .prepare(
                    "SELECT id, hook, state, tries, due, error FROM deliveries
                 ORDER BY rowid DESC LIMIT 128",
                )
                .map_err(db_err)?;
            let mut deliveries = vec![];
            let mut rows = query.query([]).map_err(db_err)?;
            while let Some(row) = rows.next().map_err(db_err)? {
                let uuid = |column| {
                    let raw: String = row.get(column).map_err(db_err)?;
                    Uuid::parse_str(&raw).map_err(|_| invalid())
                };
                deliveries.push(Delivery {
                    event_id: uuid(0)?,
                    hook_id: uuid(1)?,
                    status: row.get(2).map_err(db_err)?,
                    attempts: row.get(3).map_err(db_err)?,
                    next_attempt: row.get(4).map_err(db_err)?,
                    last_error: row.get(5).map_err(db_err)?,
                });
            }
            Ok(AutomationReply::Deliveries(deliveries))
        })
        .await
    }
    pub(crate) async fn stage_hook(
        &self,
        hook: Uuid,
        stage: Uuid,
        retry: bool,
        bytes: Option<u64>,
    ) -> Result<DeliveryState, Problem> {
        self.op(move |db| {
            let tx = db.transaction().map_err(db_err)?;
            let spec = decode(
                tx.query_row(
                    "SELECT spec FROM hooks WHERE id=?",
                    [hook.to_string()],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db_err)?
                .ok_or_else(missing)?,
            )?;
            let (id, state) = enqueue(&tx, &spec, stage, bytes, true)?;
            let out = match state.as_str() {
                "delivered" => DeliveryState::Finished {
                    receipt: id.to_string(),
                },
                "pending" => DeliveryState::Waiting,
                "failed" if retry => {
                    tx.execute(
                        "UPDATE deliveries SET state='pending',tries=0,due=?,error=NULL WHERE id=?",
                        params![now(), id.to_string()],
                    )
                    .map_err(db_err)?;
                    DeliveryState::Waiting
                }
                _ => {
                    return Err(problem(
                        "hook_delivery_failed",
                        "La entrega necesita revisión",
                        "Comprueba el receptor y su clave antes de reintentar",
                    ));
                }
            };
            tx.commit().map_err(db_err)?;
            Ok(out)
        })
        .await
    }
    pub(crate) async fn published(&self, event: &publications::Event) -> Result<(), Problem> {
        let id = event.artifact.id;
        let day = event.ms / 86400000;
        let ms = event.ms;
        let bytes = i64::try_from(event.bytes).map_err(|_| invalid())?;
        self.op(move |db| {
            let tx = db.transaction().map_err(db_err)?;
            let inserted = tx
                .execute(
                    "INSERT OR IGNORE INTO artifacts VALUES(?, ?, ?)",
                    params![id.to_string(), day, bytes],
                )
                .map_err(db_err)?;
            if inserted > 0 {
                tx.execute(
                    "INSERT INTO daily VALUES(?, 1, ?, ?)
                     ON CONFLICT(day) DO UPDATE SET
                         files = files + 1, useful = useful + excluded.useful,
                         durable = durable + excluded.durable",
                    params![day, bytes, bytes],
                )
                .map_err(db_err)?;
                let mut query = tx
                    .prepare("SELECT spec FROM hooks WHERE born <= ? ORDER BY id")
                    .map_err(db_err)?;
                let mut rows = query.query([ms]).map_err(db_err)?;
                while let Some(row) = rows.next().map_err(db_err)? {
                    let spec: HookSpec = decode(row.get(0).map_err(db_err)?)?;
                    if spec.enabled && spec.on_publication {
                        enqueue(&tx, &spec, id, Some(bytes as u64), false)?;
                    }
                }
            }
            tx.commit().map_err(db_err)
        })
        .await
    }
    pub(super) async fn deliver_one(&self) -> Result<(), Problem> {
        let _serial = self.hooks.acquire().await.map_err(|_| busy())?;
        let row = self
            .op(|db| {
                let tx = db.transaction().map_err(db_err)?;
                let delivery = tx
                    .query_row(
                        "SELECT d.id, h.spec, d.body, d.tries FROM deliveries d
                 JOIN hooks h ON h.id = d.hook
                 WHERE d.state = 'pending' AND d.due <= ?
                 ORDER BY d.due, d.rowid LIMIT 1",
                        [now()],
                        |row| {
                            Ok((
                                row.get::<_, String>(0)?,
                                row.get::<_, String>(1)?,
                                row.get::<_, String>(2)?,
                                row.get::<_, u32>(3)?,
                            ))
                        },
                    )
                    .optional()
                    .map_err(db_err)?;
                if let Some((id, _, _, attempts)) = &delivery {
                    if *attempts >= 5 {
                        tx.execute(
                        "UPDATE deliveries SET state = 'failed', error = 'hook_attempts_exhausted'
                         WHERE id = ?",
                        [id],
                    ).map_err(db_err)?;
                        tx.commit().map_err(db_err)?;
                        return Ok(None);
                    }
                    tx.execute(
                        "UPDATE deliveries SET tries = tries + 1, due = ? WHERE id = ?",
                        params![now() + 30, id],
                    )
                    .map_err(db_err)?;
                }
                tx.commit().map_err(db_err)?;
                Ok(delivery)
            })
            .await?;
        let Some((id, s, body, tries)) = row else {
            return Ok(());
        };
        let spec: HookSpec = decode(s)?;
        let target = secure(&spec.endpoint)?;
        let (done, retry, code, delay) =
            match self.providers.scoped_secret(spec.account, &target).await {
                Err(p) => (false, true, p.code, 60),
                Ok(key) => {
                    let signature = hmac::sign(
                        &hmac::Key::new(hmac::HMAC_SHA256, key.expose().as_bytes()),
                        body.as_bytes(),
                    );
                    let hex: String = signature
                        .as_ref()
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect();
                    match self
                        .http
                        .post(target)
                        .header("Content-Type", "application/json")
                        .header("X-Liquid-Event", &id)
                        .header("X-Liquid-Signature", format!("sha256={hex}"))
                        .body(body)
                        .send()
                        .await
                    {
                        Ok(r) => {
                            let s = r.status();
                            let wait = r
                                .headers()
                                .get("retry-after")
                                .and_then(|h| h.to_str().ok())
                                .and_then(|v| v.parse::<i64>().ok())
                                .unwrap_or(1i64 << tries)
                                .clamp(1, 3600);
                            (
                                s.is_success(),
                                s.is_server_error() || s.as_u16() == 429 || s.as_u16() == 408,
                                format!("http_{}", s.as_u16()),
                                wait,
                            )
                        }
                        Err(_) => (false, true, "hook_unreachable".into(), 1i64 << tries),
                    }
                }
            };
        self.op(move |db| {
            let tx = db.transaction().map_err(db_err)?;
            let updated = tx
                .execute(
                    "UPDATE deliveries SET state=?,due=?,error=? WHERE id=? AND state='pending'",
                    params![
                        if done {
                            "delivered"
                        } else if retry && tries + 1 < 5 {
                            "pending"
                        } else {
                            "failed"
                        },
                        now() + delay,
                        (!done).then_some(code),
                        id
                    ],
                )
                .map_err(db_err)?;
            if updated != 0 && !done {
                stats::count_error(&tx, now() / 86400)?;
            }
            tx.commit().map_err(db_err)
        })
        .await
    }
}
