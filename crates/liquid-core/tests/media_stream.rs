//! Local HTTP + real FFmpeg, with decoded-content checks. Run the ignored cases
//! explicitly with the Linux distribution packages or the pinned Windows tools.
use aes::cipher::{BlockEncryptMut, KeyIvInit, block_padding::Pkcs7};
use liquid_core::{engine::Engine, media_stream::MediaService};
use liquid_protocol::{Uuid, media_stream::*};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::{Duration, Instant, sleep},
};

struct Origin {
    base: String,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Origin {
    fn drop(&mut self) {
        self.task.abort();
    }
}
struct Answer {
    code: u16,
    body: Vec<u8>,
    headers: String,
    wait: Option<Arc<AtomicBool>>,
}
impl Answer {
    fn ok(b: impl Into<Vec<u8>>) -> Self {
        Self {
            code: 200,
            body: b.into(),
            headers: String::new(),
            wait: None,
        }
    }
}
async fn origin(f: impl Fn(&str, &str) -> Answer + Send + Sync + 'static) -> Origin {
    let tcp = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let base = format!("http://{}", tcp.local_addr().unwrap());
    let f = Arc::new(f);
    let task = tokio::spawn(async move {
        while let Ok((mut conn, _)) = tcp.accept().await {
            let f = f.clone();
            tokio::spawn(async move {
                let mut bytes = vec![];
                let mut buf = [0u8; 1024];
                while !bytes.windows(4).any(|s| s == b"\r\n\r\n") {
                    let n = conn.read(&mut buf).await.unwrap_or(0);
                    if n == 0 || bytes.len() > 8192 {
                        return;
                    }
                    bytes.extend_from_slice(&buf[..n]);
                }
                let h = String::from_utf8_lossy(&bytes);
                let path = h.split_ascii_whitespace().nth(1).unwrap();
                let a = f(path, &h);
                if let Some(wait) = a.wait {
                    let until = Instant::now() + Duration::from_secs(8);
                    while wait.load(Ordering::SeqCst) && Instant::now() < until {
                        sleep(Duration::from_millis(10)).await;
                    }
                }
                let header = format!(
                    "HTTP/1.1 {} response\r\nConnection: close\r\nContent-Length: {}\r\n{}\r\n",
                    a.code,
                    a.body.len(),
                    a.headers
                );
                if conn.write_all(header.as_bytes()).await.is_ok() {
                    let _ = conn.write_all(&a.body).await;
                }
            });
        }
    });
    Origin { base, task }
}
fn ff(args: &[&str], dir: &Path) -> Vec<u8> {
    #[cfg(windows)]
    let ffmpeg = {
        use sha2::{Digest, Sha256};
        use std::io::Read;
        static VALIDATED: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        VALIDATED.get_or_init(|| {
            let path = PathBuf::from(std::env::var_os("LIQUID_WINDOWS_SIDECAR_DIR").unwrap())
                .join("ffmpeg.exe");
            let mut hash = Sha256::new();
            let mut source = std::fs::File::open(&path).unwrap();
            let mut buffer = [0u8; 64 << 10];
            loop {
                let n = source.read(&mut buffer).unwrap();
                if n == 0 {
                    break;
                }
                hash.update(&buffer[..n]);
            }
            assert_eq!(
                hash.finalize()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>(),
                std::env::var("LIQUID_WINDOWS_FFMPEG_SHA256")
                    .unwrap()
                    .to_ascii_lowercase()
            );
            path
        })
    };
    #[cfg(not(windows))]
    let ffmpeg = "/usr/bin/ffmpeg";
    let o = Command::new(ffmpeg)
        .current_dir(dir)
        .args([
            "-v",
            "error",
            "-nostdin",
            "-threads",
            "1",
            "-filter_threads",
            "1",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    o.stdout
}
fn ts(freq: &str, dir: &Path) -> Vec<u8> {
    ff(
        &[
            "-f", "lavfi", "-i", freq, "-t", "0.4", "-c:a", "mp2", "-b:a", "64k", "-f", "mpegts",
            "pipe:1",
        ],
        dir,
    )
}
fn decoded(dir: &Path, path: &str, track: &str) -> Vec<u8> {
    ff(
        &[
            "-i", path, "-map", track, "-f", "hash", "-hash", "SHA256", "pipe:1",
        ],
        dir,
    )
}
fn enc(src: &[u8], key: [u8; 16], iv: [u8; 16]) -> Vec<u8> {
    let mut buf = src.to_vec();
    buf.resize(src.len() + 16, 0);
    cbc::Encryptor::<aes::Aes128>::new(&key.into(), &iv.into())
        .encrypt_padded_mut::<Pkcs7>(&mut buf, src.len())
        .unwrap()
        .to_vec()
}
fn stage_for(profile: &Path, id: Uuid) -> PathBuf {
    let db = rusqlite::Connection::open(profile.join("media/media.sqlite")).unwrap();
    let stage_id: String = db
        .query_row(
            "SELECT json_extract(record,'$.stage_id') FROM jobs WHERE id=?1",
            [id.to_string()],
            |r| r.get(0),
        )
        .unwrap();
    profile.join("media").join(stage_id)
}
fn start(id: Uuid, url: String, path: PathBuf, tracks: Vec<String>) -> MediaRequest {
    MediaRequest::Start {
        account: None,
        request_id: id,
        url,
        output: path,
        tracks,
        format_id: None,
        max_seconds: 8,
        max_bytes: 8 << 20,
    }
}
async fn wait(s: &MediaService, id: Uuid, ok: impl Fn(&MediaJob) -> bool) -> MediaJob {
    let deadline = Instant::now() + Duration::from_secs(22);
    loop {
        let MediaReply::Job(j) = s.call(MediaRequest::Status { id }).await.unwrap() else {
            panic!()
        };
        if ok(&j) {
            return j;
        }
        assert!(
            !["failed", "completed", "stopped", "incomplete", "limited"]
                .contains(&j.state.as_str())
                && Instant::now() < deadline,
            "{j:?}"
        );
        sleep(Duration::from_millis(20)).await;
    }
}
#[tokio::test]
#[ignore = "uses real packaged ffmpeg and ffprobe"]
async fn media01_aes_byteranges_rotation_discontinuity_pause_restart_and_progressive() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    let engine = Engine::new().unwrap();
    let s = MediaService::open_with_engine(p, &engine).unwrap();
    let first = ts("sine=frequency=500", p);
    let second = ts("sine=frequency=700", p);
    let mut both = first.clone();
    both.extend_from_slice(&second);
    std::fs::write(p.join("reference.ts"), both).unwrap();
    let c1 = enc(&first, [1; 16], 7u128.to_be_bytes());
    let c2 = enc(&second, [2; 16], 77u128.to_be_bytes());
    let n = c1.len();
    let m = c2.len();
    let playlist = format!(
        "#EXTM3U\n#EXT-X-MEDIA-SEQUENCE:7\n#EXT-X-TARGETDURATION:1\n#EXT-X-KEY:METHOD=AES-128,URI=\"k1\"\n#EXTINF:0.4,\n#EXT-X-BYTERANGE:{n}@5\nseg\n#EXT-X-DISCONTINUITY\n#EXT-X-KEY:METHOD=AES-128,URI=\"k2\",IV=0x4d\n#EXTINF:0.4,\n#EXT-X-BYTERANGE:{m}\nseg\n#EXT-X-ENDLIST\n"
    );
    let hold = Arc::new(AtomicBool::new(true));
    let h2 = hold.clone();
    let calls = Arc::new(Mutex::new(vec![]));
    let c = calls.clone();
    let o = origin(move |path, headers| {
        c.lock()
            .unwrap()
            .push((path.to_owned(), headers.to_owned()));
        match path {
            "/vod" => Answer::ok(playlist.clone()),
            "/k1" => Answer::ok(vec![1; 16]),
            "/k2" => Answer::ok(vec![2; 16]),
            "/seg" => {
                let first = headers.to_ascii_lowercase().contains("range: bytes=5-");
                let offset = if first { 5 } else { 5 + n };
                if headers
                    .to_ascii_lowercase()
                    .contains("if-none-match: \"s\"")
                {
                    return Answer {
                        code: 304,
                        body: vec![],
                        headers: "ETag: \"s\"\r\n".into(),
                        wait: None,
                    };
                }
                let b = if first { c1.clone() } else { c2.clone() };
                assert!(headers.contains(&format!("bytes={offset}-{}", offset + b.len() - 1)));
                Answer {
                    code: 206,
                    headers: format!(
                        "Content-Range: bytes {offset}-{}/{}\r\nETag: \"s\"\r\n",
                        offset + b.len() - 1,
                        5 + n + m
                    ),
                    body: b,
                    wait: (!first).then(|| h2.clone()),
                }
            }
            _ => panic!("unexpected {path}"),
        }
    })
    .await;
    let id = Uuid::new_v4();
    let req = start(id, format!("{}/vod", o.base), p.join("out.mkv"), vec![]);
    s.call(req.clone()).await.unwrap();
    wait(&s, id, |j| j.segments == 1).await;
    let MediaReply::Region(region) = s
        .call(MediaRequest::Read {
            id,
            offset: 0,
            length: 188,
        })
        .await
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(std::fs::read(region.path).unwrap(), first);
    assert_eq!(region.length, 188);
    assert!(!region.finished);
    assert_eq!(
        s.call(MediaRequest::Retire { id }).await.unwrap_err().code,
        "media_busy"
    );
    let awaiting = Instant::now();
    assert_eq!(
        s.call(MediaRequest::Read {
            id,
            offset: first.len() as u64,
            length: 188
        })
        .await
        .unwrap_err()
        .code,
        "media_region_unavailable"
    );
    assert!(awaiting.elapsed() >= Duration::from_secs(2));
    s.pause_all().await.unwrap();
    wait(&s, id, |j| j.state == "paused").await;
    s.shutdown().await;
    drop(s);
    let s = MediaService::open_with_engine(p, &engine).unwrap();
    wait(&s, id, |j| j.state == "paused" && j.segments == 1).await;
    // Independent state change between runs blocks exclusive publication, retaining all tracks.
    std::fs::write(p.join("out.mkv"), b"existing").unwrap();
    hold.store(false, Ordering::SeqCst);
    s.call(MediaRequest::Resume { id }).await.unwrap();
    let failed = wait(&s, id, |j| j.state == "failed").await;
    assert_eq!(failed.segments, 2);
    assert_eq!(std::fs::read(p.join("out.mkv")).unwrap(), b"existing");
    let requests = calls.lock().unwrap().len();
    std::fs::remove_file(p.join("out.mkv")).unwrap();
    s.call(MediaRequest::Resume { id }).await.unwrap();
    let j = wait(&s, id, |j| j.state == "completed").await;
    assert_eq!(j.discontinuities, 1);
    assert_eq!(j.gaps, 0);
    assert_eq!(requests, calls.lock().unwrap().len());
    assert!(
        calls
            .lock()
            .unwrap()
            .iter()
            .any(|(_, h)| h.to_ascii_lowercase().contains("if-none-match: \"s\""))
    );
    let hash = decoded(p, "out.mkv", "0:a:0");
    assert_eq!(hash, decoded(p, "reference.ts", "0:a:0"));
    println!(
        "MEDIA-01 id={id} segments={} bytes={} mux_local_sha={} decoded={}",
        j.segments,
        j.bytes,
        j.local_sha256.unwrap(),
        String::from_utf8_lossy(&hash)
    );
    let MediaReply::Retired { stage, .. } = s.call(MediaRequest::Retire { id }).await.unwrap()
    else {
        panic!()
    };
    assert!(p.join("out.mkv").exists() && stage.is_dir());
    assert!(
        matches!(s.call(MediaRequest::Retire{id}).await,Ok(MediaReply::Retired{stage:s,..}) if s==stage)
    );
    // The operator can remove their private recovery material after checking the result.
    std::fs::remove_dir_all(&stage).unwrap();
    assert!(
        matches!(s.call(MediaRequest::Retire{id}).await,Ok(MediaReply::Retired{stage:s,..}) if s==stage)
    );
    assert_eq!(s.call(req).await.unwrap_err().code, "media_retired");
    s.shutdown().await;
}
#[tokio::test]
#[ignore = "uses real packaged ffmpeg and ffprobe"]
async fn media02_live_window_gap_and_bounded_capture() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    let s = MediaService::open_with_engine(p, &Engine::new().unwrap()).unwrap();
    let bytes = ts("sine=frequency=730", p);
    let poll = AtomicUsize::new(0);
    let first_len = bytes.len() as u64;
    let o = origin(move |path, _| {
        if path == "/live" {
            let playlist = match poll.fetch_add(1, Ordering::SeqCst) {
                0 | 1 => "#EXT-X-MEDIA-SEQUENCE:1\n#EXTINF:1,\n1.ts\n",
                _ => {
                    "#EXT-X-MEDIA-SEQUENCE:4\n#EXTINF:1,\n4.ts\n#EXTINF:1,\n5.ts\n#EXT-X-ENDLIST\n"
                }
            };
            return Answer::ok(format!("#EXTM3U\n#EXT-X-TARGETDURATION:1\n{playlist}"));
        }
        if path == "/4.ts" {
            return Answer {
                code: 410,
                ..Answer::ok(vec![])
            };
        }
        Answer::ok(bytes.clone())
    })
    .await;
    let id = Uuid::new_v4();
    s.call(start(
        id,
        format!("{}/live", o.base),
        p.join("live.mkv"),
        vec![],
    ))
    .await
    .unwrap();
    let j = wait(&s, id, |j| j.state == "incomplete").await;
    assert_eq!((j.gaps, j.segments), (3, 2));
    assert_eq!(
        s.call(MediaRequest::Read {
            id,
            offset: first_len,
            length: 188
        })
        .await
        .unwrap_err()
        .code,
        "media_region_gap"
    );
    assert!(j.local_sha256.is_some());
    println!(
        "MEDIA-02 gaps={} segments={} state={}",
        j.gaps, j.segments, j.state
    );
    s.shutdown().await;
}
#[tokio::test]
#[ignore = "uses real packaged ffmpeg and ffprobe"]
async fn media03_dash_separate_audio_video() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    ff(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=64x48:rate=10",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=600",
            "-t",
            "1.5",
            "-map",
            "0:v",
            "-map",
            "1:a",
            "-c:v",
            "libx264",
            "-threads:v",
            "1",
            "-g",
            "5",
            "-c:a",
            "aac",
            "-seg_duration",
            "0.5",
            "-init_seg_name",
            "init-$RepresentationID$.mp4",
            "-media_seg_name",
            "chunk-$RepresentationID$-$Number%05d$.m4s",
            "-f",
            "dash",
            "x.mpd",
        ],
        p,
    );
    let d = p.to_path_buf();
    let o = origin(move |path, _| Answer::ok(std::fs::read(d.join(&path[1..])).unwrap())).await;
    let s = MediaService::open_with_engine(p, &Engine::new().unwrap()).unwrap();
    let url = format!("{}/x.mpd", o.base);
    let MediaReply::Manifest(m) = s
        .call(MediaRequest::Inspect {
            account: None,
            url: url.clone(),
        })
        .await
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(m.tracks.len(), 2);
    let id = Uuid::new_v4();
    s.call(start(
        id,
        url,
        p.join("av.mkv"),
        m.tracks.into_iter().map(|t| t.id).collect(),
    ))
    .await
    .unwrap();
    let j = wait(&s, id, |j| j.state == "completed").await;
    assert_eq!(j.tracks.len(), 2);
    // Assemble a separate oracle directly from the original fixture files.
    // FFmpeg 9.1's DASH input repeated the final fragments when reading x.mpd
    // here (20 video packets instead of the 15 encoded in the three chunks).
    // The source of truth is each generated segment, in order, exactly once.
    for (id, track, reference) in [(0, "0:v:0", "video-ref.mp4"), (1, "0:a:0", "audio-ref.mp4")] {
        let prefix = format!("chunk-{id}-");
        let mut files: Vec<_> = std::fs::read_dir(p)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(&prefix)
            })
            .collect();
        files.sort();
        assert!(!files.is_empty());
        let mut output = std::fs::File::create_new(p.join(reference)).unwrap();
        for f in std::iter::once(p.join(format!("init-{id}.mp4"))).chain(files) {
            let mut source = std::fs::File::open(f).unwrap();
            assert!(std::io::copy(&mut source, &mut output).unwrap() > 0);
        }
        drop(output);
        let packets = |file| {
            ff(
                &[
                    "-i", file, "-map", track, "-c", "copy", "-f", "hash", "-hash", "SHA256",
                    "pipe:1",
                ],
                p,
            )
        };
        let packet_hash = packets("av.mkv");
        assert_eq!(packet_hash, packets(reference), "{track}");
        println!(
            "MEDIA-03 track={track} encoded_payload={}",
            String::from_utf8_lossy(&packet_hash)
        );
    }
    let video = decoded(p, "av.mkv", "0:v:0");
    assert_eq!(video, decoded(p, "video-ref.mp4", "0:v:0"));
    // AAC encoder priming is interpreted differently in ISO-BMFF and Matroska.
    // Compare decoded audio against an independently assembled Matroska copy too.
    ff(
        &[
            "-i",
            "audio-ref.mp4",
            "-map",
            "0:a:0",
            "-c",
            "copy",
            "ref.mka",
        ],
        p,
    );
    let pcm = decoded(p, "av.mkv", "0:a:0");
    assert_eq!(pcm, decoded(p, "ref.mka", "0:a:0"));
    println!(
        "MEDIA-03 decoded_video={} decoded_audio_matroska={}",
        String::from_utf8_lossy(&video).trim(),
        String::from_utf8_lossy(&pcm).trim()
    );
    s.shutdown().await;
}

#[tokio::test]
#[ignore = "uses real packaged ffmpeg and ffprobe"]
async fn live_space_and_wall_clock_limits_survive_a_pause() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path();
    let engine = Engine::new().unwrap();
    let s = MediaService::open_with_engine(path, &engine).unwrap();
    let bytes = ts("sine=frequency=301", path);
    let total = bytes.len() as u64;
    let requests = Arc::new(AtomicUsize::new(0));
    let observed = requests.clone();
    let blocked = Arc::new(AtomicBool::new(true));
    let hold = blocked.clone();
    let o = origin(move |uri, _| {
        observed.fetch_add(1, Ordering::SeqCst);
        match uri {
            "/p" => Answer::ok(
                "#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:0.1,\none\n#EXTINF:0.1,\ntwo\n",
            ),
            "/blocked" => Answer::ok(
                "#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:0.1,\none\n#EXTINF:0.1,\nslow\n",
            ),
            "/slow" => Answer {
                wait: Some(hold.clone()),
                ..Answer::ok(bytes.clone())
            },
            _ => Answer::ok(bytes.clone()),
        }
    })
    .await;
    let id = Uuid::new_v4();
    let mut req = start(id, format!("{}/p", o.base), path.join("space.mkv"), vec![]);
    if let MediaRequest::Start { max_bytes, .. } = &mut req {
        *max_bytes = total + 5;
    }
    s.call(req).await.unwrap();
    let limited = wait(&s, id, |j| j.state == "limited").await;
    assert_eq!(limited.segments, 1);
    assert_eq!(limited.bytes, total);
    let id = Uuid::new_v4();
    let mut req = start(
        id,
        format!("{}/blocked", o.base),
        path.join("clock.mkv"),
        vec![],
    );
    if let MediaRequest::Start { max_seconds, .. } = &mut req {
        *max_seconds = 2;
    }
    s.call(req).await.unwrap();
    wait(&s, id, |j| j.segments == 1).await;
    s.pause_all().await.unwrap();
    s.shutdown().await;
    drop(s);
    sleep(Duration::from_millis(2100)).await;
    blocked.store(false, Ordering::SeqCst);
    let calls = requests.load(Ordering::SeqCst);
    let s = MediaService::open_with_engine(path, &engine).unwrap();
    s.call(MediaRequest::Resume { id }).await.unwrap();
    let clock = wait(&s, id, |j| j.state == "limited").await;
    assert_eq!(clock.segments, 1);
    assert_eq!(clock.bytes, total);
    assert_eq!(requests.load(Ordering::SeqCst), calls);
    println!(
        "MEDIA-02 live: space_bytes={} clock_bytes={} post_restart_requests=0",
        limited.bytes, clock.bytes
    );
    blocked.store(true, Ordering::SeqCst);
    let id = Uuid::new_v4();
    s.call(start(
        id,
        format!("{}/blocked", o.base),
        path.join("finish.mkv"),
        vec![],
    ))
    .await
    .unwrap();
    wait(&s, id, |j| j.live && j.segments == 1).await;
    s.call(MediaRequest::Finish { id }).await.unwrap();
    let stopped = wait(&s, id, |j| j.state == "stopped").await;
    assert_eq!(stopped.tracks[0].duration_ms, 100);
    assert!(stopped.local_sha256.is_some());
    assert!(
        matches!(s.call(MediaRequest::Finish{id}).await,Ok(MediaReply::Job(job)) if job.state=="stopped")
    );
    s.shutdown().await;
}

#[tokio::test]
#[ignore = "requires packaged ffmpeg and ffprobe at job admission"]
async fn a_changed_segment_after_resume_and_a_false_range_fail_before_publication() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    let s = MediaService::open_with_engine(p, &Engine::new().unwrap()).unwrap();
    let stale = Arc::new(AtomicBool::new(false));
    let toggle = stale.clone();
    let hold = Arc::new(AtomicBool::new(true));
    let h = hold.clone();
    let o = origin(move |path, _| match path {
        "/m" => Answer::ok("#EXTM3U\n#EXTINF:1,\ns1\n#EXTINF:1,\ns2\n#EXT-X-ENDLIST\n"),
        "/s1" => Answer::ok(
            if toggle.load(Ordering::SeqCst) {
                b"bbbb"
            } else {
                b"aaaa"
            }
            .to_vec(),
        ),
        "/s2" => Answer {
            wait: Some(h.clone()),
            ..Answer::ok("cccc")
        },
        "/partial" => Answer::ok("#EXTM3U\n#EXTINF:1,\n#EXT-X-BYTERANGE:4@4\ns1\n#EXT-X-ENDLIST\n"),
        _ => panic!(),
    })
    .await;
    let id = Uuid::new_v4();
    s.call(start(
        id,
        format!("{}/m", o.base),
        p.join("changed.mkv"),
        vec![],
    ))
    .await
    .unwrap();
    wait(&s, id, |j| j.segments == 1).await;
    s.call(MediaRequest::Pause { id }).await.unwrap();
    stale.store(true, Ordering::SeqCst);
    hold.store(false, Ordering::SeqCst);
    s.call(MediaRequest::Resume { id }).await.unwrap();
    let j = wait(&s, id, |j| j.state == "failed").await;
    assert_eq!(j.error.as_deref(), Some("media_source_changed"));
    assert_eq!(j.bytes, 4);
    assert!(!p.join("changed.mkv").exists());
    assert_eq!(std::fs::read_dir(stage_for(p, id)).unwrap().count(), 1);
    let id = Uuid::new_v4();
    s.call(start(
        id,
        format!("{}/partial", o.base),
        p.join("partial.mkv"),
        vec![],
    ))
    .await
    .unwrap();
    let j = wait(&s, id, |j| j.state == "failed").await;
    assert_eq!(j.error.as_deref(), Some("media_invalid"));
    assert_eq!(j.bytes, 0);
    assert!(!p.join("partial.mkv").exists());
    s.shutdown().await;
}

#[tokio::test]
async fn a_future_media_profile_is_rejected_without_downgrade_or_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let e = Engine::new().unwrap();
    let s = MediaService::open_with_engine(dir.path(), &e).unwrap();
    s.shutdown().await;
    drop(s);
    let db = rusqlite::Connection::open(dir.path().join("media/media.sqlite")).unwrap();
    let version = |db: &rusqlite::Connection| {
        db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
            .unwrap()
    };
    assert_eq!(version(&db), 1);
    db.pragma_update(None, "user_version", 2).unwrap();
    assert!(
        matches!(MediaService::open_with_engine(dir.path(),&e),Err(problem) if problem.code=="media_schema_version")
    );
    assert_eq!(version(&db), 2);
}

#[tokio::test]
#[ignore = "uses real packaged ffmpeg and ffprobe"]
async fn hls_master_selected_audio_subtitle_and_encrypted_init_map() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    ff(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=48x32:rate=5",
            "-t",
            "0.4",
            "-c:v",
            "libx264",
            "-threads:v",
            "1",
            "-movflags",
            "empty_moov+frag_keyframe+default_base_moof",
            "video.mp4",
        ],
        p,
    );
    let movie = std::fs::read(p.join("video.mp4")).unwrap();
    let mut split = 0;
    while &movie[split + 4..split + 8] != b"moof" {
        split += u32::from_be_bytes(movie[split..split + 4].try_into().unwrap()) as usize;
    }
    let init = enc(&movie[..split], [9; 16], 42u128.to_be_bytes());
    let frag = enc(&movie[split..], [8; 16], 1u128.to_be_bytes());
    let audio = ts("sine=frequency=823", p);
    let o=origin(move|path,_| match path {
        "/master"=>Answer::ok("#EXTM3U\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"voices\",NAME=\"Main\",LANGUAGE=\"en\",URI=\"audio\"\n#EXT-X-MEDIA:TYPE=SUBTITLES,GROUP-ID=\"subs\",NAME=\"Captions\",LANGUAGE=\"en\",URI=\"sub\"\n#EXT-X-STREAM-INF:BANDWIDTH=300000,RESOLUTION=48x32,AUDIO=\"voices\",SUBTITLES=\"subs\"\nvideo\n"),
        "/video"=>Answer::ok("#EXTM3U\n#EXT-X-MEDIA-SEQUENCE:1\n#EXT-X-KEY:METHOD=AES-128,URI=\"keymap\",IV=0x2a\n#EXT-X-MAP:URI=\"init.mp4\"\n#EXT-X-KEY:METHOD=AES-128,URI=\"keyfrag\"\n#EXTINF:0.4,\nfragment\n#EXT-X-ENDLIST\n"),
        "/audio"=>Answer::ok("#EXTM3U\n#EXTINF:0.4,\naudio.ts\n#EXT-X-ENDLIST\n"),
        "/sub"=>Answer::ok("#EXTM3U\n#EXTINF:0.4,\nsub.vtt\n#EXT-X-ENDLIST\n"),
        "/sub.vtt"=>Answer::ok("WEBVTT\n\n00:00:00.000 --> 00:00:00.400\nLiquid sample\n"),
        "/audio.ts"=>Answer::ok(audio.clone()),
        "/init.mp4"=>Answer::ok(init.clone()),
        "/fragment"=>Answer::ok(frag.clone()),
        "/keymap"=>Answer::ok(vec![9;16]),
        "/keyfrag"=>Answer::ok(vec![8;16]),
        _=>panic!("unknown fixture path")
    }).await;
    let s = MediaService::open_with_engine(p, &Engine::new().unwrap()).unwrap();
    let url = format!("{}/master", o.base);
    let MediaReply::Manifest(m) = s
        .call(MediaRequest::Inspect {
            url: url.clone(),
            account: None,
        })
        .await
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(m.kind, "hls-master");
    assert_eq!(m.tracks.len(), 3);
    let id = Uuid::new_v4();
    s.call(start(
        id,
        url,
        p.join("film.mkv"),
        m.tracks.into_iter().map(|t| t.id).collect(),
    ))
    .await
    .unwrap();
    let j = wait(&s, id, |j| j.state == "completed").await;
    assert!(
        j.tracks
            .iter()
            .all(|t| t.duration_ms == 400 && t.state == "muxed")
    );
    assert_eq!(
        decoded(p, "film.mkv", "0:v:0"),
        decoded(p, "video.mp4", "0:v:0")
    );
    let subtitles = ff(
        &["-i", "film.mkv", "-map", "0:s:0", "-f", "webvtt", "pipe:1"],
        p,
    );
    assert!(
        String::from_utf8(subtitles)
            .unwrap()
            .contains("Liquid sample")
    );
    println!(
        "MEDIA-01 HLS master with 3 selected tracks, encrypted initialization and fragment, remuxed WebVTT verified"
    );
    s.shutdown().await;
}

#[cfg(unix)]
#[tokio::test]
#[ignore = "requires packaged ffmpeg and ffprobe at job admission"]
async fn workspace_replacement_and_foreign_files_are_preserved() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    let s = MediaService::open_with_engine(path, &Engine::new().unwrap()).unwrap();
    let foreign = path.join("mine");
    std::fs::create_dir(&foreign).unwrap();
    std::fs::write(foreign.join("mine"), b"untouched").unwrap();
    let hold = Arc::new(AtomicBool::new(true));
    let gate = hold.clone();
    let o = origin(move |uri, _| match uri {
        "/m" => Answer::ok("#EXTM3U\n#EXTINF:1,\na\n#EXTINF:1,\nb\n#EXT-X-ENDLIST\n"),
        "/b" => Answer {
            wait: Some(gate.clone()),
            ..Answer::ok("b")
        },
        _ => Answer::ok("a"),
    })
    .await;
    let r = |id| start(id, format!("{}/m", o.base), path.join("test.mkv"), vec![]);
    let id = Uuid::new_v4();
    symlink(&foreign, path.join("media").join(id.to_string())).unwrap();
    // Requests own fresh private directories. A user-chosen basename or symlink
    // matching the RPC nonce cannot prevent the first Start or redirect a write.
    let db = rusqlite::Connection::open(path.join("media/media.sqlite")).unwrap();
    db.execute_batch("CREATE TRIGGER fail_provision BEFORE INSERT ON jobs BEGIN SELECT RAISE(ABORT, 'disk simulation'); END;").unwrap();
    let before = std::fs::read_dir(path.join("media")).unwrap().count();
    assert_eq!(s.call(r(id)).await.unwrap_err().code, "media_storage");
    assert_eq!(
        std::fs::read_dir(path.join("media")).unwrap().count(),
        before
    );
    db.execute_batch("DROP TRIGGER fail_provision;").unwrap();
    drop(db);
    s.shutdown().await;
    drop(s);
    // Abrupt death before SQLite commit could leave an empty random directory.
    let orphan = path.join("media").join(Uuid::new_v4().to_string());
    std::fs::create_dir(&orphan).unwrap();
    let s = MediaService::open_with_engine(path, &Engine::new().unwrap()).unwrap();
    s.call(r(id)).await.unwrap();
    s.call(r(id)).await.unwrap();
    assert!(orphan.is_dir());
    wait(&s, id, |j| j.segments == 1).await;
    s.pause_all().await.unwrap();
    let stage = stage_for(path, id);
    let kept = path.join("temporary");
    std::fs::rename(&stage, &kept).unwrap();
    symlink(&foreign, &stage).unwrap();
    s.call(MediaRequest::Resume { id }).await.unwrap();
    assert_eq!(
        wait(&s, id, |j| j.state == "failed").await.error.as_deref(),
        Some("media_storage")
    );
    assert!(s.call(MediaRequest::Retire { id }).await.is_err());
    assert_eq!(std::fs::read_dir(&foreign).unwrap().count(), 1);
    std::fs::remove_file(&stage).unwrap();
    std::fs::rename(kept, stage).unwrap();
    s.call(MediaRequest::Retire { id }).await.unwrap();
    assert_eq!(std::fs::read(foreign.join("mine")).unwrap(), b"untouched");
    hold.store(false, Ordering::SeqCst);
    s.shutdown().await;
}

#[tokio::test]
#[ignore = "requires packaged ffmpeg and ffprobe at job admission"]
async fn dash_updated_manifest_preserves_old_segments_for_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    let s = MediaService::open_with_engine(path, &Engine::new().unwrap()).unwrap();
    let updated = Arc::new(AtomicBool::new(false));
    let flag = updated.clone();
    let hold = Arc::new(AtomicBool::new(true));
    let gate = hold.clone();
    let o=origin(move|uri,_|match uri{
        "/m"=>{let second=if flag.load(Ordering::SeqCst){"fresh"}else{"old"};Answer::ok(format!("<MPD><Period><AdaptationSet contentType=\"audio\"><Representation id=\"1\"><SegmentList duration=\"1\"><SegmentURL media=\"one\"/><SegmentURL media=\"{second}\"/></SegmentList></Representation></AdaptationSet></Period></MPD>"))},
        "/one"=>Answer::ok("original"),
        "/old"=>Answer{wait:Some(gate.clone()),..Answer::ok("second")},
        _=>panic!("updated representation must not be fetched"),
    }).await;
    let id = Uuid::new_v4();
    s.call(start(
        id,
        format!("{}/m", o.base),
        path.join("out.mkv"),
        vec![],
    ))
    .await
    .unwrap();
    wait(&s, id, |j| j.segments == 1).await;
    s.pause_all().await.unwrap();
    updated.store(true, Ordering::SeqCst);
    hold.store(false, Ordering::SeqCst);
    s.call(MediaRequest::Resume { id }).await.unwrap();
    let job = wait(&s, id, |j| j.state == "failed").await;
    assert_eq!(job.error.as_deref(), Some("media_source_changed"));
    assert_eq!(job.bytes, 8);
    assert!(!job.output.exists());
    s.shutdown().await;
}
