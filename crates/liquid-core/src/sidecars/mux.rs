use super::*;
use serde::Deserialize;
use std::{fs::OpenOptions, io::Write};

#[derive(Clone)]
pub struct RemuxInput {
    pub path: PathBuf,
    pub sha256: String,
    pub kind: String,
}
const DEMUXERS: &str =
    "matroska,webm,mov,mp4,m4a,3gp,3g2,mj2,ogg,flac,wav,mp3,mpegts,aac,ac3,webvtt,srt,ass";
const MAX_STREAMS: usize = 16;
static JOBS: Semaphore = Semaphore::const_new(1);

#[derive(Deserialize)]
struct Probe {
    streams: Vec<ProbeStream>,
}
#[derive(Deserialize, Clone)]
struct ProbeStream {
    index: u32,
    codec_type: String,
    codec_name: String,
    nb_read_packets: String,
}
impl ProbeStream {
    fn info(&self) -> TrackInfo {
        TrackInfo {
            index: self.index,
            kind: self.codec_type.clone(),
            codec: self.codec_name.clone(),
        }
    }
}
fn input_args() -> Vec<OsString> {
    argv(&[
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        DEMUXERS,
        "-max_alloc",
        "33554432",
        "-max_streams",
        "16",
        "-probesize",
        "8388608",
        "-analyzeduration",
        "8000000",
        "-threads",
        "1",
        "-i",
    ])
}
#[cfg(windows)]
type ProbeImage = windows::VerifiedImage;
#[cfg(not(windows))]
type ProbeImage = PathBuf;

async fn open_probe(cancel: &CancellationToken) -> Result<ProbeImage, Problem> {
    check(cancel)?;
    let binary = Tool::Ffprobe.locate()?;
    #[cfg(windows)]
    let binary = windows::verify(&binary, cancel).await?;
    Ok(binary)
}

async fn probe(
    binary: &mut ProbeImage,
    path: &Path,
    cwd: &Path,
    cancel: &CancellationToken,
) -> Result<Vec<ProbeStream>, Problem> {
    let mut args = argv(&[
        "-v",
        "error",
        "-hide_banner",
        "-count_packets",
        "-show_entries",
        "stream=index,codec_type,codec_name,nb_read_packets",
        "-of",
        "json",
    ]);
    args.extend(input_args());
    args.push(path.as_os_str().to_owned());
    let bytes = run(binary, &args, cwd, 32768, Duration::from_secs(60), cancel).await?;
    let result: Probe = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    if result.streams.is_empty()
        || result.streams.len() > MAX_STREAMS
        || result.streams.iter().enumerate().any(|(i, s)| {
            s.index as usize != i
                || !matches!(s.codec_type.as_str(), "audio" | "video" | "subtitle")
                || s.codec_name.len() > 64
                || !s
                    .codec_name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                || s.nb_read_packets.parse::<u64>().unwrap_or_default() == 0
        })
    {
        return Err(invalid());
    }
    Ok(result.streams)
}
pub(super) fn snapshot(
    input: &Path,
    dest: &Path,
    remaining: u64,
    cancel: &CancellationToken,
) -> Result<(String, u64), Problem> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let mut src = options.open(input).map_err(|_| io_error())?;
    #[cfg(windows)]
    crate::publication_windows::regular(&src).map_err(|_| io_error())?;
    let meta = src.metadata().map_err(|_| io_error())?;
    if !meta.is_file() || meta.len() > remaining {
        return Err(limit());
    }
    let mut dst = File::create_new(dest).map_err(|_| io_error())?;
    let mut digest = Sha256::new();
    let mut copied = 0;
    let mut buf = [0u8; 65536];
    loop {
        check(cancel)?;
        let n = src.read(&mut buf).map_err(|_| io_error())?;
        if n == 0 {
            break;
        }
        copied += n as u64;
        if copied > remaining {
            return Err(limit());
        }
        digest.update(&buf[..n]);
        dst.write_all(&buf[..n]).map_err(|_| io_error())?;
    }
    if copied != meta.len() {
        return Err(problem(
            "artifact_changed",
            "El tamaño de la pista cambió durante la lectura",
        ));
    }
    Ok((hex_digest(digest), copied))
}

pub async fn inspect(path: &Path, cancel: CancellationToken) -> Result<Vec<TrackInfo>, Problem> {
    let _slot = JOBS
        .try_acquire()
        .map_err(|_| problem("media_busy", "Hay otra operación de medios en curso"))?;
    let dir = tempfile::tempdir().map_err(|_| io_error())?;
    let file = dir.path().join("source");
    let input = path.to_owned();
    let copy = file.clone();
    let token = cancel.clone();
    tokio::task::spawn_blocking(move || snapshot(&input, &copy, MAX_TRACK_BYTES, &token))
        .await
        .map_err(|_| io_error())??;
    let mut reader = open_probe(&cancel).await?;
    Ok(probe(&mut reader, &file, dir.path(), &cancel)
        .await?
        .iter()
        .map(ProbeStream::info)
        .collect())
}

pub async fn remux(
    tracks: Vec<RemuxInput>,
    destination: PathBuf,
    cancel: CancellationToken,
) -> Result<RemuxResult, Problem> {
    let _slot = JOBS
        .try_acquire()
        .map_err(|_| problem("media_busy", "Hay otra operación de medios en curso"))?;
    check(&cancel)?;
    if tracks.is_empty()
        || tracks.len() > MAX_STREAMS
        || !destination.is_absolute()
        || destination.extension().and_then(|s| s.to_str()) != Some("mkv")
    {
        return Err(problem(
            "media_destination",
            "Elige una ruta absoluta .mkv y de una a dieciséis pistas",
        ));
    }
    #[cfg(windows)]
    require_remux_components()?;
    let publication = receipt::Publication::new(&tracks, &destination)?;
    let replay = publication.clone();
    let token = cancel.clone();
    if let Some(verified) = tokio::task::spawn_blocking(move || replay.recover(&token))
        .await
        .map_err(|_| io_error())??
    {
        return Ok(verified);
    }
    let prepare = publication.clone();
    let (work_id, dir) = tokio::task::spawn_blocking(move || prepare.start_work())
        .await
        .map_err(|_| io_error())??;
    #[cfg(not(windows))]
    let binary = Tool::Ffmpeg.locate()?;
    let mut reader = open_probe(&cancel).await?;
    let mut remaining = MAX_TRACK_BYTES;
    let mut args = argv(&["-v", "error", "-hide_banner", "-nostdin", "-n", "-xerror"]);
    let mut maps = Vec::new();
    let mut expected = Vec::new();
    for (i, input) in tracks.into_iter().enumerate() {
        if input.sha256.len() != 64
            || !input.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            || !matches!(input.kind.as_str(), "all" | "audio" | "video" | "subtitle")
        {
            return Err(invalid());
        }
        let path = dir.join(format!("source-{i}"));
        let copy = path.clone();
        let token = cancel.clone();
        let (hash, used) =
            tokio::task::spawn_blocking(move || snapshot(&input.path, &copy, remaining, &token))
                .await
                .map_err(|_| io_error())??;
        if !input.sha256.eq_ignore_ascii_case(&hash) {
            return Err(problem(
                "artifact_changed",
                "El SHA-256 de la pista difiere del registrado",
            ));
        }
        remaining -= used;
        let streams = probe(&mut reader, &path, &dir, &cancel).await?;
        let selected: Vec<_> = streams
            .into_iter()
            .filter(|s| input.kind == "all" || input.kind == s.codec_type)
            .collect();
        if selected.is_empty()
            || (input.kind != "all" && selected.len() != 1)
            || expected.len() + selected.len() > MAX_STREAMS
        {
            return Err(invalid());
        }
        args.extend(input_args());
        args.push(path.into_os_string());
        for stream in selected {
            maps.push(OsString::from("-map"));
            maps.push(format!("{i}:{}", stream.index).into());
            expected.push(stream);
        }
    }
    args.extend(maps);
    args.extend(argv(&[
        "-map_metadata",
        "-1",
        "-map_chapters",
        "-1",
        "-c",
        "copy",
        "-fflags",
        "+bitexact",
        "-f",
        "matroska",
    ]));
    let output = dir.join("result.mkv");
    #[cfg(windows)]
    {
        // The daemon owns creation, byte accounting and flush. Windows Job
        // Objects have no equivalent to a per-file RLIMIT_FSIZE.
        args.push("pipe:1".into());
        windows::run_mux(&mut reader, &args, &dir, &output, &cancel).await?;
    }
    #[cfg(not(windows))]
    {
        args.push(output.as_os_str().to_owned());
        run(&binary, &args, &dir, 1024, Duration::from_secs(90), &cancel).await?;
    }
    let actual = probe(&mut reader, &output, &dir, &cancel).await?;
    if expected.len() != actual.len()
        || expected.iter().zip(&actual).any(|(a, b)| {
            a.codec_type != b.codec_type
                || a.codec_name != b.codec_name
                || a.nb_read_packets != b.nb_read_packets
        })
    {
        return Err(problem(
            "media_remux_mismatch",
            "La inspección final encontró diferencias entre las pistas o sus paquetes",
        ));
    }
    let token = cancel.clone();
    tokio::task::spawn_blocking(move || {
        let (sha256, bytes) = sha_file(&output, MAX_TRACK_BYTES, &token)?;
        let verified = RemuxResult {
            bytes,
            sha256,
            tracks: actual.iter().map(ProbeStream::info).collect(),
        };
        publication.prepare(work_id, verified, &token)
    })
    .await
    .map_err(|_| io_error())?
}
