//! A short-lived, origin-scoped authority used for one media response.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) struct MediaTicket {
    service: ProviderService,
    session: Session,
    lease: transport::Lease,
    origin: String,
    issued: AtomicBool,
}
impl ProviderService {
    pub(crate) async fn media_ticket(
        &self,
        account: Uuid,
        url: &Url,
    ) -> Result<super::MediaTicket, Problem> {
        let url = endpoint(url.as_str())?;
        if !credential_transport(&url) {
            return Err(invalid());
        }
        let origin = url.origin().ascii_serialization();
        let scope = origin.clone();
        let session = self
            .db(move |db| {
                let session = db.session(account, &scope)?.ok_or_else(login)?;
                if let Some(delay) = db.wait(&scope, Some(account), now())? {
                    return Err(quota(delay));
                }
                Ok(session)
            })
            .await?;
        let lease = self
            .transports
            .media(&origin, (session.id, session.revision))?;
        Ok(MediaTicket {
            service: self.clone(),
            session,
            lease,
            origin,
            issued: AtomicBool::new(false),
        })
    }
}
fn login() -> Problem {
    problem(
        "provider_login",
        "La sesión no está autenticada",
        "Autoriza la cuenta del origen o desbloquea el almacén del perfil",
    )
}
fn quota(seconds: u64) -> Problem {
    problem(
        "provider_quota",
        "El origen pidió una espera",
        &format!("Reintenta después de {seconds} segundos"),
    )
}
impl MediaTicket {
    pub(crate) fn request(&self, url: &Url) -> Result<reqwest::RequestBuilder, Problem> {
        let url = endpoint(url.as_str())?;
        if url.origin().ascii_serialization() != self.origin {
            return Err(problem(
                "provider_account_scope",
                "La cuenta no pertenece al origen",
                "Elige una cuenta autorizada para ese origen",
            ));
        }
        if self.issued.swap(true, Ordering::AcqRel) {
            return Err(problem(
                "provider_ticket_used",
                "La autorización de esta petición ya se usó",
                "Obtén otra autorización para el recurso",
            ));
        }
        Ok(self.session.authorize_request(self.lease.client.get(url)))
    }
    pub(crate) async fn validate(&self) -> Result<(), Problem> {
        let id = self.session.id;
        let revision = self.session.revision;
        self.service
            .db(move |db| {
                if db.current(id, revision) {
                    Ok(())
                } else {
                    Err(revoked())
                }
            })
            .await
    }
    pub(crate) async fn observe(&self, response: &reqwest::Response) -> Result<(), Problem> {
        self.validate().await?;
        match response.status().as_u16() {
            401 => Err(login()),
            403 => Err(problem(
                "provider_user_action",
                "El origen denegó el acceso",
                "Revisa la autorización de la cuenta antes de reintentar",
            )),
            429 | 503 => {
                let time = now();
                let delay = adapters::retry_delay(
                    response
                        .headers()
                        .get(header::RETRY_AFTER)
                        .and_then(|h| h.to_str().ok()),
                    time,
                )?;
                let end = time
                    .checked_add(delay)
                    .filter(|n| *n <= i64::MAX as u64)
                    .ok_or_else(invalid)?;
                let scope = self.origin.clone();
                let id = self.session.id;
                let revision = self.session.revision;
                self.service
                    .db(move |db| {
                        if !db.current(id, revision) {
                            return Err(revoked());
                        }
                        db.remember_wait(&scope, Some(id), end, time)
                    })
                    .await?;
                Err(quota(delay))
            }
            _ => Ok(()),
        }
    }
}
