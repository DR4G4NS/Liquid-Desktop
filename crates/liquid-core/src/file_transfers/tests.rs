use super::*;
#[cfg(any(windows, target_os = "linux"))]
use std::io::{Seek, Write};

fn source(url: &str) -> FileSource {
    FileSource {
        url: url.into(),
        username: None,
        account: None,
        ssh_host_sha256: None,
        ssh_key: None,
        ca_file: None,
        explicit_tls: false,
    }
}

fn record(dir: &Path) -> Record {
    let output = dir.join("result");
    Record {
        job: FileJob {
            id: Uuid::new_v4(),
            state: FileState::Running,
            protocol: "ftp".into(),
            source: Some("ftp://127.0.0.1:21".into()),
            placement: Default::default(),
            output: output.clone(),
            max_bytes: 65536,
            durable_bytes: 0,
            reference_verified: false,
            resume_with_reference: false,
            sha256: None,
            error: None,
        },
        spec: Spec {
            source: source("ftp://127.0.0.1/file"),
            output: output.clone(),
            expected_sha256: None,
            max_bytes: 65536,
        },
        stage: disk::fresh_path(&output).unwrap(),
        restart: false,
        identity: None,
        prefix_sha: digest(&Sha256::new()),
    }
}

#[test]
fn file_inputs_require_explicit_trust_and_isolate_credentials() {
    for url in [
        "http://localhost/file",
        "sftp://user@localhost/x",
        "ftp://localhost/x%0d",
        "ftp://localhost/x;type=a",
        "ftp://localhost/files/",
        "ftp://localhost/file?secret",
    ] {
        assert!(transport::validate(&source(url)).is_err(), "{url}");
    }
    let mut s = source("ftp://example.test/file");
    s.account = Some(Uuid::new_v4());
    s.username = Some("user".into());
    assert_eq!(
        transport::validate(&s).unwrap_err().code,
        "file_cleartext_credentials"
    );
    s.url = "ftp://[::1]/file".into();
    assert!(transport::validate(&s).is_ok());
    s.url = "sftp://localhost/file".into();
    assert_eq!(
        transport::validate(&s).unwrap_err().code,
        "file_host_pin_required"
    );
    s.ssh_host_sha256 = Some(format!("SHA256:{}", "A".repeat(43)));
    assert!(transport::validate(&s).is_ok());
    s.ca_file = Some("/ca".into());
    assert!(transport::validate(&s).is_err());
}

#[test]
#[cfg(any(windows, target_os = "linux"))]
fn file_checkpoint_uses_exact_inode_digest_and_explicit_durable_prefix() {
    let temp = tempfile::tempdir().unwrap();
    let mut r = record(temp.path());
    let stop = CancellationToken::new();
    let saved = vec![42; disk::OVERLAP * 2];
    let mut p = disk::prepare(&mut r, &stop).unwrap();
    p.file.write_all(&saved).unwrap();
    p.file.write_all(b"unchecked suffix").unwrap();
    p.file.sync_all().unwrap();
    r.job.durable_bytes = saved.len() as u64;
    r.prefix_sha = digest(&Sha256::new_with_prefix(&saved));
    drop(p);
    let mut p = disk::prepare(&mut r, &stop).unwrap();
    assert_eq!(p.tail, saved[saved.len() - disk::OVERLAP..]);
    assert_eq!(p.file.metadata().unwrap().len(), r.job.durable_bytes);
    p.file.rewind().unwrap();
    p.file.write_all(&[43]).unwrap();
    drop(p);
    assert!(disk::prepare(&mut r, &stop).is_err());
    std::fs::rename(&r.stage, temp.path().join("original")).unwrap();
    std::fs::write(&r.stage, &saved).unwrap();
    assert!(disk::prepare(&mut r, &stop).is_err());
    r.restart = true;
    assert!(disk::prepare(&mut r, &stop).is_err());
    assert_eq!(std::fs::read(&r.stage).unwrap(), saved);
}

#[test]
#[cfg(any(windows, target_os = "linux"))]
fn file_publication_can_repeat_after_crash_without_accepting_identical_foreign_file() {
    let temp = tempfile::tempdir().unwrap();
    let mut r = record(temp.path());
    let stop = CancellationToken::new();
    let data = b"verified contents";
    let mut p = disk::prepare(&mut r, &stop).unwrap();
    p.file.write_all(data).unwrap();
    p.file.sync_all().unwrap();
    drop(p);
    r.job.durable_bytes = data.len() as u64;
    r.prefix_sha = digest(&Sha256::new_with_prefix(data));
    r.spec.expected_sha256 = Some(r.prefix_sha.clone());
    std::fs::write(&r.spec.output, data).unwrap();
    assert_eq!(
        disk::publish(&r, &stop).unwrap_err().code,
        "file_output_exists"
    );
    std::fs::remove_file(&r.spec.output).unwrap();
    disk::publish(&r, &stop).unwrap();
    disk::publish(&r, &stop).unwrap(); // Crash after linking but before committing completion.
    r.restart = true;
    assert!(disk::prepare(&mut r, &stop).is_err()); // The completed file has its own hard link.
    disk::release_stage(&r.stage, r.identity.as_ref().unwrap()).unwrap();
    assert_eq!(std::fs::read(&r.spec.output).unwrap(), data);
}

#[tokio::test]
async fn file_journal_recovers_active_and_retired_requests_are_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let r = record(dir.path());
    let id = r.job.id;
    let db = Store::open(dir.path()).unwrap();
    assert!(db.insert(r.clone()).await.unwrap().1);
    assert!(!db.insert(r.clone()).await.unwrap().1);
    let db = Store::open(dir.path()).unwrap();
    assert_eq!(db.load(id).await.unwrap().job.state, FileState::Interrupted);
    assert_eq!(db.retire(id).await.unwrap(), None);
    assert_eq!(db.retire(id).await.unwrap(), None);
    assert!(db.insert(r).await.is_err());
}

#[tokio::test]
async fn completed_file_emits_one_publication_for_the_origin_and_queue() {
    let dir = tempfile::tempdir().unwrap();
    let db = Store::open(dir.path()).unwrap();
    let mut r = record(dir.path());
    r.spec.source.url = "ftp://127.0.0.1/private/path".to_string();
    db.insert(r.clone()).await.unwrap();
    r.job.state = FileState::Completed;
    r.job.sha256 = Some(digest(&Sha256::new_with_prefix(b"abc")));
    r.job.durable_bytes = 3;
    db.save(&r).await.unwrap();
    db.save(&r).await.unwrap();
    let conn = rusqlite::Connection::open(dir.path().join("file-transfers.sqlite")).unwrap();
    let (count, origin, queue, bytes): (i64, String, String, i64) = conn
        .query_row(
            "SELECT count(*), origin, queue, bytes FROM published_outbox WHERE id=?1 GROUP BY id",
            [r.job.id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(origin, "ftp://127.0.0.1:21");
    assert_eq!(queue, liquid_protocol::queues::GENERAL_QUEUE_ID.to_string());
    assert_eq!(bytes, 3);
}

/// Two private passive sessions exercise the actual installed curl executable,
/// including the supervisor, payload pipe, revalidation and final publication.
#[tokio::test]
#[cfg(any(windows, target_os = "linux"))]
#[ignore = "requires curl 8+ with FTP in the trusted system location"]
async fn native_ftp_resumes_the_confirmed_prefix_and_verifies_the_whole_file() {
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;
    use tokio::time::{sleep, timeout};

    let dir = tempfile::tempdir().unwrap();
    let providers = ProviderService::open(dir.path()).await.unwrap();
    let service =
        FileTransferService::open(dir.path(), &Engine::new().unwrap(), providers).unwrap();
    let caps = transport::capabilities(&service.0.dir).await.unwrap();
    assert!(caps.passive_ftp && caps.verified_publication);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ftp://{}/test.bin", listener.local_addr().unwrap());
    let payload: Vec<_> = (0..(2 * 1024 * 1024 + 137))
        .map(|i| (i % 253) as u8)
        .collect();
    let expected = digest(&Sha256::new_with_prefix(&payload));
    let data = payload.clone();
    let server = tokio::spawn(async move {
        let mut offset = 0;
        for first in [true, false] {
            let passive = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = passive.local_addr().unwrap().port();
            let (control, _) = listener.accept().await.unwrap();
            let (rx, mut tx) = control.into_split();
            let mut rx = BufReader::new(rx);
            tx.write_all(b"220 Liquid FTP\r\n").await.unwrap();
            for _ in 0..20 {
                let mut line = String::new();
                assert_ne!(rx.read_line(&mut line).await.unwrap(), 0);
                let reply = match line.trim().split_once(' ').unwrap_or((line.trim(), "")) {
                    ("USER", "anonymous") => "331 Password".to_string(),
                    ("PASS", _) => "230 Welcome".to_string(),
                    ("PWD", _) => "257 \"/\"".to_string(),
                    ("TYPE", "I") => "200 Binary".to_string(),
                    ("EPSV", _) => format!("229 Entering extended passive mode (|||{port}|)"),
                    ("SIZE", "test.bin") => format!("213 {}", data.len()),
                    ("REST", n) if !first => {
                        offset = n.parse().unwrap();
                        "350 Restart accepted".to_string()
                    }
                    ("RETR", "test.bin") => {
                        tx.write_all(b"150 Data follows\r\n").await.unwrap();
                        let (mut stream, _) = passive.accept().await.unwrap();
                        if first {
                            stream.write_all(&data[..1280 * 1024]).await.unwrap();
                            // Keep this session open until Pause stops its process.
                            let _ = rx.read_u8().await;
                        } else {
                            stream.write_all(&data[offset..]).await.unwrap();
                            stream.shutdown().await.unwrap();
                            tx.write_all(b"226 Complete\r\n").await.unwrap();
                        }
                        break;
                    }
                    _ => "502 Unsupported".to_string(),
                };
                tx.write_all(format!("{reply}\r\n").as_bytes())
                    .await
                    .unwrap();
            }
        }
        offset
    });
    let id = Uuid::new_v4();
    let output = dir.path().join("archivo con ñ 東京.bin");
    timeout(Duration::from_secs(45), async {
        service
            .call(FileTransferRequest::Start {
                request_id: id,
                source: Box::new(source(&url)),
                output: output.clone(),
                expected_sha256: Some(expected.clone()),
                max_bytes: payload.len() as u64,
            })
            .await
            .unwrap();
        loop {
            let job = service.0.db.load(id).await.unwrap().job;
            assert!(job.error.is_none(), "{:?}", job.error);
            if job.durable_bytes >= 1 << 20 {
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
        service
            .call(FileTransferRequest::Pause { id })
            .await
            .unwrap();
        let row = service.0.db.load(id).await.unwrap();
        assert_eq!(row.job.state, FileState::Paused);
        assert!(!output.exists());
        service
            .call(FileTransferRequest::Resume { id })
            .await
            .unwrap();
        loop {
            let job = service.0.db.load(id).await.unwrap().job;
            assert!(job.error.is_none(), "{:?}", job.error);
            if job.state == FileState::Completed {
                assert!(job.reference_verified);
                assert_eq!(job.sha256.as_deref(), Some(expected.as_str()));
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(
            server.await.unwrap(),
            row.job.durable_bytes as usize - disk::OVERLAP
        );
        service.shutdown().await;
        assert!(!row.stage.exists());
        assert_eq!(std::fs::read(output).unwrap(), payload);
    })
    .await
    .unwrap();
}
