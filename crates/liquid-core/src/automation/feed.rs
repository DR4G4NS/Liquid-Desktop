use super::*;
use futures_util::StreamExt;
use liquid_protocol::{Command, Reply};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
const MAX_DOC: usize = 512 * 1024;
const MAX_ITEMS: usize = 256;
struct Candidate {
    key: String,
    hash: String,
    title: String,
    url: Url,
}
fn hash(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn candidates(base: &Url, body: &[u8], filter: &str) -> Result<Vec<Candidate>, Problem> {
    if filter.len() > 128 || filter.chars().any(char::is_control) {
        return Err(invalid());
    }
    let text = std::str::from_utf8(body).map_err(|_| invalid())?;
    let xml = roxmltree::Document::parse_with_options(
        text,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 8192,
            ..Default::default()
        },
    )
    .map_err(|_| {
        problem(
            "feed_xml",
            "El origen no devolvió RSS/Atom válido dentro del límite",
            "Revisa la dirección del feed y su tamaño",
        )
    })?;
    let root = xml.root_element();
    let (parent, tag, atom) = match (root.tag_name().name(), root.tag_name().namespace()) {
        ("rss", _) => (
            root.children()
                .find(|n| n.has_tag_name("channel"))
                .ok_or_else(invalid)?,
            "item",
            false,
        ),
        ("feed", Some("http://www.w3.org/2005/Atom")) => (root, "entry", true),
        _ => return Err(invalid()),
    };
    let mut results = vec![];
    let mut seen = HashSet::new();
    let pattern = filter.to_lowercase();
    for (i, item) in parent
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == tag)
        .enumerate()
    {
        if i >= MAX_ITEMS {
            return Err(full());
        }
        let child = |name: &str| {
            item.children()
                .find(|n| n.is_element() && n.tag_name().name() == name)
        };
        let field = |name: &str| {
            child(name)
                .and_then(|n| n.text())
                .map(str::trim)
                .unwrap_or("")
        };
        let target = if atom {
            let link = |relation: &str| {
                item.children()
                    .find(|n| {
                        n.is_element()
                            && n.tag_name().name() == "link"
                            && n.attribute("rel").unwrap_or("alternate") == relation
                    })
                    .and_then(|n| n.attribute("href"))
            };
            link("enclosure").or_else(|| link("alternate"))
        } else {
            child("enclosure")
                .and_then(|n| n.attribute("url"))
                .or_else(|| child("link").and_then(|n| n.text()))
        };
        let Some(target) = target else { continue };
        let Ok(absolute) = base.join(target.trim()) else {
            continue;
        };
        let Ok(address) = url(absolute.as_str()) else {
            continue;
        };
        let title: String = field("title")
            .chars()
            .filter(|c| !c.is_control())
            .take(160)
            .collect();
        if !title.to_lowercase().contains(&pattern)
            && !address.path().to_lowercase().contains(&pattern)
        {
            continue;
        }
        let id = field(if atom { "id" } else { "guid" });
        let key = hash(if id.is_empty() { address.as_str() } else { id }.as_bytes());
        if seen.insert(key.clone()) {
            results.push(Candidate {
                key,
                hash: hash(
                    encode(&(&title, address.as_str(), field("updated"), field("pubDate")))?
                        .as_bytes(),
                ),
                title,
                url: address,
            });
        }
    }
    Ok(results)
}
enum Fetch {
    Same,
    New(Vec<Candidate>, Option<String>, Option<String>),
}
impl AutomationService {
    async fn fetch(
        &self,
        source: &str,
        filter: &str,
        etag: Option<String>,
        mtime: Option<String>,
    ) -> Result<Fetch, Problem> {
        let base = url(source)?;
        let mut q = self.http.get(base.clone()).header(
            "Accept",
            "application/atom+xml, application/rss+xml, application/xml",
        );
        if let Some(etag) = etag {
            q = q.header("If-None-Match", etag);
        }
        if let Some(value) = mtime {
            q = q.header("If-Modified-Since", value);
        }
        let io = || {
            problem(
                "feed_http",
                "No se pudo consultar el feed",
                "Comprueba su URL, el acceso y la fecha del próximo sondeo",
            )
        };
        let response = q.send().await.map_err(|_| io())?;
        if response.status() == 304 {
            return Ok(Fetch::Same);
        }
        if response.status() != 200
            || response
                .content_length()
                .is_some_and(|n| n > MAX_DOC as u64)
        {
            return Err(io());
        }
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .filter(|s| s.len() <= 256)
                .map(str::to_owned)
        };
        let tag = header("etag");
        let modified = header("last-modified");
        let mut bytes = vec![];
        let mut chunks = response.bytes_stream();
        while let Some(chunk) = chunks.next().await {
            let chunk = chunk.map_err(|_| io())?;
            if chunk.len() > MAX_DOC - bytes.len() {
                return Err(full());
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(Fetch::New(
            candidates(&base, &bytes, filter)?,
            tag,
            modified,
        ))
    }
    pub(super) async fn preview(
        &self,
        source: &str,
        filter: &str,
    ) -> Result<AutomationReply, Problem> {
        let _p = self.feeds.try_acquire().map_err(|_| busy())?;
        let Fetch::New(items, ..) = self.fetch(source, filter, None, None).await? else {
            return Err(invalid());
        };
        Ok(AutomationReply::Items(
            items
                .into_iter()
                .map(|i| FeedItem {
                    title: i.title,
                    origin: i.url.origin().ascii_serialization(),
                    status: "preview".into(),
                    batch_id: None,
                })
                .collect(),
        ))
    }
    pub(super) async fn save_feed(&self, s: FeedSpec) -> Result<AutomationReply, Problem> {
        url(&s.url)?;
        if s.id.is_nil()
            || !title_ok(&s.name)
            || s.contains.len() > 128
            || s.contains.chars().any(char::is_control)
            || !s.directory.is_absolute()
            || s.directory.as_os_str().len() > 1024
            || !(60..=604800).contains(&s.interval_seconds)
        {
            return Err(invalid());
        }
        self.op(move |db| {
            let id = s.id.to_string();
            let tx = db.transaction().map_err(db_err)?;
            let current = tx
                .query_row("SELECT spec FROM feeds WHERE id = ?", [&id], |row| {
                    row.get::<_, String>(0)
                })
                .optional()
                .map_err(db_err)?;
            if let Some(current) = current {
                let previous: FeedSpec = decode(current)?;
                if previous == s {
                    return Ok(());
                }
                if previous.url != s.url {
                    return Err(problem(
                        "feed_identity_changed",
                        "El identificador pertenece a otro origen de feed",
                        "Crea una suscripción nueva para esa URL",
                    ));
                }
            } else {
                let count: u32 = tx
                    .query_row("SELECT COUNT(*) FROM feeds", [], |row| row.get(0))
                    .map_err(db_err)?;
                if count >= 32 {
                    return Err(full());
                }
            }
            tx.execute(
                "INSERT INTO feeds(id, spec, enabled, due) VALUES(?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET
                     spec = excluded.spec, enabled = excluded.enabled,
                     etag = NULL, modified = NULL",
                params![id, encode(&s)?, s.enabled, now()],
            )
            .map_err(db_err)?;
            tx.commit().map_err(db_err)
        })
        .await?;
        self.feed_list().await
    }
    pub(super) async fn feed_list(&self) -> Result<AutomationReply, Problem> {
        self.op(|d| {
            let mut stmt = d
                .prepare("SELECT spec,due,error FROM feeds ORDER BY id")
                .map_err(db_err)?;
            let mut rows = stmt.query([]).map_err(db_err)?;
            let mut out = vec![];
            while let Some(r) = rows.next().map_err(db_err)? {
                let s: FeedSpec = decode(r.get(0).map_err(db_err)?)?;
                out.push(Subscription {
                    id: s.id,
                    name: s.name,
                    enabled: s.enabled,
                    origin: url(&s.url)?.origin().ascii_serialization(),
                    interval_seconds: s.interval_seconds,
                    due: r.get(1).map_err(db_err)?,
                    last_error: r.get(2).map_err(db_err)?,
                });
            }
            Ok(AutomationReply::Feeds(out))
        })
        .await
    }
    pub(super) async fn poll(&self, id: Uuid, manual: bool) -> Result<(), Problem> {
        let _p = self.feeds.try_acquire().map_err(|_| busy())?;
        let key = id.to_string();
        let (raw, etag, modified, failures, due) = self
            .op(move |d| {
                d.query_row(
                    "SELECT spec,etag,modified,failures,due FROM feeds WHERE id=?",
                    [key],
                    |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get(1)?,
                            r.get(2)?,
                            r.get::<_, u32>(3)?,
                            r.get::<_, i64>(4)?,
                        ))
                    },
                )
                .optional()
                .map_err(db_err)?
                .ok_or_else(missing)
            })
            .await?;
        let s: FeedSpec = decode(raw.clone())?;
        if (!manual && !s.enabled) || due > now() {
            return Err(problem(
                "feed_wait",
                "El feed está dentro del intervalo de sondeo",
                "Consulta los candidatos guardados y la fecha del siguiente sondeo",
            ));
        }
        let value = self.fetch(&s.url, &s.contains, etag, modified).await;
        let error = value.as_ref().err().cloned();
        self.op(move |db| {
            let tx = db.transaction().map_err(db_err)?;
            let id = id.to_string();
            let current_spec = tx.query_row(
                "SELECT spec FROM feeds WHERE id = ?",
                [&id],
                |row| row.get::<_, String>(0),
            ).optional().map_err(db_err)?;
            if current_spec.as_ref() != Some(&raw) {
                return Err(missing());
            }
            let interval = i64::from(s.interval_seconds);
            match value {
                Ok(Fetch::New(items, tag, modified)) => {
                    let mut count: i64 = tx.query_row(
                        "SELECT COUNT(*) FROM items WHERE feed = ?",
                        [&id],
                        |row| row.get(0),
                    ).map_err(db_err)?;
                    for item in items {
                        let previous_hash = tx.query_row(
                            "SELECT fingerprint FROM items WHERE feed = ? AND identity = ?",
                            params![id, item.key],
                            |row| row.get::<_, String>(0),
                        ).optional().map_err(db_err)?;
                        if let Some(previous_hash) = previous_hash {
                            if previous_hash != item.hash {
                                tx.execute(
                                    "UPDATE items SET fingerprint = ?, title = ?,
                                         status = CASE WHEN batch IS NULL THEN status ELSE 'updated' END
                                     WHERE feed = ? AND identity = ?",
                                    params![item.hash, item.title, id, item.key],
                                ).map_err(db_err)?;
                            }
                            continue;
                        }
                        if count >= 2048 {
                            tx.execute(
                                "UPDATE feeds SET due = ?, error = 'feed_capacity' WHERE id = ?",
                                params![now() + interval, id],
                            ).map_err(db_err)?;
                            tx.commit().map_err(db_err)?;
                            return Err(full());
                        }
                        tx.execute(
                            "INSERT INTO items(feed, identity, fingerprint, title, url,
                                               directory, status, request)
                             VALUES(?, ?, ?, ?, ?, ?, 'pending', ?)",
                            params![
                                id, item.key, item.hash, item.title, item.url.as_str(),
                                s.directory.to_str().ok_or_else(invalid)?,
                                Uuid::new_v4().to_string(),
                            ],
                        ).map_err(db_err)?;
                        count += 1;
                    }
                    tx.execute(
                        "UPDATE feeds SET etag = ?, modified = ? WHERE id = ?",
                        params![tag, modified, id],
                    ).map_err(db_err)?;
                }
                Ok(Fetch::Same) => {}
                Err(problem) => {
                    let delay = interval.saturating_mul(1_i64 << failures.min(6)).min(604800);
                    tx.execute(
                        "UPDATE feeds SET due = ?, failures = MIN(failures + 1, 7), error = ?
                         WHERE id = ?",
                        params![now() + delay, problem.code, id],
                    ).map_err(db_err)?;
                    return tx.commit().map_err(db_err);
                }
            }
            tx.execute(
                "UPDATE feeds SET due = ?, failures = 0, error = NULL WHERE id = ?",
                params![now() + interval, id],
            ).map_err(db_err)?;
            tx.commit().map_err(db_err)
        }).await?;
        error.map_or(Ok(()), Err)
    }
    pub(super) async fn drain_items(&self, service: &Service) -> Result<(), Problem> {
        let _permit = self.feeds.acquire().await.map_err(|_| busy())?;
        let items = self
            .op(|db| {
                let mut query = db
                    .prepare(
                        "SELECT seq, url, directory, request FROM items
                 WHERE status = 'pending' ORDER BY seq LIMIT 8",
                    )
                    .map_err(db_err)?;
                query
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                            row.get::<_, String>(3)?,
                        ))
                    })
                    .map_err(db_err)?
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(db_err)
            })
            .await?;
        for (seq, url, dir, key) in items {
            let reply = service
                .call_job(Command::CreateBatch {
                    text: url,
                    directory: dir.into(),
                    name: "RSS".into(),
                    idempotency_key: Uuid::parse_str(&key).map_err(|_| invalid())?,
                })
                .await;
            match reply {
                Reply::Batch(b) => {
                    self.op(move |d| {
                        d.execute(
                            "UPDATE items SET status='review',batch=? WHERE seq=? AND request=?",
                            params![b.id.to_string(), seq, key],
                        )
                        .map_err(db_err)?;
                        Ok(())
                    })
                    .await?
                }
                Reply::Error(p) => return Err(p),
                _ => return Err(invalid()),
            }
        }
        Ok(())
    }
    pub(super) async fn feed_items(&self, id: Uuid) -> Result<AutomationReply, Problem> {
        self.op(move |db| {
            let mut query = db
                .prepare(
                    "SELECT title, url, status, batch FROM items
                 WHERE feed = ? ORDER BY seq DESC LIMIT 64",
                )
                .map_err(db_err)?;
            let mut rows = query.query([id.to_string()]).map_err(db_err)?;
            let mut items = vec![];
            while let Some(row) = rows.next().map_err(db_err)? {
                let title = row.get(0).map_err(db_err)?;
                let source: String = row.get(1).map_err(db_err)?;
                let origin = url(&source)?.origin().ascii_serialization();
                let status = row.get(2).map_err(db_err)?;
                let batch: Option<String> = row.get(3).map_err(db_err)?;
                let batch_id = batch
                    .map(|v| Uuid::parse_str(&v))
                    .transpose()
                    .map_err(|_| invalid())?;
                items.push(FeedItem {
                    title,
                    origin,
                    status,
                    batch_id,
                });
            }
            Ok(AutomationReply::Items(items))
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enclosure_identity_survives_atom_reeditions_and_rss_duplicates() {
        let base = url("https://fixture.invalid/news/").unwrap();
        let body = r#"<feed xmlns="http://www.w3.org/2005/Atom"><entry><id>A</id><title>Version A</title><link href="article"/><link rel="enclosure" href="stream.bin"/><updated>1</updated></entry></feed>"#;
        let a = candidates(&base, body.as_bytes(), "version")
            .unwrap()
            .pop()
            .unwrap();
        let b = candidates(
            &base,
            body.replace("Version A", "Version B").as_bytes(),
            "stream",
        )
        .unwrap()
        .pop()
        .unwrap();
        assert_eq!(a.key, b.key);
        assert_ne!(a.hash, b.hash);
        assert_eq!(a.url.as_str(), "https://fixture.invalid/news/stream.bin");
        let item = "<item><guid>id</guid><title>New</title><link>/file</link></item>";
        let rss = format!("<rss><channel>{item}{item}</channel></rss>");
        assert_eq!(candidates(&base, rss.as_bytes(), "").unwrap().len(), 1);
        assert!(
            candidates(&base, rss.as_bytes(), "absent")
                .unwrap()
                .is_empty()
        );
    }
}
