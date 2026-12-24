//! Hosted links are resolved only when an admitted job starts. Neither a
//! landing page nor an unauthenticated ciphertext is a publishable payload.
use super::{
    mega::{self, Mega},
    shared_link::SharedLink,
    *,
};

pub(super) enum HostedFile {
    Shared(SharedLink, Url),
    Mega(Mega),
}

impl HostedFile {
    pub(super) fn parse(url: &Url) -> Result<Option<Self>, Problem> {
        if let Some(mega) = Mega::parse(url)? {
            return Ok(Some(Self::Mega(mega)));
        }
        Ok(SharedLink::parse(url)?.map(|(link, first)| Self::Shared(link, first)))
    }
}

/// Other fragments still have no meaning in the HTTP intake. In particular
/// we never send a MEGA key as part of a GET, Referer or API request.
pub(crate) fn validate_fragment(url: &Url) -> Result<(), Problem> {
    if Mega::parse(url)?.is_none() && url.fragment().is_some() {
        return Err(invalid_url());
    }
    Ok(())
}

/// Explicit name lookup for the Save dialog and the shared "direct" tool.
/// The provider client has a separate request deadline and admission pool.
/// Do not pass the temporary storage ticket to a client.
pub(crate) async fn preview_mega(url: &Url, client: &Client) -> Result<(String, u64), Problem> {
    let mega = Mega::parse(url)?.ok_or_else(invalid_url)?;
    let response = mega
        .request(client)
        .header(header::ACCEPT_ENCODING, "identity")
        .send()
        .await
        .map_err(request_problem)?;
    let bytes = preview_document(response).await?;
    let (_, size, name, _) = mega.resolve(&bytes)?;
    Ok((name, size))
}

async fn preview_document(mut response: reqwest::Response) -> Result<Vec<u8>, Problem> {
    if response.status() != StatusCode::OK {
        return Err(status_problem(response.status()));
    }
    Representation::from_full_response(response.status(), response.headers())?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| body_problem())? {
        if chunk.len() > 128 * 1024 - bytes.len() {
            return Err(unavailable());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Only called by an explicit Direct resolution. Microsoft exposes the name
/// on the second Location. Never visit that signed URL or submit a download
/// form when the user is still choosing a destination.
pub(crate) async fn preview_public_name<L>(
    url: &Url,
    acquire: impl Fn(&str) -> Result<(Client, L), Problem>,
) -> Result<String, Problem> {
    let (link, mut current) = SharedLink::parse(url)?.ok_or_else(unavailable)?;
    for hop in 0..2 {
        let (client, _lease) = acquire(&current.origin().ascii_serialization())?;
        let request = client
            .get(current.clone())
            .header(header::ACCEPT_ENCODING, "identity");
        match &link {
            SharedLink::Microsoft(file) => {
                let response = request
                    .header(header::USER_AGENT, microsoft::USER_AGENT)
                    .send()
                    .await
                    .map_err(request_problem)?;
                if !matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                    return Err(unavailable());
                }
                let to = redirect_target(&current, response.headers())?;
                if !link.allows(&to) {
                    return Err(unavailable());
                }
                if hop == 0
                    && current.host_str() == Some("1drv.ms")
                    && to.host_str() == Some("onedrive.live.com")
                    && to.path().starts_with("/:")
                {
                    current = to;
                    continue;
                }
                return file.suggested_name(&current, &to).ok_or_else(unavailable);
            }
            SharedLink::OneFichier(_) if current.host_str() == Some("1fichier.com") => {
                let response = request.send().await.map_err(request_problem)?;
                if !is_html(response.headers()) {
                    return Err(unavailable());
                }
                let bytes = preview_document(response).await?;
                return tokio::task::spawn_blocking(move || onefichier::preview_name(&bytes))
                    .await
                    .map_err(|_| worker_failed())?;
            }
            _ => return Err(unavailable()),
        }
    }
    Err(unavailable())
}

#[derive(Clone, Copy)]
pub(super) enum DownloadScope<'a> {
    Direct,
    Shared(&'a SharedLink),
    GuestForm(&'a super::onefichier::OneFichier),
    Mega,
}

impl DownloadScope<'_> {
    pub(super) fn check(self, url: &Url) -> Result<(), Problem> {
        match self {
            Self::Direct => Ok(()),
            Self::Mega => mega::validate_download_url(url),
            Self::Shared(link) if link.allows(url) => Ok(()),
            Self::GuestForm(file) if file.allows(url) => Ok(()),
            Self::Shared(_) | Self::GuestForm(_) => Err(unavailable()),
        }
    }
}

pub(super) fn unavailable() -> Problem {
    Problem::new(
        "shared_link_unavailable",
        "El enlace no ofrece un archivo público",
        "Abre el enlace en el navegador y comprueba que permita la descarga",
    )
}

pub(super) fn is_html(headers: &header::HeaderMap) -> bool {
    headers.get_all(header::CONTENT_TYPE).iter().any(|value| {
        value.to_str().ok().is_some_and(|value| {
            let kind = value.split(';').next().unwrap_or_default().trim();
            kind.eq_ignore_ascii_case("text/html")
                || kind.eq_ignore_ascii_case("application/xhtml+xml")
        })
    })
}

// A MEGA URL contains both the public handle and the decryption/authentication
// key. Bind the checkpoint to a digest of that exact input, never to a
// renewable CDN ticket. The empty validator cannot be used for HTTP If-Range.
fn mega_identity(source: &str, total: u64) -> ObservedRepresentation {
    ObservedRepresentation {
        resource_url: format!(
            "mega:{}",
            digest_hex(Sha256::new().chain_update(source.as_bytes()))
        ),
        metadata: Representation {
            total,
            strong_etag: String::new(),
        },
    }
}

fn mega_offset(
    request: &TransferRequest,
    expected: &ObservedRepresentation,
) -> Result<u64, Problem> {
    let Some(point) = &request.resume else {
        return Ok(0);
    };
    if point.segmented
        || point.durable_bytes > expected.metadata.total
        || point.representation.as_ref() != Some(expected)
    {
        return Err(representation_changed());
    }
    Ok(point.durable_bytes)
}

impl Engine {
    /// Read a bounded control document under the same host, queue and
    /// bandwidth limits as the body. Drop the stream before the next GET.
    pub(super) async fn read_metadata(
        &self,
        mut reply: BudgetedResponse,
        request: &TransferRequest,
        cancel: &CancellationToken,
        max: usize,
    ) -> Result<Option<Vec<u8>>, Problem> {
        if reply.status() != StatusCode::OK {
            return Err(status_problem(reply.status()));
        }
        Representation::from_full_response(reply.status(), reply.headers())?;
        if reply.content_length().is_some_and(|n| n > max as u64) {
            return Err(unavailable());
        }
        let admission = self.admission_for(request, reply.url().as_str(), 0, 0, 0)?;
        let scope = self.register_body(&admission, request)?;
        let mut data = Vec::with_capacity(reply.content_length().unwrap_or(0) as usize);
        let mut remaining = self.timeouts.stall;
        loop {
            let started = std::time::Instant::now();
            let chunk = tokio::select! {
                biased;
                _ = cancel.cancelled() => return Ok(None),
                result = timeout(remaining, reply.response.chunk()) =>
                    result.map_err(|_| body_timeout())?.map_err(|_| body_problem())?,
            };
            remaining = remaining
                .checked_sub(started.elapsed())
                .ok_or_else(body_timeout)?;
            let Some(chunk) = chunk else {
                return Ok(Some(data));
            };
            if chunk.len() > max - data.len() {
                return Err(unavailable());
            }
            for part in chunk.chunks(BUFFER_BYTES) {
                if scope.charge(part.len() as u32, cancel).await.is_err() {
                    if cancel.is_cancelled() {
                        return Ok(None);
                    }
                    return Err(worker_failed());
                }
                data.extend_from_slice(part);
            }
        }
    }

    pub(super) async fn open_mega(
        &self,
        mega: &Mega,
        request: &TransferRequest,
        cancel: &CancellationToken,
    ) -> Result<Option<(ValidatedResponse, mega::Decryptor)>, Problem> {
        let admission = self.admission_for(request, mega::API_URL, 1, 1, 0)?;
        let permit = match self.budget.acquire(admission, cancel).await {
            Ok(permit) => permit,
            Err(_) if cancel.is_cancelled() => return Ok(None),
            Err(_) => return Err(worker_failed()),
        };
        let response = tokio::select! {
            biased;
            _ = cancel.cancelled() => return Ok(None),
            result = timeout(self.timeouts.headers, mega.request(&self.client)
                .header(header::ACCEPT_ENCODING, "identity").send()) =>
                result.map_err(|_| header_timeout())?.map_err(request_problem)?,
        };
        let reply = BudgetedResponse {
            response,
            permit: Some(permit),
        };
        let Some(bytes) = self
            .read_metadata(reply, request, cancel, 128 * 1024)
            .await?
        else {
            return Ok(None);
        };
        let (url, total, _name, decryptor) = mega.resolve(&bytes)?;
        let identity = mega_identity(&request.url, total);
        let start = mega_offset(request, &identity)?;
        let already_complete = request.resume.is_some() && start == total;
        let range = (start != 0 && !already_complete).then_some((start, None));
        let Some(response) = self
            .open_http_headers(
                url,
                None,
                range,
                cancel,
                None,
                Some((request, DownloadScope::Mega)),
            )
            .await?
        else {
            return Ok(None);
        };
        if response.status().as_u16() == 509 {
            return Err(Problem::new(
                "mega_quota",
                "Se agotó la cuota de MEGA",
                "Espera a que se renueve la cuota y vuelve a intentarlo",
            ));
        }
        if !response.status().is_success() {
            return Err(status_problem(response.status()));
        }
        if is_html(response.headers()) {
            return Err(unavailable());
        }
        if range.is_some() {
            identity.metadata.validate_range_body(
                start,
                total,
                response.status(),
                response.headers(),
            )?;
        } else {
            Representation::from_full_response(response.status(), response.headers())?;
            if response
                .content_length()
                .is_some_and(|length| length != total)
            {
                return Err(body_problem());
            }
        }
        Ok(Some((
            ValidatedResponse {
                response,
                total: Some(total),
                representation: Some(identity),
                already_complete,
            },
            decryptor,
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

    const LINK: &str = "https://mega.nz/file/Abcdef12#xaDn-k_nJD2cmh2oXOPZ5sWh5flL4iI6lJMXo1Du1-k";
    const RESPONSE: &[u8] = br#"[{"s":25,"g":"https://gfs1.userstorage.mega.co.nz/dl/ticket","at":"4uBRoN41AgGR7DwKheSR8ecQuDeEFiqVZhIll30aKds"}]"#;

    async fn write_part(request: &TransferRequest, ciphertext: &[u8]) -> Written {
        let mega = Mega::parse(&Url::parse(LINK).unwrap()).unwrap().unwrap();
        let (_, length, _, decoder) = mega.resolve(RESPONSE).unwrap();
        let identity = mega_identity(&request.url, length);
        let writer = DiskWriter::start(request, Some(identity), Some(Box::new(decoder)), None)
            .await
            .unwrap();
        for chunk in ciphertext.chunks(7) {
            let mut buf = new_buffer();
            buf[..chunk.len()].copy_from_slice(chunk);
            buf.truncate(chunk.len());
            writer.sender.send(buf).await.unwrap();
        }
        writer.finish().await.unwrap()
    }

    #[tokio::test]
    async fn mega_disk_resume_authenticates_the_entire_plaintext_including_the_durable_prefix() {
        let directory = tempfile::tempdir().unwrap();
        let ciphertext = URL_SAFE_NO_PAD
            .decode("BmCtUYlPlLVCk00wc1bmzF5q6Cy98tComw")
            .unwrap();
        let mut request =
            super::super::tests::request(LINK.to_owned(), directory.path().join("part"));
        let first = write_part(&request, &ciphertext[..11]).await;
        assert_eq!(first.checkpoint.durable_bytes, 11);
        assert_eq!(std::fs::read(&request.temporary).unwrap(), b"Liquid down");
        request.resume = Some(first.checkpoint);
        request.generation += 1;
        assert_eq!(mega_offset(&request, &mega_identity(LINK, 25)).unwrap(), 11);
        assert!(mega_offset(&request, &mega_identity(LINK, 26)).is_err());
        assert!(mega_offset(&request, &mega_identity("another public key", 25)).is_err());
        let second = write_part(&request, &ciphertext[11..]).await;
        second.decryptor.unwrap().finish().unwrap();
        assert_eq!(
            second.local_sha256,
            "51341a1d28bdd7c0148df5fceca19f80dc79499a9855c70fe13b81349ca28b6e"
        );
        assert_eq!(
            std::fs::read(&request.temporary).unwrap(),
            b"Liquid download fixture.\n"
        );
        // An EOF checkpoint is not sufficient. Even an empty response body
        // requires a complete replay and validation before publication.
        request.resume = Some(second.checkpoint);
        write_part(&request, &[])
            .await
            .decryptor
            .unwrap()
            .finish()
            .unwrap();
    }

    #[tokio::test]
    async fn a_matching_length_and_a_local_digest_cannot_replace_the_file_mac() {
        let directory = tempfile::tempdir().unwrap();
        let mut ciphertext = URL_SAFE_NO_PAD
            .decode("BmCtUYlPlLVCk00wc1bmzF5q6Cy98tComw")
            .unwrap();
        ciphertext[0] ^= 1;
        let request = super::super::tests::request(LINK.to_owned(), directory.path().join("part"));
        let written = write_part(&request, &ciphertext).await;
        assert_eq!(written.received, 25);
        assert_eq!(
            written.decryptor.unwrap().finish().unwrap_err().code,
            "mega_integrity"
        );
    }
}
