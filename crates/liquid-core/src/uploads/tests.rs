use super::*;

fn s3() -> Destination {
    Destination {
        id: Uuid::new_v4(),
        label: "QA".into(),
        backend: Backend::S3,
        base: "https://objects.example.invalid/bucket".into(),
        account: Uuid::new_v4(),
        username: "AKIAIOSFODNN7EXAMPLE".into(),
        region: Some("us-east-1".into()),
        allow_links: true,
    }
}

#[test]
fn published_sigv4_get_vector_and_escaping() {
    // AWS S3 API Reference: Signature Calculations for the Authorization
    // Query String (examplebucket / test.txt, 2013-05-24).
    let d = s3();
    let url = Url::parse("https://examplebucket.s3.amazonaws.com/test.txt").unwrap();
    let signature = sign::presign(
        &d,
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        url,
        1369353600,
        86400,
    )
    .unwrap();
    assert!(signature.expose().ends_with(
        "X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
    ));
    assert_eq!(
        remote::object(&d, "dir/café +%?").unwrap().path(),
        "/bucket/dir/caf%C3%A9%20%2B%25%3F"
    );
    assert_eq!(
        sign::query(&[("uploads", ""), ("uploadId", "a+/=")]),
        "uploadId=a%2B%2F%3D&uploads="
    );
}

#[test]
fn storage_requests_keep_private_scopes_and_reserved_paths() {
    let mut d = s3();
    for raw in [
        "http://host.invalid/bucket",
        "https://u:p@host.invalid/bucket",
        "https://host.invalid/bucket?token=x",
        "https://host.invalid/bucket#frag",
        "https://host.invalid/",
    ] {
        d.base = raw.into();
        assert!(validate_dest(&mut d).is_err(), "{raw}");
    }
    d.base = "http://127.0.0.1:10101/bucket/".into();
    validate_dest(&mut d).unwrap();
    assert!(!d.base.ends_with('/'));
    d.backend = Backend::Webdav;
    assert!(validate_dest(&mut d).is_err());
    for key in [
        "../file",
        "folder/../file",
        "/file",
        "file/",
        "dir//file",
        ".liquid-shares/a",
        "dir/.liquid-stage-x",
        "a\\b",
        "a\nb",
    ] {
        assert!(!valid_key(key));
    }
}
#[test]
fn s3_error_with_http_ok_cannot_ack_a_part_or_copy() {
    assert_eq!(
        remote::xml(b"<Error><ETag>bogus</ETag></Error>", "ETag")
            .unwrap_err()
            .code,
        "upload_network"
    );
    assert_eq!(remote::xml(b"<CompleteMultipartUploadResult xmlns='urn:x'><ETag>&quot;opaque&quot;</ETag></CompleteMultipartUploadResult>","ETag").unwrap(),"\"opaque\"");
}
#[tokio::test]
async fn empty_source_and_same_length_replacement() {
    use std::fs;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("owned");
    fs::write(&source, []).unwrap();
    let token = CancellationToken::new();
    let id = disk::fingerprint(source.clone(), token.clone())
        .await
        .unwrap();
    assert_eq!(id.digest, sign::digest(&[]));
    assert!(id.parts.is_empty());
    fs::write(&source, b"one").unwrap();
    let id = disk::fingerprint(source.clone(), token).await.unwrap();
    let replaced = dir.path().join("old");
    fs::rename(&source, replaced).unwrap();
    fs::write(&source, b"two").unwrap();
    assert_eq!(
        disk::reader(source, &id).await.unwrap_err().code,
        "upload_changed"
    );
}
