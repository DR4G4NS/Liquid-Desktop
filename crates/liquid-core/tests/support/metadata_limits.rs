//! Metadata witnesses only; these tests do not claim HTTP compatibility,
//! physical memory usage, global quotas or durable resource reservations.
use super::*;
use crate::store::{Attempt, AttemptReason, PublicationArtifact};
use liquid_protocol::{JobState, Uuid};

fn record() -> StoredJob {
    StoredJob {
        renewal_binding: None,
        batch_origin: None,
        mirrors: vec![],
        mirror_index: 0,
        publication: None,
        checkpoint: None,
        resume_pending: false,
        attempts: vec![],
        representation: None,
        job: Job {
            placement: Default::default(),
            mirror_origins: vec![],
            policy: Default::default(),
            metrics: Default::default(),
            expected_sha256: None,
            verification: Default::default(),
            durable_bytes: 0,
            resumable: false,
            id: Uuid::new_v4(),
            revision: 1,
            generation: 0,
            name: "fixture.bin".into(),
            source: "https://example.test".into(),
            destination: "fixture.bin".into(),
            state: JobState::Held,
            received: 0,
            total: None,
            local_sha256: None,
            problem: None,
        },
        url: "https://example.test/fixture".into(),
        temporary: "fixture.part".into(),
    }
}
fn padded(mut record: StoredJob, bytes: usize) -> StoredJob {
    record.job.problem = Some(Problem::new("fixture", "", "metadata witness"));
    let initial = encode_json_bounded(&record, MAX_LEGACY_RECORD_BYTES)
        .unwrap()
        .len();
    record.job.problem.as_mut().unwrap().message = "x".repeat(bytes.checked_sub(initial).unwrap());
    assert_eq!(
        encode_json_bounded(&record, MAX_LEGACY_RECORD_BYTES)
            .unwrap()
            .len(),
        bytes
    );
    record
}

#[test]
fn bounded_writer_checks_escaped_utf8_before_extend_and_preserves_exact_serialization() {
    let input = "é\\\"\n日本語";
    let expected = serde_json::to_vec(input).unwrap();
    assert_eq!(
        encode_json_bounded(input, expected.len()).unwrap(),
        expected
    );
    assert_eq!(
        encode_json_bounded(input, expected.len() - 1)
            .unwrap_err()
            .code,
        "metadata_limit"
    );
    let mut writer = BoundedWriter {
        bytes: vec![],
        limit: 5,
        exceeded: false,
    };
    writer.write_all(b"12345").unwrap();
    assert!(writer.write_all(b"6").is_err());
    assert_eq!(writer.bytes, b"12345");
    assert!(writer.bytes.capacity() <= 5);
}

#[test]
fn individual_new_and_execution_boundaries_are_exact_and_legacy_growth_has_its_own_allowance() {
    let mut new = padded(record(), MAX_JOB_JSON_BYTES);
    assert_eq!(encode_new_record(&new).unwrap().len(), MAX_JOB_JSON_BYTES);
    new.job.problem.as_mut().unwrap().message.push('x');
    assert_eq!(encode_new_record(&new).unwrap_err().code, "metadata_limit");
    assert_eq!(
        encode_updated_record(&new, MAX_JOB_JSON_BYTES as u64, MAX_JOB_JSON_BYTES as u64)
            .unwrap_err()
            .code,
        "metadata_limit"
    );
    let mut base = padded(record(), MAX_EXECUTION_BASE_JSON_BYTES);
    check_execution_base(&base).unwrap();
    base.job.problem.as_mut().unwrap().message.push('x');
    assert_eq!(
        check_execution_base(&base).unwrap_err().code,
        "metadata_limit"
    );
    let old_len = MAX_JOB_JSON_BYTES + 4096;
    let mut legacy = padded(record(), old_len + MAX_METADATA_TRANSITION_BYTES);
    assert!(encode_new_record(&legacy).is_err());
    assert_eq!(
        encode_quiescent_record(&legacy, (old_len + MAX_METADATA_TRANSITION_BYTES) as u64)
            .unwrap()
            .len(),
        old_len + MAX_METADATA_TRANSITION_BYTES
    );
    legacy.job.problem.as_mut().unwrap().message.push('x');
    assert_eq!(
        encode_quiescent_record(&legacy, (old_len + MAX_METADATA_TRANSITION_BYTES) as u64)
            .unwrap_err()
            .code,
        "metadata_limit"
    );
    assert!(encode_updated_record(&record(), u64::MAX, u64::MAX).is_err());
    assert!(checked_legacy_len(MAX_LEGACY_RECORD_BYTES as u64).is_ok());
    assert!(checked_legacy_len(MAX_LEGACY_RECORD_BYTES as u64 + 1).is_err());
}

#[test]
fn public_projection_marks_only_abbreviated_diagnostics_and_never_changes_private_identity() {
    let mut original = record().job;
    original.problem = Some(Problem::new(
        &"日".repeat(80),
        &"é\\\"".repeat(300),
        &"界".repeat(300),
    ));
    original.metrics.reason = "界".repeat(200);
    let public = project_job(&original).unwrap();
    let problem = public.problem.as_ref().unwrap();
    assert!(problem.abbreviated);
    for (value, max) in [
        (&problem.code, MAX_DIAGNOSTIC_CODE_BYTES),
        (&problem.message, MAX_DIAGNOSTIC_TEXT_BYTES),
        (&problem.action, MAX_DIAGNOSTIC_TEXT_BYTES),
        (&public.metrics.reason, MAX_METRIC_REASON_BYTES),
    ] {
        assert!(value.len() <= max);
        assert!(value.ends_with(ABBREVIATION_MARKER));
    }
    assert_eq!(public.id, original.id);
    assert_eq!(public.revision, original.revision);
    assert_eq!(public.generation, original.generation);
    assert_eq!(public.destination, original.destination);
    assert_eq!(public.source, original.source);
    assert_eq!(public.name, original.name);
    assert!(!original.problem.as_ref().unwrap().abbreviated);
    assert!(original.problem.as_ref().unwrap().message.len() > MAX_DIAGNOSTIC_TEXT_BYTES);
    let short = Problem::new("code", "message", "action");
    assert_eq!(
        serde_json::to_string(&short).unwrap(),
        r#"{"code":"code","message":"message","action":"action"}"#
    );
    original.destination = std::path::PathBuf::from("x".repeat(MAX_PUBLIC_JOB_BYTES + 1));
    assert_eq!(project_job(&original).unwrap_err().code, "metadata_limit");
    assert_eq!(
        original.destination.as_os_str().len(),
        MAX_PUBLIC_JOB_BYTES + 1
    );
}

#[test]
fn maximum_execution_base_has_room_for_real_checkpoint_and_publication_shape() {
    let mut source = record();
    let prefix = "https://example.test/";
    let raw_url = format!("{prefix}{}", "\\".repeat(MAX_HTTP_URL_BYTES - prefix.len()));
    let canonical_url = url::Url::parse(&raw_url).unwrap().to_string();
    assert_eq!(raw_url.len(), MAX_HTTP_URL_BYTES);
    assert_eq!(canonical_url.len(), MAX_HTTP_URL_BYTES);
    source.url = raw_url.clone();
    source.mirrors = vec![raw_url; 4];
    source.job.mirror_origins = vec!["https://example.test".into(); 4];
    source.job.name = "x".repeat(255);
    let mut parent = "C:\\".to_owned();
    while parent.len() + 202 < 1023 {
        parent.push_str(&"a".repeat(199));
        parent.push('\\');
    }
    parent.push_str(&"a".repeat(1023 - parent.len() - 1));
    parent.push('\\');
    source.job.destination = std::path::PathBuf::from(format!("{parent}x"));
    assert_eq!(source.job.destination.as_os_str().len(), 1024);
    source.temporary =
        std::path::PathBuf::from(format!("{parent}.liquid-{}-1.part", source.job.id));
    source.attempts = (0..31)
        .map(|generation| Attempt {
            generation,
            start_offset: u64::MAX,
            reason: AttemptReason::SourceReplaced,
        })
        .collect();
    let mut source = padded(source, MAX_EXECUTION_BASE_JSON_BYTES);
    check_execution_base(&source).unwrap();
    let identity = crate::file_identity::LocalFileIdentity::Windows {
        volume: u64::MAX,
        id: [255; 16],
    };
    let observed = crate::representation::ObservedRepresentation {
        resource_url: canonical_url,
        metadata: crate::representation::Representation {
            strong_etag: format!("\"{}\"", "\\".repeat(MAX_STRONG_ETAG_BYTES - 2)),
            total: crate::block_ledger::BLOCK_BYTES * u64::from(crate::block_ledger::MAX_BLOCKS),
        },
    };
    assert_eq!(observed.metadata.strong_etag.len(), MAX_STRONG_ETAG_BYTES);
    source.representation = Some(observed.clone());
    source.checkpoint = Some(crate::checkpoint::Checkpoint {
        segmented: true,
        ledger_generation: Some(i64::MAX as u64),
        recovery_generation: Some(i64::MAX as u64 - 1),
        file_identity: identity.clone(),
        durable_bytes: crate::block_ledger::BLOCK_BYTES
            * u64::from(crate::block_ledger::MAX_BLOCKS),
        prefix_sha256: "f".repeat(64),
        representation: Some(observed),
    });
    source.publication = Some(PublicationArtifact {
        path: std::path::PathBuf::from(format!(
            "{parent}.liquid-{}-{}-{}.publish",
            source.job.id,
            i64::MAX,
            Uuid::new_v4()
        )),
        identity,
    });
    source.attempts.push(Attempt {
        generation: i64::MAX as u64,
        start_offset: crate::block_ledger::BLOCK_BYTES * u64::from(crate::block_ledger::MAX_BLOCKS),
        reason: AttemptReason::SourceRenewed,
    });
    source.job.generation = i64::MAX as u64;
    source.job.revision = i64::MAX as u64;
    source.job.received =
        crate::block_ledger::BLOCK_BYTES * u64::from(crate::block_ledger::MAX_BLOCKS);
    source.job.durable_bytes = source.job.received;
    source.job.total = Some(source.job.received);
    source.job.local_sha256 = Some("f".repeat(64));
    source.job.expected_sha256 = Some("e".repeat(64));
    source.job.metrics.reason = "x".repeat(MAX_METRIC_REASON_BYTES);
    let encoded = encode_new_record(&source).unwrap();
    assert!(encoded.len() > MAX_EXECUTION_BASE_JSON_BYTES);
    assert!(encoded.len() <= MAX_JOB_JSON_BYTES);
    // Two validators retain every backslash and byte; no projection is used to
    // make this private witness fit. The URL is a canonical HTTP URL of8192B.
    let decoded: StoredJob = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(decoded.representation, source.representation);
    assert_eq!(decoded.checkpoint, source.checkpoint);
}

#[test]
fn private_page_budget_stops_before_overflow_and_does_not_consume_the_unread_row() {
    let mut bytes = 0;
    assert!(take_private_bytes(&mut bytes, MAX_PRIVATE_PAGE_BYTES as u64).unwrap());
    assert!(!take_private_bytes(&mut bytes, 1).unwrap());
    assert_eq!(bytes, MAX_PRIVATE_PAGE_BYTES);
    assert!(take_private_bytes(&mut bytes, u64::MAX).is_err());
    assert_eq!(bytes, MAX_PRIVATE_PAGE_BYTES);
}
