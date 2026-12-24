//! Exercise the actual TCP/Noise transport with independent profile identities.
use super::*;
use liquid_protocol::{GlobalLimits, sharing::SharingRequest as R};
use std::{
    fs,
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};
use tempfile::TempDir;
use tokio::time::{Instant, sleep};
struct Device {
    home: TempDir,
    service: SharingService,
    fingerprint: String,
}
impl Device {
    async fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let service = SharingService::open(home.path(), Engine::new().unwrap())
            .await
            .unwrap();
        let SharingReply::Status(initial) = service.call(R::Status).await.unwrap() else {
            panic!("initial status")
        };
        assert!(initial.listening.is_none() && !initial.discovery);
        Self {
            home,
            service,
            fingerprint: initial.fingerprint,
        }
    }
    async fn listen(&self, discover: bool) -> SocketAddr {
        let SharingReply::Status(status) = self
            .service
            .call(R::Listen {
                address: "127.0.0.1:0".parse().unwrap(),
                discovery: discover,
            })
            .await
            .unwrap()
        else {
            panic!("listener status")
        };
        status.listening.unwrap()
    }
    async fn pair(&self, other: &Device, address: Option<SocketAddr>) {
        self.service
            .call(R::Pair {
                fingerprint: other.fingerprint.clone(),
                label: "QA".into(),
                address,
            })
            .await
            .unwrap();
    }
    async fn grant(&self, other: &Device, file: &Path, ttl_seconds: u32) -> Offer {
        let SharingReply::Grant(g) = self
            .service
            .call(R::Grant {
                id: Uuid::new_v4(),
                fingerprint: other.fingerprint.clone(),
                file: file.into(),
                ttl_seconds,
            })
            .await
            .unwrap()
        else {
            panic!("grant")
        };
        g.offer
    }
    async fn start(&self, other: &Device, id: Uuid, grant: Uuid, out: &str) {
        self.service
            .call(R::Receive {
                id,
                fingerprint: other.fingerprint.clone(),
                grant,
                output: self.home.path().join(out),
            })
            .await
            .unwrap();
    }
    async fn until(&self, id: Uuid, predicate: impl Fn(&ShareTransfer) -> bool) -> ShareTransfer {
        let end = Instant::now() + Duration::from_secs(12);
        loop {
            let SharingReply::Transfers(rows) = self.service.call(R::Transfers).await.unwrap()
            else {
                panic!("transfers")
            };
            let t = rows.into_iter().find(|t| t.id == id).unwrap();
            if predicate(&t) {
                return t;
            }
            assert!(
                t.state != TransferState::Failed && Instant::now() < end,
                "unexpected transfer {:?}",
                t
            );
            sleep(Duration::from_millis(10)).await;
        }
    }
    async fn offers(&self, other: &Device) -> Result<Vec<Offer>> {
        match self
            .service
            .call(R::Offers {
                fingerprint: other.fingerprint.clone(),
            })
            .await?
        {
            SharingReply::Offers { files, .. } => Ok(files),
            _ => panic!("offers"),
        }
    }
    async fn restart(&mut self) {
        self.service.shutdown().await;
        self.service = SharingService::open(self.home.path(), Engine::new().unwrap())
            .await
            .unwrap();
        let SharingReply::Status(s) = self.service.call(R::Status).await.unwrap() else {
            panic!("status")
        };
        assert_eq!(s.fingerprint, self.fingerprint);
        assert!(s.listening.is_none());
    }
}
fn bounded(engine: &Engine) {
    engine
        .set_limits(&GlobalLimits {
            global_bytes_per_second: Some(512 * 1024),
            ..Default::default()
        })
        .unwrap()
}
#[tokio::test]
async fn explicit_discovery_mutual_approval_expiry_and_revocation() {
    let source = Device::new().await;
    let receiver = Device::new().await;
    let stranger = Device::new().await;
    for addr in [
        "0.0.0.0:1",
        "[::]:9",
        "192.0.2.1:80",
        "[::ffff:192.0.2.1]:80",
    ] {
        assert_eq!(
            source
                .service
                .call(R::Listen {
                    address: addr.parse().unwrap(),
                    discovery: true
                })
                .await
                .unwrap_err()
                .code,
            "sharing_invalid"
        );
    }
    let addr = source.listen(false).await;
    assert_eq!(
        receiver
            .service
            .call(R::Discover { address: addr })
            .await
            .unwrap_err()
            .code,
        "sharing_denied"
    );
    source.service.call(R::Stop).await.unwrap();
    let addr = source.listen(true).await;
    let SharingReply::Nearby(devices) = receiver
        .service
        .call(R::Nearby {
            interface: Ipv4Addr::LOCALHOST,
        })
        .await
        .unwrap()
    else {
        panic!("nearby")
    };
    assert!(devices.contains(&Candidate {
        address: addr,
        fingerprint: source.fingerprint.clone()
    }));
    let SharingReply::Candidate(c) = receiver
        .service
        .call(R::Discover { address: addr })
        .await
        .unwrap()
    else {
        panic!("discovery")
    };
    assert_eq!(c.fingerprint, source.fingerprint);
    assert_eq!(
        receiver
            .service
            .call(R::Pair {
                fingerprint: stranger.fingerprint.clone(),
                label: "wrong key".into(),
                address: Some(addr)
            })
            .await
            .unwrap_err()
            .code,
        "sharing_denied"
    );
    receiver.pair(&source, Some(addr)).await;
    stranger.pair(&source, Some(addr)).await;
    assert_eq!(
        receiver.offers(&source).await.unwrap_err().code,
        "sharing_denied"
    );
    source.pair(&receiver, None).await;
    assert!(receiver.offers(&source).await.unwrap().is_empty());
    let file = source.home.path().join("authorized");
    fs::write(&file, b"one").unwrap();
    fs::write(source.home.path().join("sibling"), b"secret").unwrap();
    let first = source.grant(&receiver, &file, 30).await;
    assert_eq!(receiver.offers(&source).await.unwrap(), vec![first.clone()]);
    assert_eq!(
        stranger.offers(&source).await.unwrap_err().code,
        "sharing_denied"
    );
    let intruder = Uuid::new_v4();
    stranger.start(&source, intruder, first.id, "attempt").await;
    assert_eq!(
        stranger
            .until(intruder, |t| t.state == TransferState::Failed)
            .await
            .error
            .as_deref(),
        Some("sharing_denied")
    );
    assert!(!stranger.home.path().join("attempt").exists());
    source
        .service
        .call(R::Revoke { id: first.id })
        .await
        .unwrap();
    assert!(receiver.offers(&source).await.unwrap().is_empty());
    assert_eq!(
        source
            .service
            .call(R::Grant {
                id: first.id,
                fingerprint: receiver.fingerprint.clone(),
                file: file.clone(),
                ttl_seconds: 30
            })
            .await
            .unwrap_err()
            .code,
        "sharing_denied"
    );
    let short = source.grant(&receiver, &file, 1).await;
    sleep(Duration::from_millis(1100)).await;
    let id = Uuid::new_v4();
    receiver.start(&source, id, short.id, "expired").await;
    assert_eq!(
        receiver
            .until(id, |t| t.state == TransferState::Failed)
            .await
            .error
            .as_deref(),
        Some("sharing_denied")
    );
    let live = source.grant(&receiver, &file, 60).await;
    source
        .service
        .call(R::Unpair {
            fingerprint: receiver.fingerprint.clone(),
        })
        .await
        .unwrap();
    assert_eq!(
        receiver.offers(&source).await.unwrap_err().code,
        "sharing_denied"
    );
    source.pair(&receiver, None).await;
    assert!(receiver.offers(&source).await.unwrap().is_empty());
    let id = Uuid::new_v4();
    receiver.start(&source, id, live.id, "retired").await;
    assert_eq!(
        receiver
            .until(id, |t| t.state == TransferState::Failed)
            .await
            .error
            .as_deref(),
        Some("sharing_denied")
    );
    source.service.call(R::Stop).await.unwrap();
    assert_eq!(
        receiver
            .service
            .call(R::Discover { address: addr })
            .await
            .unwrap_err()
            .code,
        "sharing_unreachable"
    );
    source.service.shutdown().await;
    receiver.service.shutdown().await;
    stranger.service.shutdown().await;
}

#[tokio::test]
async fn durable_prefix_resumes_over_noise_and_publishes_exact_bytes() {
    let source = Device::new().await;
    let mut receiver = Device::new().await;
    let addr = source.listen(false).await;
    source.pair(&receiver, None).await;
    receiver.pair(&source, Some(addr)).await;
    let bytes = (0..(2 * 1024 * 1024 + 21))
        .map(|i| (i % 251) as u8)
        .collect::<Vec<_>>();
    let path = source.home.path().join("binary");
    fs::write(&path, &bytes).unwrap();
    let o = source.grant(&receiver, &path, 90).await;
    assert_eq!(o.sha256, hex(&Sha256::digest(&bytes)));
    bounded(&receiver.service.0.engine);
    let id = Uuid::new_v4();
    receiver.start(&source, id, o.id, "output").await;
    receiver.until(id, |t| t.durable >= 256 * 1024).await;
    let SharingReply::Transfer(paused) = receiver.service.call(R::Pause { id }).await.unwrap()
    else {
        panic!("paused")
    };
    assert_eq!(paused.state, TransferState::Paused);
    assert!(paused.durable >= 256 * 1024 && paused.durable < o.bytes);
    assert!(!receiver.home.path().join("output").exists());
    receiver.restart().await;
    assert_eq!(
        receiver
            .service
            .call(R::Receive {
                id,
                fingerprint: source.fingerprint.clone(),
                grant: o.id,
                output: receiver.home.path().join("different")
            })
            .await
            .unwrap_err()
            .code,
        "sharing_changed"
    );
    receiver.service.call(R::Resume { id }).await.unwrap();
    let t = receiver
        .until(id, |t| t.state == TransferState::Completed)
        .await;
    assert_eq!(t.durable, o.bytes);
    assert_eq!(fs::read(&t.output).unwrap(), bytes);
    assert_eq!(
        receiver.service.0.engine.backend_budget().1.totals().0,
        o.bytes - paused.durable
    );
    receiver.service.call(R::Retire { id }).await.unwrap();
    assert_eq!(fs::read(&t.output).unwrap(), bytes);
    source.service.shutdown().await;
    receiver.service.shutdown().await;
}

#[tokio::test]
async fn changed_source_collision_revocation_during_read_and_pause_barrier() {
    let a = Device::new().await;
    let b = Device::new().await;
    let addr = a.listen(false).await;
    a.pair(&b, None).await;
    b.pair(&a, Some(addr)).await;
    let p = a.home.path().join("source");
    let bytes = vec![42; 2 * 1024 * 1024];
    fs::write(&p, &bytes).unwrap();
    let o = a.grant(&b, &p, 120).await;
    let id = Uuid::new_v4();
    bounded(&a.service.0.engine);
    b.start(&a, id, o.id, "revoked").await;
    b.until(id, |t| t.durable > 0).await;
    a.service.call(R::Revoke { id: o.id }).await.unwrap();
    let failure = b.until(id, |t| t.state == TransferState::Failed).await;
    assert_eq!(failure.error.as_deref(), Some("sharing_denied"));
    assert!(failure.durable < o.bytes && !failure.output.exists());
    let r = b.service.call(R::Retire { id }).await.unwrap();
    assert_eq!(b.service.call(R::Retire { id }).await.unwrap(), r);
    let SharingReply::Retired {
        partial: Some(path),
        ..
    } = r
    else {
        panic!("retain checkpoint")
    };
    assert!(path.is_file());
    a.service
        .0
        .engine
        .set_limits(&GlobalLimits::default())
        .unwrap();
    let o = a.grant(&b, &p, 90).await;
    a.service.set_paused(true).await.unwrap();
    let id = Uuid::new_v4();
    b.start(&a, id, o.id, "gated").await;
    assert_eq!(
        b.until(id, |t| t.state == TransferState::Failed)
            .await
            .error
            .as_deref(),
        Some("sharing_paused")
    );
    a.service.set_paused(false).await.unwrap();
    fs::write(&p, vec![43; bytes.len()]).unwrap();
    b.service.call(R::Resume { id }).await.unwrap();
    assert_eq!(
        b.until(id, |t| t.state == TransferState::Failed)
            .await
            .error
            .as_deref(),
        Some("sharing_changed")
    );
    fs::write(&p, []).unwrap();
    let empty = a.grant(&b, &p, 30).await;
    fs::write(b.home.path().join("occupied"), b"existing").unwrap();
    let id = Uuid::new_v4();
    b.start(&a, id, empty.id, "occupied").await;
    assert_eq!(
        b.until(id, |t| t.state == TransferState::Failed)
            .await
            .error
            .as_deref(),
        Some("sharing_destination_exists")
    );
    assert_eq!(
        fs::read(b.home.path().join("occupied")).unwrap(),
        b"existing"
    );
    a.service.call(R::Revoke { id: empty.id }).await.unwrap();
    b.service
        .call(R::SaveAs {
            id,
            output: b.home.path().join("recovered"),
        })
        .await
        .unwrap();
    b.until(id, |t| t.state == TransferState::Completed).await;
    assert!(b.home.path().join("recovered").is_file());
    let empty = a.grant(&b, &p, 30).await;
    let id = Uuid::new_v4();
    b.start(&a, id, empty.id, "empty").await;
    b.until(id, |t| t.state == TransferState::Completed).await;
    assert_eq!(fs::metadata(b.home.path().join("empty")).unwrap().len(), 0);
    a.service.shutdown().await;
    b.service.shutdown().await;
}

#[test]
fn future_schema_refuses_to_mutate_profile() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("sharing.sqlite");
    let db = rusqlite::Connection::open(&file).unwrap();
    db.pragma_update(None, "user_version", 200).unwrap();
    drop(db);
    let before = fs::read(&file).unwrap();
    assert!(matches!(store::Store::open(dir.path()),Err(e) if e.code=="sharing_schema"));
    assert_eq!(fs::read(file).unwrap(), before);
}

#[test]
fn original_link_excludes_session_material_and_redacts_debug() {
    assert!(
        matches!(public_original("https://example.invalid/path/file"), Ok(SharingReply::OriginalLink{url}) if url=="https://example.invalid/path/file")
    );
    for raw in [
        "file:///tmp/secret",
        "https://account@example.invalid/a",
        "https://example.invalid/a?q=private",
        "https://example.invalid/a#part",
    ] {
        assert_eq!(
            public_original(raw).unwrap_err().code,
            "original_link_unavailable"
        );
    }
    assert!(
        !format!(
            "{:?}",
            public_original("https://example.invalid/private").unwrap()
        )
        .contains("private")
    );
}

#[tokio::test]
async fn folder_is_an_atomic_reviewed_snapshot_without_links_or_later_files() {
    let a = Device::new().await;
    let b = Device::new().await;
    let addr = a.listen(false).await;
    a.pair(&b, None).await;
    b.pair(&a, Some(addr)).await;
    let dir = a.home.path().join("share");
    fs::create_dir_all(dir.join("one")).unwrap();
    fs::write(dir.join("one/approved"), b"exact").unwrap();
    fs::write(dir.join("plain"), b"plain").unwrap();
    fs::write(dir.join(".hidden"), b"hidden").unwrap();
    let alias = dir.join("identity-alias");
    fs::hard_link(a.home.path().join("sharing.sqlite"), &alias).unwrap();
    let blocked = a
        .service
        .call(R::Grant {
            id: Uuid::new_v4(),
            fingerprint: b.fingerprint.clone(),
            file: alias,
            ttl_seconds: 30,
        })
        .await
        .unwrap_err();
    assert_eq!(blocked.code, "sharing_denied");
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink(
            a.home.path().join("sharing.sqlite"),
            dir.join("private-link"),
        )
        .unwrap();
        symlink(a.home.path(), dir.join("up")).unwrap();
    }
    let preview = || {
        a.service.call(R::PreviewFolder {
            fingerprint: b.fingerprint.clone(),
            directory: dir.clone(),
            ttl_seconds: 30,
        })
    };
    let SharingReply::Folder(d) = preview().await.unwrap() else {
        panic!("review")
    };
    assert!(!d.approved);
    assert_eq!(
        d.files.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(),
        ["one/approved", "plain"]
    );
    #[cfg(unix)]
    assert_eq!(d.skipped, 4);
    assert!(b.offers(&a).await.unwrap().is_empty());
    fs::write(dir.join("plain"), b"changed").unwrap();
    assert_eq!(
        a.service
            .call(R::GrantFolder { review: d.id })
            .await
            .unwrap_err()
            .code,
        "sharing_folder_review"
    );
    assert!(b.offers(&a).await.unwrap().is_empty());
    let SharingReply::Folder(d) = preview().await.unwrap() else {
        panic!("review")
    };
    fs::write(dir.join("later"), b"later").unwrap();
    let SharingReply::Folder(receipt) = a
        .service
        .call(R::GrantFolder { review: d.id })
        .await
        .unwrap()
    else {
        panic!("group receipt")
    };
    assert!(receipt.approved);
    let files = b.offers(&a).await.unwrap();
    assert_eq!(files.len(), 2);
    assert!(!files.iter().any(|o| o.name == "later"));
    let child = files
        .into_iter()
        .find(|o| o.name == "one/approved")
        .unwrap();
    let id = Uuid::new_v4();
    b.start(&a, id, child.id, "received").await;
    b.until(id, |t| t.state == TransferState::Completed).await;
    assert_eq!(fs::read(b.home.path().join("received")).unwrap(), b"exact");
    a.service
        .call(R::RevokeFolder { review: d.id })
        .await
        .unwrap();
    assert!(b.offers(&a).await.unwrap().is_empty());
    assert_eq!(
        a.service
            .call(R::GrantFolder { review: d.id })
            .await
            .unwrap_err()
            .code,
        "sharing_denied"
    );
    let SharingReply::Folder(short) = a
        .service
        .call(R::PreviewFolder {
            fingerprint: b.fingerprint.clone(),
            directory: dir,
            ttl_seconds: 1,
        })
        .await
        .unwrap()
    else {
        panic!("review")
    };
    a.service
        .call(R::GrantFolder { review: short.id })
        .await
        .unwrap();
    sleep(Duration::from_millis(1100)).await;
    assert!(b.offers(&a).await.unwrap().is_empty());
    assert_eq!(
        a.service
            .call(R::GrantFolder { review: short.id })
            .await
            .unwrap_err()
            .code,
        "sharing_denied"
    );
    a.service.shutdown().await;
    b.service.shutdown().await;
}
