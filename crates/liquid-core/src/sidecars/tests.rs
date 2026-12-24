use super::*;
use std::io::Write;

static PROCESS_TEST: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[cfg(unix)]
#[tokio::test]
async fn supervised_output_is_bounded_and_cancelled_children_are_reaped() {
    let _serial = PROCESS_TEST.lock().await;
    #[cfg(target_os = "linux")]
    {
        let dir = tempfile::tempdir().unwrap();
        let args = argv(&["-c", "printf '%s' $$ > leader; exec /bin/sleep 60"]);
        let token = CancellationToken::new();
        let task = tokio::spawn({
            let path = dir.path().to_owned();
            let token = token.clone();
            async move {
                run(
                    Path::new("/bin/sh"),
                    &args,
                    &path,
                    32,
                    Duration::from_secs(5),
                    &token,
                )
                .await
            }
        });
        let pid = tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                if let Some(pid) = std::fs::read_to_string(dir.path().join("leader"))
                    .ok()
                    .and_then(|s| s.parse::<u32>().ok())
                {
                    break pid;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        let held = PROCESSES.try_acquire().unwrap();
        let busy = run(
            Path::new("/bin/true"),
            &[],
            dir.path(),
            32,
            Duration::from_secs(1),
            &token,
        )
        .await;
        assert_eq!(busy.unwrap_err().code, "media_busy");
        drop(held);
        token.cancel();
        assert_eq!(task.await.unwrap().unwrap_err().code, "media_cancelled");
        assert!(!Path::new(&format!("/proc/{pid}")).exists());
        let overflow = run(
            Path::new("/usr/bin/printf"),
            &argv(&["abcdef"]),
            dir.path(),
            3,
            Duration::from_secs(1),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(overflow.unwrap_err().code, "media_limit");
        let hung = run(
            Path::new("/bin/sleep"),
            &argv(&["20"]),
            dir.path(),
            10,
            Duration::from_millis(25),
            &CancellationToken::new(),
        )
        .await;
        assert_eq!(hung.unwrap_err().code, "media_limit");
    }
}

#[test]
fn formats_do_not_return_secrets_or_unusable_representations() {
    let bytes=br#"{"formats":[{"format_id":"a","ext":"mp4","url":"https://media.invalid/a?sig=secret","protocol":"https","vcodec":"h264","acodec":"none"},{"format_id":"b","ext":"mp4","url":"https://media.invalid/drm","has_drm":true},{"format_id":"c","ext":"mp4","url":"https://media.invalid/auth","http_headers":{"Cookie":"secret"}},{"format_id":"d","ext":"mp4","url":"file:///bad"}],"subtitles":{"es":[{"ext":"vtt","url":"https://media.invalid/s"}]}}"#;
    let formats = extractor::parse(bytes).unwrap();
    assert_eq!(formats.len(), 2);
    assert_eq!(formats[0].0.kind, "video");
    assert!(
        !serde_json::to_string(&formats[0].0)
            .unwrap()
            .contains("secret")
    );
    assert_eq!(formats[1].0.id, "sub:es:vtt:0");
}

#[test]
fn stale_and_oversized_inputs_do_not_touch_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    std::fs::write(&source, b"abcdef").unwrap();
    let copied = dir.path().join("input");
    assert_eq!(
        mux::snapshot(&source, &copied, 2, &CancellationToken::new())
            .unwrap_err()
            .code,
        "media_limit"
    );
    assert!(!copied.exists());
    assert_eq!(std::fs::read(&source).unwrap(), b"abcdef");
}

fn wave(samples: u32) -> Vec<u8> {
    let mut wave = Vec::new();
    wave.write_all(b"RIFF").unwrap();
    wave.extend_from_slice(&(36 + samples * 2).to_le_bytes());
    wave.extend_from_slice(b"WAVEfmt ");
    wave.extend_from_slice(&16u32.to_le_bytes());
    wave.extend_from_slice(&1u16.to_le_bytes());
    wave.extend_from_slice(&1u16.to_le_bytes());
    wave.extend_from_slice(&8000u32.to_le_bytes());
    wave.extend_from_slice(&16000u32.to_le_bytes());
    wave.extend_from_slice(&2u16.to_le_bytes());
    wave.extend_from_slice(&16u16.to_le_bytes());
    wave.extend_from_slice(b"data");
    wave.extend_from_slice(&(samples * 2).to_le_bytes());
    for sample in 0..samples {
        wave.extend_from_slice(&(sample as i16).to_le_bytes());
    }
    wave
}

/// Run explicitly against the installed system build, including its demuxers/muxers.
#[tokio::test]
#[ignore = "requires distribution-managed FFmpeg and ffprobe"]
async fn installed_ffmpeg_remuxes_two_audio_tracks_and_preserves_collisions() {
    let _serial = PROCESS_TEST.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("fuente.wav");
    std::fs::write(&wav, wave(32000)).unwrap();
    let token = CancellationToken::new();
    let hash = sha_file(&wav, MAX_TRACK_BYTES, &token).unwrap().0;
    let dest = dir.path().join("salida.mkv");
    let inputs = || {
        [1, 2]
            .into_iter()
            .map(|_| RemuxInput {
                path: wav.clone(),
                sha256: hash.clone(),
                kind: "audio".into(),
            })
            .collect()
    };
    let result = remux(inputs(), dest.clone(), token.clone()).await.unwrap();
    assert_eq!(result.tracks.len(), 2);
    assert!(
        result
            .tracks
            .iter()
            .all(|s| s.codec == "pcm_s16le" && s.kind == "audio")
    );
    assert_eq!(
        sha_file(&dest, MAX_TRACK_BYTES, &token).unwrap(),
        (result.sha256.clone(), result.bytes)
    );
    assert_eq!(
        remux(inputs(), dest.clone(), token.clone()).await.unwrap(),
        result
    );
    std::fs::remove_file(&dest).unwrap();
    assert_eq!(
        remux(inputs(), dest.clone(), token.clone()).await.unwrap(),
        result
    );
    let independent = dir.path().join("repeat.mkv");
    let second = remux(inputs(), independent.clone(), token.clone())
        .await
        .unwrap();
    println!(
        "two independent remuxes: {} bytes, SHA-256 {}",
        result.bytes, result.sha256
    );
    assert_eq!(second, result);
    assert_eq!(
        std::fs::read(&independent).unwrap(),
        std::fs::read(&dest).unwrap()
    );
    ack_remux(&inputs(), &independent).await.unwrap();
    std::fs::remove_file(independent).unwrap();
    let unrelated = dir.path().join("identical");
    std::fs::copy(&dest, &unrelated).unwrap();
    std::fs::rename(&unrelated, &dest).unwrap();
    assert_eq!(
        remux(inputs(), dest.clone(), token.clone())
            .await
            .unwrap_err()
            .code,
        "destination_exists"
    );
    std::fs::remove_file(&dest).unwrap();
    assert_eq!(
        remux(inputs(), dest.clone(), token.clone()).await.unwrap(),
        result
    );
    assert_eq!(
        ack_remux_in(dir.path(), &dest, &"0".repeat(64))
            .await
            .unwrap_err()
            .code,
        "media_publication_changed"
    );
    ack_remux_in(dir.path(), &dest, &result.sha256)
        .await
        .unwrap();
    ack_remux(&inputs(), &dest).await.unwrap();
    assert_eq!(
        sha_file(&dest, MAX_TRACK_BYTES, &token).unwrap().0,
        result.sha256
    );
    assert_eq!(sha_file(&wav, MAX_TRACK_BYTES, &token).unwrap().0, hash);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[tokio::test]
#[ignore = "requires distribution-managed yt-dlp with --no-plugin-dirs"]
async fn installed_extractor_resolves_an_anonymous_loopback_resource() {
    let _serial = PROCESS_TEST.lock().await;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/fixture.wav", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        while let Ok((mut conn, _)) = listener.accept().await {
            let mut buf = [0; 2048];
            let n = conn.read(&mut buf).await.unwrap_or(0);
            let head = buf[..n].starts_with(b"HEAD ");
            let body = wave(8000);
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: audio/wav\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = conn.write_all(header.as_bytes()).await;
            if !head {
                let _ = conn.write_all(&body).await;
            }
        }
    });
    let cancel = CancellationToken::new();
    let choices = formats(&url, cancel.clone()).await.unwrap();
    let selected = resolve_format(&url, &choices[0].id, cancel).await.unwrap();
    assert_eq!(selected.url, url);
    server.abort();
}

#[test]
fn interrupted_work_reuses_its_directory_and_preserves_unrecognized_files() {
    let job = tempfile::tempdir().unwrap();
    let input = RemuxInput {
        path: job.path().join("track-0.input"),
        kind: "all".into(),
        sha256: "a".repeat(64),
    };
    let dest = job.path().join("result.mkv");
    let plan = receipt::Publication::new(std::slice::from_ref(&input), &dest).unwrap();
    let (id, work) = plan.start_work().unwrap();
    std::fs::write(work.join("source-0"), b"incomplete").unwrap();
    std::fs::write(work.join("result.mkv"), b"incomplete").unwrap();
    let recovered = receipt::Publication::new(&[input], &dest).unwrap();
    assert_eq!(recovered.start_work().unwrap(), (id, work.clone()));
    assert_eq!(std::fs::read_dir(&work).unwrap().count(), 0);
    std::fs::write(work.join("user-file"), b"keep").unwrap();
    assert_eq!(
        recovered.start_work().unwrap_err().code,
        "media_publication_changed"
    );
    assert_eq!(std::fs::read(work.join("user-file")).unwrap(), b"keep");
}
#[test]
fn failures_use_public_cause_codes_without_stderr() {
    for (message, code) in [
        ("DRM protected", "media_drm"),
        ("Sign in", "media_authentication_required"),
        ("HTTP Error 429", "media_rate_limited"),
        ("JavaScript runtime", "media_js_required"),
        ("Unsupported URL", "media_extractor_unsupported"),
        ("invalid data", "media_unsupported"),
    ] {
        let e = classify(format!("{message}: https://example.test/?token=private").as_bytes());
        assert_eq!(e.code, code);
        assert!(!serde_json::to_string(&e).unwrap().contains("private"));
    }
}
