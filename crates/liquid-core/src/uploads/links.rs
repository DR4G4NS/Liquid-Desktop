//! Sharing requires an explicit S3 destination capability. A URL signs GET only
//! for a fresh private copy. Revocation removes the copy and leaves the original.
use super::*;
use remote::{Remote, object, ok, strong};
use reqwest::Method;

fn owned(head: &reqwest::Response, id: Uuid) -> bool {
    head.headers()
        .get("x-amz-meta-liquid-share")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v == id.to_string())
}
fn unsupported() -> Problem {
    problem(
        "upload_links_unavailable",
        "El destino no acreditó el acceso privado, la expiración y la revocación",
        "Comprueba la política del bucket y revoca el registro de preparación para limpiar sus objetos",
    )
}
async fn status(rem: &Remote<'_>, url: &str) -> Result<reqwest::StatusCode, Problem> {
    let request = rem.service.0.http.get(url).header("range", "bytes=0-0");
    tokio::select! {biased; _=rem.stop.cancelled()=>Err(paused()), r=request.send()=>Ok(r.map_err(|_|network())?.status())}
}
fn denied(code: reqwest::StatusCode) -> bool {
    matches!(code.as_u16(), 401 | 403)
}
async fn delete_owned(rem: &Remote<'_>, alias: &Url, id: Uuid) -> Result<(), Problem> {
    if let Some(h) = rem.head(alias).await? {
        if !owned(&h, id) {
            return Err(conflict());
        }
        let tag = strong(&h).ok_or_else(changed)?;
        ok(rem
            .control(
                Method::DELETE,
                alias.clone(),
                &[],
                &[("if-match", &tag)],
                vec![],
            )
            .await?)?;
        if rem.head(alias).await?.is_some() {
            return Err(network());
        }
    }
    Ok(())
}
// Test real access controls using a one-byte disposable object before copying
// personal data. Its name is derivable from the durable intent after a crash.
async fn probe(rem: &Remote<'_>, url: &Url, id: Uuid, now: i64) -> Result<(), Problem> {
    match rem.head(url).await? {
        Some(h) if !owned(&h, id) => return Err(conflict()),
        Some(_) => (),
        None => {
            ok(rem
                .control(
                    Method::PUT,
                    url.clone(),
                    &[],
                    &[
                        ("x-amz-meta-liquid-share", &id.to_string()),
                        ("x-amz-acl", "private"),
                        ("if-none-match", "*"),
                        ("cache-control", "private, no-store"),
                    ],
                    vec![0],
                )
                .await?)?;
        }
    }
    let secret = rem
        .service
        .0
        .providers
        .scoped_secret(rem.d.account, url)
        .await?;
    let signed = sign::presign(rem.d, secret.expose(), url.clone(), now, 60)?;
    let expired = sign::presign(rem.d, secret.expose(), url.clone(), now - 3600, 60)?;
    let permissions = async {
        if !denied(status(rem, url.as_str()).await?)
            || !denied(status(rem, expired.expose()).await?)
            || !status(rem, signed.expose()).await?.is_success()
        {
            return Err(unsupported());
        }
        Ok(())
    }
    .await;
    delete_owned(rem, url, id).await?;
    if !matches!(
        status(rem, signed.expose()).await?.as_u16(),
        401 | 403 | 404
    ) {
        return Err(unsupported());
    }
    permissions
}
pub(super) async fn run(s: &UploadService, request: UploadRequest) -> Result<UploadReply, Problem> {
    let _slot = s.0.links.try_acquire().map_err(|_| busy())?;
    let now = jiff::Timestamp::now().as_second();
    let (id, create) = match request {
        UploadRequest::PublishLink {
            request_id,
            upload,
            expires_seconds,
        } => {
            if !(60..=86400).contains(&expires_seconds) || request_id.is_nil() {
                return Err(invalid());
            }
            (request_id, Some((upload, expires_seconds)))
        }
        UploadRequest::RevealLink { id } | UploadRequest::RevokeLink { id } => (id, None),
        _ => return Err(invalid()),
    };
    let old = s.0.store.link(id).await?;
    let mut link = match (&old, create) {
        (Some(l), Some((u, ttl))) if l.info.upload != u || l.ttl != ttl => return Err(conflict()),
        (Some(l), _) => l.clone(),
        (None, Some((upload, ttl))) => LinkRecord {
            info: ShareLink {
                id,
                upload,
                expires_unix: now + i64::from(ttl),
                state: "preparing".into(),
            },
            alias: format!(".liquid-shares/{}", Uuid::new_v4()),
            verified_etag: None,
            start: now,
            ttl,
        },
        (None, None) => return Err(missing()),
    };
    let r = s.0.store.record(link.info.upload).await?;
    let dest = s.0.store.dest(r.job.destination).await?;
    if !dest.allow_links || dest.backend != Backend::S3 || r.job.state != UploadState::Complete {
        return Err(problem(
            "upload_links_unavailable",
            "El destino no admite enlaces revocables o el archivo no está verificado",
            "Configura explícitamente un destino S3 con permisos de copia privada, lectura y borrado",
        ));
    }
    let token = s.0.stop.child_token();
    let _job = s.0.engine.backend_job_permit(&token).await?;
    let (_permit, debit) = s
        .acquire(Uuid::new_v4(), &dest, &r.job.source, &token)
        .await?;
    let rem = Remote {
        d: &dest,
        service: s,
        stop: &token,
        debit,
    };
    let alias = object(&dest, &link.alias)?;
    let probe_url = object(&dest, &format!("{}-probe", link.alias))?;
    match request {
        UploadRequest::PublishLink { .. } => {
            if link.info.state != "preparing" {
                if link.info.state == "active" && link.info.expires_unix <= now {
                    link.info.state = "expired".into();
                }
                return Ok(UploadReply::Link(link.info));
            }
            if now >= link.info.expires_unix {
                return Err(expired());
            }
            if old.is_none() {
                s.0.store.put_link(link.clone()).await?
            }
            probe(&rem, &probe_url, id, now).await?;
            if let Some(existing) = rem.head(&alias).await? {
                if !owned(&existing, id) {
                    return Err(conflict());
                }
            } else {
                let source = object(&dest, &r.job.key)?;
                let head = rem.head(&source).await?.ok_or_else(missing)?;
                if head
                    .headers()
                    .get("x-amz-meta-liquid-intent")
                    .and_then(|h| h.to_str().ok())
                    != Some(r.job.id.to_string().as_str())
                {
                    return Err(conflict());
                }
                let tag = strong(&head).ok_or_else(changed)?;
                if r.remote_etag.as_ref() != Some(&tag) {
                    return Err(changed());
                }
                let body = remote::metadata(ok(rem
                    .control(
                        Method::PUT,
                        alias.clone(),
                        &[],
                        &[
                            ("x-amz-copy-source", source.path()),
                            ("x-amz-copy-source-if-match", &tag),
                            ("x-amz-metadata-directive", "REPLACE"),
                            ("x-amz-meta-liquid-share", &id.to_string()),
                            ("x-amz-acl", "private"),
                            ("cache-control", "private, no-store"),
                        ],
                        vec![],
                    )
                    .await?)?)
                .await?;
                remote::xml(&body, "ETag")?;
                if !rem.head(&alias).await?.is_some_and(|h| owned(&h, id)) {
                    return Err(changed());
                }
            }
            if !denied(status(&rem, alias.as_str()).await?) {
                delete_owned(&rem, &alias, id).await?;
                return Err(unsupported());
            }
            let head = rem.head(&alias).await?.ok_or_else(changed)?;
            let tag = strong(&head).ok_or_else(changed)?;
            let length = head
                .headers()
                .get("content-length")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            // CopyObject identified the already verified source with a strong
            // source precondition. Multipart ETags need not survive copying.
            if !owned(&head, id) || length != Some(r.job.bytes) {
                return Err(changed());
            }
            link.verified_etag = Some(tag);
            link.info.state = "active".into();
        }
        UploadRequest::RevealLink { .. } => {
            if link.info.state != "active" || link.info.expires_unix <= now {
                return Err(expired());
            }
            let head = rem.head(&alias).await?.ok_or_else(missing)?;
            if !owned(&head, id)
                || link.verified_etag.is_none()
                || strong(&head) != link.verified_etag
            {
                return Err(changed());
            }
            let secret = s.0.providers.scoped_secret(dest.account, &alias).await?;
            let url = sign::presign(&dest, secret.expose(), alias, link.start, link.ttl)?;
            return Ok(UploadReply::Revealed {
                link: link.info,
                url,
            });
        }
        UploadRequest::RevokeLink { .. } => {
            if link.info.state == "revoked" {
                return Ok(UploadReply::Link(link.info));
            }
            link.info.state = "revoking".into();
            s.0.store.put_link(link.clone()).await?;
            delete_owned(&rem, &alias, id).await?;
            delete_owned(&rem, &probe_url, id).await?;
            link.info.state = "revoked".into();
        }
        _ => return Err(invalid()),
    }
    s.0.store.put_link(link.clone()).await?;
    Ok(UploadReply::Link(link.info))
}
fn expired() -> Problem {
    problem(
        "upload_link_expired",
        "El enlace no está activo o ha caducado",
        "Crea un enlace nuevo con una duración explícita",
    )
}
