use super::{bad, limit, manifest::Resource, unsupported};
use crate::{
    engine::{BUFFER_BYTES, Engine},
    scheduler::{ResourcePermit, ScopeKey},
};
use futures_util::StreamExt;
use liquid_protocol::{Problem, Uuid, queues::GENERAL_QUEUE_ID};
use reqwest::{Client, StatusCode, header};
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;
use url::Url;
pub(super) const MANIFEST_MAX: usize = 512 * 1024;
pub(super) const SEGMENT_MAX: usize = 16 * 1024 * 1024;
pub(super) struct Blob {
    pub bytes: Vec<u8>,
    pub tag: Option<String>,
    _reservation: ResourcePermit,
}
pub(super) fn client() -> Result<Client, Problem> {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(12))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| network())
}
fn network() -> Problem {
    Problem::new(
        "media_http",
        "Fallo al leer el recurso multimedia",
        "Comprueba el origen y reanuda el trabajo",
    )
}
pub(super) fn parse_url(s: &str) -> Result<Url, Problem> {
    let url = Url::parse(s).map_err(|_| bad())?;
    if s.len() > 8192
        || !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err(unsupported());
    }
    Ok(url)
}
pub(super) struct Fetch<'a> {
    pub session: Option<(Uuid, &'a crate::providers::ProviderService)>,
    pub engine: &'a Engine,
    pub client: &'a Client,
    pub id: Uuid,
    pub dir: &'a Path,
    pub cancel: &'a CancellationToken,
}
impl Fetch<'_> {
    pub async fn bytes(
        &self,
        res: &Resource,
        max: usize,
        conditional: Option<&str>,
    ) -> Result<Option<Blob>, Problem> {
        let capacity = match res.range {
            Some((_, n)) => usize::try_from(n).map_err(|_| limit())?,
            None => max,
        };
        if capacity > max || capacity == 0 {
            return Err(limit());
        }
        let (budget, limiter) = self.engine.media_budget();
        let admission = self.engine.media_admission(
            self.id,
            &res.url,
            self.dir,
            (capacity.div_ceil(BUFFER_BYTES) + 1) as u16,
        )?;
        let host = admission.host;
        let reservation = budget.acquire(admission, self.cancel).await.map_err(|_| {
            if self.cancel.is_cancelled() {
                super::paused()
            } else {
                limit()
            }
        })?;
        let debit = limiter
            .register_body(host, ScopeKey(self.id), ScopeKey(GENERAL_QUEUE_ID), None)
            .map_err(|_| limit())?;
        // Keep the scoped lease until the entire response has been validated.
        let ticket = match self.session {
            Some((account, broker)) => Some(broker.media_ticket(account, &res.url).await?),
            None => None,
        };
        let mut req = match &ticket {
            Some(ticket) => ticket.request(&res.url)?,
            None => self.client.get(res.url.clone()),
        }
        .header(header::ACCEPT_ENCODING, "identity");
        if let Some((offset, n)) = res.range {
            let end = offset.checked_add(n - 1).ok_or_else(bad)?;
            req = req.header(header::RANGE, format!("bytes={offset}-{end}"));
        }
        if let Some(tag) = conditional {
            req = req.header(header::IF_NONE_MATCH, tag);
        }
        let response = tokio::select! {_ = self.cancel.cancelled()=>return Err(super::paused()),r=req.send()=>r.map_err(|_|network())?};
        if let Some(ticket) = &ticket {
            ticket.observe(&response).await?;
        } else if matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        ) {
            return Err(Problem::new(
                "media_login_required",
                "El origen requiere autorización para leer el recurso",
                "Autoriza una cuenta de ese origen e indica su identificador al abrir el manifiesto",
            ));
        }
        if conditional.is_some() && response.status() == StatusCode::NOT_MODIFIED {
            if response
                .headers()
                .get(header::ETAG)
                .and_then(|h| h.to_str().ok())
                != conditional
            {
                return Err(super::changed());
            }
            return Ok(None);
        }
        if response.status().is_redirection() {
            return Err(Problem::new(
                "media_redirect",
                "El origen redirige la petición multimedia",
                "Revisa la dirección final del manifiesto o renueva la fuente autorizada",
            ));
        }
        if matches!(response.status(), StatusCode::NOT_FOUND | StatusCode::GONE) {
            return Err(Problem::new(
                "media_object_missing",
                "El origen ya no ofrece este objeto",
                "Actualiza el manifiesto o conserva el material confirmado",
            ));
        }
        if response
            .headers()
            .get(header::CONTENT_ENCODING)
            .is_some_and(|v| v != "identity")
        {
            return Err(unsupported());
        }
        if let Some((start, n)) = res.range {
            let value = response
                .headers()
                .get(header::CONTENT_RANGE)
                .and_then(|h| h.to_str().ok())
                .ok_or_else(bad)?;
            let (b, total) = value
                .strip_prefix("bytes ")
                .and_then(|v| v.split_once('/'))
                .ok_or_else(bad)?;
            let end = start.checked_add(n - 1).ok_or_else(bad)?;
            if response.status() != StatusCode::PARTIAL_CONTENT
                || b != format!("{start}-{end}")
                || total.parse::<u64>().map_or(true, |n| n <= end)
            {
                return Err(bad());
            }
        } else if response.status() != StatusCode::OK {
            return Err(network());
        }
        if response
            .content_length()
            .is_some_and(|n| n > capacity as u64)
        {
            return Err(limit());
        }
        let tag = response
            .headers()
            .get(header::ETAG)
            .and_then(|h| h.to_str().ok())
            .filter(|s| s.len() <= 256 && s.starts_with('"') && s.ends_with('"'))
            .map(str::to_owned);
        let mut chunks = response.bytes_stream();
        let mut bytes = Vec::with_capacity(capacity);
        while let Some(chunk) = tokio::select! {_=self.cancel.cancelled()=>return Err(super::paused()),c=chunks.next()=>c}
        {
            let chunk = chunk.map_err(|_| network())?;
            if chunk.len() > capacity - bytes.len() {
                return Err(limit());
            }
            for part in chunk.chunks(BUFFER_BYTES) {
                if !part.is_empty() {
                    debit
                        .charge(part.len() as u32, self.cancel)
                        .await
                        .map_err(|_| {
                            if self.cancel.is_cancelled() {
                                super::paused()
                            } else {
                                network()
                            }
                        })?;
                    bytes.extend_from_slice(part);
                }
            }
        }
        if bytes.is_empty() || res.range.is_some_and(|(_, n)| n != bytes.len() as u64) {
            return Err(bad());
        }
        if let Some(ticket) = &ticket {
            ticket.validate().await?;
        }
        Ok(Some(Blob {
            bytes,
            tag,
            _reservation: reservation,
        }))
    }
    pub async fn get(&self, res: &Resource, max: usize) -> Result<Blob, Problem> {
        self.bytes(res, max, None).await?.ok_or_else(bad)
    }
}
pub(super) fn whole(url: Url) -> Resource {
    Resource { url, range: None }
}
