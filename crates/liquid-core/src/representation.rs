//! Conservative HTTP identity and range validation, independent of requests or disk I/O.
//!
//! [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html) §§8.4, 8.6,
//! 8.8.3, 13.1.5 and 14.4 govern these checks.
//! Reqwest 0.13.5 re-exports http::header; get_all is intentional so duplicate
//! fields cannot hide a conflicting coding, validator, length or range.
//! A strong ETag applies to the selected resource, not arbitrary other URLs.
//! Callers must bind this identity to the original request context and must not
//! infer mirror equivalence merely from matching tags and lengths.
use liquid_protocol::Problem;
use reqwest::{
    StatusCode,
    header::{self, HeaderMap, HeaderName, HeaderValue},
};
use serde::{Deserialize, Serialize};

/// Enough metadata for the initial, deliberately conservative resume policy.
/// This is private persisted metadata; an opaque tag must not be logged.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Representation {
    pub strong_etag: String,
    pub total: u64,
}

/// Private identity bound to the final resource after redirects. Neither the
/// URL nor opaque ETag belongs in public snapshots or diagnostics.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ObservedRepresentation {
    pub resource_url: String,
    pub metadata: Representation,
}

impl std::fmt::Debug for ObservedRepresentation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ObservedRepresentation")
            .field("total", &self.metadata.total)
            .finish_non_exhaustive()
    }
}

/// A satisfied byte range with known total length. Offsets are inclusive.
/// Unknown totals and unsatisfied ranges are never evidence of reusable bytes.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContentRange {
    pub start: u64,
    pub end: u64,
    pub total: u64,
}

impl ContentRange {
    pub fn parse(value: &str) -> Result<Self, Problem> {
        let value = trim_ows(value);
        let (unit, range) = value.split_once(' ').ok_or_else(invalid_range)?;
        if !unit.eq_ignore_ascii_case("bytes") {
            return Err(invalid_range());
        }
        let (interval, total) = range.split_once('/').ok_or_else(invalid_range)?;
        let (start, end) = interval.split_once('-').ok_or_else(invalid_range)?;
        let start = decimal(start).ok_or_else(invalid_range)?;
        let end = decimal(end).ok_or_else(invalid_range)?;
        let total = decimal(total).ok_or_else(invalid_range)?;
        if start > end || end >= total {
            return Err(invalid_range());
        }
        Ok(Self { start, end, total })
    }
}

impl Representation {
    /// Validate a normal full GET and capture resume metadata when sufficient.
    /// Missing, weak, malformed, duplicate or non-UTF-8 validators leave the
    /// transfer sequential-only; dates and Accept-Ranges do not grant identity.
    /// Empty files may have identity, but cannot produce a nonempty resume range.
    pub fn from_full_response(
        status: StatusCode,
        headers: &HeaderMap,
    ) -> Result<Option<Self>, Problem> {
        if status != StatusCode::OK {
            return Err(Problem::new(
                "unexpected_status",
                "El servidor no devolvió el archivo completo solicitado",
                "Revisa el enlace antes de iniciar otra descarga",
            ));
        }
        validate_identity_encoding(headers)?;
        if headers.contains_key(header::CONTENT_RANGE) {
            return Err(Problem::new(
                "unexpected_range",
                "El servidor devolvió un intervalo no solicitado",
                "Vuelve a iniciar con un enlace de archivo completo",
            ));
        }
        let total = content_length(headers)?;
        Ok(strong_etag(headers)?.zip(total).map(|(etag, total)| Self {
            strong_etag: etag.to_owned(),
            total,
        }))
    }

    /// Validate the response to Range: bytes=start- and If-Range: strong_etag.
    /// A success grants only permission to receive exactly the returned count;
    /// the caller must still enforce body length, write/sync and durable commit.
    /// No failed status grants permission to write over existing bytes.
    pub fn validate_resume_response(
        &self,
        start: u64,
        status: StatusCode,
        headers: &HeaderMap,
    ) -> Result<u64, Problem> {
        self.validate_range_response(start, self.total, status, headers)
    }

    /// Validate exactly one requested half-open interval of this representation.
    pub fn validate_range_response(
        &self,
        start: u64,
        end_exclusive: u64,
        status: StatusCode,
        headers: &HeaderMap,
    ) -> Result<u64, Problem> {
        if self.strong_etag.len() > liquid_protocol::storage::MAX_STRONG_ETAG_BYTES {
            return Err(liquid_protocol::storage::metadata_limit());
        }
        if !is_strong_etag(&self.strong_etag) {
            return Err(Problem::new(
                "resume_identity_invalid",
                "El estado guardado no contiene un validador fuerte válido",
                "Conserva el temporal e inicia una descarga nueva",
            ));
        }
        let remaining = self.validate_range_body(start, end_exclusive, status, headers)?;
        let etag = strong_etag(headers)?.ok_or_else(|| {
            Problem::new(
                "resume_validator_missing",
                "La respuesta no contiene un ETag fuerte único y utilizable",
                "Continúa solo mediante una descarga nueva desde el principio",
            )
        })?;
        if etag != self.strong_etag {
            return Err(Problem::new(
                "representation_changed",
                "La representación del recurso cambió",
                "Conserva el temporal e inicia una descarga nueva; no mezcles ambas versiones",
            ));
        }
        Ok(remaining)
    }

    /// Validates framing only. A caller must also authenticate the resource
    /// with the exact HTTP validator above or MEGA's full-file MAC.
    pub(crate) fn validate_range_body(
        &self,
        start: u64,
        end_exclusive: u64,
        status: StatusCode,
        headers: &HeaderMap,
    ) -> Result<u64, Problem> {
        let remaining = end_exclusive
            .checked_sub(start)
            .filter(|size| *size != 0 && end_exclusive <= self.total);
        let remaining = remaining.ok_or_else(|| {
            Problem::new(
                "resume_offset_invalid",
                "El punto de reanudación no pertenece al contenido pendiente",
                "Verifica la cobertura durable antes de volver a solicitar bytes",
            )
        })?;
        match status {
            StatusCode::PARTIAL_CONTENT => (),
            StatusCode::OK => {
                return Err(Problem::new(
                    "range_not_honored",
                    "El servidor devolvió el archivo completo al pedir un intervalo",
                    "Conserva el temporal; reinicia por separado sin anexar esta respuesta",
                ));
            }
            StatusCode::RANGE_NOT_SATISFIABLE => {
                return Err(Problem::new(
                    "range_unsatisfiable",
                    "El servidor no pudo satisfacer el intervalo solicitado",
                    "Revalida el recurso; esta respuesta no demuestra que el archivo esté completo",
                ));
            }
            _ => {
                return Err(Problem::new(
                    "resume_status",
                    "El servidor no aceptó la solicitud de reanudación",
                    "Comprueba el enlace y revalida el recurso antes de continuar",
                ));
            }
        }
        validate_identity_encoding(headers)?;
        // A multipart response is an envelope, never the bytes of this range.
        if headers.get_all(header::CONTENT_TYPE).iter().any(|value| {
            value.to_str().ok().is_some_and(|value| {
                value.split(';').next().is_some_and(|media_type| {
                    trim_ows(media_type).eq_ignore_ascii_case("multipart/byteranges")
                })
            })
        }) {
            return Err(invalid_range());
        }
        let range = unique_header(headers, header::CONTENT_RANGE)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(invalid_range)?;
        let range = ContentRange::parse(range)?;
        if range.start != start || range.total != self.total || range.end != end_exclusive - 1 {
            return Err(Problem::new(
                "range_mismatch",
                "El intervalo recibido no coincide con los bytes pendientes",
                "Conserva el temporal y revalida el recurso sin mezclar respuestas",
            ));
        }
        if content_length(headers)?.is_some_and(|length| length != remaining) {
            return Err(Problem::new(
                "range_length_mismatch",
                "La longitud de la respuesta no coincide con el intervalo",
                "Conserva el temporal y vuelve a validar la respuesta del servidor",
            ));
        }
        Ok(remaining)
    }
}

/// Require identity representation, examining every field and list member.
/// An explicit identity token is tolerated although RFC 9110 discourages it in
/// Content-Encoding; malformed or nonidentity codings are refused.
pub fn validate_identity_encoding(headers: &HeaderMap) -> Result<(), Problem> {
    for value in headers.get_all(header::CONTENT_ENCODING) {
        let identity = value.to_str().ok().is_some_and(|value| {
            value
                .split(',')
                .all(|coding| trim_ows(coding).eq_ignore_ascii_case("identity"))
        });
        if !identity {
            return Err(Problem::new(
                "unexpected_encoding",
                "El servidor cambió la codificación binaria solicitada",
                "Usa un enlace que entregue la representación original",
            ));
        }
    }
    Ok(())
}

fn unique_header(headers: &HeaderMap, name: HeaderName) -> Option<&HeaderValue> {
    let values = headers.get_all(name);
    let mut values = values.iter();
    let first = values.next()?;
    values.next().is_none().then_some(first)
}

fn strong_etag(headers: &HeaderMap) -> Result<Option<&str>, Problem> {
    let Some(value) = unique_header(headers, header::ETAG) else {
        return Ok(None);
    };
    // Persisting String is deliberately conservative for opaque non-UTF-8 tags.
    // Do not decode lossily: distinct validators must never compare as equal.
    let Ok(value) = std::str::from_utf8(value.as_bytes()) else {
        return Ok(None);
    };
    let value = trim_ows(value);
    if !is_strong_etag(value) {
        return Ok(None);
    }
    if value.len() > liquid_protocol::storage::MAX_STRONG_ETAG_BYTES {
        return Err(liquid_protocol::storage::metadata_limit());
    }
    Ok(Some(value))
}

fn is_strong_etag(value: &str) -> bool {
    let value = value.as_bytes();
    value.len() >= 2
        && value.first() == Some(&b'"')
        && value.last() == Some(&b'"')
        && value[1..value.len() - 1]
            .iter()
            .all(|byte| *byte == 0x21 || (0x23..=0x7e).contains(byte) || *byte >= 0x80)
}

fn content_length(headers: &HeaderMap) -> Result<Option<u64>, Problem> {
    if !headers.contains_key(header::CONTENT_LENGTH) {
        return Ok(None);
    }
    unique_header(headers, header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| decimal(trim_ows(value)))
        .map(Some)
        .ok_or_else(|| {
            Problem::new(
                "invalid_content_length",
                "El servidor declaró una longitud inválida o ambigua",
                "No uses esta respuesta para continuar el archivo existente",
            )
        })
}

fn decimal(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn trim_ows(value: &str) -> &str {
    value.trim_matches([' ', '\t'])
}

fn invalid_range() -> Problem {
    Problem::new(
        "invalid_content_range",
        "El servidor devolvió un intervalo inválido o ambiguo",
        "Conserva el temporal y usa una respuesta con un único rango binario verificable",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usable_strong_etags_have_an_exact_byte_limit_and_are_never_truncated() {
        let max = liquid_protocol::storage::MAX_STRONG_ETAG_BYTES;
        let mut headers = HeaderMap::new();
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from_static("1"));
        let tag = format!("\"{}\"", "\\".repeat(max - 2));
        headers.insert(header::ETAG, HeaderValue::from_str(&tag).unwrap());
        assert_eq!(
            Representation::from_full_response(StatusCode::OK, &headers)
                .unwrap()
                .unwrap()
                .strong_etag,
            tag
        );
        let excessive = format!("\"{}\"", "x".repeat(max - 1));
        headers.insert(header::ETAG, HeaderValue::from_str(&excessive).unwrap());
        assert_eq!(
            Representation::from_full_response(StatusCode::OK, &headers)
                .unwrap_err()
                .code,
            "metadata_limit"
        );
        // A weak tag never grants identity, independent of its length.
        headers.insert(
            header::ETAG,
            HeaderValue::from_str(&format!("W/{excessive}")).unwrap(),
        );
        assert!(
            Representation::from_full_response(StatusCode::OK, &headers)
                .unwrap()
                .is_none()
        );
    }

    fn representation() -> Representation {
        Representation {
            strong_etag: "\"generation-1\"".into(),
            total: 100,
        }
    }

    fn response_headers() -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::CONTENT_RANGE,
            HeaderValue::from_static("bytes 40-99/100"),
        );
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from_static("60"));
        headers.insert(header::ETAG, HeaderValue::from_static("\"generation-1\""));
        headers
    }

    #[test]
    fn closed_ranges_validate_exact_network_intervals_independently_of_blocks() {
        let expected = representation();
        let mut headers = response_headers();
        headers.insert(
            header::CONTENT_RANGE,
            HeaderValue::from_static("bytes 40-59/100"),
        );
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from_static("20"));
        assert_eq!(
            expected
                .validate_range_response(40, 60, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap(),
            20
        );
        assert!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .is_err()
        );
        for (start, end) in [
            (40, 59),
            (41, 60),
            (40, 61),
            (40, 100),
            (40, 40),
            (0, 101),
            (0, u64::MAX),
        ] {
            assert!(
                expected
                    .validate_range_response(start, end, StatusCode::PARTIAL_CONTENT, &headers)
                    .is_err()
            );
        }
        headers.insert(
            header::CONTENT_RANGE,
            HeaderValue::from_static("bytes 0-0/100"),
        );
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from_static("1"));
        assert_eq!(
            expected
                .validate_range_response(0, 1, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap(),
            1
        );
        assert!(
            expected
                .validate_range_response(0, 1, StatusCode::OK, &headers)
                .is_err()
        );
    }

    #[test]
    fn full_capture_requires_strong_identity_and_known_size_without_forbidding_sequential() {
        let mut headers = HeaderMap::new();
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from_static("100"));
        headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
        headers.insert(
            header::LAST_MODIFIED,
            HeaderValue::from_static("Wed, 21 Oct 2015 07:28:00 GMT"),
        );
        assert!(
            Representation::from_full_response(StatusCode::OK, &headers)
                .unwrap()
                .is_none()
        );
        for etag in ["W/\"a\"", "w/\"a\"", "unquoted", "\"a b\"", "\"a\", \"b\""] {
            headers.insert(header::ETAG, HeaderValue::from_str(etag).unwrap());
            assert!(
                Representation::from_full_response(StatusCode::OK, &headers)
                    .unwrap()
                    .is_none()
            );
        }
        headers.insert(header::ETAG, HeaderValue::from_static("\"generation-1\""));
        assert_eq!(
            Representation::from_full_response(StatusCode::OK, &headers).unwrap(),
            Some(representation())
        );
        headers.remove(header::CONTENT_LENGTH);
        assert!(
            Representation::from_full_response(StatusCode::OK, &headers)
                .unwrap()
                .is_none()
        );
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from_static("0"));
        assert_eq!(
            Representation::from_full_response(StatusCode::OK, &headers)
                .unwrap()
                .unwrap()
                .total,
            0
        );
        headers.insert(
            header::CONTENT_RANGE,
            HeaderValue::from_static("bytes 0-99/100"),
        );
        assert_eq!(
            Representation::from_full_response(StatusCode::OK, &headers)
                .unwrap_err()
                .code,
            "unexpected_range"
        );
        assert!(Representation::from_full_response(StatusCode::PARTIAL_CONTENT, &headers).is_err());
    }

    #[test]
    fn content_ranges_reject_unknown_unsatisfied_malformed_and_overflowing_intervals() {
        for value in [
            "bytes */100",
            "bytes 0-99/*",
            "bytes 99-0/100",
            "bytes 0-100/100",
            "bytes 0-0/0",
            "items 0-99/100",
            "bytes 0-99/100, 200-299/300",
            "bytes +0-99/100",
            "bytes -1-99/100",
            "bytes 0-99/1e2",
            "bytes 0-99/18446744073709551616",
            "bytes 0-18446744073709551615/100",
            "bytes  0-99/100",
            "bytes\t0-99/100",
            "bytes 0 -99/100",
            "bytes 0-99/100/200",
            "bytes ０-99/100",
            "bytes 0-99/100\n",
        ] {
            assert!(ContentRange::parse(value).is_err(), "accepted {value:?}");
        }
        assert_eq!(
            ContentRange::parse(" \tBYTES 000-099/100\t").unwrap(),
            ContentRange {
                start: 0,
                end: 99,
                total: 100
            }
        );
        let large =
            ContentRange::parse("bytes 4294967297-18446744073709551614/18446744073709551615")
                .unwrap();
        assert_eq!(large.start, 4_294_967_297);
        assert_eq!(large.total, u64::MAX);
    }

    #[test]
    fn resume_requires_exact_pending_range_even_with_matching_etag() {
        let expected = representation();
        let mut headers = response_headers();
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap(),
            60
        );
        headers.remove(header::CONTENT_LENGTH);
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap(),
            60
        );
        for range in [
            "bytes 0-59/100",
            "bytes 40-98/100",
            "bytes 40-99/101",
            "bytes 41-99/100",
        ] {
            headers.insert(header::CONTENT_RANGE, HeaderValue::from_str(range).unwrap());
            assert_eq!(
                expected
                    .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                    .unwrap_err()
                    .code,
                "range_mismatch"
            );
        }
        for start in [100, 101, u64::MAX] {
            assert_eq!(
                expected
                    .validate_resume_response(
                        start,
                        StatusCode::PARTIAL_CONTENT,
                        &response_headers()
                    )
                    .unwrap_err()
                    .code,
                "resume_offset_invalid"
            );
        }
        let mut large = expected;
        large.total = u64::MAX;
        headers.insert(
            header::CONTENT_RANGE,
            HeaderValue::from_static("bytes 4294967297-18446744073709551614/18446744073709551615"),
        );
        assert_eq!(
            large
                .validate_resume_response(4_294_967_297, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap(),
            u64::MAX - 4_294_967_297
        );
    }

    #[test]
    fn full_and_unsatisfiable_responses_never_authorize_appending() {
        let expected = representation();
        let mut headers = response_headers();
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::OK, &headers)
                .unwrap_err()
                .code,
            "range_not_honored"
        );
        headers.insert(
            header::CONTENT_RANGE,
            HeaderValue::from_static("bytes */100"),
        );
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::RANGE_NOT_SATISFIABLE, &headers)
                .unwrap_err()
                .code,
            "range_unsatisfiable"
        );
        assert!(
            expected
                .validate_resume_response(40, StatusCode::PRECONDITION_FAILED, &headers)
                .is_err()
        );
        headers = response_headers();
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("Multipart/ByteRanges; boundary=secret"),
        );
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap_err()
                .code,
            "invalid_content_range"
        );
    }

    #[test]
    fn changed_weak_missing_and_ambiguous_validators_never_reuse_bytes() {
        let expected = representation();
        let mut headers = response_headers();
        headers.insert(header::ETAG, HeaderValue::from_static("\"generation-2\""));
        let error = expected
            .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
            .unwrap_err();
        assert_eq!(error.code, "representation_changed");
        assert!(!error.to_string().contains("generation-2"));
        for value in ["W/\"generation-1\"", "\"generation-1\", \"generation-1\""] {
            headers.insert(header::ETAG, HeaderValue::from_str(value).unwrap());
            assert_eq!(
                expected
                    .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                    .unwrap_err()
                    .code,
                "resume_validator_missing"
            );
        }
        headers = response_headers();
        headers.append(header::ETAG, HeaderValue::from_static("\"generation-1\""));
        assert!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .is_err()
        );
        headers.remove(header::ETAG);
        assert!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .is_err()
        );
        let invalid_persisted = Representation {
            strong_etag: "W/\"generation-1\"".into(),
            total: 100,
        };
        assert_eq!(
            invalid_persisted
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &response_headers())
                .unwrap_err()
                .code,
            "resume_identity_invalid"
        );
    }

    #[test]
    fn opaque_etags_are_not_split_on_commas_unescaped_or_lossily_decoded() {
        let mut headers = response_headers();
        let etag = "\"comma,back\\slash\"";
        headers.insert(header::ETAG, HeaderValue::from_str(etag).unwrap());
        let expected = Representation {
            strong_etag: etag.into(),
            total: 100,
        };
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap(),
            60
        );
        headers.insert(header::ETAG, HeaderValue::from_static("\"\""));
        let empty = Representation {
            strong_etag: "\"\"".into(),
            total: 100,
        };
        assert!(
            empty
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .is_ok()
        );
        headers.insert(header::ETAG, HeaderValue::from_bytes(b"\"\xff\"").unwrap());
        assert!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .is_err()
        );
    }

    #[test]
    fn every_encoding_field_and_list_member_must_preserve_identity() {
        let expected = representation();
        let mut headers = response_headers();
        headers.append(
            header::CONTENT_ENCODING,
            HeaderValue::from_static("identity"),
        );
        headers.append(
            header::CONTENT_ENCODING,
            HeaderValue::from_static(" Identity , identity "),
        );
        assert!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .is_ok()
        );
        headers.append(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap_err()
                .code,
            "unexpected_encoding"
        );
        for value in [
            "",
            "identity,",
            ",identity",
            "identity, gzip",
            "gzip, identity",
            "identity;level=1",
        ] {
            headers.insert(
                header::CONTENT_ENCODING,
                HeaderValue::from_str(value).unwrap(),
            );
            assert!(
                validate_identity_encoding(&headers).is_err(),
                "accepted {value:?}"
            );
        }
    }

    #[test]
    fn conflicting_duplicate_and_overflow_lengths_or_ranges_are_refused() {
        let expected = representation();
        for length in [
            "59",
            "61",
            "100",
            "18446744073709551616",
            "60, 60",
            "+60",
            "",
        ] {
            let mut headers = response_headers();
            headers.insert(
                header::CONTENT_LENGTH,
                HeaderValue::from_str(length).unwrap(),
            );
            assert!(
                expected
                    .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                    .is_err(),
                "accepted {length:?}"
            );
        }
        let mut headers = response_headers();
        headers.append(header::CONTENT_LENGTH, HeaderValue::from_static("60"));
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap_err()
                .code,
            "invalid_content_length"
        );
        headers = response_headers();
        headers.append(
            header::CONTENT_RANGE,
            HeaderValue::from_static("bytes 40-99/100"),
        );
        assert_eq!(
            expected
                .validate_resume_response(40, StatusCode::PARTIAL_CONTENT, &headers)
                .unwrap_err()
                .code,
            "invalid_content_range"
        );
    }
}
