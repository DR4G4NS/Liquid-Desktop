use super::*;
use crate::scheduler::PayloadBody;
use futures_util::StreamExt;
use reqwest::{Body, Method, Response, StatusCode};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

pub(super) struct Remote<'a> {
    pub d: &'a Destination,
    pub service: &'a UploadService,
    pub stop: &'a CancellationToken,
    pub debit: Arc<PayloadBody>,
}
pub(super) fn object(d: &Destination, key: &str) -> Result<Url, Problem> {
    Url::parse(&format!(
        "{}/{}",
        d.base.trim_end_matches('/'),
        sign::encode(key, true)
    ))
    .map_err(|_| invalid())
}
pub(super) fn strong(r: &Response) -> Option<String> {
    let v = r.headers().get(reqwest::header::ETAG)?.to_str().ok()?;
    if !(2..=256).contains(&v.len())
        || !v.starts_with('"')
        || !v.ends_with('"')
        || v.bytes().any(|b| b < 32 || b == 127)
    {
        return None;
    }
    Some(v.into())
}
pub(super) fn http(status: StatusCode) -> Problem {
    match status.as_u16() {
        401 | 403 => problem(
            "upload_authorization",
            "El destino remoto rechazó la autorización",
            "Revisa la cuenta, su origen y los permisos de lectura y escritura",
        ),
        409 | 412 => conflict(),
        413 | 429 | 507 => problem(
            "upload_quota",
            "El destino rechazó el tamaño, la cuota o la frecuencia",
            "Libera cuota o espera antes de reanudar",
        ),
        301..=399 => problem(
            "upload_redirect",
            "El destino redirige la operación",
            "Revisa la URL final y autoriza ese origen",
        ),
        _ => problem(
            "upload_remote",
            "El servidor no confirmó la operación",
            "Consulta el estado y reanuda cuando vuelva a estar disponible",
        ),
    }
}
pub(super) fn ok(r: Response) -> Result<Response, Problem> {
    if r.status().is_success() {
        Ok(r)
    } else {
        Err(http(r.status()))
    }
}
pub(super) async fn metadata(res: Response) -> Result<Vec<u8>, Problem> {
    tokio::time::timeout(Duration::from_secs(20), read_metadata(res))
        .await
        .map_err(|_| network())?
}
async fn read_metadata(mut res: Response) -> Result<Vec<u8>, Problem> {
    const MAX: usize = 96 * 1024;
    if res.content_length().is_some_and(|n| n > MAX as u64) {
        return Err(limit());
    }
    let mut data = vec![];
    while let Some(chunk) = res.chunk().await.map_err(|_| network())? {
        if chunk.len() > MAX - data.len() {
            return Err(limit());
        }
        data.extend_from_slice(&chunk)
    }
    Ok(data)
}
pub(super) fn xml(b: &[u8], field: &str) -> Result<String, Problem> {
    let txt = std::str::from_utf8(b).map_err(|_| network())?;
    let doc = roxmltree::Document::parse_with_options(
        txt,
        roxmltree::ParsingOptions {
            nodes_limit: 8192,
            ..Default::default()
        },
    )
    .map_err(|_| network())?;
    if doc.root_element().tag_name().name() == "Error" {
        return Err(network());
    }
    doc.descendants()
        .find(|n| n.has_tag_name(field))
        .and_then(|n| n.text())
        .filter(|v| !v.is_empty() && v.len() <= 1024)
        .map(str::to_owned)
        .ok_or_else(network)
}

impl Remote<'_> {
    pub async fn send(
        &self,
        method: Method,
        mut url: Url,
        query: &[(&str, &str)],
        extra: &[(&str, &str)],
        hash: &str,
        body: Option<(Body, u64)>,
    ) -> Result<Response, Problem> {
        check(self.stop)?;
        if !query.is_empty() {
            url.set_query(Some(&sign::query(query)))
        }
        let secret = self
            .service
            .0
            .providers
            .scoped_secret(self.d.account, &url)
            .await?;
        let mut headers = extra
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>();
        let mut builder = self.service.0.http.request(method.clone(), url.clone());
        match self.d.backend {
            Backend::S3 => sign::signed_headers(
                self.d,
                secret.expose(),
                method.as_str(),
                &url,
                &mut headers,
                hash,
            )?,
            Backend::Webdav => {
                builder = builder.basic_auth(&self.d.username, Some(secret.expose()));
            }
        }
        for (k, v) in &headers {
            builder = builder.header(k, v);
        }
        builder = builder.header("accept-encoding", "identity");
        if let Some((body, len)) = body {
            builder = builder.header("content-length", len).body(body)
        }
        tokio::select! {biased;_=self.stop.cancelled()=>Err(paused()), r=builder.send()=>r.map_err(|_|network())}
    }
    pub async fn control(
        &self,
        m: Method,
        url: Url,
        q: &[(&str, &str)],
        headers: &[(&str, &str)],
        bytes: Vec<u8>,
    ) -> Result<Response, Problem> {
        let hash = sign::digest(&bytes);
        let n = bytes.len() as u64;
        let body = if matches!(m, Method::GET | Method::HEAD | Method::DELETE) {
            None
        } else {
            Some((Body::from(bytes), n))
        };
        tokio::time::timeout(
            Duration::from_secs(30),
            self.send(m, url, q, headers, &hash, body),
        )
        .await
        .map_err(|_| network())?
    }
    pub async fn head(&self, url: &Url) -> Result<Option<Response>, Problem> {
        let r = self
            .control(Method::HEAD, url.clone(), &[], &[], vec![])
            .await?;
        if r.status() == StatusCode::NOT_FOUND {
            Ok(None)
        } else {
            ok(r).map(Some)
        }
    }
    #[allow(clippy::too_many_arguments)] // S3 signs each part hash, its query and its conditional headers.
    pub async fn put_bytes(
        &self,
        r: &Record,
        u: Url,
        start: u64,
        len: u64,
        sha: &str,
        q: &[(&str, &str)],
        headers: &[(&str, &str)],
    ) -> Result<Response, Problem> {
        let identity = r.identity.as_ref().ok_or_else(local)?;
        let mut f = disk::reader(r.job.source.clone(), identity).await?;
        f.seek(std::io::SeekFrom::Start(start))
            .await
            .map_err(|_| local())?;
        let debit = self.debit.clone();
        let stop = self.stop.clone();
        let expected = sha.to_owned();
        let stream = futures_util::stream::try_unfold(
            (f, len, Sha256::new(), debit, stop, expected),
            |(mut f, left, mut hash, debit, stop, expected)| async move {
                if left == 0 {
                    return Ok::<_, std::io::Error>(None);
                }
                let n = left.min(disk::CHUNK as u64) as usize;
                let mut chunk = vec![0u8; n];
                tokio::select! {biased;_=stop.cancelled()=>return Err(std::io::Error::other("paused")),r=f.read_exact(&mut chunk)=>r?};
                hash.update(&chunk);
                if left == n as u64 && sign::hex(&hash.clone().finalize()) != expected {
                    return Err(std::io::Error::other("source changed"));
                }
                debit
                    .charge(n as u32, &stop)
                    .await
                    .map_err(|_| std::io::Error::other("budget"))?;
                Ok(Some((
                    chunk,
                    (f, left - n as u64, hash, debit, stop, expected),
                )))
            },
        );
        self.send(
            Method::PUT,
            u,
            q,
            headers,
            sha,
            Some((Body::wrap_stream(stream), len)),
        )
        .await
    }
    pub async fn verify(
        &self,
        url: &Url,
        expected: &disk::Identity,
        tag: Option<&str>,
    ) -> Result<(), Problem> {
        let headers: Vec<_> = tag.into_iter().map(|s| ("if-match", s)).collect();
        let res = ok(self
            .control(Method::GET, url.clone(), &[], &headers, vec![])
            .await?)?;
        if res.status() != StatusCode::OK
            || res.content_length().is_some_and(|len| len != expected.len)
        {
            return Err(changed());
        }
        let mut stream = res.bytes_stream();
        let mut len = 0u64;
        let mut hash = Sha256::new();
        while let Some(data) =
            tokio::select! {biased;_=self.stop.cancelled()=>return Err(paused()),r=stream.next()=>r}
        {
            let bytes = data.map_err(|_| network())?;
            len = len
                .checked_add(bytes.len() as u64)
                .filter(|n| *n <= expected.len)
                .ok_or_else(changed)?;
            for chunk in bytes.chunks(disk::CHUNK) {
                if !chunk.is_empty() {
                    self.debit
                        .charge(chunk.len() as u32, self.stop)
                        .await
                        .map_err(|_| paused())?;
                    hash.update(chunk);
                }
            }
        }
        if len != expected.len || sign::hex(&hash.finalize()) != expected.digest {
            return Err(changed());
        }
        Ok(())
    }
}
