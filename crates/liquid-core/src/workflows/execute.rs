//! Trusted user commands run in their own process group. External parsers receive
//! a private snapshot and never choose the destination of a published artifact.
use super::*;
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
#[cfg(target_os = "linux")]
use std::process::Stdio;
use std::{
    ffi::OsString,
    fs::{File, OpenOptions},
    io::{Read, Write},
};
use tempfile::TempDir;

const MAX_INPUT: u64 = 512 << 20;
pub(super) fn safe_absolute(p: &Path) -> bool {
    #[cfg(windows)]
    if !crate::publication_windows::valid_path(p) {
        return false;
    }
    p.is_absolute()
        && p.to_str()
            .is_some_and(|s| s.len() <= 1536 && !s.chars().any(char::is_control))
        && !p.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::CurDir
            )
        })
}
pub(super) fn file(p: &Path) -> Result<File, Problem> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    #[cfg(windows)]
    let _pins = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
        };
        if !crate::publication_windows::valid_path(p) {
            return Err(changed());
        }
        options
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
        crate::publication_windows::pin_directory(p.parent().ok_or_else(changed)?)
            .map_err(|_| changed())?
    };
    let f = options.open(p).map_err(|_| changed())?;
    #[cfg(windows)]
    crate::publication_windows::regular(&f).map_err(|_| changed())?;
    if !f.metadata().map_err(|_| changed())?.is_file() {
        return Err(changed());
    }
    Ok(f)
}
fn copy_hash(
    f: &mut File,
    mut out: impl Write,
    max: u64,
    cancel: &CancellationToken,
) -> Result<(String, u64), Problem> {
    let mut buf = [0; 65536];
    let mut sha = Sha256::new();
    let mut count = 0;
    loop {
        if cancel.is_cancelled() {
            return Err(stopped());
        }
        let n = f.read(&mut buf).map_err(|_| changed())?;
        if n == 0 {
            break;
        }
        count += n as u64;
        if count > max {
            return Err(limit());
        }
        sha.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|_| disk())?;
    }
    Ok((hex(&sha.finalize()), count))
}
pub(super) fn pin(p: &Path) -> Result<String, Problem> {
    if !safe_absolute(p) {
        return Err(bad());
    }
    #[cfg(windows)]
    if !p.extension().is_some_and(|s| s.eq_ignore_ascii_case("exe")) {
        return Err(bad());
    }
    let mut f = file(p)?;
    let (hash, _) = copy_hash(&mut f, std::io::sink(), 64 << 20, &CancellationToken::new())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if f.metadata().map_err(|_| bad())?.permissions().mode() & 0o111 == 0 {
            return Err(bad());
        }
    }
    Ok(hash)
}
pub(super) struct Snapshot {
    pub dir: TempDir,
    pub input: PathBuf,
}
pub(super) fn snapshot(
    db: &store::Db,
    private: &Path,
    parts: &[PublishedArtifact],
    stop: &CancellationToken,
) -> Result<Snapshot, Problem> {
    let dir = db.scratch(private)?;
    let input = dir.path().join("artifact");
    let mut out = File::create_new(&input).map_err(|_| disk())?;
    let mut used = 0;
    for part in parts {
        let mut f = file(&part.path)?;
        let size = f.metadata().map_err(|_| changed())?.len();
        if size > MAX_INPUT - used
            || fs2::available_space(dir.path()).map_err(|_| disk())? < size.saturating_add(1 << 20)
        {
            return Err(limit());
        }
        let (sha, n) = copy_hash(&mut f, &mut out, MAX_INPUT - used, stop)?;
        if sha != part.sha256 || size != n {
            return Err(changed());
        }
        used += n;
    }
    out.sync_all().map_err(|_| disk())?;
    drop(out);
    Ok(Snapshot { dir, input })
}

#[cfg(target_os = "linux")]
struct Child(tokio::process::Child, libc::pid_t);
#[cfg(target_os = "linux")]
impl Drop for Child {
    fn drop(&mut self) {
        // The child is started as leader of its own process group. Kill members
        // left behind by a command even when its leading process already exited.
        unsafe {
            libc::kill(-self.1, libc::SIGKILL);
        }
        let _ = self.0.start_kill();
    }
}
#[cfg(not(windows))]
type ReviewedHandles = (File, Option<publish::Area>);
#[cfg(windows)]
type ReviewedHandles = (String, Option<publish::Area>);
#[cfg(target_os = "linux")]
async fn process(
    binary: &Path,
    args: Vec<OsString>,
    cwd: &Path,
    stdin: Option<SecretToken>,
    timeout: u16,
    stop: &CancellationToken,
    pin: Option<ReviewedHandles>,
) -> Result<Option<i32>, Problem> {
    use std::os::fd::AsRawFd;
    use tokio::io::AsyncWriteExt;
    let fd = pin.as_ref().map(|(program, _)| program.as_raw_fd());
    let output_fd = pin
        .as_ref()
        .and_then(|(_, area)| area.as_ref())
        .map(|a| a.dir.as_raw_fd());
    let mut c = tokio::process::Command::new(if let Some(n) = fd {
        PathBuf::from(format!("/proc/self/fd/{n}"))
    } else {
        binary.into()
    });
    c.current_dir(cwd)
        .args(args)
        .env_clear()
        .env("HOME", cwd)
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C.UTF-8")
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);
    let parent = std::process::id() as libc::pid_t;
    // All calls below are async-signal-safe. Keep the reviewed executable open
    // across exec for shebang interpreters; the parent retains its own handle.
    unsafe {
        c.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 || libc::getppid() != parent
            {
                return Err(std::io::Error::other("parent gone"));
            }
            for n in [fd, output_fd].into_iter().flatten() {
                if libc::fcntl(n, libc::F_SETFD, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            for (resource, bound) in [
                (libc::RLIMIT_FSIZE, MAX_INPUT),
                (libc::RLIMIT_AS, 512 << 20),
                (libc::RLIMIT_NOFILE, 64),
                (libc::RLIMIT_CPU, u64::from(timeout) + 1),
            ] {
                let mut lim = libc::rlimit {
                    rlim_cur: 0,
                    rlim_max: 0,
                };
                if libc::getrlimit(resource, &mut lim) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                lim.rlim_cur = lim.rlim_cur.min(bound);
                lim.rlim_max = lim.rlim_max.min(bound);
                if libc::setrlimit(resource, &lim) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            libc::umask(0o077);
            Ok(())
        });
    }
    if stop.is_cancelled() {
        return Err(stopped());
    }
    let child = c.spawn().map_err(|_| {
        problem(
            "workflow_launch",
            "No se pudo iniciar el proceso configurado",
            "Comprueba el ejecutable y los permisos",
        )
    })?;
    let pid = child.id().ok_or_else(disk)? as libc::pid_t;
    let mut child = Child(child, pid);
    drop(pin);
    if let Some(value) = stdin {
        let mut pipe = child.0.stdin.take().ok_or_else(disk)?;
        pipe.write_all(value.expose().as_bytes())
            .await
            .map_err(|_| disk())?;
    }
    tokio::select! {
        _=stop.cancelled()=>Ok(None),
        _=tokio::time::sleep(std::time::Duration::from_secs(timeout.into()))=>Ok(None),
        exit=child.0.wait()=>Ok(exit.map_err(|_|disk())?.code()),
    }
}
#[cfg(windows)]
async fn process(
    binary: &Path,
    args: Vec<OsString>,
    cwd: &Path,
    stdin: Option<SecretToken>,
    timeout: u16,
    stop: &CancellationToken,
    pin: Option<ReviewedHandles>,
) -> Result<Option<i32>, Problem> {
    use crate::sidecars::windows;
    use tokio::io::AsyncWriteExt;
    if stop.is_cancelled() {
        return Err(stopped());
    }
    let executable = binary.to_owned();
    let cwd = cwd.to_owned();
    let cancellation = stop.child_token();
    let _abort = cancellation.clone().drop_guard();
    let (mut child, mut control, mut stdout, _output) = tokio::task::spawn_blocking(move || {
        let (result, area) = match pin {
            Some((digest, output)) => {
                if !safe_absolute(&executable)
                    || !executable
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
                {
                    return Err(bad());
                }
                let child = windows::post_command(&executable, &args, &cwd, &digest, &cancellation)
                    .map_err(|_| {
                        if cancellation.is_cancelled() {
                            stopped()
                        } else {
                            changed()
                        }
                    })?;
                (child, output)
            }
            None => (
                windows::python(&cwd, args, false).map_err(|_| platform())?,
                None,
            ),
        };
        Ok::<_, Problem>((result.0, result.1, result.2, area))
    })
    .await
    .map_err(|_| disk())??;

    // No user output is logged. Drain with constant memory so a verbose
    // command cannot prevent its own exit or tie up a blocking executor.
    let drain = tokio::spawn(async move {
        let _ = tokio::io::copy(&mut stdout, &mut tokio::io::sink()).await;
    });
    let outcome = tokio::select! {
        biased;
        _=stop.cancelled()=>Ok(None),
        _=tokio::time::sleep(std::time::Duration::from_secs(timeout.into()))=>Ok(None),
        exit=async {
            if let Some(value) = stdin {
                control.write_all(value.expose().as_bytes()).await.map_err(|_| disk())?;
                control.flush().await.map_err(|_| disk())?;
            }
            drop(control);
            child.wait().await.map_err(|_| disk())
        }=>exit.map(|s| s.code()),
    };
    // Close the non-inheritable Job on every path, including successful
    // commands which left descendants running. Wait before returning scratch.
    let _ = child.start_kill();
    let _ = tokio::time::timeout(std::time::Duration::from_secs(2), child.wait()).await;
    drain.abort();
    outcome
}
#[cfg(not(any(target_os = "linux", windows)))]
async fn process(
    _: &Path,
    _: Vec<OsString>,
    _: &Path,
    _: Option<SecretToken>,
    _: u16,
    _: &CancellationToken,
    _: Option<ReviewedHandles>,
) -> Result<Option<i32>, Problem> {
    Err(platform())
}
pub(super) fn platform() -> Problem {
    #[cfg(windows)]
    return problem(
        "workflow_platform",
        "No se pudo iniciar el extractor con los componentes de Windows",
        "Comprueba LIQUID_WINDOWS_PYTHON, el SHA-256 de Python y la disponibilidad de archiveint.dll",
    );
    #[cfg(not(windows))]
    problem(
        "workflow_platform",
        "El ejecutor de etapas no está disponible en esta plataforma",
        "Consulta las capacidades de la instalación",
    )
}
pub(super) async fn command(
    snap: Snapshot,
    cmd: PostCommand,
    r: &Record,
    stop: &CancellationToken,
) -> Result<(), Problem> {
    let extracted = if cmd.args.iter().any(|a| a == "{extracted}") {
        let publication = r.publication.clone().ok_or_else(changed)?;
        let options = r.run.rule.spec.extract.clone().ok_or_else(changed)?;
        let id = r.run.id;
        let cancellation = stop.clone();
        Some(
            tokio::task::spawn_blocking(move || {
                let area = publication.open(&options.directory, id)?;
                if !area.published
                    || publication.signature.as_deref()
                        != Some(&area.inventory(&options, &cancellation)?)
                {
                    return Err(changed());
                }
                Ok(area)
            })
            .await
            .map_err(|_| disk())??,
        )
    } else {
        None
    };
    let mut args = vec![];
    for arg in cmd.args {
        let value: OsString = match arg.as_str() {
            "{file}" => snap.input.as_os_str().into(),
            "{name}" => r.run.artifact.path.file_name().ok_or_else(bad)?.into(),
            "{sha256}" => r.run.artifact.sha256.clone().into(),
            "{extracted}" => extracted.as_ref().ok_or_else(bad)?.path.as_os_str().into(),
            _ => arg.into(),
        };
        args.push(value);
    }
    // Windows verifies and locks the original image through CreateProcessW,
    // preserving the trusted location of its adjacent runtime libraries.
    #[cfg(windows)]
    let handle = r.run.rule.executable_sha256.clone().ok_or_else(changed)?;
    #[cfg(not(windows))]
    let handle = {
        let pgm = cmd.program.clone();
        let stop2 = stop.clone();
        let snapshot_program = snap.dir.path().join("program");
        let (handle, digest) = tokio::task::spawn_blocking(move || {
            let mut f = file(&pgm)?;
            let mut out = File::create_new(&snapshot_program).map_err(|_| disk())?;
            let (hash, _) = copy_hash(&mut f, &mut out, 64 << 20, &stop2)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                out.set_permissions(std::fs::Permissions::from_mode(0o500))
                    .map_err(|_| disk())?;
            }
            drop(out);
            Ok::<_, Problem>((file(&snapshot_program)?, hash))
        })
        .await
        .map_err(|_| disk())??;
        if Some(digest) != r.run.rule.executable_sha256 {
            return Err(changed());
        }
        handle
    };
    match process(
        &cmd.program,
        args,
        snap.dir.path(),
        None,
        cmd.timeout_seconds,
        stop,
        Some((handle, extracted)),
    )
    .await?
    {
        Some(0) => Ok(()),
        Some(_) => Err(problem(
            "post_command_failed",
            "La acción posterior terminó con error",
            "Revisa sus efectos antes de decidir si repetirla",
        )),
        None => Err(unknown()),
    }
}
pub(super) async fn unpack(
    snap: &Snapshot,
    folder: &Path,
    opts: &Extraction,
    secret: Option<SecretToken>,
    stop: &CancellationToken,
) -> Result<(), Problem> {
    let args = vec![
        "-I".into(),
        "-S".into(),
        "-B".into(),
        "-c".into(),
        include_str!("archive_reader.py").into(),
        snap.input.as_os_str().into(),
        opts.max_files.to_string().into(),
        opts.max_bytes.to_string().into(),
    ];
    match process(
        Path::new("/usr/bin/python3"),
        args,
        folder,
        secret,
        60,
        stop,
        None,
    )
    .await?
    {
        Some(0) => Ok(()),
        Some(21) => Err(limit()),
        Some(22) => Err(problem(
            "archive_password",
            "El archivo necesita una contraseña válida",
            "Introduce la contraseña para esta etapa",
        )),
        Some(23) => Err(platform()),
        Some(25) => Err(problem(
            "archive_encryption_unsupported",
            "El decodificador no admite este método de cifrado",
            "Conserva el archivo y utiliza un decodificador compatible",
        )),
        Some(24) => Err(disk()),
        None => Err(stopped()),
        _ => Err(problem(
            "archive_invalid",
            "Se rechazó la estructura o el contenido del archivo",
            "Comprueba formato, integridad, rutas y tipos de entrada",
        )),
    }
}
