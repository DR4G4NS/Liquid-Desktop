//! Media subprocesses have a separate, fail-fast process budget. Extraction
//! yields a representation URL; the daemon remains responsible for its payload.
use liquid_protocol::{
    Problem,
    sidecars::{ComponentStatus, FormatChoice, RemuxResult, TrackInfo},
};
use sha2::{Digest, Sha256};
#[cfg(not(windows))]
use std::process::Stdio;
use std::{
    ffi::OsString,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::sync::Semaphore;
#[cfg(not(windows))]
use tokio::{io::AsyncReadExt, process::Command};
use tokio_util::sync::CancellationToken;

mod extractor;
mod mux;
mod receipt;
#[cfg(windows)]
pub(crate) mod windows;
pub use extractor::{ResolvedFormat, formats, resolve_format};
pub use mux::{RemuxInput, inspect, remux};
pub use receipt::{ack_remux, ack_remux_in};

static PREPARATIONS: Semaphore = Semaphore::const_new(2);
static PROCESSES: Semaphore = Semaphore::const_new(2);
const MAX_TRACK_BYTES: u64 = 512 * 1024 * 1024;
fn problem(code: &str, message: &str) -> Problem {
    Problem::new(
        code,
        message,
        "Consulta los componentes y la selección multimedia, después reintenta",
    )
}
fn cancelled() -> Problem {
    problem("media_cancelled", "Operación multimedia cancelada")
}
fn missing() -> Problem {
    #[cfg(windows)]
    return problem(
        "media_component_missing",
        "Revisa el ejecutable y la ruta de auxiliares en LIQUID_WINDOWS_SIDECAR_DIR",
    );
    #[cfg(not(windows))]
    problem(
        "media_component_missing",
        "Instala el componente de la distribución en una ruta de sistema admitida",
    )
}
fn invalid() -> Problem {
    problem(
        "media_unsupported",
        "El componente no pudo procesar esta representación",
    )
}
fn limit() -> Problem {
    problem(
        "media_limit",
        "La operación supera el límite de tiempo, espacio o salida permitido",
    )
}
fn io_error() -> Problem {
    problem(
        "media_io",
        "Comprueba el espacio y los permisos del directorio de trabajo",
    )
}
fn check(cancel: &CancellationToken) -> Result<(), Problem> {
    if cancel.is_cancelled() {
        Err(cancelled())
    } else {
        Ok(())
    }
}
#[derive(Clone, Copy)]
enum Tool {
    Ffmpeg,
    Ffprobe,
    Ytdlp,
}
impl Tool {
    fn id(self) -> &'static str {
        match self {
            Self::Ffmpeg => "ffmpeg",
            Self::Ffprobe => "ffprobe",
            Self::Ytdlp => "yt-dlp",
        }
    }
    #[cfg(unix)]
    fn locate(self) -> Result<PathBuf, Problem> {
        use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};
        for base in ["/usr/bin", "/usr/local/bin", "/opt/local/bin"] {
            let candidate = Path::new(base).join(self.id());
            let Ok(binary) = candidate.canonicalize() else {
                continue;
            };
            let Ok(path) = std::ffi::CString::new(binary.as_os_str().as_bytes()) else {
                continue;
            };
            // SAFETY: path is NUL-terminated and valid for the duration of access.
            if binary.is_file()
                && unsafe { libc::access(path.as_ptr(), libc::X_OK) } == 0
                && candidate.ancestors().chain(binary.ancestors()).all(|p| {
                    p.metadata()
                        .is_ok_and(|m| m.uid() == 0 && m.mode() & 0o022 == 0)
                })
            {
                return Ok(binary);
            }
        }
        Err(missing())
    }
    #[cfg(windows)]
    fn locate(self) -> Result<PathBuf, Problem> {
        windows::locate(self)
    }
    #[cfg(not(any(unix, windows)))]
    fn locate(self) -> Result<PathBuf, Problem> {
        Err(problem(
            "media_platform_unavailable",
            "Esta plataforma requiere un adaptador de supervisión de procesos",
        ))
    }
}

/// Admission preflight. Recheck the selected executables again at point of use.
pub fn require_remux_components() -> Result<(), Problem> {
    Tool::Ffmpeg.locate()?;
    Tool::Ffprobe.locate()?;
    Ok(())
}

// A private installation may point to this exact upstream Unix zipapp. It is
// copied and verified inside the operation directory before Python can open it.
#[cfg(unix)]
const ZIPAPP_SHA: &str = "72dc239eb5d7706361f166198753981d5353ef2d44672d0a5034a57ce595b26d";
async fn executable(
    tool: Tool,
    dir: &Path,
    cancel: &CancellationToken,
) -> Result<(PathBuf, String), Problem> {
    #[cfg(not(unix))]
    let _ = (dir, cancel);
    #[cfg(unix)]
    if matches!(tool, Tool::Ytdlp)
        && let Some(source) = std::env::var_os("LIQUID_YTDLP_ZIPAPP")
    {
        use std::os::unix::fs::PermissionsExt;
        let source = PathBuf::from(source);
        if !source.is_absolute() {
            return Err(missing());
        }
        let path = dir.join("yt-dlp");
        let copy = path.clone();
        let token = cancel.clone();
        tokio::task::spawn_blocking(move || {
            let (hash, _) = mux::snapshot(&source, &copy, 16 * 1024 * 1024, &token)?;
            if hash != ZIPAPP_SHA {
                return Err(problem(
                    "media_component_hash",
                    "El SHA-256 del extractor difiere del paquete fijado",
                ));
            }
            std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o500))
                .map_err(|_| io_error())
        })
        .await
        .map_err(|_| io_error())??;
        return Ok((path, "yt-dlp/yt-dlp 2026.12.06 Unix zipimport".into()));
    }
    let binary = tool.locate()?;
    let origin = binary.display().to_string();
    Ok((binary, origin))
}

#[cfg(not(windows))]
struct Process {
    child: tokio::process::Child,
}
#[cfg(not(windows))]
impl Process {
    fn stop(&mut self) {
        if let Some(_id) = self.child.id() {
            #[cfg(unix)]
            // SAFETY: process_group(0) made our unreaped child the process
            // group leader, so the negative PID refers to that group.
            unsafe {
                libc::kill(-(_id as i32), libc::SIGKILL);
            }
            let _ = self.child.start_kill();
        }
    }
}
#[cfg(not(windows))]
impl Drop for Process {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(windows)]
use windows::run;

#[cfg(not(windows))]
async fn run(
    binary: &Path,
    args: &[OsString],
    dir: &Path,
    bound: u64,
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<Vec<u8>, Problem> {
    check(cancel)?;
    let _slot = PROCESSES
        .try_acquire()
        .map_err(|_| problem("media_busy", "Los dos procesos multimedia están ocupados"))?;
    let mut cmd = Command::new(binary);
    cmd.env_clear()
        .env("LC_ALL", "C")
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", dir)
        .env("XDG_CONFIG_HOME", dir)
        .env("XDG_CACHE_HOME", dir)
        .env("PYTHONNOUSERSITE", "1")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("OPENBLAS_NUM_THREADS", "1")
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    {
        cmd.process_group(0);
        // SAFETY: only async-signal-safe resource and permission calls run
        // between fork and exec. Preserve any stricter limit of the parent.
        #[cfg(target_os = "linux")]
        let parent = std::process::id() as libc::pid_t;
        unsafe {
            cmd.pre_exec(move || {
                #[cfg(target_os = "linux")]
                {
                    if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    if libc::getppid() != parent {
                        return Err(std::io::ErrorKind::Interrupted.into());
                    }
                }
                macro_rules! cap {
                    ($resource:expr, $max:expr) => {{
                        let mut old = libc::rlimit {
                            rlim_cur: 0,
                            rlim_max: 0,
                        };
                        if libc::getrlimit($resource, &mut old) != 0 {
                            return Err(std::io::Error::last_os_error());
                        }
                        let new = libc::rlimit {
                            rlim_cur: old.rlim_cur.min($max),
                            rlim_max: old.rlim_max.min($max),
                        };
                        if libc::setrlimit($resource, &new) != 0 {
                            return Err(std::io::Error::last_os_error());
                        }
                    }};
                }
                cap!(libc::RLIMIT_FSIZE, MAX_TRACK_BYTES as _);
                cap!(libc::RLIMIT_CPU, 90);
                cap!(libc::RLIMIT_NOFILE, 128);
                #[cfg(target_os = "linux")]
                cap!(libc::RLIMIT_AS, 1024 * 1024 * 1024);
                libc::umask(0o077);
                Ok(())
            });
        }
    }
    let mut process = Process {
        child: cmd.spawn().map_err(|_| missing())?,
    };
    let stdout = process.child.stdout.take().ok_or_else(invalid)?;
    let stderr = process.child.stderr.take().ok_or_else(invalid)?;
    async fn bounded(
        pipe: impl tokio::io::AsyncRead + Unpin,
        max: u64,
    ) -> Result<Vec<u8>, Problem> {
        let mut data = Vec::new();
        pipe.take(max + 1)
            .read_to_end(&mut data)
            .await
            .map_err(|_| invalid())?;
        if data.len() as u64 > max {
            Err(limit())
        } else {
            Ok(data)
        }
    }
    let work = async {
        let (bytes, errors) = tokio::try_join!(bounded(stdout, bound), bounded(stderr, 32768))?;
        let status = process.child.wait().await.map_err(|_| invalid())?;
        if status.success() {
            Ok(bytes)
        } else {
            Err(classify(&errors))
        }
    };
    let result = tokio::select! {
        result=work=>result,
        _=cancel.cancelled()=>Err(cancelled()),
        _=tokio::time::sleep(timeout)=>Err(limit()),
    };
    if result.is_err() {
        process.stop();
        let _ = process.child.wait().await;
    }
    result
}

fn classify(stderr: &[u8]) -> Problem {
    // Recognize only public causes. Raw helper output may contain signed
    // URLs, user paths or headers and must never enter replies or logs.
    let text = String::from_utf8_lossy(stderr).to_ascii_lowercase();
    if text.contains("drm protected") || text.contains("drm-protected") {
        return problem("media_drm", "El recurso declara protección DRM");
    }
    if text.contains("sign in")
        || text.contains("login required")
        || text.contains("http error 401")
    {
        return problem(
            "media_authentication_required",
            "El extractor requiere acceso autorizado para este recurso",
        );
    }
    if text.contains("http error 429") {
        return problem(
            "media_rate_limited",
            "El origen ha limitado las consultas. Espera antes de reintentar",
        );
    }
    if text.contains("javascript runtime") || text.contains("js challenge") {
        return problem(
            "media_js_required",
            "El extractor requiere un runtime de JavaScript no habilitado para este recurso",
        );
    }
    if text.contains("no such option") && text.contains("--no-plugin-dirs") {
        return problem(
            "media_extractor_version",
            "Esta versión requiere una actualización para aislar los plugins",
        );
    }
    if text.contains("unsupported url") {
        return problem(
            "media_extractor_unsupported",
            "El extractor instalado no admite este tipo de enlace",
        );
    }
    invalid()
}
fn prepare_slot() -> Result<tokio::sync::SemaphorePermit<'static>, Problem> {
    PREPARATIONS.try_acquire().map_err(|_| {
        problem(
            "media_busy",
            "Las consultas de componentes multimedia están ocupadas",
        )
    })
}
fn argv(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}
fn hex_digest(digest: Sha256) -> String {
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn sha_file(path: &Path, cap: u64, cancel: &CancellationToken) -> Result<(String, u64), Problem> {
    let mut src = File::open(path).map_err(|_| io_error())?;
    sha_reader(&mut src, cap, cancel)
}
fn sha_reader(
    src: &mut File,
    cap: u64,
    cancel: &CancellationToken,
) -> Result<(String, u64), Problem> {
    let mut sum = Sha256::new();
    let mut bytes = 0;
    let mut block = [0u8; 65536];
    loop {
        check(cancel)?;
        let n = src.read(&mut block).map_err(|_| io_error())?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        if bytes > cap {
            return Err(limit());
        }
        sum.update(&block[..n]);
    }
    Ok((hex_digest(sum), bytes))
}

async fn identify(tool: Tool, cancel: &CancellationToken) -> Result<ComponentStatus, Problem> {
    let _slot = prepare_slot()?;
    let tmp = tempfile::tempdir().map_err(|_| io_error())?;
    let (binary, origin) = executable(tool, tmp.path(), cancel).await?;
    #[cfg(windows)]
    let binary = windows::verify(&binary, cancel).await?;
    let ytdlp = matches!(tool, Tool::Ytdlp);
    let args = if ytdlp {
        argv(&["--ignore-config", "--no-plugin-dirs", "--version"])
    } else {
        argv(&["-version"])
    };
    let bytes = run(
        &binary,
        &args,
        tmp.path(),
        32768,
        Duration::from_secs(5),
        cancel,
    )
    .await?;
    let text = std::str::from_utf8(&bytes).map_err(|_| invalid())?;
    let version = if ytdlp {
        text.split_whitespace().next()
    } else {
        text.split_whitespace().nth(2)
    }
    .ok_or_else(invalid)?;
    if version.len() > 96
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-~_:".contains(&b))
    {
        return Err(invalid());
    }
    let license = if ytdlp && origin.starts_with("yt-dlp/yt-dlp ") {
        Some("Unlicense; ISC (meriyah); MIT (astring)".into())
    } else if ytdlp && cfg!(windows) {
        Some("GPL-3.0-or-later (yt-dlp 2026.12.06 Windows x64 PyInstaller)".into())
    } else if ytdlp {
        // The installed distribution's copyright notice includes licensing
        // exceptions for the packaged binary and its bundled dependencies.
        Path::new("/usr/share/doc/yt-dlp/copyright")
            .is_file()
            .then(|| "/usr/share/doc/yt-dlp/copyright".into())
    } else {
        let license = run(
            &binary,
            &argv(&["-hide_banner", "-L"]),
            tmp.path(),
            32768,
            Duration::from_secs(5),
            cancel,
        )
        .await?;
        let declaration = String::from_utf8_lossy(&license);
        declaration
            .split("\n\n")
            .map(|paragraph| paragraph.split_whitespace().collect::<Vec<_>>().join(" "))
            .find(|s| s.contains("General Public License") || s.contains("unredistributable"))
            .filter(|s| s.len() <= 1024)
    };
    let (args, expected, operation) = match tool {
        Tool::Ytdlp => (
            argv(&["--ignore-config", "--no-plugin-dirs", "--help"]),
            "--no-plugin-dirs",
            "extract_formats",
        ),
        Tool::Ffmpeg => (
            argv(&["-hide_banner", "-h", "muxer=matroska"]),
            "Muxer matroska",
            "remux_matroska",
        ),
        Tool::Ffprobe => (
            argv(&["-hide_banner", "-h", "demuxer=matroska"]),
            "Demuxer matroska",
            "inspect_tracks",
        ),
    };
    let capability = run(
        &binary,
        &args,
        tmp.path(),
        180 * 1024,
        Duration::from_secs(10),
        cancel,
    )
    .await?;
    let supported = String::from_utf8_lossy(&capability).contains(expected);
    #[cfg(windows)]
    let hash = binary.sha256;
    #[cfg(not(windows))]
    let (hash, _) = {
        let token = cancel.clone();
        tokio::task::spawn_blocking(move || sha_file(&binary, 256 * 1024 * 1024, &token))
            .await
            .map_err(|_| io_error())??
    };
    Ok(ComponentStatus {
        id: tool.id().into(),
        origin: Some(origin),
        version: Some(version.into()),
        sha256: Some(hash),
        license,
        error: (!supported).then(|| "media_component_capability".to_owned()),
        operations: supported
            .then(|| operation.to_owned())
            .into_iter()
            .collect(),
    })
}
pub async fn inventory(cancel: CancellationToken) -> Vec<ComponentStatus> {
    let mut out = Vec::new();
    for tool in [Tool::Ytdlp, Tool::Ffmpeg, Tool::Ffprobe] {
        out.push(
            identify(tool, &cancel)
                .await
                .unwrap_or_else(|e| ComponentStatus {
                    id: tool.id().into(),
                    origin: None,
                    version: None,
                    sha256: None,
                    license: None,
                    error: Some(e.code),
                    operations: vec![],
                }),
        );
    }
    out
}

#[cfg(test)]
mod tests;
