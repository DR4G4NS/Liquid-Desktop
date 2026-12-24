use super::*;
use remote::{Remote, object, ok, strong};
use reqwest::{Method, StatusCode};

fn owner(head: &reqwest::Response, id: Uuid) -> bool {
    head.headers()
        .get("x-amz-meta-liquid-intent")
        .and_then(|s| s.to_str().ok())
        .is_some_and(|s| s == id.to_string())
}
pub(super) fn dav_stage(r: &Record) -> String {
    let leaf = format!(".liquid-stage-{}", r.stage);
    r.job
        .key
        .rsplit_once('/')
        .map_or(leaf.clone(), |(dir, _)| format!("{dir}/{leaf}"))
}
fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn ambiguous() -> Problem {
    problem(
        "upload_ambiguous",
        "El servidor pudo aceptar la operación antes de la desconexión",
        "Inspecciona el destino. Para WebDAV puedes confirmar el objeto mediante lectura íntegra; para un multipart sin ID revisa las cargas incompletas en el servidor",
    )
}
fn cleanup() -> Problem {
    problem(
        "upload_cleanup_review",
        "Falta una prueba de propiedad para retirar el temporal remoto",
        "Revisa el temporal o multipart en el destino antes de confirmar su limpieza",
    )
}
pub(super) async fn execute(
    s: &UploadService,
    rem: &Remote<'_>,
    r: &mut Record,
    confirm: bool,
) -> Result<(), Problem> {
    let id = disk::fingerprint(r.job.source.clone(), rem.stop.clone()).await?;
    if r.expected.as_ref().is_some_and(|d| d != &id.digest)
        || r.identity.as_ref().is_some_and(|old| old != &id)
    {
        return Err(changed());
    }
    r.job.bytes = id.len;
    r.job.local_sha256 = Some(id.digest.clone());
    r.identity = Some(id.clone());
    s.0.store.save(r).await?;
    let url = object(rem.d, &r.job.key)?;
    match rem.d.backend {
        Backend::S3 => s3(s, rem, r, &id, &url).await?,
        Backend::Webdav => dav(s, rem, r, &id, &url, confirm).await?,
    }
    r.job.remote_sha256 = Some(id.digest);
    r.job.state = UploadState::Complete;
    r.job.error = None;
    s.0.store.save(r).await
}
async fn s3(
    s: &UploadService,
    rem: &Remote<'_>,
    r: &mut Record,
    id: &disk::Identity,
    url: &Url,
) -> Result<(), Problem> {
    if let Some(head) = rem.head(url).await? {
        if !owner(&head, r.job.id) {
            return Err(conflict());
        }
        r.remote_etag = strong(&head);
        return rem.verify(url, id, r.remote_etag.as_deref()).await;
    }
    let job = r.job.id.to_string();
    if id.len <= disk::PART {
        ok(rem
            .put_bytes(
                r,
                url.clone(),
                0,
                id.len,
                &id.digest,
                &[],
                &[("if-none-match", "*"), ("x-amz-meta-liquid-intent", &job)],
            )
            .await?)?;
    } else {
        if r.multipart.is_none() {
            if r.initiating {
                return Err(ambiguous());
            }
            r.initiating = true;
            s.0.store.save(r).await?;
            let result = rem
                .control(
                    Method::POST,
                    url.clone(),
                    &[("uploads", "")],
                    &[("x-amz-meta-liquid-intent", &job)],
                    vec![],
                )
                .await?;
            if result.status().is_client_error() {
                r.initiating = false;
                s.0.store.save(r).await?;
                return Err(remote::http(result.status()));
            }
            let response = remote::metadata(ok(result)?).await?;
            r.multipart = Some(remote::xml(&response, "UploadId")?);
            r.initiating = false;
            s.0.store.save(r).await?;
        }
        let upload = r.multipart.clone().ok_or_else(ambiguous)?;
        // Part numbers are replaceable before Complete. A part whose reply was
        // lost is safely sent again; acknowledged parts stay in the private ledger.
        for i in r.parts.len()..id.parts.len() {
            let start = i as u64 * disk::PART;
            let len = (id.len - start).min(disk::PART);
            let number = (i + 1).to_string();
            let response = ok(rem
                .put_bytes(
                    r,
                    url.clone(),
                    start,
                    len,
                    &id.parts[i],
                    &[("partNumber", &number), ("uploadId", &upload)],
                    &[],
                )
                .await?)?;
            let tag = strong(&response).ok_or_else(network)?;
            r.parts.push(tag);
            r.job.checkpoint_bytes = start + len;
            s.0.store.save(r).await?;
        }
        let mut xml = String::from("<CompleteMultipartUpload>");
        for (i, etag) in r.parts.iter().enumerate() {
            use std::fmt::Write;
            write!(
                xml,
                "<Part><PartNumber>{}</PartNumber><ETag>{}</ETag></Part>",
                i + 1,
                xml_escape(etag)
            )
            .expect("String writer");
        }
        xml.push_str("</CompleteMultipartUpload>");
        let bytes = remote::metadata(ok(rem
            .control(
                Method::POST,
                url.clone(),
                &[("uploadId", &upload)],
                &[("if-none-match", "*"), ("content-type", "application/xml")],
                xml.into_bytes(),
            )
            .await?)?)
        .await?;
        // Some servers return HTTP 200 with an XML Error for Complete.
        remote::xml(&bytes, "ETag")?;
    }
    let head = rem.head(url).await?.ok_or_else(network)?;
    if !owner(&head, r.job.id) {
        return Err(conflict());
    }
    r.remote_etag = strong(&head);
    rem.verify(url, id, r.remote_etag.as_deref()).await
}
async fn dav(
    s: &UploadService,
    rem: &Remote<'_>,
    r: &mut Record,
    id: &disk::Identity,
    url: &Url,
    confirm: bool,
) -> Result<(), Problem> {
    let stage = object(rem.d, &dav_stage(r))?;
    if let Some(final_head) = rem.head(url).await? {
        if !r.publishing {
            return Err(conflict());
        }
        if !r.published && !confirm {
            return Err(ambiguous());
        }
        rem.verify(url, id, strong(&final_head).as_deref()).await?;
        if rem.head(&stage).await?.is_some() {
            return Err(conflict());
        }
        return Ok(());
    }
    if confirm {
        return Err(conflict());
    }
    let existing = rem.head(&stage).await?;
    if existing.is_some() && !r.attempted {
        return Err(conflict());
    }
    let mut head = existing;
    if head.is_none() {
        r.attempted = true;
        s.0.store.save(r).await?;
        ok(rem
            .put_bytes(
                r,
                stage.clone(),
                0,
                id.len,
                &id.digest,
                &[],
                &[("if-none-match", "*")],
            )
            .await?)?;
        head = rem.head(&stage).await?;
    }
    let tag = head.as_ref().and_then(strong);
    rem.verify(&stage, id, tag.as_deref()).await?;
    r.dav_tag = tag.clone();
    r.publishing = true;
    s.0.store.save(r).await?;
    let mut headers = vec![("destination", url.as_str()), ("overwrite", "F")];
    if let Some(t) = tag.as_deref() {
        headers.push(("if-match", t))
    }
    let mv = Method::from_bytes(b"MOVE").expect("WebDAV method");
    let response = rem.control(mv, stage, &[], &headers, vec![]).await?;
    if matches!(
        response.status().as_u16(),
        401 | 403 | 405 | 409 | 412 | 423 | 507
    ) {
        // This server positively rejected the MOVE. A final key that appeared
        // concurrently belongs to someone else; cleanup may still remove our stage.
        r.publishing = false;
        s.0.store.save(r).await?;
        return Err(remote::http(response.status()));
    }
    ok(response)?;
    r.published = true;
    s.0.store.save(r).await?;
    rem.verify(url, id, None).await
}

async fn no_pending_multipart(rem: &Remote<'_>, r: &Record) -> Result<(), Problem> {
    let mut bucket = Url::parse(&rem.d.base).map_err(|_| invalid())?;
    let (name, prefix) = bucket
        .path()
        .trim_start_matches('/')
        .split_once('/')
        .unwrap_or((bucket.path().trim_start_matches('/'), ""));
    let key = if prefix.is_empty() {
        r.job.key.clone()
    } else {
        format!("{prefix}/{}", r.job.key)
    };
    let path = format!("/{name}");
    bucket.set_path(&path);
    let body = remote::metadata(ok(rem
        .control(
            Method::GET,
            bucket,
            &[("uploads", ""), ("prefix", &key), ("max-uploads", "32")],
            &[],
            vec![],
        )
        .await?)?)
    .await?;
    let doc = roxmltree::Document::parse(std::str::from_utf8(&body).map_err(|_| network())?)
        .map_err(|_| network())?;
    if !doc
        .root_element()
        .has_tag_name("ListMultipartUploadsResult")
        || !doc
            .descendants()
            .any(|n| n.has_tag_name("IsTruncated") && n.text() == Some("false"))
        || doc
            .descendants()
            .any(|n| n.has_tag_name("Key") && n.text() == Some(&key))
    {
        return Err(cleanup());
    }
    Ok(())
}
pub(super) async fn abort(rem: &Remote<'_>, r: &mut Record) -> Result<(), Problem> {
    if r.initiating {
        return no_pending_multipart(rem, r).await;
    }
    if !r.attempted && r.multipart.is_none() && r.identity.is_none() {
        return Ok(());
    }
    let url = object(rem.d, &r.job.key)?;
    if let Some(head) = rem.head(&url).await? {
        if owner(&head, r.job.id) || (r.publishing && r.published) {
            let id = r.identity.as_ref().ok_or_else(changed)?;
            r.remote_etag = strong(&head);
            rem.verify(&url, id, r.remote_etag.as_deref()).await?;
            r.job.remote_sha256 = Some(id.digest.clone());
            r.job.state = UploadState::Complete;
            return Ok(());
        }
        if r.publishing {
            return Err(ambiguous());
        }
    }
    match rem.d.backend {
        Backend::S3 => {
            if let Some(upload) = &r.multipart {
                let res = rem
                    .control(Method::DELETE, url, &[("uploadId", upload)], &[], vec![])
                    .await?;
                if res.status() != StatusCode::NOT_FOUND {
                    ok(res)?;
                }
            }
        }
        Backend::Webdav if r.attempted => {
            let stage = object(rem.d, &dav_stage(r))?;
            if let Some(head) = rem.head(&stage).await? {
                let observed = strong(&head).ok_or_else(cleanup)?;
                if let Some(tag) = &r.dav_tag {
                    if tag != &observed {
                        return Err(cleanup());
                    }
                } else {
                    rem.verify(
                        &stage,
                        r.identity.as_ref().ok_or_else(cleanup)?,
                        Some(&observed),
                    )
                    .await?;
                }
                ok(rem
                    .control(
                        Method::DELETE,
                        stage,
                        &[],
                        &[("if-match", &observed)],
                        vec![],
                    )
                    .await?)?;
            }
        }
        _ => (),
    }
    Ok(())
}
