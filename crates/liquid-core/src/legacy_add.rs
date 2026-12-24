//! Immutable evidence for legacy Add, separate from the mutable Job snapshot.
use liquid_protocol::{
    Job, JobState, Problem, StartMode, TransferMetrics, TransferMode, TransferPolicy, Uuid,
    Verification, normalize_sha256,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fmt,
    path::{Path, PathBuf},
};

/// Validated, bounded request data. Only its digest and proven canonical target
/// are persisted; no second copy of a possibly signed source URL is necessary.
#[derive(Clone)]
pub struct Intent {
    url: String,
    source: String,
    destination: PathBuf,
    expected_sha256: Option<String>,
    policy: TransferPolicy,
    start_mode: StartMode,
    digest: String,
}
impl fmt::Debug for Intent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LegacyAddIntent { redacted }")
    }
}

// Freeze the original policy serialization instead of hashing a growing public
// command/configuration type. Field order and omission rules are V1's contract.
#[derive(Serialize)]
struct PolicyV1 {
    mode: TransferMode,
    max_streams: u16,
    bytes_per_second: Option<u64>,
}
impl From<&TransferPolicy> for PolicyV1 {
    fn from(value: &TransferPolicy) -> Self {
        // Deliberately exhaustive: a future policy field must choose an intent
        // version/projection explicitly rather than silently escaping the hash.
        let TransferPolicy {
            mode,
            max_streams,
            bytes_per_second,
        } = value;
        Self {
            mode: *mode,
            max_streams: *max_streams,
            bytes_per_second: *bytes_per_second,
        }
    }
}

fn invalid_path() -> Problem {
    Problem::new(
        "invalid_destination",
        "El destino no es una ruta absoluta válida",
        "Elige un archivo dentro de una carpeta accesible; conserva la clave de una intención ya aceptada",
    )
}
fn path_text(path: &Path) -> Result<&str, Problem> {
    let value = path.to_str().ok_or_else(invalid_path)?;
    // 1024 permits exact textual proof of previously canonicalized targets;
    // preparing a NEW target still uses normalize_destination's raw512 budget.
    if !path.is_absolute() || value.is_empty() || value.len() > 1024 || value.contains('\0') {
        return Err(invalid_path());
    }
    Ok(value)
}

impl Intent {
    pub fn new(
        start_mode: StartMode,
        url: String,
        destination: PathBuf,
        expected_sha256: Option<String>,
        policy: TransferPolicy,
    ) -> Result<Self, Problem> {
        policy.validate()?;
        let expected_sha256 = expected_sha256
            .as_deref()
            .map(normalize_sha256)
            .transpose()?;
        let (_, source) = crate::service::validate_url(&url)?;
        let text = path_text(&destination)?;
        let encoded = serde_json::to_vec(&(
            "legacy-add-raw-v1",
            &url,
            text,
            &expected_sha256,
            PolicyV1::from(&policy),
            start_mode,
        ))
        .map_err(|_| invalid_path())?;
        let digest = hex(&encoded);
        Ok(Self {
            url,
            source,
            destination,
            expected_sha256,
            policy,
            start_mode,
            digest,
        })
    }
    pub fn raw_digest(&self) -> &str {
        &self.digest
    }
    pub fn destination(&self) -> &Path {
        &self.destination
    }
    pub fn validate_new_metadata(&self) -> Result<(), Problem> {
        crate::service::validate_new_url(&self.url).map(|_| ())
    }
    pub fn fingerprint(&self, canonical: &Path) -> Result<String, Problem> {
        fingerprint(
            self.start_mode,
            &self.url,
            canonical,
            self.expected_sha256.as_deref(),
            &self.policy,
        )
    }
    /// Only call after a Missing probe and successful destination validation.
    /// This creates metadata, never a file or a transfer worker.
    pub fn prepare(
        &self,
        canonical: PathBuf,
    ) -> Result<(crate::store::StoredJob, String), Problem> {
        self.validate_new_metadata()?;
        let fingerprint = self.fingerprint(&canonical)?;
        Ok((self.record(canonical, Uuid::new_v4())?, fingerprint))
    }
    fn record(&self, canonical: PathBuf, id: Uuid) -> Result<crate::store::StoredJob, Problem> {
        let name = canonical
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(invalid_path)?
            .to_owned();
        let temporary = canonical.with_file_name(format!(".liquid-{id}-1.part"));
        Ok(crate::store::StoredJob {
            renewal_binding: None,
            batch_origin: None,
            mirrors: Vec::new(),
            mirror_index: 0,
            publication: None,
            checkpoint: None,
            resume_pending: false,
            attempts: Vec::new(),
            representation: None,
            job: Job {
                placement: Default::default(),
                mirror_origins: Vec::new(),
                policy: self.policy.clone(),
                metrics: TransferMetrics::default(),
                verification: if self.expected_sha256.is_some() {
                    Verification::Pending
                } else {
                    Verification::NotRequested
                },
                expected_sha256: self.expected_sha256.clone(),
                durable_bytes: 0,
                resumable: false,
                id,
                revision: 1,
                generation: 0,
                name,
                source: self.source.clone(),
                destination: canonical,
                state: if self.start_mode == StartMode::Held {
                    JobState::Held
                } else {
                    JobState::Queued
                },
                received: 0,
                total: None,
                local_sha256: None,
                problem: None,
            },
            url: self.url.clone(),
            temporary,
        })
    }
    /// The Store independently checks that the new row is a fresh realization
    /// of this intent. Current Job fields are NEVER used to prove a replay.
    pub fn matches_prepared(
        &self,
        record: &crate::store::StoredJob,
        canonical: &Path,
    ) -> Result<bool, Problem> {
        let mut expected = self.record(canonical.to_path_buf(), record.job.id)?;
        expected.job.placement.order = record.job.placement.order;
        Ok(serde_json::to_value(expected).map_err(|_| invalid_path())?
            == serde_json::to_value(record).map_err(|_| invalid_path())?)
    }
}

/// Historical V1: preserve the exact URL, normalized reference, baseline policy
/// omission and Immediate's pre-start_mode representation, with no filesystem.
pub(crate) fn fingerprint(
    start_mode: StartMode,
    url: &str,
    destination: &Path,
    reference: Option<&str>,
    policy: &TransferPolicy,
) -> Result<String, Problem> {
    let destination = path_text(destination)?;
    let mut digest = Sha256::new();
    digest.update(url.as_bytes());
    digest.update([0]);
    digest.update(destination.as_bytes());
    if let Some(reference) = reference {
        digest.update([0]);
        digest.update(reference.as_bytes());
    }
    if policy.mode != TransferMode::Auto
        || policy.max_streams != 8
        || policy.bytes_per_second.is_some()
    {
        digest.update([0]);
        digest.update(serde_json::to_vec(&PolicyV1::from(policy)).map_err(|_| invalid_path())?);
    }
    if start_mode == StartMode::Held {
        digest.update(b"\0start_mode:held");
    }
    Ok(digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub(crate) fn unverifiable(id: Uuid) -> Problem {
    Problem::new(
        "legacy_replay_unverifiable",
        "La clave ya está aceptada, pero falta evidencia para comparar este destino",
        &format!(
            "Inspecciona el trabajo {id} y conserva su clave. Restaura el acceso a la carpeta de la solicitud y reintenta; no uses otra clave para recuperar el mismo trabajo"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn path(name: &str) -> PathBuf {
        std::env::temp_dir().join(name)
    }
    #[test]
    fn immutable_raw_digest_separates_every_intention_field_and_normalizes_only_sha() {
        let target = path("liquid-intent.bin");
        let url = "https://example.test/a?signature=private&b=%2f";
        let make =
            |url: &str,
             dest: PathBuf,
             sha: Option<String>,
             policy: TransferPolicy,
             mode: StartMode| Intent::new(mode, url.into(), dest, sha, policy).unwrap();
        let base = make(
            url,
            target.clone(),
            Some("AB".repeat(32)),
            TransferPolicy::default(),
            StartMode::Held,
        );
        assert_eq!(
            base.raw_digest(),
            make(
                url,
                target.clone(),
                Some("ab".repeat(32)),
                TransferPolicy::default(),
                StartMode::Held
            )
            .raw_digest()
        );
        for changed in [
            make(
                "https://example.test/a?b=%2f&signature=private",
                target.clone(),
                Some("AB".repeat(32)),
                TransferPolicy::default(),
                StartMode::Held,
            ),
            make(
                url,
                path("other.bin"),
                Some("AB".repeat(32)),
                TransferPolicy::default(),
                StartMode::Held,
            ),
            make(
                url,
                target.clone(),
                None,
                TransferPolicy::default(),
                StartMode::Held,
            ),
            make(
                url,
                target.clone(),
                Some("AB".repeat(32)),
                TransferPolicy {
                    max_streams: 4,
                    ..Default::default()
                },
                StartMode::Held,
            ),
            make(
                url,
                target,
                Some("AB".repeat(32)),
                TransferPolicy::default(),
                StartMode::Immediate,
            ),
        ] {
            assert_ne!(base.raw_digest(), changed.raw_digest());
        }
        let debug = format!("{base:?}");
        assert!(!debug.contains("private") && !debug.contains("intent.bin"));
    }
    #[test]
    fn v1_vectors_preserve_default_omission_reference_and_held_marker_without_filesystem() {
        // Independent literal encoding of the old preimage; no canonicalize.
        let target = path("nonexistent-intent-parent").join("file.bin");
        let url = "https://example.test/a?x=%2F&b=2";
        for mode in [StartMode::Immediate, StartMode::Held] {
            for policy in [
                TransferPolicy::default(),
                TransferPolicy {
                    mode: TransferMode::Sequential,
                    max_streams: 3,
                    bytes_per_second: Some(12345),
                },
            ] {
                for reference in [None, Some("cd".repeat(32))] {
                    let intent = Intent::new(
                        mode,
                        url.into(),
                        target.clone(),
                        reference.clone(),
                        policy.clone(),
                    )
                    .unwrap();
                    let mut expected = url.as_bytes().to_vec();
                    expected.push(0);
                    expected.extend_from_slice(target.to_str().unwrap().as_bytes());
                    if let Some(reference) = reference {
                        expected.push(0);
                        expected.extend_from_slice(reference.as_bytes());
                    }
                    if policy != TransferPolicy::default() {
                        expected.push(0);
                        expected.extend_from_slice(
                            br#"{"mode":"sequential","max_streams":3,"bytes_per_second":12345}"#,
                        );
                    }
                    if mode == StartMode::Held {
                        expected.extend_from_slice(b"\0start_mode:held");
                    }
                    assert_eq!(intent.fingerprint(&target).unwrap(), hex(&expected));
                }
            }
        }
    }
    #[test]
    fn invalid_or_unbounded_intentions_fail_without_filesystem_or_sensitive_diagnostics() {
        assert!(
            Intent::new(
                StartMode::Held,
                "https://example.test/a".into(),
                path("bad\0parent").join("file.bin"),
                None,
                TransferPolicy::default()
            )
            .is_err()
        );
        assert!(
            Intent::new(
                StartMode::Held,
                "https://example.test/a".into(),
                "relative.bin".into(),
                None,
                TransferPolicy::default()
            )
            .is_err()
        );
        assert!(
            Intent::new(
                StartMode::Held,
                "https://example.test/a#fragment".into(),
                path("x"),
                None,
                TransferPolicy::default()
            )
            .is_err()
        );
        assert!(
            Intent::new(
                StartMode::Held,
                "https://example.test/a".into(),
                path(&"x".repeat(1025)),
                None,
                TransferPolicy::default()
            )
            .is_err()
        );
    }
}
