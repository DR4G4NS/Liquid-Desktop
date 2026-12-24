//! AWS Signature Version 4 for path-style S3. Caller supplies already escaped
//! canonical path and sorted query. Signing keys are derived for a single service/date.
use super::*;
use ring::hmac;
use std::collections::BTreeMap;
use zeroize::Zeroizing;

pub(super) fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(2 * b.len());
    for x in b {
        write!(out, "{x:02x}").expect("String writer")
    }
    out
}
pub(super) fn digest(b: &[u8]) -> String {
    hex(ring::digest::digest(&ring::digest::SHA256, b).as_ref())
}
pub(super) fn encode(s: &str, slash: bool) -> String {
    let mut out = String::with_capacity(s.len());
    use std::fmt::Write;
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) || (slash && b == b'/') {
            out.push(char::from(b))
        } else {
            write!(out, "%{b:02X}").expect("String writer")
        }
    }
    out
}
pub(super) fn query(p: &[(&str, &str)]) -> String {
    let mut q = p
        .iter()
        .map(|(k, v)| (encode(k, false), encode(v, false)))
        .collect::<Vec<_>>();
    q.sort();
    q.into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}
fn sig(key: &[u8], data: &str) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(
        hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), data.as_bytes())
            .as_ref()
            .to_vec(),
    )
}
fn sign(
    secret: &str,
    date: &str,
    region: &str,
    scope: &str,
    stamp: &str,
    canonical: &str,
) -> String {
    let seed = Zeroizing::new(format!("AWS4{secret}"));
    let date_key = sig(seed.as_bytes(), date);
    let regional = sig(&date_key, region);
    let service = sig(&regional, "s3");
    let key = sig(&service, "aws4_request");
    hex(&sig(
        &key,
        &format!(
            "AWS4-HMAC-SHA256\n{stamp}\n{scope}\n{}",
            digest(canonical.as_bytes())
        ),
    ))
}
fn host(url: &Url) -> String {
    url[url::Position::BeforeHost..url::Position::AfterPort].to_owned()
}
pub(super) fn signed_headers(
    d: &Destination,
    secret: &str,
    method: &str,
    url: &Url,
    headers: &mut BTreeMap<String, String>,
    data_hash: &str,
) -> Result<(), Problem> {
    let region = d.region.as_deref().ok_or_else(invalid)?;
    let stamp = jiff::Timestamp::now()
        .strftime("%Y%m%dT%H%M%SZ")
        .to_string();
    let date = &stamp[..8];
    headers.insert("host".into(), host(url));
    headers.insert("x-amz-date".into(), stamp.clone());
    headers.insert("x-amz-content-sha256".into(), data_hash.into());
    let names = headers
        .keys()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(";");
    let fields = headers
        .iter()
        .map(|(k, v)| {
            format!(
                "{k}:{}\n",
                v.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
            )
        })
        .collect::<String>();
    let request = format!(
        "{method}\n{}\n{}\n{fields}\n{names}\n{data_hash}",
        url.path(),
        url.query().unwrap_or("")
    );
    let scope = format!("{date}/{region}/s3/aws4_request");
    let signature = sign(secret, date, region, &scope, &stamp, &request);
    headers.insert(
        "authorization".into(),
        format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={names}, Signature={signature}",
            d.username
        ),
    );
    Ok(())
}
pub(super) fn presign(
    d: &Destination,
    secret: &str,
    mut url: Url,
    start: i64,
    seconds: u32,
) -> Result<SecretToken, Problem> {
    let region = d.region.as_deref().ok_or_else(invalid)?;
    let stamp = jiff::Timestamp::from_second(start)
        .map_err(|_| invalid())?
        .strftime("%Y%m%dT%H%M%SZ")
        .to_string();
    let date = &stamp[..8];
    let scope = format!("{date}/{region}/s3/aws4_request");
    let credential = format!("{}/{scope}", d.username);
    let ttl = seconds.to_string();
    let q = query(&[
        ("X-Amz-Algorithm", "AWS4-HMAC-SHA256"),
        ("X-Amz-Credential", &credential),
        ("X-Amz-Date", &stamp),
        ("X-Amz-Expires", &ttl),
        ("X-Amz-SignedHeaders", "host"),
    ]);
    let canonical = format!(
        "GET\n{}\n{q}\nhost:{}\n\nhost\nUNSIGNED-PAYLOAD",
        url.path(),
        host(&url)
    );
    url.set_query(Some(&format!(
        "{q}&X-Amz-Signature={}",
        sign(secret, date, region, &scope, &stamp, &canonical)
    )));
    Ok(SecretToken::new(url.into()))
}
