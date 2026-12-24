use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
struct Fixture {
    origin: String,
    calls: Arc<AtomicUsize>,
    mode: Arc<AtomicUsize>,
    server: tokio::task::JoinHandle<()>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.server.abort()
    }
}
impl Fixture {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let calls = Arc::new(AtomicUsize::default());
        let mode = Arc::new(AtomicUsize::default());
        let tally = calls.clone();
        let state = mode.clone();
        let base = origin.clone();
        let server = tokio::spawn(async move {
            loop {
                let (mut s, _) = listener.accept().await.unwrap();
                let mut req = Vec::new();
                loop {
                    let mut buf = [0; 1024];
                    let n = s.read(&mut buf).await.unwrap();
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&buf[..n]);
                    if req.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                    assert!(req.len() < 8192);
                }
                let request = String::from_utf8(req).unwrap().to_lowercase();
                let n = tally.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(40)).await;
                let (status, body) = match state.load(Ordering::SeqCst) {
                    2 => ("429 Too Many Requests", String::new()),
                    3 => ("200 OK", "<html>login</html>".into()),
                    4 => ("302 Found", String::new()),
                    5 => ("403 Forbidden", String::new()),
                    6 => ("410 Gone", String::new()),
                    7 => ("503 Service Unavailable", String::new()),
                    8 => ("200 OK", "x".repeat(adapters::MAX_DOCUMENT + 1)),
                    _ if !request.contains("authorization: bearer ephemeral") => {
                        ("401 Unauthorized", String::new())
                    }
                    m => (
                        "200 OK",
                        serde_json::json!({"sdk":1,"items":[{"id":"asset","name":"part.bin",
                    "url":format!("{base}/part.bin?ticket={n}"),"bytes":32,
                    "sha256":(if m==1{"c"}else{"b"}).repeat(64),"expires_unix":now()+600}]})
                        .to_string(),
                    ),
                };
                let _=s.write_all(format!("HTTP/1.1 {status}\r\nConnection: close\r\nRetry-After: 120\r\nLocation: http://127.0.0.1/other\r\nContent-Length: {}\r\n\r\n{body}",body.len()).as_bytes()).await;
            }
        });
        Self {
            origin,
            calls,
            mode,
            server,
        }
    }
    fn source(&self, account: Option<Uuid>) -> ProviderSource {
        ProviderSource {
            family: ProviderFamily::Session,
            url: format!("{}/resolve", self.origin),
            account,
        }
    }
    async fn authorize(&self, s: &ProviderService) -> Uuid {
        let ProviderReply::Accounts { accounts } = s
            .call(ProviderRequest::Authorize {
                origin: self.origin.clone(),
                label: "test".into(),
                token: SecretToken::new("ephemeral".into()),
            })
            .await
            .unwrap()
        else {
            panic!()
        };
        accounts[0].id
    }
}
#[tokio::test]
async fn concurrent_renewals_share_one_request_and_match_across_fresh_urls() {
    let temp = tempfile::tempdir().unwrap();
    let s = ProviderService::open(temp.path()).await.unwrap();
    let f = Fixture::start().await;
    let id = f.authorize(&s).await;
    let renew = ProviderRequest::Renew {
        source: f.source(Some(id)),
        resource_id: "asset".into(),
        expected_sha256: "b".repeat(64),
    };
    let calls: Vec<_> = futures_util::future::join_all((0..8).map(|_| s.call(renew.clone()))).await;
    assert_eq!(f.calls.load(Ordering::SeqCst), 1);
    for result in calls {
        let ProviderReply::Resolution { items } = result.unwrap() else {
            panic!()
        };
        assert!(items[0].url.ends_with("?ticket=0"));
        assert_eq!(items[0].bytes, Some(32));
        assert!(!format!("{items:?}").contains("ticket"));
    }
    f.mode.store(1, Ordering::SeqCst);
    assert_eq!(
        s.call(renew).await.unwrap_err().code,
        "provider_representation_changed"
    );
}
#[tokio::test]
async fn quotas_survive_restart_and_auth_never_crosses_origins() {
    let temp = tempfile::tempdir().unwrap();
    let s = ProviderService::open(temp.path()).await.unwrap();
    let f = Fixture::start().await;
    assert!(matches!(
        s.call(ProviderRequest::Resolve {
            source: f.source(None)
        })
        .await
        .unwrap(),
        ProviderReply::Interaction {
            kind: InteractionKind::Login,
            ..
        }
    ));
    let id = f.authorize(&s).await;
    let other = Fixture::start().await;
    assert_eq!(
        s.call(ProviderRequest::Resolve {
            source: other.source(Some(id))
        })
        .await
        .unwrap_err()
        .code,
        "provider_account_scope"
    );
    assert_eq!(other.calls.load(Ordering::SeqCst), 0);
    f.mode.store(2, Ordering::SeqCst);
    assert!(matches!(
        s.call(ProviderRequest::Resolve {
            source: f.source(Some(id))
        })
        .await
        .unwrap(),
        ProviderReply::Interaction {
            kind: InteractionKind::Quota,
            ..
        }
    ));
    drop(s);
    let s = ProviderService::open(temp.path()).await.unwrap();
    assert!(matches!(
        s.call(ProviderRequest::Resolve {
            source: f.source(Some(id))
        })
        .await
        .unwrap(),
        ProviderReply::Interaction {
            kind: InteractionKind::Quota,
            ..
        }
    ));
    assert_eq!(f.calls.load(Ordering::SeqCst), 2);
    let bytes = std::fs::read(temp.path().join("provider-accounts.sqlite3")).unwrap();
    assert!(!bytes.windows(9).any(|w| w == b"ephemeral"));
    s.call(ProviderRequest::Forget { account: id })
        .await
        .unwrap();
    assert_eq!(
        s.call(ProviderRequest::Resolve {
            source: f.source(Some(id))
        })
        .await
        .unwrap_err()
        .code,
        "provider_account_scope"
    );
}
#[tokio::test]
async fn malformed_plugin_and_redirect_leave_other_adapters_available() {
    let temp = tempfile::tempdir().unwrap();
    let s = ProviderService::open(temp.path()).await.unwrap();
    let f = Fixture::start().await;
    for (mode, code) in [
        (3, "provider_manifest"),
        (4, "provider_redirect"),
        (6, "provider_removed"),
        (8, "provider_invalid"),
    ] {
        f.mode.store(mode, Ordering::SeqCst);
        assert_eq!(
            s.call(ProviderRequest::Resolve {
                source: f.source(None)
            })
            .await
            .unwrap_err()
            .code,
            code
        )
    }
    f.mode.store(5, Ordering::SeqCst);
    assert!(matches!(
        s.call(ProviderRequest::Resolve {
            source: f.source(None)
        })
        .await
        .unwrap(),
        ProviderReply::Interaction {
            kind: InteractionKind::UserAction,
            ..
        }
    ));
    for (family, backend) in [
        (ProviderFamily::Direct, ProviderBackend::NativeHttp),
        (ProviderFamily::Media, ProviderBackend::Media),
    ] {
        let mut source = f.source(None);
        source.family = family;
        let ProviderReply::Resolution { items } =
            s.call(ProviderRequest::Resolve { source }).await.unwrap()
        else {
            panic!()
        };
        assert_eq!(items[0].backend, backend)
    }
    assert_eq!(f.calls.load(Ordering::SeqCst), 5);
}
#[test]
fn release_collection_plugin_pins_owner_and_digest() {
    use adapters::Resolver;
    let url = Url::parse("https://api.github.com/repos/octo/demo/releases/latest").unwrap();
    let mut data = serde_json::json!({"assets":[{"id":123,"name":"demo.tar","size":32,"browser_download_url":"https://github.com/octo/demo/releases/download/v1/demo.tar","digest":format!("sha256:{}","1".repeat(64)),"state":"uploaded"}]});
    let adapter = adapters::Adapter(ProviderFamily::Collection);
    let ProviderReply::Resolution { items } = adapter
        .decode(&url, &serde_json::to_vec(&data).unwrap(), 0)
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(items[0].id, "123");
    data["assets"][0]["browser_download_url"] =
        "https://github.com/evil/demo/releases/download/v1/demo.tar".into();
    assert_eq!(
        adapter
            .decode(&url, &serde_json::to_vec(&data).unwrap(), 0)
            .unwrap_err()
            .code,
        "provider_asset_scope"
    );
}

#[tokio::test]
async fn keepalive_is_reused_only_within_its_account_epoch() {
    use tokio::io::{AsyncBufReadExt, BufReader};
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_requests = seen.clone();
    let base = origin.clone();
    let server = tokio::spawn(async move {
        loop {
            let (socket, peer) = listener.accept().await.unwrap();
            let seen = seen_requests.clone();
            let base = base.clone();
            tokio::spawn(async move {
                let mut io = BufReader::new(socket);
                loop {
                    let mut auth = false;
                    loop {
                        let mut line = String::new();
                        if io.read_line(&mut line).await.unwrap() == 0 {
                            return;
                        }
                        if line == "\r\n" {
                            break;
                        }
                        auth |= line
                            .to_ascii_lowercase()
                            .starts_with("authorization: bearer");
                    }
                    seen.lock().unwrap().push((peer, auth));
                    let body = serde_json::json!({"sdk":1,"items":[{"id":"1","name":"a","url":format!("{base}/a")}]}).to_string();
                    io.get_mut()
                        .write_all(
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                                body.len()
                            )
                            .as_bytes(),
                        )
                        .await
                        .unwrap();
                }
            });
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let service = ProviderService::open(dir.path()).await.unwrap();
    let resolve = |account| ProviderRequest::Resolve {
        source: ProviderSource {
            family: ProviderFamily::Collection,
            url: format!("{origin}/collection"),
            account,
        },
    };
    let authorize = |token: &str| ProviderRequest::Authorize {
        origin: origin.clone(),
        label: "session".to_owned(),
        token: SecretToken::new(token.to_owned()),
    };
    service.call(resolve(None)).await.unwrap();
    service.call(resolve(None)).await.unwrap();
    let ProviderReply::Accounts { accounts } = service.call(authorize("token1")).await.unwrap()
    else {
        panic!()
    };
    let id = accounts[0].id;
    service.call(resolve(Some(id))).await.unwrap();
    service.call(resolve(Some(id))).await.unwrap();
    service.call(authorize("token2")).await.unwrap();
    service.call(resolve(Some(id))).await.unwrap();
    service.call(resolve(None)).await.unwrap();
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 6);
    assert_eq!(seen[0], seen[1]);
    assert_eq!(seen[0], seen[5]);
    assert_eq!(seen[2], seen[3]);
    assert_ne!(seen[2].0, seen[0].0);
    assert_ne!(seen[4].0, seen[2].0);
    assert_ne!(seen[4].0, seen[0].0);
    assert_eq!(
        seen.iter().map(|s| s.1).collect::<Vec<_>>(),
        [false, false, true, true, true, false]
    );
    server.abort();
}

#[tokio::test]
async fn revocation_while_resolving_suppresses_the_old_reply() {
    let dir = tempfile::tempdir().unwrap();
    let service = ProviderService::open(dir.path()).await.unwrap();
    let fixture = Fixture::start().await;
    let id = fixture.authorize(&service).await;
    let op = ProviderRequest::Resolve {
        source: fixture.source(Some(id)),
    };
    let task = tokio::spawn({
        let service = service.clone();
        async move { service.call(op).await }
    });
    tokio::time::timeout(Duration::from_secs(1), async {
        while fixture.calls.load(Ordering::SeqCst) == 0 {
            tokio::task::yield_now().await
        }
    })
    .await
    .unwrap();
    service
        .call(ProviderRequest::Forget { account: id })
        .await
        .unwrap();
    assert_eq!(
        task.await.unwrap().unwrap_err().code,
        "provider_session_changed"
    );
}

#[test]
fn retry_after_delta_or_http_date_are_normalized() {
    let at = 1_000_000;
    let date = httpdate::fmt_http_date(UNIX_EPOCH + Duration::from_secs(at + 75));
    assert_eq!(adapters::retry_delay(Some(&date), at).unwrap(), 75);
    assert_eq!(adapters::retry_delay(Some("7"), at).unwrap(), 7);
    assert_eq!(adapters::retry_delay(Some("n/a"), at).unwrap(), 60);
}

#[tokio::test]
async fn media_tickets_enforce_scope_revocation_and_quota_across_adapters() {
    let dir = tempfile::tempdir().unwrap();
    let service = ProviderService::open(dir.path()).await.unwrap();
    let fixture = Fixture::start().await;
    let account = fixture.authorize(&service).await;
    let url = Url::parse(&fixture.source(Some(account)).url).unwrap();
    let ticket = service.media_ticket(account, &url).await.unwrap();
    assert!(
        ticket
            .request(&Url::parse("https://different.example/key").unwrap())
            .is_err()
    );
    let response = ticket.request(&url).unwrap().send().await.unwrap();
    ticket.observe(&response).await.unwrap();
    assert_eq!(response.status().as_u16(), 200);
    drop(response);
    fixture.authorize(&service).await;
    assert_eq!(
        ticket.validate().await.unwrap_err().code,
        "provider_session_changed"
    );
    drop(ticket);
    fixture.mode.store(7, Ordering::SeqCst);
    let ticket = service.media_ticket(account, &url).await.unwrap();
    let response = ticket.request(&url).unwrap().send().await.unwrap();
    assert_eq!(
        ticket.observe(&response).await.unwrap_err().code,
        "provider_quota"
    );
    drop(ticket);
    assert!(matches!(
        service
            .call(ProviderRequest::Resolve {
                source: fixture.source(Some(account))
            })
            .await
            .unwrap(),
        ProviderReply::Interaction {
            kind: InteractionKind::Quota,
            ..
        }
    ));
    assert!(matches!(service.media_ticket(account,&url).await, Err(p) if p.code=="provider_quota"));
    assert_eq!(fixture.calls.load(Ordering::SeqCst), 2);
}
