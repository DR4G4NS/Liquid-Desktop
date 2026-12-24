//! Real HTTP/1.1 headers-only fixtures: no body is released before refusal.
use super::*;
use tokio::{io::AsyncWriteExt, net::TcpListener};

#[tokio::test]
async fn oversized_saved_identity_is_rejected_before_a_get_including_range_probes() {
    for excessive_tag in [true, false] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let initial =
            Url::parse(&format!("http://{}/entry", listener.local_addr().unwrap())).unwrap();
        let mut observed = ObservedRepresentation {
            resource_url: initial.to_string(),
            metadata: Representation {
                strong_etag: "\"tag\"".into(),
                total: 100,
            },
        };
        if excessive_tag {
            observed.metadata.strong_etag = format!(
                "\"{}\"",
                "x".repeat(liquid_protocol::storage::MAX_STRONG_ETAG_BYTES)
            );
        } else {
            observed
                .resource_url
                .push_str(&"x".repeat(liquid_protocol::storage::MAX_HTTP_URL_BYTES));
        }
        let before = serde_json::to_vec(&observed).unwrap();
        let engine = Engine::build(
            Timeouts {
                headers: Duration::from_millis(250),
                ..Timeouts::default()
            },
            true,
        )
        .unwrap();
        let result = engine
            .open_http_headers(
                initial,
                Some(&observed),
                Some((0, Some(1))),
                &CancellationToken::new(),
                None,
                None,
            )
            .await;
        assert!(matches!(result, Err(problem) if problem.code == "metadata_limit"));
        assert_eq!(serde_json::to_vec(&observed).unwrap(), before);
        assert!(
            timeout(Duration::from_millis(30), listener.accept())
                .await
                .is_err()
        );
    }
}

fn request(url: String, temporary: PathBuf) -> TransferRequest {
    TransferRequest {
        queue_id: liquid_protocol::queues::GENERAL_QUEUE_ID,
        policy: TransferPolicy {
            mode: TransferMode::Sequential,
            ..Default::default()
        },
        store: None,
        metrics: None,
        id: Uuid::new_v4(),
        generation: 1,
        url,
        temporary,
        resume: None,
        checkpoints: None,
    }
}

async fn headers_only(
    headers: String,
) -> (String, oneshot::Sender<()>, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (release, released) = oneshot::channel();
    let fixture = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            let mut byte = [0_u8; 1];
            assert_eq!(stream.read(&mut byte).await.unwrap(), 1);
            request.push(byte[0]);
            assert!(request.len() <= 16 * 1024);
        }
        stream.write_all(headers.as_bytes()).await.unwrap();
        // Never send a body, and keep the connection open until the assertion.
        let _ = released.await;
    });
    (format!("http://{address}/entry"), release, fixture)
}

#[tokio::test]
async fn oversized_strong_validator_fails_before_body_and_temporary_in_both_engines() {
    for segmented in [false, true] {
        let etag = format!(
            "\"{}\"",
            "x".repeat(liquid_protocol::storage::MAX_STRONG_ETAG_BYTES - 1)
        );
        let status = if segmented {
            "206 Partial Content\r\nContent-Range: bytes 0-0/25165824"
        } else {
            "200 OK"
        };
        let (url, release, fixture) = headers_only(format!(
            "HTTP/1.1 {status}\r\nContent-Length: 1\r\nETag: {etag}\r\n\r\n"
        ))
        .await;
        let directory = tempfile::tempdir().unwrap();
        let temporary = directory.path().join("part");
        let mut request = request(url, temporary.clone());
        let (checkpoint_sender, receiver) = mpsc::channel(8);
        let _receiver = receiver;
        if segmented {
            request.policy.mode = TransferMode::Manual;
            request.policy.max_streams = 2;
            request.store =
                Some(crate::store::Store::open(&directory.path().join("state.db")).unwrap());
            request.checkpoints = Some(CheckpointSink {
                reservation_sender: None,
                sender: checkpoint_sender,
                id: request.id,
                generation: request.generation,
            });
        }
        let (progress, receive) = watch::channel(Progress::default());
        let engine = Engine::build(
            Timeouts {
                stall: Duration::from_millis(250),
                ..Timeouts::default()
            },
            true,
        )
        .unwrap();
        let error = timeout(
            Duration::from_secs(3),
            engine.transfer(request, CancellationToken::new(), progress),
        )
        .await
        .unwrap()
        .unwrap_err();
        assert_eq!(error.code, "metadata_limit");
        assert_eq!(receive.borrow().received, 0);
        assert!(!temporary.exists());
        assert!(!error.to_string().contains(&etag));
        release.send(()).unwrap();
        fixture.await.unwrap();
    }
}

#[tokio::test]
async fn relative_redirect_is_bounded_after_resolution_before_the_target_get() {
    let location = format!(
        "/{}",
        "a".repeat(liquid_protocol::storage::MAX_HTTP_URL_BYTES - 2)
    );
    assert!(location.len() < liquid_protocol::storage::MAX_HTTP_URL_BYTES);
    let (url, release, fixture) = headers_only(format!(
        "HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 1\r\n\r\n"
    ))
    .await;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("part");
    let (progress, receive) = watch::channel(Progress::default());
    let error = timeout(
        Duration::from_secs(3),
        Engine::build(Timeouts::default(), true).unwrap().transfer(
            request(url, path.clone()),
            CancellationToken::new(),
            progress,
        ),
    )
    .await
    .unwrap()
    .unwrap_err();
    assert_eq!(error.code, "metadata_limit");
    assert_eq!(receive.borrow().received, 0);
    assert!(!path.exists());
    release.send(()).unwrap();
    fixture.await.unwrap();
}

#[test]
fn canonical_url_expansion_is_checked_without_changing_legacy_intent_normalization() {
    let supplied = format!("https://example.test/{}", "é".repeat(2000));
    assert!(supplied.len() < liquid_protocol::storage::MAX_HTTP_URL_BYTES);
    assert!(crate::service::validate_url(&supplied).is_ok());
    assert_eq!(
        crate::service::validate_new_url(&supplied)
            .unwrap_err()
            .code,
        "metadata_limit"
    );
    let exact = format!(
        "https://example.test/{}",
        "x".repeat(liquid_protocol::storage::MAX_HTTP_URL_BYTES - "https://example.test/".len())
    );
    assert!(crate::service::validate_new_url(&exact).is_ok());
    assert!(crate::service::validate_new_url(&(exact + "x")).is_err());
}
