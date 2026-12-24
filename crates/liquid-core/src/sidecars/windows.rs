//! Windows 10+ supervisor. The allow-listed handle and Job lists are applied
//! by CreateProcessW before the sole primary thread can run user code.
pub(crate) mod accounting;

use super::*;
use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io::{self, PipeReader};
use std::mem::{size_of, size_of_val};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
    Storage::FileSystem::{FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ},
    System::{JobObjects::*, SystemInformation::GetWindowsDirectoryW, Threading::*},
};

const YTDLP_WIN_SHA: &str = "ac8abef21e2c2a6a341cff7969b05497aad40390b22beb5ab1bd1cdcf8792df5";

fn failure() -> Problem {
    problem(
        "media_windows_job",
        "Windows no pudo iniciar el auxiliar con el presupuesto y el aislamiento requeridos",
    )
}
fn system_dir() -> Result<PathBuf, Problem> {
    let mut path = vec![0u16; 32768];
    // SAFETY: path has capacity for the full advertised writable slice.
    let n = unsafe { GetWindowsDirectoryW(path.as_mut_ptr(), path.len() as u32) } as usize;
    if n == 0 || n >= path.len() {
        return Err(failure());
    }
    Ok(OsString::from_wide(&path[..n]).into())
}
pub(super) fn expected(tool: Tool) -> Result<String, Problem> {
    let pin = match tool {
        Tool::Ytdlp if cfg!(target_arch = "x86_64") => return Ok(YTDLP_WIN_SHA.to_owned()),
        Tool::Ytdlp => return Err(missing()),
        Tool::Ffmpeg => "LIQUID_WINDOWS_FFMPEG_SHA256",
        Tool::Ffprobe => "LIQUID_WINDOWS_FFPROBE_SHA256",
    };
    expected_sha(pin)
}
fn expected_sha(pin: &str) -> Result<String, Problem> {
    std::env::var(pin)
        .ok()
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(|s| s.to_ascii_lowercase())
        .ok_or_else(|| {
            problem(
                "media_component_pin",
                "Configura el SHA-256 obtenido de una fuente de confianza para este ejecutable",
            )
        })
}
pub(super) fn locate(tool: Tool) -> Result<PathBuf, Problem> {
    expected(tool)?;
    sidecar_path(tool.id())
}
/// A private distribution may provide a dedicated, trusted installation.
/// Only explicitly pinned binaries can be selected from this directory.
fn sidecar_directory() -> Result<PathBuf, Problem> {
    if let Some(path) = std::env::var_os("LIQUID_WINDOWS_SIDECAR_DIR") {
        let path = PathBuf::from(path);
        if !crate::publication_windows::valid_path(&path) {
            return Err(missing());
        }
        Ok(path)
    } else {
        let win = system_dir()?;
        Ok(win
            .ancestors()
            .last()
            .ok_or_else(missing)?
            .join("Program Files")
            .join("Liquid")
            .join("sidecars"))
    }
}
fn sidecar_path(name: &str) -> Result<PathBuf, Problem> {
    let path = sidecar_directory()?.join(format!("{name}.exe"));
    if !path.is_file() {
        return Err(missing());
    }
    Ok(path)
}
/// One verified image per operation. A multi-step inventory or extraction
/// retains the executable and ancestor pins until all child processes exit.
/// Nothing is cached across operations or trusted by pathname alone.
pub(super) struct VerifiedImage {
    path: PathBuf,
    _guards: Vec<File>,
    _slot: tokio::sync::SemaphorePermit<'static>,
    pub(super) sha256: String,
}

pub(super) async fn verify(
    path: &Path,
    cancel: &CancellationToken,
) -> Result<VerifiedImage, Problem> {
    check(cancel)?;
    let slot = PROCESSES
        .try_acquire()
        .map_err(|_| problem("media_busy", "Los dos procesos multimedia están ocupados"))?;
    let path = path.to_owned();
    let token = cancel.child_token();
    let _cancel_verification = token.clone().drop_guard();
    tokio::task::spawn_blocking(move || {
        let tool = [Tool::Ytdlp, Tool::Ffmpeg, Tool::Ffprobe]
            .into_iter()
            .find(|t| locate(*t).is_ok_and(|p| p == path))
            .ok_or_else(missing)?;
        let sha256 = expected(tool)?;
        let guards = lock_binary(&path, Some(&sha256), &token)?;
        Ok(VerifiedImage {
            path,
            _guards: guards,
            _slot: slot,
            sha256,
        })
    })
    .await
    .map_err(|_| failure())?
}

fn lock_binary(
    path: &Path,
    pin: Option<&str>,
    cancel: &CancellationToken,
) -> Result<Vec<File>, Problem> {
    let mut guards = crate::publication_windows::pin_directory(path.parent().ok_or_else(missing)?)
        .map_err(|_| missing())?;
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|_| missing())?;
    crate::publication_windows::regular(&file).map_err(|_| missing())?;
    if let Some(expected) = pin
        && sha_reader(&mut file, 256 * 1024 * 1024, cancel)?.0 != expected
    {
        return Err(problem(
            "media_component_hash",
            "El ejecutable difiere del SHA-256 autorizado",
        ));
    }
    guards.push(file);
    Ok(guards)
}
fn wide(value: &OsStr) -> Result<Vec<u16>, Problem> {
    let v: Vec<_> = value.encode_wide().chain(std::iter::once(0)).collect();
    if v[..v.len() - 1].contains(&0) {
        return Err(invalid());
    }
    Ok(v)
}
fn argv_wide(path: &Path, args: &[OsString]) -> Result<Vec<u16>, Problem> {
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    let mut line = Vec::new();
    for item in std::iter::once(path.as_os_str()).chain(args.iter().map(OsString::as_os_str)) {
        if !line.is_empty() {
            line.push(32);
        }
        line.push(QUOTE);
        let mut count = 0;
        for c in item.encode_wide() {
            if c == 0 {
                return Err(invalid());
            }
            if c == SLASH {
                count += 1;
                continue;
            }
            let escapes = if c == QUOTE { count * 2 + 1 } else { count };
            line.extend(std::iter::repeat_n(SLASH, escapes));
            count = 0;
            line.push(c);
        }
        line.extend(std::iter::repeat_n(SLASH, count * 2));
        line.push(QUOTE);
    }
    line.push(0);
    if line.len() > 32767 {
        return Err(limit());
    }
    Ok(line)
}
fn env_block(cwd: &Path) -> Result<Vec<u16>, Problem> {
    let system = system_dir()?;
    let mut block = Vec::new();
    for (key, value) in [
        ("CURL_HOME", cwd),
        ("HOME", cwd),
        ("LC_ALL", Path::new("C")),
        ("PATH", &system.join("System32")),
        ("SystemRoot", &system),
        ("TEMP", cwd),
        ("TMP", cwd),
        ("USERPROFILE", cwd),
        ("XDG_CACHE_HOME", cwd),
        ("XDG_CONFIG_HOME", cwd),
    ] {
        let mut entry = OsString::from(key);
        entry.push("=");
        entry.push(value.as_os_str());
        block.extend(wide(&entry)?);
    }
    block.push(0);
    Ok(block)
}
fn owned(raw: HANDLE) -> Result<OwnedHandle, Problem> {
    if raw.is_null() {
        return Err(failure());
    }
    // SAFETY: only successful Win32 calls returning a newly owned handle are passed.
    Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
}
fn inheritable(handle: &impl AsRawHandle) -> Result<OwnedHandle, Problem> {
    let mut duplicate = null_mut();
    // SAFETY: the input handle remains owned by the caller, duplicate receives a new handle.
    unsafe {
        let proc = GetCurrentProcess();
        if DuplicateHandle(
            proc,
            handle.as_raw_handle(),
            proc,
            &mut duplicate,
            0,
            1,
            DUPLICATE_SAME_ACCESS,
        ) == 0
        {
            return Err(failure());
        }
    }
    owned(duplicate)
}
struct Attributes(Vec<usize>);
impl Attributes {
    fn new() -> Result<Self, Problem> {
        let mut n = 0;
        // SAFETY: the first call queries the required size of a two-entry list.
        unsafe {
            InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut n);
        }
        if n == 0 {
            return Err(failure());
        }
        let mut storage = vec![0usize; n.div_ceil(size_of::<usize>())];
        // SAFETY: the backing buffer is properly aligned, writable and remains valid until Drop.
        if unsafe { InitializeProcThreadAttributeList(storage.as_mut_ptr().cast(), 2, 0, &mut n) }
            == 0
        {
            return Err(failure());
        }
        Ok(Self(storage))
    }
    fn add(&mut self, key: u32, handles: &[HANDLE]) -> Result<(), Problem> {
        // SAFETY: caller keeps handles alive and the slice in place until CreateProcess returns.
        if unsafe {
            UpdateProcThreadAttribute(
                self.0.as_mut_ptr().cast(),
                0,
                key as usize,
                handles.as_ptr().cast(),
                size_of_val(handles),
                null_mut(),
                null(),
            )
        } == 0
        {
            return Err(failure());
        }
        Ok(())
    }
}
impl Drop for Attributes {
    fn drop(&mut self) {
        // SAFETY: new successfully initialized this list in its backing allocation.
        unsafe {
            DeleteProcThreadAttributeList(self.0.as_mut_ptr().cast());
        }
    }
}
struct Running {
    _job: OwnedHandle,
    process: OwnedHandle,
    stdout: PipeReader,
    stderr: PipeReader,
}
fn launch(path: &Path, args: &[OsString], cwd: &Path) -> Result<Running, Problem> {
    launch_inner(path, args, cwd, None, accounting::session())
}
fn launch_inner(
    path: &Path,
    args: &[OsString],
    cwd: &Path,
    input: Option<&PipeReader>,
    session: Option<&OwnedHandle>,
) -> Result<Running, Problem> {
    // SAFETY: null attributes and name produce a private, non-inheritable unnamed job.
    let job = owned(unsafe { CreateJobObjectW(null(), null()) })?;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_JOB_MEMORY
        | JOB_OBJECT_LIMIT_JOB_TIME
        | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
    limits.BasicLimitInformation.ActiveProcessLimit = 3;
    limits.BasicLimitInformation.PerJobUserTimeLimit = 90 * 10_000_000;
    limits.JobMemoryLimit = 1024 * 1024 * 1024;
    // SAFETY: passing the size and address of a fully initialized matching structure.
    if unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of_val(&limits) as u32,
        )
    } == 0
    {
        return Err(failure());
    }
    let (stdout, writeout) = io::pipe().map_err(|_| failure())?;
    let (stderr, writeerr) = io::pipe().map_err(|_| failure())?;
    let (stdin, err) = if let Some(pipe) = input {
        let null = OpenOptions::new()
            .write(true)
            .open("NUL")
            .map_err(|_| failure())?;
        (inheritable(pipe)?, inheritable(&null)?)
    } else {
        let nul = File::open("NUL").map_err(|_| failure())?;
        (inheritable(&nul)?, inheritable(&writeerr)?)
    };
    let out = inheritable(&writeout)?;
    let handles = [
        stdin.as_raw_handle(),
        out.as_raw_handle(),
        err.as_raw_handle(),
    ];
    // The accounting parent goes first. The private job stays the immediate
    // owner of the per-operation limits and of KILL_ON_JOB_CLOSE.
    let jobs = [
        session.map_or(null_mut(), AsRawHandle::as_raw_handle),
        job.as_raw_handle(),
    ];
    let job_list = if session.is_some() {
        &jobs[..]
    } else {
        &jobs[1..]
    };
    let mut attrs = Attributes::new()?;
    attrs.add(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &handles)?;
    attrs.add(PROC_THREAD_ATTRIBUTE_JOB_LIST, job_list)?;
    let executable = wide(path.as_os_str())?;
    let mut cmd = argv_wide(path, args)?;
    let cwd_w = wide(cwd.as_os_str())?;
    let env = env_block(cwd)?;
    let mut startup = STARTUPINFOEXW::default();
    startup.StartupInfo.cb = size_of_val(&startup) as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.StartupInfo.hStdInput = handles[0];
    startup.StartupInfo.hStdOutput = handles[1];
    startup.StartupInfo.hStdError = handles[2];
    startup.lpAttributeList = attrs.0.as_mut_ptr().cast();
    let mut info = PROCESS_INFORMATION::default();
    let flags = EXTENDED_STARTUPINFO_PRESENT
        | CREATE_UNICODE_ENVIRONMENT
        | CREATE_NO_WINDOW
        | CREATE_SUSPENDED;
    // SAFETY: paths and environment are terminated UTF-16; buffers, allowlists and their
    // members remain live throughout this call. Only the listed standard handles inherit.
    if unsafe {
        CreateProcessW(
            executable.as_ptr(),
            cmd.as_mut_ptr(),
            null(),
            null(),
            1,
            flags,
            env.as_ptr().cast(),
            cwd_w.as_ptr(),
            &startup.StartupInfo,
            &mut info,
        )
    } == 0
    {
        return Err(failure());
    }
    let process = owned(info.hProcess)?;
    let thread = owned(info.hThread)?;
    if !accounting::contains(&job, &process)
        || session.is_some_and(|parent| !accounting::contains(parent, &process))
        // SAFETY: CreateProcess returned this suspended primary thread.
        || unsafe { ResumeThread(thread.as_raw_handle()) } != 1
    {
        // Fail closed even if the membership query unexpectedly reports no job.
        // SAFETY: CreateProcess returned a live process handle with termination rights.
        unsafe {
            TerminateProcess(process.as_raw_handle(), 1);
        }
        return Err(failure());
    }
    Ok(Running {
        _job: job,
        process,
        stdout,
        stderr,
    })
}

/// A bounded streaming child. Dropping its non-inheritable job handle kills
/// all descendants even on abrupt daemon exit. Secrets cross only stdin.
pub(crate) struct PipeProcess {
    job: Option<OwnedHandle>,
    process: OwnedHandle,
    _verified: Vec<File>,
}

impl PipeProcess {
    pub(crate) fn start_kill(&mut self) -> io::Result<()> {
        drop(self.job.take());
        Ok(())
    }
    pub(crate) async fn wait(&mut self) -> io::Result<std::process::ExitStatus> {
        use std::os::windows::process::ExitStatusExt;
        wait(&self.process)
            .await
            .map(std::process::ExitStatus::from_raw)
            .map_err(|_| io::Error::other("cannot observe child exit"))
    }
}
pub(crate) type PipeOutput = std::pin::Pin<Box<dyn tokio::io::AsyncRead + Send>>;
pub(crate) type PipeChild = (PipeProcess, tokio::fs::File, PipeOutput);

/// Anonymous Windows pipes are synchronous. A slow network read must never
/// occupy one of the daemon's four blocking threads needed for checkpoints.
/// One short-lived reader per bounded child, one buffered chunk in flight.
fn output_pipe(mut reader: PipeReader) -> Result<PipeOutput, Problem> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    std::thread::Builder::new()
        .name("liquid-pipe".into())
        .stack_size(256 << 10)
        .spawn(move || {
            loop {
                let mut chunk = vec![0u8; 32 << 10];
                match reader.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        chunk.truncate(n);
                        if tx.blocking_send(Ok(io::Cursor::new(chunk))).is_err() {
                            break;
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) if e.kind() == io::ErrorKind::BrokenPipe => break,
                    Err(e) => {
                        let _ = tx.blocking_send(Err(e));
                        break;
                    }
                }
            }
        })
        .map_err(|_| failure())?;
    let stream = futures_util::stream::poll_fn(move |cx| rx.poll_recv(cx));
    Ok(Box::pin(tokio_util::io::StreamReader::new(stream)))
}

fn pipe_child(
    path: &Path,
    args: &[OsString],
    cwd: &Path,
    pin: Option<&str>,
) -> Result<PipeChild, Problem> {
    let verified = lock_binary(path, pin, &CancellationToken::new())?;
    verified_child(path, args, cwd, verified)
}

fn verified_child(
    path: &Path,
    args: &[OsString],
    cwd: &Path,
    verified: Vec<File>,
) -> Result<PipeChild, Problem> {
    let (input, writer) = io::pipe().map_err(|_| failure())?;
    let Running {
        _job,
        process,
        stdout,
        ..
    } = launch_inner(path, args, cwd, Some(&input), accounting::session())?;
    let child = PipeProcess {
        job: Some(_job),
        process,
        _verified: verified,
    };
    Ok((
        child,
        tokio::fs::File::from_std(File::from(OwnedHandle::from(writer))),
        output_pipe(stdout)?,
    ))
}

pub(crate) fn curl(cwd: &Path, config: bool) -> Result<PipeChild, Problem> {
    const PIN: &str = "LIQUID_WINDOWS_CURL_SHA256";
    let (path, pin) = if std::env::var_os(PIN).is_some() {
        (sidecar_path("curl")?, Some(expected_sha(PIN)?))
    } else {
        // Only the Windows installation's own binary may run without a pin.
        (system_dir()?.join("System32").join("curl.exe"), None)
    };
    let args = if config {
        argv(&["--disable", "--config", "-"])
    } else {
        argv(&["--disable", "--version"])
    };
    pipe_child(&path, &args, cwd, pin.as_deref())
}

/// Isolated Python for the two embedded, fixed workers. The wheel's native
/// extension is loaded from a pinned absolute path, never via import search.
pub(crate) fn python(
    cwd: &Path,
    mut args: Vec<OsString>,
    torrent: bool,
) -> Result<PipeChild, Problem> {
    const LT_CP312_X64: &str = "8e4344ec2a3357e401c02bd9f09b921cdc70d14234458bffdee8fa05ea9a4057";
    let path = std::env::var_os("LIQUID_WINDOWS_PYTHON")
        .map(PathBuf::from)
        .filter(|p| {
            crate::publication_windows::valid_path(p)
                && p.extension().is_some_and(|s| s.eq_ignore_ascii_case("exe"))
        })
        .ok_or_else(missing)?;
    let pin = expected_sha("LIQUID_WINDOWS_PYTHON_SHA256")?;
    let mut guards = crate::publication_windows::pin_directory(cwd).map_err(|_| missing())?;
    if torrent {
        if !cfg!(target_arch = "x86_64") {
            return Err(missing());
        }
        let binding = sidecar_directory()?
            .join("libtorrent")
            .join("__init__.cp312-win_amd64.pyd");
        guards.extend(lock_binary(
            &binding,
            Some(LT_CP312_X64),
            &CancellationToken::new(),
        )?);
        args.push(binding.into_os_string());
    }
    let mut proc = pipe_child(&path, &args, cwd, Some(&pin))?;
    proc.0._verified.extend(guards);
    Ok(proc)
}

pub(crate) fn post_command(
    path: &Path,
    args: &[OsString],
    cwd: &Path,
    pin: &str,
    cancel: &CancellationToken,
) -> Result<PipeChild, Problem> {
    let mut guards = lock_binary(path, Some(pin), cancel)?;
    guards.extend(crate::publication_windows::pin_directory(cwd).map_err(|_| missing())?);
    check(cancel)?;
    verified_child(path, args, cwd, guards)
}
async fn read(pipe: PipeReader, bound: u64) -> Result<Vec<u8>, Problem> {
    use tokio::io::AsyncReadExt;
    let mut bytes = Vec::new();
    output_pipe(pipe)?
        .take(bound + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| failure())?;
    if bytes.len() as u64 > bound {
        return Err(limit());
    }
    Ok(bytes)
}
async fn wait(process: &OwnedHandle) -> Result<u32, Problem> {
    loop {
        // SAFETY: the process handle remains owned while reading its completion state.
        match unsafe { WaitForSingleObject(process.as_raw_handle(), 0) } {
            WAIT_OBJECT_0 => {
                let mut exit = 0;
                if unsafe { GetExitCodeProcess(process.as_raw_handle(), &mut exit) } == 0 {
                    return Err(failure());
                }
                return Ok(exit);
            }
            WAIT_TIMEOUT => tokio::time::sleep(Duration::from_millis(10)).await,
            _ => return Err(failure()),
        }
    }
}

async fn write_bounded(
    mut input: PipeOutput,
    output: &mut tokio::fs::File,
    maximum: u64,
) -> Result<(), Problem> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut remaining = maximum;
    let mut bytes = vec![0; 64 << 10];
    loop {
        let n = input.read(&mut bytes).await.map_err(|_| io_error())?;
        if n == 0 {
            return Ok(());
        }
        remaining = remaining.checked_sub(n as u64).ok_or_else(limit)?;
        output
            .write_all(&bytes[..n])
            .await
            .map_err(|_| io_error())?;
    }
}

/// Exclusively borrow the probe's process permit during the intervening mux.
/// Its executable and directories stay pinned from the first track through
/// the final packet check. FFmpeg gets its own independent hash and handles.
pub(super) async fn run_mux(
    _probe: &mut VerifiedImage,
    args: &[OsString],
    cwd: &Path,
    destination: &Path,
    cancel: &CancellationToken,
) -> Result<(), Problem> {
    use tokio::io::AsyncWriteExt;
    check(cancel)?;
    let token = cancel.child_token();
    let _cancel_verification = token.clone().drop_guard();
    let stage = destination.to_owned();
    let (path, _guards, mut file) = tokio::task::spawn_blocking(move || {
        let path = locate(Tool::Ffmpeg)?;
        let mut guards = lock_binary(&path, Some(&expected(Tool::Ffmpeg)?), &token)?;
        guards.extend(
            crate::publication_windows::pin_directory(stage.parent().ok_or_else(invalid)?)
                .map_err(|_| io_error())?,
        );
        let file = crate::publication_windows::open_stage(&stage, true).map_err(|_| io_error())?;
        Ok::<_, Problem>((path, guards, tokio::fs::File::from_std(file)))
    })
    .await
    .map_err(|_| failure())??;
    check(cancel)?;
    let Running {
        _job,
        process,
        stdout,
        stderr,
    } = launch(&path, args, cwd)?;
    let input = output_pipe(stdout)?;
    let outcome = tokio::select! {
        result = async {
            let ((), err, status) = tokio::try_join!(
                write_bounded(input, &mut file, MAX_TRACK_BYTES),
                read(stderr, 32768),
                wait(&process)
            )?;
            if status == 0 { Ok(()) } else { Err(classify(&err)) }
        } => result,
        _ = cancel.cancelled() => Err(cancelled()),
        _ = tokio::time::sleep(Duration::from_secs(90)) => Err(limit()),
    };
    drop(_job);
    if outcome.is_err() {
        let _ = tokio::time::timeout(Duration::from_secs(2), wait(&process)).await;
    }
    // Await the final blocking write even when the operation was cancelled.
    file.flush().await.map_err(|_| io_error())?;
    outcome?;
    file.sync_all().await.map_err(|_| io_error())
}
pub(super) async fn run(
    image: &VerifiedImage,
    args: &[OsString],
    cwd: &Path,
    bound: u64,
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<Vec<u8>, Problem> {
    check(cancel)?;
    let Running {
        _job,
        process,
        stdout,
        stderr,
    } = launch(&image.path, args, cwd)?;
    // Keep the image and path pins as well as the kill-on-close job through cleanup.
    let result = tokio::select! {
        result=async {let (out,err,status)=tokio::try_join!(read(stdout,bound),read(stderr,32768),wait(&process))?;
            if status==0{Ok(out)}else{Err(classify(&err))}
        }=>result,
        _=cancel.cancelled()=>Err(cancelled()),
        _=tokio::time::sleep(timeout)=>Err(limit()),
    };
    drop(_job);
    // Wait only for this killed root after closing its non-inheritable job handle.
    if result.is_err() {
        let _ = tokio::time::timeout(Duration::from_secs(2), wait(&process)).await;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn media_stream_never_writes_past_the_daemon_file_budget() {
        use std::io::Write;
        let mut storage = tokio::fs::File::from_std(tempfile::tempfile().unwrap());
        let (input, mut tx) = io::pipe().unwrap();
        tx.write_all(b"too many bytes").unwrap();
        drop(tx);
        let result = write_bounded(output_pipe(input).unwrap(), &mut storage, 5).await;
        assert_eq!(result.unwrap_err().code, "media_limit");
        assert!(storage.metadata().await.unwrap().len() <= 5);
    }

    #[test]
    fn arguments_preserve_embedded_quotes_and_trailing_backslashes() {
        let cmd = argv_wide(
            Path::new("C:\\Program Files\\Liquid\\sidecars\\ffprobe.exe"),
            &argv(&["", "a b", "a\"b", "last\\"]),
        )
        .unwrap();
        assert_eq!(
            String::from_utf16(&cmd[..cmd.len() - 1]).unwrap(),
            r#""C:\Program Files\Liquid\sidecars\ffprobe.exe" "" "a b" "a\"b" "last\\""#
        );
        assert!(argv_wide(Path::new("tool"), &argv(&["x\0y"])).is_err());
    }

    // Run this same executable under the production supervisor, then start a
    // real descendant. A readiness file written by the grandchild proves that
    // it entered user code. Neither a transient console host nor a shell
    // exiting before starting its command can satisfy the parent assertions.
    const TREE_ARGS: &[&str] = &[
        "--exact",
        "sidecars::windows::tests::job_contains_child_tree_before_releasing_primary_thread",
        "--test-threads=1",
    ];

    pub(super) async fn live_tree(cwd: &Path, session: Option<&OwnedHandle>) -> Running {
        std::fs::File::create_new(cwd.join("launch-test-child")).unwrap();
        let run = launch_inner(
            &std::env::current_exe().unwrap(),
            &argv(TREE_ARGS),
            cwd,
            None,
            session,
        )
        .unwrap();
        tokio::time::timeout(Duration::from_secs(7), async {
            while !cwd.join("child-is-running").is_file() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("supervised process did not start its descendant");
        let child = std::fs::read_to_string(cwd.join("child-is-running")).unwrap();
        let child = accounting::member_handle(&run._job, child.parse().unwrap())
            .expect("the grandchild must belong to the operation job");
        if let Some(job) = session {
            assert!(accounting::contains(job, &child));
        }
        run
    }

    #[tokio::test]
    async fn job_contains_child_tree_before_releasing_primary_thread() {
        use std::os::windows::process::CommandExt;
        // Roles exist only in the unique temporary working directory created
        // by live_tree. Even if supervision breaks, the pair exits on its own.
        if Path::new("launch-test-child").is_file() {
            if std::env::var_os("LIQUID_TEST_GRANDCHILD").is_some() {
                std::fs::write("child-starting", std::process::id().to_string()).unwrap();
                std::fs::rename("child-starting", "child-is-running").unwrap();
                tokio::time::sleep(Duration::from_secs(15)).await;
            } else {
                let status = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(TREE_ARGS)
                    .creation_flags(DETACHED_PROCESS)
                    .env("LIQUID_TEST_GRANDCHILD", "1")
                    .status()
                    .unwrap();
                assert!(status.success());
            }
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let run = live_tree(dir.path(), accounting::session()).await;
        let seen = tokio::time::timeout(Duration::from_secs(4), async {
            loop {
                let mut status = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
                // SAFETY: valid live job handle and writable accounting information structure.
                let ok = unsafe {
                    QueryInformationJobObject(
                        run._job.as_raw_handle(),
                        JobObjectBasicAccountingInformation,
                        (&mut status as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                        size_of_val(&status) as u32,
                        null_mut(),
                    )
                };
                assert_ne!(ok, 0);
                if status.ActiveProcesses >= 2 {
                    break status.ActiveProcesses;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        assert!(seen <= 3);
        drop(run._job);
        tokio::time::timeout(Duration::from_secs(3), wait(&run.process))
            .await
            .unwrap()
            .unwrap();
        // Inherited pipe writers of *all* descendants must be closed as well.
        tokio::time::timeout(Duration::from_secs(3), read(run.stdout, 16384))
            .await
            .unwrap()
            .unwrap();
    }
}
