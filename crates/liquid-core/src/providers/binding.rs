//! Persisted in the same bounded job record as the accepted source transition.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct RenewalBinding {
    pub(super) source: ProviderSource,
    pub(super) resource: String,
    pub(super) sha256: String,
}

impl RenewalBinding {
    pub(crate) fn install_in(self, record: &mut crate::store::StoredJob) -> Result<(), Problem> {
        let url = endpoint(&self.source.url)?;
        if url.query().is_some()
            || self.resource.is_empty()
            || self.resource.len() > 256
            || self.resource.chars().any(char::is_control)
            || !matches!(
                self.source.family,
                ProviderFamily::Collection | ProviderFamily::Session
            )
            || self.sha256 != liquid_protocol::normalize_sha256(&self.sha256)?
            || record.job.expected_sha256.as_ref() != Some(&self.sha256)
        {
            return Err(invalid());
        }
        if record
            .renewal_binding
            .as_ref()
            .is_some_and(|old| *old != self)
        {
            return Err(problem(
                "provider_binding_conflict",
                "La fuente de renovación registrada es distinta",
                "Usa la fuente y el identificador originales",
            ));
        }
        record.renewal_binding = Some(self);
        Ok(())
    }
}
